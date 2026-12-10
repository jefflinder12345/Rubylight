//! Asks on the PC before a device opens Desktop: the "wants to connect" card.
//!
//! With **When another device joins the running game** on **Ask the player** (`guest_join` =
//! `ask`), a fresh Desktop launch by a device without Host control waits for an answer on the
//! PC's card (`butterpollo_win_io::guest_join_popup`, [`JoinKind::Connect`]), as joining a game
//! does. Joining a running Desktop goes through `crate::multiclient` instead. **Let in** admits
//! the device with its own permissions for the chosen stay ("This time only" covers a reconnect
//! within [`ONCE`]); **Deny** or no answer within [`APPROVAL_WAIT`] refuses this launch; **Block**
//! refuses the device until the host restarts. Without an interactive desktop nobody can answer,
//! so the launch is refused as unanswered. The answers live in memory only.
//!
//! The refusals reuse the guest texts (`multiclient::Refusal`), which Nightjar translates.
//!
//! Fork addition: not part of upstream Rubylight (RamazanKara/Rubylight).

use crate::state::Shared;
use butterpollo_session::{
    guest_join_popup::{JoinKind, JoinOutcome},
    multiclient::{APPROVAL_WAIT, JoinPolicy, Permission, Refusal},
    state::{App, Client},
};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Condvar, Mutex, MutexGuard, PoisonError, atomic::Ordering},
    time::{Duration, Instant},
};

/// How long "This time only" lets a device back in, so a client that reconnects right after it
/// was let in (Nightjar does while it settles the stream) isn't asked again.
pub const ONCE: Duration = Duration::from_secs(2 * 60);

/// Card request ids, far from the guest ids `multiclient` hands out, so the two kinds of card
/// never share one.
const FIRST_ID: u32 = 0x7000_0000;

/// One device's waiting request, and its answer once the card gave one.
struct Pending {
    id: u32,
    outcome: Option<JoinOutcome>,
}

/// What the PC answered, per device uuid.
struct Book {
    /// Let in until then.
    approved: BTreeMap<String, Instant>,
    /// Blocked until the host restarts.
    blocked: BTreeSet<String>,
    pending: BTreeMap<String, Pending>,
    next: u32,
}

impl Book {
    const fn new() -> Self {
        Self {
            approved: BTreeMap::new(),
            blocked: BTreeSet::new(),
            pending: BTreeMap::new(),
            next: FIRST_ID,
        }
    }

    /// The answer already given to `device`, if any still holds.
    fn known(&mut self, device: &str, now: Instant) -> Option<Result<(), Refusal>> {
        if self.blocked.contains(device) {
            return Some(Err(Refusal::Revoked));
        }
        match self.approved.get(device) {
            Some(until) if now < *until => Some(Ok(())),
            Some(_) => {
                self.approved.remove(device);
                None
            }
            None => None,
        }
    }

    /// Records the card's `outcome` for `device` and says what it means for the launch. Every
    /// launch that waited on the same card reads the same outcome, so this is idempotent.
    fn settle(&mut self, device: &str, outcome: JoinOutcome, now: Instant) -> Result<(), Refusal> {
        match outcome {
            JoinOutcome::LetIn { stay, .. } => {
                let until = now + stay.lifetime().unwrap_or(ONCE);
                self.approved.insert(device.to_owned(), until);
                Ok(())
            }
            JoinOutcome::Deny => Err(Refusal::Denied),
            JoinOutcome::Block => {
                self.blocked.insert(device.to_owned());
                Err(Refusal::Revoked)
            }
            JoinOutcome::Cancelled | JoinOutcome::TimedOut => Err(Refusal::Unanswered),
        }
    }

    fn next_id(&mut self) -> u32 {
        let id = self.next;
        self.next = self.next.checked_add(1).unwrap_or(FIRST_ID);
        id
    }
}

static BOOK: Mutex<Book> = Mutex::new(Book::new());
static ANSWERED: Condvar = Condvar::new();

fn book() -> MutexGuard<'static, Book> {
    BOOK.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether a launch asks first: `guest_join` asks, the device has no Host control, and it opens
/// Desktop fresh (not a resume, a join of the running app, or a stream of another kind).
pub(crate) fn asks(policy: JoinPolicy, host_control: bool, opens_desktop: bool) -> bool {
    policy == JoinPolicy::Ask && !host_control && opens_desktop
}

/// An app that starts nothing: no command and no detached commands, as Desktop.
pub(crate) fn starts_nothing(app: &App) -> bool {
    let blank = |value: &Value| value.as_str().is_none_or(|text| text.trim().is_empty());
    app.cmd.trim().is_empty()
        && app
            .extra
            .get("detached")
            .and_then(Value::as_array)
            .is_none_or(|commands| commands.iter().all(blank))
}

/// Whether launch `requested` (or `appuuid`) names an app that starts nothing.
fn opens_desktop(h: &Shared, requested: u32, appuuid: Option<&str>) -> bool {
    h.apps
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .find(|app| {
            (requested != 0 && (app.id() == requested || app.aliases.contains(&requested)))
                || appuuid.is_some_and(|uuid| {
                    !uuid.is_empty() && app.extra.get("uuid").and_then(Value::as_str) == Some(uuid)
                })
        })
        .is_some_and(starts_nothing)
}

/// The launch path's check for a fresh, plain launch (`nvhttp::launch`): `Ok` lets it go on.
/// Waits up to [`APPROVAL_WAIT`] for the PC's answer when it asks.
pub(crate) fn gate(
    h: &Shared,
    client: &Client,
    requested: u32,
    appuuid: Option<&str>,
) -> Result<(), Refusal> {
    let config = h.config_snapshot();
    if !asks(
        JoinPolicy::from_config(&config),
        client.allows_host_control(),
        opens_desktop(h, requested, appuuid),
    ) {
        return Ok(());
    }
    ask(h, &client.uuid, &client.name)
}

fn ask(h: &Shared, device: &str, name: &str) -> Result<(), Refusal> {
    let mut state = book();
    if let Some(known) = state.known(device, Instant::now()) {
        tracing::info!(client = %name, allowed = known.is_ok(), "Desktop connection already answered on the PC");
        return known;
    }
    // A request already answered is spent; one still waiting is shared by this launch.
    if state
        .pending
        .get(device)
        .is_some_and(|p| p.outcome.is_some())
    {
        state.pending.remove(device);
    }
    let id = match state.pending.get(device) {
        Some(pending) => pending.id,
        None => {
            let id = state.next_id();
            state
                .pending
                .insert(device.to_owned(), Pending { id, outcome: None });
            drop(state);
            tracing::info!(client = %name, request = id, "device asks to connect to Desktop; waiting for the PC");
            let answering = device.to_owned();
            let shown = butterpollo_win_io::guest_join_popup::show(
                butterpollo_win_io::guest_join_popup::JoinRequest {
                    request_id: id,
                    device_name: butterpollo_session::webrtc::guests::guest_name(name),
                    kind: JoinKind::Connect,
                    default_permission: Permission::ControllerKeyboardMouse,
                    max_permission: Permission::ControllerKeyboardMouse,
                    timeout: APPROVAL_WAIT,
                },
                move |outcome| answer(&answering, id, outcome),
            );
            state = book();
            if !shown {
                if state.pending.get(device).is_some_and(|p| p.id == id) {
                    state.pending.remove(device);
                }
                tracing::warn!(client = %name, "no interactive desktop to ask on; Desktop connection refused as unanswered");
                return Err(Refusal::Unanswered);
            }
            id
        }
    };
    let deadline = Instant::now() + APPROVAL_WAIT + Duration::from_secs(1);
    loop {
        match state.pending.get(device) {
            Some(pending) if pending.id == id => {
                if let Some(outcome) = pending.outcome {
                    let verdict = state.settle(device, outcome, Instant::now());
                    tracing::info!(client = %name, request = id, ?outcome, "Desktop connection answered on the PC");
                    return verdict;
                }
            }
            // Spent by a newer request of this device: go by what is known now.
            _ => {
                return state
                    .known(device, Instant::now())
                    .unwrap_or(Err(Refusal::Unanswered));
            }
        }
        if Instant::now() >= deadline || h.stop.load(Ordering::Acquire) {
            state.pending.remove(device);
            drop(state);
            butterpollo_win_io::guest_join_popup::dismiss(id);
            return Err(Refusal::Unanswered);
        }
        state = ANSWERED
            .wait_timeout(state, Duration::from_millis(500))
            .unwrap_or_else(PoisonError::into_inner)
            .0;
    }
}

/// The card's answer to request `id` of `device`, on the card's thread.
fn answer(device: &str, id: u32, outcome: JoinOutcome) {
    let mut state = book();
    if let Some(pending) = state.pending.get_mut(device).filter(|p| p.id == id) {
        pending.outcome = Some(outcome);
    }
    drop(state);
    ANSWERED.notify_all();
}

#[cfg(test)]
mod tests {
    use super::*;
    use butterpollo_session::guest_join_popup::Stay;
    use serde_json::json;

    #[test]
    fn asks_only_when_set_to_ask_for_desktop_without_host_control() {
        assert!(asks(JoinPolicy::Ask, false, true));
        assert!(!asks(JoinPolicy::Off, false, true), "off asks nobody");
        assert!(!asks(JoinPolicy::Allow, false, true), "allow asks nobody");
        assert!(
            !asks(JoinPolicy::Ask, true, true),
            "Host control is the PC's owner"
        );
        assert!(
            !asks(JoinPolicy::Ask, false, false),
            "only Desktop asks here"
        );
    }

    #[test]
    fn desktop_is_an_app_that_starts_nothing() {
        let app = |value| serde_json::from_value::<App>(value).unwrap();
        assert!(starts_nothing(&app(json!({"name": "Desktop"}))));
        assert!(starts_nothing(&app(
            json!({"name": "Desktop", "cmd": "  ", "detached": []})
        )));
        assert!(!starts_nothing(&app(
            json!({"name": "Game", "cmd": "game.exe"})
        )));
        assert!(!starts_nothing(&app(
            json!({"name": "Steam Big Picture", "detached": ["steam://open/bigpicture"]})
        )));
    }

    #[test]
    fn answers_are_remembered_by_kind() {
        let now = Instant::now();
        let mut book = Book::new();
        assert_eq!(book.known("a", now), None, "nothing answered yet");

        let once = JoinOutcome::LetIn {
            permission: Permission::Controller,
            stay: Stay::UntilGameEnds,
        };
        assert_eq!(book.settle("a", once, now), Ok(()));
        assert_eq!(
            book.known("a", now + ONCE / 2),
            Some(Ok(())),
            "a reconnect gets in"
        );
        assert_eq!(book.known("a", now + ONCE), None, "then it asks again");

        let hour = JoinOutcome::LetIn {
            permission: Permission::Controller,
            stay: Stay::OneHour,
        };
        book.settle("b", hour, now).unwrap();
        assert_eq!(
            book.known("b", now + Duration::from_secs(59 * 60)),
            Some(Ok(()))
        );

        assert_eq!(
            book.settle("c", JoinOutcome::Deny, now),
            Err(Refusal::Denied)
        );
        assert_eq!(book.known("c", now), None, "a denial asks again next time");

        assert_eq!(
            book.settle("d", JoinOutcome::Block, now),
            Err(Refusal::Revoked)
        );
        assert_eq!(
            book.known("d", now + Duration::from_secs(86_400)),
            Some(Err(Refusal::Revoked))
        );

        assert_eq!(
            book.settle("e", JoinOutcome::TimedOut, now),
            Err(Refusal::Unanswered)
        );
        assert_eq!(
            book.settle("e", JoinOutcome::Cancelled, now),
            Err(Refusal::Unanswered)
        );
    }

    #[test]
    fn card_ids_stay_clear_of_guest_ids() {
        let mut book = Book::new();
        assert_eq!(book.next_id(), FIRST_ID);
        assert_eq!(book.next_id(), FIRST_ID + 1);
        book.next = u32::MAX;
        assert_eq!(book.next_id(), u32::MAX);
        assert_eq!(book.next_id(), FIRST_ID, "wraps back into its own range");
    }
}
