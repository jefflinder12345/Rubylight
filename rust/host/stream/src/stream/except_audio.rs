//! "System audio except one app" (`audio_capture_mode = except`): every
//! program's sound but one program's tree (`audio_exclude_app`, Discord by
//! default), through Windows' process loopback in exclude mode, so a friend in
//! the player's voice call doesn't hear themselves come back over the stream.
//! Device routing, PC muting and the virtual sink stay System audio's
//! (`super::audio`); only the capture differs. While the app isn't running,
//! the capture leaves out this host's own process, which plays none of the
//! PC's sound, so it captures all of it; it switches when the app starts,
//! restarts or quits.
//!
//! Process discovery runs on its own thread, as for game-only audio: listing
//! the PC's processes must not delay the packet sender.
//!
//! Fork addition: not part of upstream Rubylight (RamazanKara/Rubylight).
use crate::state::{Session, Shared};
use anyhow::Result;
use butterpollo_session::audio_scope::{Identity, named_root};
use butterpollo_win_io::{
    audio::{Loopback, ProcessActivation},
    process::AudioProcess,
};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

/// The `audio_capture_mode` value.
pub(super) const MODE: &str = "except";
/// The app left out when `audio_exclude_app` is unset.
pub(super) const DEFAULT_APP: &str = "Discord.exe";
/// How often the app is looked for: how soon a started or restarted app leaves the stream.
const LOOK_EVERY: Duration = Duration::from_secs(2);

pub(super) struct ExceptAudio {
    app: String,
    /// The app's running top process, as the worker last found it.
    found: Arc<Mutex<Option<AudioProcess>>>,
    /// This host process: left out while the app isn't running, which leaves out nothing.
    own: AudioProcess,
    stop: Arc<AtomicBool>,
    worker: Option<thread::JoinHandle<()>>,
    pending: Option<ProcessActivation>,
    check: Instant,
}

impl ExceptAudio {
    pub fn start(h: Shared, s: Arc<Session>, app: String) -> Result<Self> {
        let pid = std::process::id();
        let own = AudioProcess::open(Identity {
            pid,
            started: butterpollo_win_io::process::creation_time(pid),
        })?;
        let found = Arc::new(Mutex::new(None));
        let stop = Arc::new(AtomicBool::new(false));
        let worker = thread::Builder::new()
            .name("excluded app audio".into())
            .spawn({
                let (found, stop, app) = (found.clone(), stop.clone(), app.clone());
                move || {
                    while !stop.load(Ordering::Acquire)
                        && !s.stopping()
                        && !h.stop.load(Ordering::Acquire)
                    {
                        let process = butterpollo_win_io::process::processes()
                            .ok()
                            .and_then(|list| named_root(&app, &list))
                            .and_then(|identity| AudioProcess::open(identity).ok());
                        *found.lock().unwrap() = process;
                        thread::park_timeout(LOOK_EVERY);
                    }
                }
            })?;
        Ok(Self {
            app,
            found,
            own,
            stop,
            worker: Some(worker),
            pending: None,
            check: Instant::now(),
        })
    }

    /// What to leave out now: the app while it runs, else this host process.
    fn wanted(&self) -> AudioProcess {
        self.found
            .lock()
            .unwrap()
            .clone()
            .filter(AudioProcess::alive)
            .unwrap_or_else(|| self.own.clone())
    }

    fn failed(&mut self, s: &Session, message: &str) {
        s.launch.warnings.set("audio_except", format!("Leaving {} out of the stream's sound is unavailable ({message}); retrying. Choose System audio in Audio settings if this repeats. It needs Windows build 20348 or newer.", self.app));
        self.pending = None;
        self.check = Instant::now() + Duration::from_secs(5);
    }

    /// Keeps `capture` leaving out what [`Self::wanted`] says. The capture in use keeps
    /// sending until its replacement is ready; `retire` takes the one this drops, to count
    /// what it lost.
    pub fn update(
        &mut self,
        s: &Session,
        capture: &mut Option<Loopback>,
        retire: &mut dyn FnMut(Loopback),
    ) {
        if Instant::now() >= self.check {
            self.check = Instant::now() + Duration::from_secs(1);
            let wanted = self.wanted();
            let target = Some(wanted.identity);
            if capture.as_ref().and_then(Loopback::process_identity) != target
                && self.pending.as_ref().map(ProcessActivation::identity) != target
            {
                let leaves_out_app = wanted.identity != self.own.identity;
                tracing::info!(
                    app = %self.app,
                    pid = wanted.identity.pid,
                    leaves_out_app,
                    "capturing all sound except {}",
                    if leaves_out_app { &self.app } else { "this host (the app isn't running)" }
                );
                match ProcessActivation::excluding(wanted) {
                    Ok(pending) => self.pending = Some(pending),
                    Err(error) => self.failed(s, &format!("{error:#}")),
                }
            }
        }
        if let Some(pending) = &self.pending {
            let output_rate = if s.config.audio_codec == rubylight_protocol::audio_ext::CODEC_PCM {
                s.config
                    .audio_pcm_format()
                    .map_or(48_000, |fmt| fmt.rate_hz)
            } else {
                48_000
            };
            match pending.poll_rate(s.config.audio_channels as usize, output_rate) {
                Ok(Some(value)) => {
                    if let Some(old) = capture.take() {
                        retire(old);
                    }
                    *capture = Some(value);
                    self.pending = None;
                    s.launch.warnings.clear("audio_except");
                    s.launch.warnings.clear("audio_capture");
                    if s.config.audio_channels > 2 {
                        s.launch.warnings.set("audio_surround", "System audio except one app captures stereo and maps it into the negotiated surround layout. Choose stereo for this mode.");
                    }
                }
                Ok(None) => {}
                Err(error) => self.failed(s, &format!("{error:#}")),
            }
        }
    }
}

impl Drop for ExceptAudio {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            worker.thread().unpark();
            super::finish_worker(worker, "excluded app audio");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support::Fixture;
    use butterpollo_session::session::Role;

    /// An app that isn't running leaves out this host, which captures all sound; the
    /// worker stops with the stream.
    #[test]
    fn an_app_that_is_not_running_leaves_out_only_this_host() {
        let fixture = Fixture::new();
        let session = fixture.session(fixture.client(u32::MAX), Role::Stream);
        let audio = ExceptAudio::start(
            fixture.host.clone(),
            session,
            "no-such-program-rubylight-test.exe".into(),
        )
        .unwrap();
        assert_eq!(audio.wanted().identity, audio.own.identity);
        assert_eq!(audio.own.identity.pid, std::process::id());
        drop(audio);
    }

    /// A running app is left out, once the worker has found it.
    #[test]
    fn a_running_app_is_left_out() {
        let own = std::env::current_exe().unwrap();
        let name = own.file_name().unwrap().to_string_lossy().into_owned();
        let fixture = Fixture::new();
        let session = fixture.session(fixture.client(u32::MAX), Role::Stream);
        let audio = ExceptAudio::start(fixture.host.clone(), session, name).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while audio.found.lock().unwrap().is_none() {
            assert!(Instant::now() < deadline, "the worker never found the app");
            thread::sleep(Duration::from_millis(10));
        }
        // This test binary is the app here, so the earliest copy of it is left out.
        assert_eq!(
            audio.wanted().identity,
            audio.found.lock().unwrap().clone().unwrap().identity
        );
        drop(audio);
    }
}
