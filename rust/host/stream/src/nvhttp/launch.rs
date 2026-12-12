//! `/launch` and `/resume`, and the launch of a WebRTC session: the order of a launch, the same for both
//! transports (`launch_back_half`). Its steps are in `launch_steps`.

use super::*;

// Launching prepares displays and audio and runs prep commands, for seconds
// to minutes: on the blocking pool, not on the workers that serve every
// other request.
pub(super) async fn launch(
    State(h): State<Shared>,
    Extension(connection): Extension<Connection>,
    Query(args): Query<Args>,
) -> Response {
    blocking(move || start(h, connection, args, false)).await
}
pub(super) async fn resume(
    State(h): State<Shared>,
    Extension(connection): Extension<Connection>,
    Query(args): Query<Args>,
) -> Response {
    blocking(move || start(h, connection, args, true)).await
}
pub(super) async fn blocking(work: impl FnOnce() -> Response + Send + 'static) -> Response {
    tokio::task::spawn_blocking(work)
        .await
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}
pub fn check_streaming_session(h: &Shared, phase: &'static str) -> Result<()> {
    #[cfg(any(test, feature = "test-support"))]
    let result = match &h.reconnect_fixture {
        Some(fixture) => fixture.check_streaming_session(),
        None => ensure_windows_streaming_session(),
    };
    #[cfg(not(any(test, feature = "test-support")))]
    let result = {
        let _ = h;
        ensure_windows_streaming_session()
    };
    // Success is useful evidence too: launch preparation can take seconds or
    // minutes, so the final accepted-launch timestamp is not the first check.
    tracing::info!(
        phase,
        ready = result.is_ok(),
        "Windows streaming session gate sampled"
    );
    result
}
/// Runs `work` and logs how long it took, so a launch's waits show in the log: the codec wait,
/// the previous streams' teardown, the display and the app. Moonlight times a launch request out,
/// and none of these had a measurement.
pub(crate) fn timed<T>(step: &'static str, work: impl FnOnce() -> T) -> T {
    let began = Instant::now();
    let result = work();
    tracing::info!(
        step,
        ms = began.elapsed().as_millis() as u64,
        "launch step timing"
    );
    result
}
pub fn start(h: Shared, connection: Connection, args: Args, resume: bool) -> Response {
    let began = Instant::now();
    // A game an earlier host run left running with its settings files swapped in is the running
    // app this launch joins, not one to start beside it (issue #187).
    crate::game_settings::adopt(&h);
    let requested = args
        .get("appid")
        .and_then(|id| id.parse::<u32>().ok())
        .unwrap_or(0);
    let active = remote_game(&h);
    let control = remote::identify(requested, args.get("appuuid").map_or("", String::as_str))
        .or_else(|| {
            active
                .as_ref()
                .filter(|game| requested == remote::running_game_id(game.app.id))
                .map(|_| Control::RunningGame)
        });
    // A device streams its second screen under one pairing: the launch carries `rlSecondScreen=1`
    // and the client is the device's second screen (`as_requested`), which every session rule
    // treats as a device of its own, so it neither replaces the first screen's stream nor shares
    // its display. Only a launch of a paired, authorized device gets there.
    let joins_running = control.is_none()
        && !resume
        && requested != 0
        && active.as_ref().is_some_and(|game| game.app.id == requested);
    let mut invited_view = false;
    let mut guest_view_only = false;
    let authorized = validate_launch_client(&h, &connection, control, resume).or_else(|error| {
        // A device paired from an invite may not launch: it joins the game being played with
        // View streams alone, as a resume of it would.
        if !joins_running {
            return Err(error);
        }
        match validate_launch_client(&h, &connection, control, true) {
            Ok(client) if crate::invites::invited_live(&client) => {
                invited_view = true;
                Ok(client)
            }
            // A later-paired stock Moonlight device with View streams sees `currentgame=0`
            // in `/serverinfo` and sends `/launch?appid=X` when clicking the running game.
            // When `guest_join` is enabled, admit it to the guest-join gate instead of 401.
            Ok(client)
                if h.config.read().unwrap().get("guest_join", "off") != "off"
                    && !args.get("input_only").is_some_and(|v| v == "1")
                    && !args.get("remote_monitor").is_some_and(|v| v == "1")
                    && !crate::nvhttp::launch_steps::mic_only_requested(&args) =>
            {
                guest_view_only = true;
                Ok(client)
            }
            _ => Err(error),
        }
    });
    let client = match authorized {
        Ok(c) => c,
        Err(error) => {
            tracing::warn!(%error, app_id = requested, resume, "Moonlight launch authorization failed");
            return xml(401, &[], Some(error.to_string()));
        }
    };
    // A device joining another device's game becomes its guest when `guest_join` lets it
    // (`multiclient`), and may wait for the owner's answer: before the launch lock, so other
    // launches, the owner's among them, go on meanwhile. Otherwise it streams as it always did.
    let plain = matches!(control, None | Some(Control::Resume | Control::RunningGame))
        && !args.get("input_only").is_some_and(|v| v == "1")
        && !args.get("remote_monitor").is_some_and(|v| v == "1");
    // Every plain start or resume that doesn't join another device's game may wait for the PC's
    // answer (`connect_ask`, fork addition), once the guest gate below says so: a guest join is
    // asked there, so nothing is asked twice.
    let asks_to_connect = plain
        && !invited_view
        && !guest_view_only
        && !crate::nvhttp::launch_steps::mic_only_requested(&args);
    let mut gate_attempts = 0u8;
    let (guest, _transition) = loop {
        let active_now = remote_game(&h);
        let joins_game = resume
            || matches!(control, Some(Control::Resume | Control::RunningGame))
            || (control.is_none()
                && requested != 0
                && active_now
                    .as_ref()
                    .is_some_and(|game| game.app.id == requested));
        let guest = match h.device_guests.gate(
            &h,
            &crate::multiclient::Join {
                client: &client,
                joins_game,
                plain,
            },
        ) {
            Ok(crate::multiclient::Gate::Guest { id, .. }) => Some(id),
            Ok(crate::multiclient::Gate::NotGuest) if asks_to_connect => {
                if let Err(refusal) = crate::connect_ask::gate(&h, &client) {
                    return launch_response(
                        Err(LaunchFailure(refusal.status(), refusal.message()).into()),
                        requested,
                        if resume { "resume" } else { "gamesession" },
                        resume,
                        false,
                    );
                }
                None
            }
            Ok(crate::multiclient::Gate::NotGuest) => None,
            Err(refusal) => {
                return launch_response(
                    Err(LaunchFailure(refusal.status(), refusal.message()).into()),
                    requested,
                    if resume { "resume" } else { "gamesession" },
                    resume,
                    false,
                );
            }
        };
        // The device's earlier launch that still prepares is given up for this one, as its
        // queued launch is (`Sessions::supersede`), rather than waited for.
        if plain {
            h.stop_launch(|device| device == client.uuid);
        }
        let transition = h.launch_transition.lock().unwrap();
        let joins_now = resume
            || matches!(control, Some(Control::Resume | Control::RunningGame))
            || (control.is_none()
                && requested != 0
                && remote_game(&h).is_some_and(|game| game.app.id == requested));
        if guest.is_none() && plain && joins_now && h.device_guests.requires_guest_gate(&h, &client)
        {
            drop(transition);
            gate_attempts += 1;
            if gate_attempts >= 3 {
                return launch_response(
                    Err(LaunchFailure(503, STILL_CLOSING).into()),
                    requested,
                    if resume { "resume" } else { "gamesession" },
                    resume,
                    false,
                );
            }
            continue;
        }
        break (guest, transition);
    };
    // If the running game exited (or changed) before the launch lock was acquired, a
    // View-streams-only client admitted for guest-join or an invite must not fall through
    // to launching an app.
    let running_app_id = remote_game(&h).map(|game| game.app.id);
    if view_only_launch_refused(
        guest_view_only,
        invited_view,
        client.allows(butterpollo_session::state::LAUNCH_APPS),
        guest.is_some(),
        requested,
        running_app_id,
    ) {
        tracing::warn!(
            client = %client.name,
            app_id = requested,
            invited_view,
            guest_view_only,
            "view-only launch refused after running game ended"
        );
        return xml(
            401,
            &[],
            Some("client lacks permission to launch applications".into()),
        );
    }
    let _started = h.launch_started(&client.uuid);
    // Whatever refuses this launch below, a press of Continue here it was for ends with it.
    let attempt = crate::continue_here::Attempt::new(
        &h,
        &client.uuid,
        matches!(control, None | Some(Control::Resume | Control::RunningGame))
            && !args.get("input_only").is_some_and(|v| v == "1")
            && !args.get("remote_monitor").is_some_and(|v| v == "1"),
    );
    // A new stream: the last one's failure no longer describes it.
    h.clear_failure(&client.uuid);
    // The reply names the endpoint Moonlight called. Android and iOS read
    // <gamesession> from /launch and fail without it, also when the launch
    // joins the running game.
    let reply = if resume { "resume" } else { "gamesession" };
    if control != Some(Control::Terminate)
        && let Err(error) = timed("session check", || {
            check_streaming_session(
                &h,
                if resume {
                    "resume_request"
                } else {
                    "launch_request"
                },
            )
        })
    {
        return launch_response(Err(error), requested, reply, resume, false);
    }
    h.request_codec_probe();
    let owner = match validate_launch_request(&h, &client, control) {
        ControlFlow::Continue(owner) => owner,
        ControlFlow::Break(response) => return response,
    };
    // A guest streams the running game, also when it named the game in a `/launch`.
    let required_permission = Some(
        if resume
            || invited_view
            || guest.is_some()
            || matches!(control, Some(Control::Resume | Control::RunningGame))
        {
            1 << 25
        } else {
            1 << 26
        },
    );
    let resume = effective_resume(resume, invited_view, control, owner, guest.is_some());
    let result = (|| -> Result<Started> {
        if let Some(id) = guest
            && !h.device_guests.guest_live(&h, id)
        {
            return Err(LaunchFailure(403, butterpollo_session::multiclient::REVOKED).into());
        }
        let key: [u8; 16] = hex::decode(args.get("rikey").context("missing stream key")?)?
            .try_into()
            .map_err(|_| anyhow::anyhow!("invalid stream key length"))?;
        let key_id = stream_key_id(args.get("rikeyid").context("missing stream key ID")?)?;
        let (role, app, app_id, coop) = timed("app lookup", || {
            resolve_launch_app(&h, &args, &client, requested, control, owner, resume)
        })?;
        if role != Role::InputOnly {
            timed("codec wait", || {
                h.wait_for_startup_codecs_blocking(STARTUP_CODEC_WAIT)
            });
        }
        if role != Role::InputOnly
            && h.codecs.load(std::sync::atomic::Ordering::Acquire) & 0x0783_0301 == 0
        {
            return Err(no_encoder(&h, &client.uuid));
        }
        let mut launch =
            build_launch_session(&connection, &args, client, app_id, role, key, key_id);
        if let Some(id) = guest {
            launch.options.insert(
                butterpollo_session::multiclient::LAUNCH_OPTION.into(),
                id.to_string(),
            );
        }
        // A refused `rlFecPercentage` fails the launch rather than streaming
        // with protection the client did not ask for.
        butterpollo_media_policy::extensions::fec_choice(&launch.options)?;
        // And a refused `rlHdrDynamic`.
        butterpollo_media_policy::extensions::hdr_dynamic_choice(&launch.options)?;
        // So does a refused `rlRateChange`, rather than a stream without 0x553C.
        butterpollo_media_policy::rate_change::launch_choice(&launch.options)?;
        // And a display scale Windows does not offer (`rlDisplayScale`).
        butterpollo_media_policy::display_policy::client_display_scale(&launch.options)?;
        // A co-op launch is no background stream; a background stream runs
        // in a Nucleus Co-op session of its own ([`launch_back_half`]).
        launch.background = Some(coop.is_none() && validate_background_launch(&h, &launch)?);
        // Beside another device's game a Moonlight stream never ends what that device streams,
        // whether it joins by `/resume` or by a `/launch` of the Resume or Running Game tile.
        if resume
            && launch.plain_stream()
            && !plays_game(&h, &launch.client.uuid)
            && h.sessions
                .lock()
                .unwrap()
                .plain_webrtc_held_by_other(&launch.client.uuid)
        {
            return Err(LaunchFailure(409, WEBRTC_HELD_BY_OTHER).into());
        }
        let rtsp_port = h.config.read().unwrap().ports()?.rtsp;
        if !launch.rtsp_encrypted
            && crate::network::encryption_mode(&h.config.read().unwrap(), connection.peer) == 2
        {
            let (network, setting) =
                if crate::network::peer_reach(connection.peer) <= crate::network::Reach::Lan {
                    ("the local network", "Local network encryption")
                } else {
                    ("the internet", "Internet encryption")
                };
            bail!(
                "this PC requires encrypted streams on {network} and this device cannot encrypt: update its Moonlight app, or set {setting} to When the device supports it"
            );
        }
        let scheme = if launch.rtsp_encrypted {
            "rtspenc"
        } else {
            "rtsp"
        };
        let launch = launch_back_half(
            &h,
            &args,
            launch,
            app,
            coop,
            resume,
            owner,
            required_permission,
        )?;
        if let Some(id) = guest
            && (!h.device_guests.guest_live(&h, id) || !h.device_guests.joined(id, &launch))
        {
            let canceled = h.sessions.lock().unwrap().pending.remove(&launch.id);
            drop(canceled);
            let previous = h.app_display.lock().unwrap().remove(&launch.client.uuid);
            drop(previous);
            h.device_guests.unplug_guest_pad(&h, id);
            h.controller_sessions
                .unplug(&crate::controller_sessions::key(&launch));
            return Err(LaunchFailure(403, butterpollo_session::multiclient::REVOKED).into());
        }
        let url = rtsp_url(scheme, connection.local.ip(), rtsp_port);
        Ok(started(&launch, control, reply, url))
    })();
    if result.is_ok() {
        attempt.succeeded();
    }
    tracing::info!(
        ok = result.is_ok(),
        ms = began.elapsed().as_millis() as u64,
        "launch request timing"
    );
    let driver_ready =
        result.is_ok() && butterpollo_win_display::display::virtual_display_available();
    launch_response(result, requested, reply, resume, driver_ready)
}
/// A background stream leaves the PC to whoever uses it, so its game is heard
/// only on the stream, whatever the device's "play audio on the PC" says: that
/// setting stays for its normal streams (#56). A co-op player's choice stands.
pub fn keep_background_sound_off_the_pc(launch: &mut Launch) {
    if launch.background == Some(true) && launch.host_audio {
        tracing::info!(client = %launch.client.name, "background stream: the game's sound stays off the PC, whatever the device asks");
        launch.host_audio = false;
    }
}

/// What a launch does once its client is known and the request is parsed, the same for a
/// Moonlight and a WebRTC launch: end the sessions it replaces, wait for their resources, begin
/// the session state, queue the launch, prepare the display, controllers and app, and keep the
/// app. The caller holds `launch_transition`. The launch stays queued until its transport starts it.
/// A co-op launch (`coop`) takes a slot of Nucleus Co-op's session instead, and a background
/// launch (`Launch::background`) a private session of its app: the game it streams is
/// Nucleus's, so the host's own app is neither replaced, started nor kept.
#[allow(
    clippy::too_many_arguments,
    reason = "the launch's parts, as both transports parse them"
)]
fn launch_back_half(
    h: &Shared,
    args: &Args,
    mut launch: Launch,
    app: Option<App>,
    coop: Option<crate::nucleus::CoopApp>,
    resume: bool,
    owner: remote::Owner,
    required_permission: Option<u32>,
) -> Result<Launch> {
    // The app as this device streams it: the device's block in its `device-overrides` on top,
    // for its Radeon profile and its managed game files.
    let app = app.map(|app| {
        butterpollo_session::device_overrides::for_device(
            &app,
            butterpollo_session::state::device_uuid(&launch.client.uuid),
        )
    });
    let role = launch.role;
    let app_id = launch.app_id;
    let id = launch.id.clone();
    // A stream of Nucleus Co-op's (a co-op or a background launch) streams a
    // game window of its own: it neither ends the other transport's streams
    // nor takes the host's session from whoever owns it.
    let in_nucleus = coop.is_some() || launch.background == Some(true);
    let running_app = h
        .current_app
        .lock()
        .unwrap()
        .as_ref()
        .map(|running| (running.id, running.owner.clone()));
    launch.options.remove(crate::display_session::RESUMES_GAME);
    if should_resume_game_display(
        resume,
        role,
        in_nucleus,
        launch.is_guest_room(),
        app_id,
        &launch.client.uuid,
        running_app
            .as_ref()
            .map(|(id, owner)| (*id, owner.as_str())),
    ) {
        launch
            .options
            .insert(crate::display_session::RESUMES_GAME.into(), "1".into());
    }
    keep_background_sound_off_the_pc(&mut launch);
    // Stopping streams can still own displays shared with this launch.
    // Read both maps under one lock so a worker moving into teardown
    // cannot disappear from the wait before releasing its resources.
    let (canceled, stopping) = {
        let mut sessions = h.sessions.lock().unwrap();
        let mut canceled = sessions.supersede(&launch.client.uuid, role);
        // A Moonlight stream and a WebRTC stream never run together: the newer one ends the older.
        // Any normal stream also ends an open PC-owned browser guest room.
        if !in_nucleus {
            canceled.extend(sessions.supersede_other_transport(role, launch.transport));
            if role == Role::Stream && !launch.is_guest_room() {
                canceled.extend(sessions.supersede_guest_rooms());
            }
        }
        let stopping: Vec<_> = sessions
            .active
            .values()
            .filter(|s| s.stopping())
            .map(|s| s.launch.id.clone())
            .chain(sessions.teardown.keys().cloned())
            .collect();
        (canceled, stopping)
    };
    drop(canceled);
    if !stopping.is_empty() {
        tracing::info!(client = %launch.client.name, "waiting for previous streams to release their resources");
        if !timed("previous streams' teardown", || {
            wait_for_teardown(&h.sessions, &stopping, Duration::from_secs(5))
        }) {
            return Err(LaunchFailure(503, STILL_CLOSING).into());
        }
    }
    if h.launch_stopped() {
        return Err(LaunchFailure(503, crate::process::LAUNCH_STOPPED).into());
    }
    // The state machine follows non-guest stream launches; a failure before the
    // reply returns it to what it was.
    let mut session = (role == Role::Stream
        && !in_nucleus
        && launch.guest().is_none()
        && !launch.is_guest_room())
    .then(|| {
        h.moves.forget(&launch.client.uuid);
        h.session_begin(&launch.client.uuid, app.as_ref())
    });
    let game = match (&coop, launch.background == Some(true)) {
        (Some(coop), _) => Some(crate::nucleus::Game::Coop(coop)),
        // A background stream runs only in Nucleus Co-op: an app it can't
        // run is refused, never streamed from the PC's displays.
        (None, true) => Some(crate::nucleus::Game::Background(
            app.as_ref().context(APPLICATION_NOT_FOUND)?,
        )),
        (None, false) => None,
    };
    // The game a Nucleus stream's notice on the PC names (`stream_notice`).
    let announced = match &game {
        Some(crate::nucleus::Game::Coop(coop)) => Some(coop.app.name.clone()),
        Some(crate::nucleus::Game::Background(app)) => Some(app.name.clone()),
        None => None,
    };
    match game {
        Some(game) => {
            let config = crate::stream::effective_config(h, &launch)?;
            let on_pc = crate::stream::plays_on_pc(
                &config,
                crate::stream::plays_host_audio(&config, &launch),
            );
            let instances = crate::stream::instance_routes(h, &config, on_pc);
            let size = launch_size(args, &config)?;
            let seat = h.nucleus.admit(crate::nucleus::Admission {
                launch: &id,
                client: &launch.client,
                game,
                size,
                config: &config,
                warnings: launch.warnings.clone(),
                release_parked: &|| release_parked_pads(h),
                instances,
            })?;
            tracing::info!(client = %launch.client.name, session = seat.session, slot = seat.slot, "Co-op seat taken");
            // A slot another player held, or whose instance started before
            // its player was known, follows this player's choice.
            if let Some(message) = h.nucleus.plays_on_pc(seat, on_pc) {
                launch.warnings.set("audio_game_pc", message);
            }
            launch.nucleus = Some(seat);
            // Every copy holds the slot: a failure here, the launch's expiry
            // or replacement, or the end of its stream gives it back.
            launch.held = Some(std::sync::Arc::new(crate::nucleus::Held::new(h, seat, &id)));
        }
        None => replace_launch_app(h, &launch, resume, owner)?,
    }
    // Preparing can outlast the pending launch's 30 s (prep commands may
    // run for minutes); it expires only from the reply on, on every path.
    struct Preparing(std::sync::Arc<std::sync::atomic::AtomicBool>);
    impl Drop for Preparing {
        fn drop(&mut self) {
            self.0.store(false, std::sync::atomic::Ordering::Release);
        }
    }
    launch
        .preparing
        .store(true, std::sync::atomic::Ordering::Release);
    let preparing = Preparing(launch.preparing.clone());
    let canceled = {
        let paired = required_permission.map(|_| h.paired.read().unwrap());
        let mut sessions = h.sessions.lock().unwrap();
        if let (Some(permission), Some(paired)) = (required_permission, paired.as_ref()) {
            let uuid = butterpollo_session::state::device_uuid(&launch.client.uuid);
            let valid = paired.clients.iter().any(|c| {
                let permitted = if permission == 1 << 25 {
                    c.perm & VIEW != 0
                } else {
                    c.allows(permission)
                };
                c.uuid == uuid
                    && c.enabled
                    && permitted
                    && crypto::equal(c.cert.as_bytes(), launch.client.cert.as_bytes())
            });
            if !valid {
                anyhow::bail!("client is not paired or is disabled");
            }
        }
        sessions.queue(launch.clone())?
    };
    drop(canceled);
    // Snapshot the user's pre-stream audio defaults BEFORE display preparation can
    // turn off physical HDMI/DP monitors in exclusive virtual-display mode and cause
    // Windows to fall back to Steam Streaming Speakers (#217).
    let pre_display_audio = if role != Role::InputOnly {
        butterpollo_win_io::audio_route::snapshot_before_display(&h.directory)
    } else {
        None
    };
    if role != Role::InputOnly {
        #[cfg(any(test, feature = "test-support"))]
        if let Some(fixture) = &h.reconnect_fixture {
            fixture.prepare(&launch);
        }
        if launch.preparation.lock().unwrap().is_none() {
            let prepared = timed("display preparation", || {
                prepare_launch_display(h, args, &launch)
            });
            match prepared {
                Ok(prepared) => *launch.preparation.lock().unwrap() = Some(Box::new(prepared)),
                Err(error) => {
                    let canceled = h.sessions.lock().unwrap().pending.remove(&id);
                    drop(canceled);
                    return Err(error);
                }
            }
        }
    }
    // A co-op player's controller drives its slot's pad, never one of its own; a view-only
    // guest has none on the PC.
    let prepared_controllers =
        if launch.nucleus.is_none() && h.device_guests.gamepads_allowed(&launch) {
            if let Some(value) = args.get("rlControllers") {
                match crate::controller_sessions::prepare(h, &launch, value) {
                    Ok(prepared) => prepared,
                    Err(error) => {
                        let canceled = h.sessions.lock().unwrap().pending.remove(&id);
                        drop(canceled);
                        return Err(error);
                    }
                }
            } else if let Some(spec) = crate::controller_sessions::stock_bitmap_spec(args) {
                // Stock Moonlight sends `gcmap` / `remoteControllersBitmap` (and optional `psmap`):
                // pre-attach those controllers best-effort when controller types are unambiguous
                // (explicit `psmap` or fixed host gamepad profile) with a short timeout so launches
                // never stall without a driver or churn Xbox->DualSense under `gamepad=auto`.
                match crate::controller_sessions::prepare_best_effort(
                    h,
                    &launch,
                    &spec,
                    args.contains_key("psmap"),
                ) {
                    Ok(prepared) => prepared,
                    Err(error) => {
                        tracing::debug!(
                            client = %launch.client.name,
                            %error,
                            "stock controller pre-attach skipped"
                        );
                        None
                    }
                }
            } else {
                None
            }
        } else {
            None
        };
    if let Some(session) = &session {
        session.app_starting();
    }
    // Before the game starts: it reads Vertical sync then.
    let vsync = (role == Role::Stream
        && launch.guest().is_none()
        && launch.nucleus.is_none()
        && !launch.is_guest_room())
    .then(|| force_vsync(h, args, app.as_ref(), &launch));
    let prepared_app = if launch.nucleus.is_some() {
        // Nucleus Co-op started the game when it admitted the launch.
        Ok(None)
    } else {
        timed("app preparation", || {
            prepare_launch_app(
                h,
                args,
                app.as_ref(),
                &launch,
                resume,
                pre_display_audio.as_ref(),
            )
        })
    };
    let prepared_app = match prepared_app {
        Ok(prepared_app) => prepared_app,
        Err(error) => {
            // Any failure here, including a config or app lookup error, must
            // release the pending slot now: the client got an error and will
            // never connect, so waiting for expiry would count it for 30 s.
            let canceled = h.sessions.lock().unwrap().pending.remove(&id);
            drop(canceled);
            return Err(error);
        }
    };
    // If a global or app preparation command resized a physical/RDP display
    // (e.g. multiseat RDP or QRes), re-read the display mode outside the lock
    // so the stream uses the new size without a stale display_resolution warning (#229).
    let recheck_display = if prepared_app.is_some() {
        #[cfg(any(test, feature = "test-support"))]
        let real_display = h.reconnect_fixture.is_none();
        #[cfg(not(any(test, feature = "test-support")))]
        let real_display = true;
        if real_display {
            launch
                .preparation
                .lock()
                .unwrap()
                .as_ref()
                .filter(|prep| !prep.prepared().on_virtual_display())
                .map(|prep| std::sync::Arc::clone(&prep.prepared().display))
        } else {
            None
        }
    } else {
        None
    };
    if let Some(display) = recheck_display {
        display.recheck_mode_after_prep();
    }
    if let Err(error) = check_streaming_session(
        h,
        if resume {
            "resume_prepared"
        } else {
            "launch_prepared"
        },
    ) {
        let canceled = h.sessions.lock().unwrap().pending.remove(&id);
        // A newly started app still belongs to this attempt. Its RAII
        // teardown stops it and undoes prep commands, outside host locks.
        // An existing/resumed app has never been moved out of current_app.
        drop(prepared_app);
        drop(canceled);
        return Err(error);
    }
    // Stopped meanwhile (Quit, End session, the device's next launch): the game this launch
    // started is closed again, and nothing of it is kept.
    if h.launch_stopped() {
        let canceled = h.sessions.lock().unwrap().pending.remove(&id);
        drop(prepared_app);
        drop(canceled);
        return Err(LaunchFailure(503, crate::process::LAUNCH_STOPPED).into());
    }
    // The client has 30 s to connect from now on.
    match h.sessions.lock().unwrap().pending.get_mut(&id) {
        Some(pending) => pending.created = Instant::now(),
        None => bail!("the launch was replaced by a newer one from this device"),
    }
    if launch.nucleus.is_none() && !launch.is_guest_room() {
        retain_launch_app(h, &launch, prepared_app);
    }
    if !launch.is_guest_room() {
        crate::launch_curtain::begin_for(h, &launch, resume);
    }
    if let Some(vsync) = vsync {
        vsync.keep();
    }
    if let Some(controllers) = prepared_controllers {
        controllers.keep();
    }
    drop(preparing);
    let mode = args.get("mode").map_or("", String::as_str);
    let hdr = args.get("hdrMode").is_some_and(|v| v == "1");
    if launch.transport == Transport::WebRtc {
        tracing::info!(client = %launch.client.name, app_id, role = ?role, mode, hdr, resume, "WebRTC session launched");
    } else {
        tracing::info!(client = %launch.client.name, app_id, role = ?role, mode, hdr, resume, "Moonlight session launched");
    }
    // Everything the client asked for, without the stream's AES key.
    let parameters = args
        .iter()
        .filter(|(name, _)| !matches!(name.as_str(), "rikey" | "rikeyid"))
        .map(|(name, value)| format!("{name}={value}"))
        .collect::<Vec<_>>()
        .join("&");
    tracing::info!(client = %launch.client.name, resume, ?parameters, "Moonlight launch parameters");
    if let Some(session) = &mut session {
        session.succeed();
    }
    if role == Role::Stream && launch.guest().is_none() {
        // Off the launch path: the profile's settings are written on a thread of their own.
        crate::radeon_profile::launched(
            h,
            &launch.client.uuid,
            app.as_ref(),
            args.get("mode")
                .and_then(|mode| crate::radeon_profile::stream_fps(mode)),
        );
    }
    if let Some(app) = &announced {
        crate::stream_notice::started(
            &launch.client.uuid,
            &launch.client.name,
            app,
            launch.background == Some(true),
            launch.nucleus,
        );
    }
    Ok(launch)
}
/// The width and height a launch asks for (`mode`, else `fallback_mode`),
/// even like the stream's.
fn launch_size(args: &Args, config: &Config) -> Result<(u32, u32)> {
    let mode = args
        .get("mode")
        .map(String::as_str)
        .unwrap_or(config.get("fallback_mode", "1920x1080x60"));
    let mut dimensions = mode.split('x').map(str::parse::<u32>);
    match (dimensions.next(), dimensions.next()) {
        (Some(Ok(width)), Some(Ok(height))) => Ok((width & !1, height & !1)),
        _ => bail!("launch mode must be WIDTHxHEIGHTxFPS"),
    }
}
/// What a WebRTC start-session asks the launch for. The settings are the validated ones.
pub struct WebRtcLaunch {
    pub client: Client,
    pub peer: std::net::IpAddr,
    /// The browser runs on this PC ([`crate::network::browser_on_this_pc`]).
    pub this_pc: bool,
    pub app_id: u32,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub hdr: bool,
    /// Opens this PC directly to browser guests with no local browser-tab receiver, leaving
    /// physical displays, audio playback, and running apps untouched.
    pub guest_room: bool,
    /// Optional physical monitor override when `guest_room` is true.
    pub output: Option<String>,
}
/// Why a WebRTC launch did not happen.
#[derive(Debug, PartialEq, Eq)]
pub enum WebRtcLaunchError {
    InvalidApplication,
    /// Another app, or another device's WebRTC stream, holds the host.
    SessionActive(String),
    /// A stream operation of another session has not finished.
    HostBusy,
    Failed(String),
}
/// The launch of a WebRTC session: the same preparation as a Moonlight launch, for the device
/// that signalled start-session. The returned launch is queued; `Sessions::start` takes it over
/// once the peer connection is up. Waits for displays and apps, so never on the async runtime.
pub fn launch_webrtc(
    h: &Shared,
    request: WebRtcLaunch,
) -> std::result::Result<Launch, WebRtcLaunchError> {
    h.stop_launch(|device| device == request.client.uuid);
    let _transition = h.launch_transition.lock().unwrap();
    // See [`start`]: an orphaned game is the running app a launch joins.
    crate::game_settings::adopt(h);
    let _started = h.launch_started(&request.client.uuid);
    let attempt = crate::continue_here::Attempt::new(h, &request.client.uuid, true);
    let outcome = (|| -> Result<Launch> {
        check_streaming_session(h, "launch_request")?;
        h.request_codec_probe();
        if crate::updater::installing(h) {
            return Err(LaunchFailure(
                503,
                "Rubylight is installing an update. Reconnect shortly.",
            )
            .into());
        }
        let mut args = Args::from([
            ("appid".to_owned(), request.app_id.to_string()),
            (
                "mode".to_owned(),
                format!("{}x{}x{}", request.width, request.height, request.fps),
            ),
            (
                "hdrMode".to_owned(),
                if request.hdr { "1" } else { "0" }.to_owned(),
            ),
        ]);
        if request.guest_room {
            args.insert("localAudioPlayMode".to_owned(), "1".to_owned());
        }
        let owner = remote_owner(h, &request.client.uuid);
        let (role, app, app_id, coop) = if request.guest_room {
            if h.sessions.lock().unwrap().has_stream_session() {
                return Err(LaunchFailure(
                    409,
                    "A stream is already active; stop it before opening this PC to guests",
                )
                .into());
            }
            (Role::Stream, None, 0, None)
        } else {
            let resolved = resolve_launch_app(
                h,
                &args,
                &request.client,
                request.app_id,
                None,
                owner,
                false,
            )
            .map_err(launch_app_error)?;
            // A co-op game runs beside the host's app, as on a Moonlight launch.
            if resolved.3.is_none()
                && h.current_app
                    .lock()
                    .unwrap()
                    .as_ref()
                    .is_some_and(|running| running.id != resolved.2)
            {
                return Err(LaunchFailure(
                    409,
                    "Another app is running; switch to this one or stop the host session first",
                )
                .into());
            }
            if h.sessions.lock().unwrap().held_by_other(
                Role::Stream,
                Transport::WebRtc,
                &request.client.uuid,
            ) {
                return Err(LaunchFailure(409, "Another device is streaming over WebRTC").into());
            }
            resolved
        };
        h.wait_for_startup_codecs_blocking(STARTUP_CODEC_WAIT);
        if h.codecs.load(std::sync::atomic::Ordering::Acquire) & 0x0783_0301 == 0 {
            return Err(no_encoder(h, &request.client.uuid));
        }
        // The stream key belongs to GameStream's RTSP; nothing on this launch uses it.
        let mut launch = build_launch(
            request.peer,
            &args,
            request.client,
            app_id,
            role,
            crypto::random::<16>(),
            rand::random(),
        );
        launch.transport = Transport::WebRtc;
        if request.this_pc {
            launch.options.insert(
                crate::display_session::BROWSER_ON_THIS_PC.into(),
                "1".into(),
            );
        }
        if request.guest_room {
            launch.options.insert(
                butterpollo_session::session::GUEST_ROOM_OPTION.into(),
                "1".into(),
            );
            if let Some(output) = request
                .output
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                launch.options.insert(
                    butterpollo_session::session::GUEST_ROOM_OUTPUT_OPTION.into(),
                    output.to_owned(),
                );
            }
            launch.background = Some(false);
        } else {
            launch.background = Some(coop.is_none() && validate_background_launch(h, &launch)?);
        }
        launch_back_half(h, &args, launch, app, coop, false, owner, None)
    })();
    if outcome.is_ok() {
        attempt.succeeded();
    }
    outcome.map_err(|error| match error.downcast_ref::<LaunchFailure>() {
        Some(LaunchFailure(404, _)) => WebRtcLaunchError::InvalidApplication,
        Some(LaunchFailure(409, message)) => WebRtcLaunchError::SessionActive((*message).into()),
        Some(LaunchFailure(503, message))
            if *message != butterpollo_media_policy::encoder_gpu::NO_ENCODER_LAUNCH =>
        {
            WebRtcLaunchError::HostBusy
        }
        _ => match error.downcast_ref::<crate::nucleus::Refusal>() {
            // Busy or refused by the session; a missing handler or an
            // unavailable Nucleus keeps its own text.
            Some(refusal) if refusal.status == 409 => {
                WebRtcLaunchError::SessionActive(refusal.message.clone())
            }
            _ => WebRtcLaunchError::Failed(format!("{error:#}")),
        },
    })
}
/// The launch refused for want of an encoder, with the encoder check's own cause
/// first (the device's `/serverinfo` keeps it too), then what to do.
fn no_encoder(h: &Shared, uuid: &str) -> anyhow::Error {
    let refused = anyhow::Error::new(LaunchFailure(
        503,
        butterpollo_media_policy::encoder_gpu::NO_ENCODER_LAUNCH,
    ));
    let Some(cause) = h.encoder_probe_error.lock().unwrap().clone() else {
        h.record_launch_failure(
            uuid,
            butterpollo_media_policy::encoder_gpu::NO_ENCODER_LAUNCH,
        );
        return refused;
    };
    let cause = format!("The encoder check failed: {cause}");
    h.record_launch_failure(uuid, &cause);
    refused.context(cause)
}

/// Whether a launch should set [`crate::display_session::RESUMES_GAME`] so
/// `display_session_machine::joined_display` joins the running app's display
/// instead of spawning a second empty virtual display (including when another
/// device joins the same running app via `/launch` under `guest_join = "off"`).
pub(super) fn should_resume_game_display(
    resume: bool,
    role: Role,
    in_nucleus: bool,
    guest_room: bool,
    app_id: u32,
    client_uuid: &str,
    running_app: Option<(u32, &str)>,
) -> bool {
    resume
        || (role == Role::Stream
            && !in_nucleus
            && !guest_room
            && app_id != 0
            && running_app.is_some_and(|(id, owner)| {
                id == app_id && !owner.is_empty() && owner != client_uuid
            }))
}

/// Whether a View-streams-only `/launch` admitted before `launch_transition` must be
/// rejected with `401` once the lock is held.
fn view_only_launch_refused(
    guest_view_only: bool,
    invited_view: bool,
    can_launch: bool,
    has_guest: bool,
    requested: u32,
    running_app_id: Option<u32>,
) -> bool {
    if has_guest {
        return false;
    }
    if guest_view_only {
        return true;
    }
    invited_view && !can_launch && !(requested != 0 && running_app_id == Some(requested))
}

/// Whether this launch request enters the resume/join path rather than cold-launching an app.
fn effective_resume(
    resume: bool,
    invited_view: bool,
    control: Option<Control>,
    owner: remote::Owner,
    has_guest: bool,
) -> bool {
    resume
        || invited_view
        || matches!(control, Some(Control::Resume | Control::RunningGame))
        || (control == Some(Control::Monitor) && owner == remote::Owner::Monitor)
        || has_guest
}

/// A failed app lookup keeps its own status: only an unknown app is a 404.
pub(super) fn launch_app_error(error: anyhow::Error) -> anyhow::Error {
    if error.downcast_ref::<LaunchFailure>().is_none() && error.to_string() == APPLICATION_NOT_FOUND
    {
        LaunchFailure(404, APPLICATION_NOT_FOUND).into()
    } else {
        error
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use butterpollo_media_policy::display_session_machine::{
        JoinAsk, JoinedGame, SessionRole, joined_display,
    };

    #[test]
    fn joining_running_app_sets_resumes_game_display_without_affecting_replacement() {
        // Explicit /resume always sets RESUMES_GAME.
        assert!(should_resume_game_display(
            true,
            Role::Stream,
            false,
            false,
            7,
            "device-1",
            Some((7, "device-1"))
        ));
        // Second client joining the same running app via /launch (e.g. guest_join = "off").
        assert!(should_resume_game_display(
            false,
            Role::Stream,
            false,
            false,
            7,
            "device-2",
            Some((7, "device-1"))
        ));
        // Same owner or unowned running app on plain /launch does NOT set RESUMES_GAME.
        assert!(!should_resume_game_display(
            false,
            Role::Stream,
            false,
            false,
            7,
            "device-1",
            Some((7, "device-1"))
        ));
        assert!(!should_resume_game_display(
            false,
            Role::Stream,
            false,
            false,
            7,
            "device-1",
            Some((7, ""))
        ));
        // Launching a different app (replacement) does NOT set RESUMES_GAME.
        assert!(!should_resume_game_display(
            false,
            Role::Stream,
            false,
            false,
            8,
            "device-2",
            Some((7, "device-1"))
        ));
        // Fresh launch when nothing is running does NOT set RESUMES_GAME.
        assert!(!should_resume_game_display(
            false,
            Role::Stream,
            false,
            false,
            7,
            "device-2",
            None
        ));
        // Background/co-op, guest room, and non-stream roles do NOT inherit display.
        assert!(!should_resume_game_display(
            false,
            Role::Stream,
            true,
            false,
            7,
            "device-2",
            Some((7, "device-1"))
        ));
        assert!(!should_resume_game_display(
            false,
            Role::Stream,
            false,
            true,
            7,
            "device-2",
            Some((7, "device-1"))
        ));
        assert!(!should_resume_game_display(
            false,
            Role::RemoteMonitor,
            false,
            false,
            7,
            "device-2",
            Some((7, "device-1"))
        ));
    }

    #[test]
    fn joining_running_game_or_desktop_shares_per_client_virtual_display() {
        let resumes = should_resume_game_display(
            false,
            Role::Stream,
            false,
            false,
            7,
            "device-2",
            Some((7, "device-1")),
        );
        assert!(resumes);
        let ask = JoinAsk {
            client: "device-2",
            role: SessionRole::Stream,
            resumes,
            launched: Some(7),
            virtual_mode: true,
            display_mode: "per_client",
            identity: "device-2",
            claim_live: false,
            second_screen: false,
        };
        let running_game = JoinedGame {
            id: 7,
            display: Some("device-1"),
            background: false,
            desktop: false,
        };
        let running_desktop = JoinedGame {
            desktop: true,
            ..running_game
        };
        assert_eq!(
            joined_display(&ask, Some(running_game)).as_deref(),
            Some("device-1")
        );
        assert_eq!(
            joined_display(&ask, Some(running_desktop)).as_deref(),
            Some("device-1")
        );
    }

    #[test]
    fn invited_view_client_cannot_bypass_launch_permission_after_toctou() {
        // Invited view-only client without LAUNCH_APPS must be rejected with 401 once the
        // launch lock is held if it has no guest slot and the requested app is no longer running.
        assert!(view_only_launch_refused(
            false, true, false, false, 42, None
        ));
        assert!(view_only_launch_refused(
            false,
            true,
            false,
            false,
            42,
            Some(99)
        ));
        assert!(view_only_launch_refused(
            false,
            true,
            false,
            false,
            0,
            Some(0)
        ));
        // If the requested app is still running, or the client holds a guest slot or LAUNCH_APPS,
        // the post-lock guard admits it (and `effective_resume` keeps `invited_view` on resume).
        assert!(!view_only_launch_refused(
            false,
            true,
            false,
            false,
            42,
            Some(42)
        ));
        assert!(!view_only_launch_refused(
            false, true, false, true, 42, None
        ));
        assert!(!view_only_launch_refused(
            false, true, true, false, 42, None
        ));
        // `guest_view_only` without a guest slot remains rejected even if an app is running.
        assert!(view_only_launch_refused(
            true,
            false,
            false,
            false,
            42,
            Some(42)
        ));
        // `invited_view` forces `resume = true` so it can never cold-launch an app.
        assert!(effective_resume(
            false,
            true,
            None,
            remote::Owner::None,
            false
        ));
        assert!(!effective_resume(
            false,
            false,
            None,
            remote::Owner::None,
            false
        ));

        // End-to-end check: an invited client without LAUNCH_APPS sending `/launch` when the
        // requested app is not running is refused with status_code="401" and starts no app.
        let f = crate::state::test_support::Fixture::new();
        let _ = f.client(
            butterpollo_session::state::LIST_APPS | butterpollo_session::state::VIEW_STREAMS,
        );
        {
            let mut paired = f.host.paired.write().unwrap();
            paired.clients[0].extra.insert(
                butterpollo_session::invites::MARKER.into(),
                json!({"until": u64::MAX, "permission": "view"}),
            );
            assert!(crate::invites::invited_live(&paired.clients[0]));
        }
        let app_id = f.host.apps.read().unwrap()[0].id();
        let mut args = Args::new();
        args.insert("appid".into(), app_id.to_string());
        args.insert("rikey".into(), "00112233445566778899aabbccddeeff".into());
        args.insert("rikeyid".into(), "1".into());
        let response = start(f.host.clone(), f.connection(true), args, false);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let body = runtime
            .block_on(axum::body::to_bytes(response.into_body(), 64 * 1024))
            .unwrap();
        let xml_body = String::from_utf8_lossy(&body);
        assert!(
            xml_body.contains("status_code=\"401\""),
            "expected 401 XML refusal, got: {xml_body}"
        );
        assert!(f.host.current_app.lock().unwrap().is_none());
    }
}
