//! Parsec-style "wants to join" prompt on the PC itself: the platform-free model behind
//! `butterpollo_win_io::guest_join_popup`.
//!
//! When a paired device asks to join the running game (`guest_join` = `ask`, or any invited
//! device), the host shows a small always-on-top card with **Let in**, **Deny** and **Block**,
//! a permission and a stay to choose, and a countdown to [`crate::multiclient::APPROVAL_WAIT`].
//! The same card asks, as [`JoinKind::Connect`], before a device without Host control opens
//! Desktop: there the device's own permissions apply, so it offers only a stay.
//! The card never takes focus from the game: it answers to the mouse, to global hotkeys
//! (Ctrl+Alt+Y / Ctrl+Alt+N) and to controller chords held with Back/View (see [`decode_pad`]).
//!
//! Fork addition: not part of upstream Rubylight (RamazanKara/Rubylight).

use crate::multiclient::Permission;
use std::time::{Duration, Instant};

/// What the card asks about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JoinKind {
    /// A device joins the game someone plays, as a guest with a permission.
    Join,
    /// A device opens Desktop with its own permissions: the card offers only a stay.
    Connect,
}

/// How long a guest may stay, as the console offers it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stay {
    UntilGameEnds,
    OneHour,
    OneDay,
}

impl Stay {
    /// The lifetime passed to `DeviceGuests::approve`: `None` is until the game ends.
    pub fn lifetime(self) -> Option<Duration> {
        match self {
            Self::UntilGameEnds => None,
            Self::OneHour => Some(Duration::from_secs(60 * 60)),
            Self::OneDay => Some(Duration::from_secs(24 * 60 * 60)),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::UntilGameEnds => "Until the game ends",
            Self::OneHour => "1 hour",
            Self::OneDay => "24 hours",
        }
    }

    /// The label on a card of `kind`: a Desktop connection has no game to end, so its shortest
    /// stay lets in this connection (and a reconnect right after it) only.
    pub fn label_for(self, kind: JoinKind) -> &'static str {
        match (kind, self) {
            (JoinKind::Connect, Self::UntilGameEnds) => "This time only",
            _ => self.label(),
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::UntilGameEnds => Self::OneHour,
            Self::OneHour => Self::OneDay,
            Self::OneDay => Self::UntilGameEnds,
        }
    }
}

/// Order of the permissions from least to most, for cycling and capping.
const PERMISSIONS: [Permission; 3] = [
    Permission::View,
    Permission::Controller,
    Permission::ControllerKeyboardMouse,
];

fn rank(permission: Permission) -> usize {
    PERMISSIONS
        .iter()
        .position(|p| *p == permission)
        .unwrap_or(0)
}

pub fn permission_label(permission: Permission) -> &'static str {
    match permission {
        Permission::View => "View only",
        Permission::Controller => "Controller",
        Permission::ControllerKeyboardMouse => "Controller, keyboard and mouse",
    }
}

/// The clickable parts of the card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Permission,
    Stay,
    Block,
    Deny,
    LetIn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JoinInput {
    /// A click or tap on a control.
    Tap(Control),
    /// Ctrl+Alt+Y, or Back+A on a controller.
    LetIn,
    /// Ctrl+Alt+N, or Back+B on a controller.
    Deny,
    /// Back+X on a controller.
    CyclePermission,
    /// Back+Y on a controller.
    CycleStay,
    /// The request was answered in the console or Nightjar, ended, or the host is stopping.
    ExternalCancel,
    Tick(Instant),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JoinOutcome {
    LetIn {
        permission: Permission,
        stay: Stay,
    },
    Deny,
    /// Deny and refuse this device's joins until the game ends.
    Block,
    /// Closed without an answer from this card; the host already decides the request.
    Cancelled,
    /// The countdown ran out; the host refuses the join as unanswered.
    TimedOut,
}

/// One waiting join, as the card shows it.
#[derive(Clone, Debug)]
pub struct JoinPopupState {
    pub request_id: u32,
    pub device_name: String,
    pub kind: JoinKind,
    pub permission: Permission,
    /// The most this guest may get: an invited device never gets more than its invite.
    pub max_permission: Permission,
    pub stay: Stay,
    asked: Instant,
    timeout: Duration,
}

impl JoinPopupState {
    pub fn new(
        request_id: u32,
        device_name: String,
        kind: JoinKind,
        default_permission: Permission,
        max_permission: Permission,
        asked: Instant,
        timeout: Duration,
    ) -> Self {
        let permission = if rank(default_permission) > rank(max_permission) {
            max_permission
        } else {
            default_permission
        };
        Self {
            request_id,
            device_name,
            kind,
            permission,
            max_permission,
            stay: Stay::UntilGameEnds,
            asked,
            timeout,
        }
    }

    pub fn remaining_seconds(&self, now: Instant) -> u64 {
        let left = self
            .timeout
            .saturating_sub(now.saturating_duration_since(self.asked));
        // Round up so the card reads 1 until the very end, never 0 while still open.
        left.as_millis().div_ceil(1000) as u64
    }

    fn cycle_permission(&mut self) {
        // A Desktop connection keeps the device's own permissions: there is none to choose.
        if self.kind == JoinKind::Connect {
            return;
        }
        let allowed = rank(self.max_permission) + 1;
        self.permission = PERMISSIONS[(rank(self.permission) + 1) % allowed];
    }

    fn let_in(&self) -> JoinOutcome {
        JoinOutcome::LetIn {
            permission: self.permission,
            stay: self.stay,
        }
    }

    /// Apply one input. `Some` ends the card with that outcome.
    pub fn handle(&mut self, input: JoinInput) -> Option<JoinOutcome> {
        match input {
            JoinInput::Tap(Control::Permission) | JoinInput::CyclePermission => {
                self.cycle_permission();
                None
            }
            JoinInput::Tap(Control::Stay) | JoinInput::CycleStay => {
                self.stay = self.stay.next();
                None
            }
            JoinInput::Tap(Control::LetIn) | JoinInput::LetIn => Some(self.let_in()),
            JoinInput::Tap(Control::Deny) | JoinInput::Deny => Some(JoinOutcome::Deny),
            JoinInput::Tap(Control::Block) => Some(JoinOutcome::Block),
            JoinInput::ExternalCancel => Some(JoinOutcome::Cancelled),
            JoinInput::Tick(now) => (now.saturating_duration_since(self.asked) >= self.timeout)
                .then_some(JoinOutcome::TimedOut),
        }
    }
}

// XInput button bits (`XINPUT_GAMEPAD_*`).
pub const PAD_BACK: u16 = 0x0020;
pub const PAD_A: u16 = 0x1000;
pub const PAD_B: u16 = 0x2000;
pub const PAD_X: u16 = 0x4000;
pub const PAD_Y: u16 = 0x8000;

/// Controller chords: hold Back/View and press A (let in), B (deny), X (permission) or Y (stay).
/// A face button alone does nothing, so playing the game never answers the card by accident.
/// Only a press while Back is held counts, on the press itself.
pub fn decode_pad(previous: u16, current: u16) -> Vec<JoinInput> {
    if current & PAD_BACK == 0 {
        return Vec::new();
    }
    let pressed = current & !previous;
    let mut inputs = Vec::new();
    if pressed & PAD_A != 0 {
        inputs.push(JoinInput::LetIn);
    }
    if pressed & PAD_B != 0 {
        inputs.push(JoinInput::Deny);
    }
    if pressed & PAD_X != 0 {
        inputs.push(JoinInput::CyclePermission);
    }
    if pressed & PAD_Y != 0 {
        inputs.push(JoinInput::CycleStay);
    }
    inputs
}

#[cfg(test)]
mod tests {
    use super::*;

    fn popup(default: Permission, max: Permission) -> (JoinPopupState, Instant) {
        let now = Instant::now();
        (
            JoinPopupState::new(
                7,
                "Alex's Pixel".into(),
                JoinKind::Join,
                default,
                max,
                now,
                Duration::from_secs(45),
            ),
            now,
        )
    }

    #[test]
    fn let_in_carries_the_chosen_permission_and_stay() {
        let (mut p, _) = popup(Permission::Controller, Permission::ControllerKeyboardMouse);
        assert_eq!(p.handle(JoinInput::Tap(Control::Stay)), None);
        assert_eq!(p.handle(JoinInput::Tap(Control::Permission)), None);
        assert_eq!(
            p.handle(JoinInput::Tap(Control::LetIn)),
            Some(JoinOutcome::LetIn {
                permission: Permission::ControllerKeyboardMouse,
                stay: Stay::OneHour
            })
        );
    }

    #[test]
    fn permission_cycles_and_never_passes_the_cap() {
        let (mut p, _) = popup(Permission::ControllerKeyboardMouse, Permission::Controller);
        assert_eq!(p.permission, Permission::Controller, "default is capped");
        p.handle(JoinInput::CyclePermission);
        assert_eq!(p.permission, Permission::View);
        p.handle(JoinInput::CyclePermission);
        assert_eq!(p.permission, Permission::Controller);
        p.handle(JoinInput::CyclePermission);
        assert_eq!(p.permission, Permission::View);
    }

    #[test]
    fn connect_card_offers_only_a_stay() {
        let now = Instant::now();
        let mut p = JoinPopupState::new(
            9,
            "EVANS_PC".into(),
            JoinKind::Connect,
            Permission::Controller,
            Permission::ControllerKeyboardMouse,
            now,
            Duration::from_secs(45),
        );
        p.handle(JoinInput::CyclePermission);
        assert_eq!(
            p.permission,
            Permission::Controller,
            "no permission to pick"
        );
        assert_eq!(p.stay.label_for(p.kind), "This time only");
        p.handle(JoinInput::CycleStay);
        assert_eq!(p.stay.label_for(p.kind), "1 hour");
        assert_eq!(
            p.handle(JoinInput::LetIn),
            Some(JoinOutcome::LetIn {
                permission: Permission::Controller,
                stay: Stay::OneHour
            })
        );
        assert_eq!(
            Stay::UntilGameEnds.label_for(JoinKind::Join),
            "Until the game ends"
        );
    }

    #[test]
    fn view_only_cap_stays_view() {
        let (mut p, _) = popup(Permission::Controller, Permission::View);
        p.handle(JoinInput::CyclePermission);
        assert_eq!(p.permission, Permission::View);
    }

    #[test]
    fn stay_cycles_through_all_three() {
        let (mut p, _) = popup(Permission::Controller, Permission::Controller);
        let seen: Vec<Stay> = (0..3)
            .map(|_| {
                p.handle(JoinInput::CycleStay);
                p.stay
            })
            .collect();
        assert_eq!(seen, [Stay::OneHour, Stay::OneDay, Stay::UntilGameEnds]);
        assert_eq!(Stay::UntilGameEnds.lifetime(), None);
        assert_eq!(Stay::OneDay.lifetime(), Some(Duration::from_secs(86_400)));
    }

    #[test]
    fn deny_block_cancel_and_timeout() {
        let (mut p, asked) = popup(Permission::Controller, Permission::Controller);
        assert_eq!(p.handle(JoinInput::Deny), Some(JoinOutcome::Deny));
        assert_eq!(
            p.handle(JoinInput::Tap(Control::Block)),
            Some(JoinOutcome::Block)
        );
        assert_eq!(
            p.handle(JoinInput::ExternalCancel),
            Some(JoinOutcome::Cancelled)
        );
        assert_eq!(
            p.handle(JoinInput::Tick(asked + Duration::from_secs(44))),
            None
        );
        assert_eq!(
            p.handle(JoinInput::Tick(asked + Duration::from_secs(45))),
            Some(JoinOutcome::TimedOut)
        );
    }

    #[test]
    fn countdown_rounds_up() {
        let (p, asked) = popup(Permission::Controller, Permission::Controller);
        assert_eq!(p.remaining_seconds(asked), 45);
        assert_eq!(
            p.remaining_seconds(asked + Duration::from_millis(44_100)),
            1
        );
        assert_eq!(p.remaining_seconds(asked + Duration::from_secs(50)), 0);
    }

    #[test]
    fn pad_needs_back_held_and_fires_on_press_only() {
        assert!(decode_pad(0, PAD_A).is_empty(), "A alone is game input");
        assert_eq!(decode_pad(PAD_BACK, PAD_BACK | PAD_A), [JoinInput::LetIn]);
        assert!(
            decode_pad(PAD_BACK | PAD_A, PAD_BACK | PAD_A).is_empty(),
            "holding does not repeat"
        );
        // Back and B pressed in the same poll still counts.
        assert_eq!(decode_pad(0, PAD_BACK | PAD_B), [JoinInput::Deny]);
        assert_eq!(
            decode_pad(PAD_BACK, PAD_BACK | PAD_X | PAD_Y),
            [JoinInput::CyclePermission, JoinInput::CycleStay]
        );
    }
}
