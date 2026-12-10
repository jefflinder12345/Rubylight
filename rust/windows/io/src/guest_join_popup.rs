//! Parsec-style "wants to join" card on the PC: a small always-on-top window in the corner of
//! the work area with **Block**, **Deny** and **Let in**, a permission and a stay, and a countdown.
//!
//! The card never takes focus from the game (`WS_EX_NOACTIVATE`), so a game in borderless
//! fullscreen keeps running underneath. It answers to the mouse, to the global hotkeys
//! Ctrl+Alt+Y (let in) and Ctrl+Alt+N (deny), and to controller chords held with Back/View
//! (see [`butterpollo_session::guest_join_popup::decode_pad`]). The model lives in
//! `butterpollo_session::guest_join_popup`; the host answers through `DeviceGuests`.
//!
//! One card per waiting request, stacked upward; only the first card that registers the hotkeys
//! gets them. A game in exclusive fullscreen can hide the card: the sound, the hotkeys and the
//! controller chords still work then. A [`JoinKind::Connect`] card ("wants to connect", before a
//! device opens Desktop) leaves out the permission row and is shorter.
//!
//! Fork addition: not part of upstream Rubylight (RamazanKara/Rubylight). The window lifecycle
//! follows `crate::pairing_popup`.

use butterpollo_session::guest_join_popup::{
    Control, JoinInput, JoinKind, JoinOutcome, JoinPopupState, decode_pad, permission_label,
};
use butterpollo_session::multiclient::Permission;
use std::{
    collections::BTreeMap,
    sync::{Mutex, PoisonError},
    thread,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{Diagnostics::Debug::MessageBeep, LibraryLoader::GetModuleHandleW},
        UI::{
            HiDpi::GetDpiForSystem,
            Input::KeyboardAndMouse::{
                MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey,
            },
            WindowsAndMessaging::*,
        },
    },
    core::w,
};

/// Polls XInput (~30 Hz) and ticks the countdown.
const POLL_TIMER_ID: usize = 1;
const POLL_INTERVAL_MS: u32 = 33;
/// Posted by [`dismiss`] when the request is answered elsewhere or ends.
const WM_DISMISS_POPUP: u32 = WM_APP + 31;
const HOTKEY_LET_IN: i32 = 0x5251;
const HOTKEY_DENY: i32 = 0x5252;
const VK_Y: u32 = 0x59;
const VK_N: u32 = 0x4E;

/// Card size at 96 DPI.
const CARD_W: i32 = 440;
const CARD_H: i32 = 240;
/// A connect card has no permission row.
const CARD_H_CONNECT: i32 = 202;
const MARGIN: i32 = 16;

fn card_height(kind: JoinKind) -> i32 {
    match kind {
        JoinKind::Join => CARD_H,
        JoinKind::Connect => CARD_H_CONNECT,
    }
}

// Same palette as the pairing popup (GDI COLORREF is 0x00BBGGRR).
const BG_CARD: u32 = 0x0021_1814;
const BG_BUTTON: u32 = 0x002E_241F;
const BG_APPROVE: u32 = 0x0052_8C28;
const BG_DENY: u32 = 0x0033_2438;
const BORDER_SUBTLE: u32 = 0x0044_3932;
const BORDER_ACCENT: u32 = 0x0042_12C4;
const TEXT_PRIMARY: u32 = 0x00F6_F1EE;
const TEXT_MUTED: u32 = 0x00B8_AAB0;

/// Where each request's card is: reserved before its thread runs, so a [`dismiss`] that comes
/// first stops the window from ever showing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Slot {
    Pending,
    Open(isize),
}

static OPEN: Mutex<BTreeMap<u32, Slot>> = Mutex::new(BTreeMap::new());

fn open_slots() -> std::sync::MutexGuard<'static, BTreeMap<u32, Slot>> {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the host passes to [`show`].
pub struct JoinRequest {
    pub request_id: u32,
    pub device_name: String,
    pub kind: JoinKind,
    pub default_permission: Permission,
    pub max_permission: Permission,
    pub timeout: Duration,
}

/// Show the card for a waiting join on its own UI thread. `on_answer` runs once, on that thread,
/// with the outcome; [`JoinOutcome::Cancelled`] and [`JoinOutcome::TimedOut`] need no answer.
/// Returns `false` when no card can be shown (no interactive desktop, or one already shows for
/// this request), so the caller can fall back to the tray notice.
pub fn show(request: JoinRequest, on_answer: impl FnOnce(JoinOutcome) + Send + 'static) -> bool {
    if !crate::pairing_popup::interactive_session() {
        return false;
    }
    let stack_index = {
        let mut open = open_slots();
        if open.contains_key(&request.request_id) {
            return false;
        }
        let index = open.len() as i32;
        open.insert(request.request_id, Slot::Pending);
        index
    };
    let id = request.request_id;
    let on_answer: Box<dyn FnOnce(JoinOutcome) + Send> = Box::new(on_answer);
    let spawn = thread::Builder::new()
        .name("guest-join-popup".into())
        .spawn(move || run_window(request, stack_index, on_answer));
    if let Err(error) = spawn {
        open_slots().remove(&id);
        tracing::warn!(%error, "could not start the guest join popup thread");
        return false;
    }
    true
}

/// Close request `request_id`'s card, if it shows or is about to.
pub fn dismiss(request_id: u32) {
    let slot = open_slots().remove(&request_id);
    if let Some(Slot::Open(hwnd)) = slot {
        // SAFETY: The message carries no pointers; a window already gone makes this fail harmlessly.
        unsafe {
            let _ = PostMessageW(
                Some(HWND(hwnd as *mut _)),
                WM_DISMISS_POPUP,
                WPARAM(0),
                LPARAM(0),
            );
        }
    }
}

/// Pixel rectangles of the card's parts, in client coordinates.
struct Layout {
    title: RECT,
    subtitle: RECT,
    controls: Vec<(Control, RECT)>,
    hint: RECT,
}

impl Layout {
    fn compute(scale: f32, kind: JoinKind) -> Self {
        let s = |v: i32| (v as f32 * scale).round() as i32;
        let rect = |l: i32, t: i32, r: i32, b: i32| RECT {
            left: s(l),
            top: s(t),
            right: s(r),
            bottom: s(b),
        };
        let pad = 20;
        let right = CARD_W - pad;
        let gap = 8;
        let button_w = (CARD_W - pad * 2 - gap * 2) / 3;
        let b0 = pad;
        let b1 = b0 + button_w + gap;
        let b2 = b1 + button_w + gap;
        // A connect card has no permission row: everything below it moves up by one row.
        let (mut controls, shift) = match kind {
            JoinKind::Join => (vec![(Control::Permission, rect(pad, 76, right, 108))], 0),
            JoinKind::Connect => (Vec::new(), 38),
        };
        controls.extend([
            (Control::Stay, rect(pad, 114 - shift, right, 146 - shift)),
            (
                Control::Block,
                rect(b0, 158 - shift, b0 + button_w, 196 - shift),
            ),
            (
                Control::Deny,
                rect(b1, 158 - shift, b1 + button_w, 196 - shift),
            ),
            (Control::LetIn, rect(b2, 158 - shift, right, 196 - shift)),
        ]);
        Self {
            title: rect(pad, 14, right, 44),
            subtitle: rect(pad, 44, right, 66),
            controls,
            hint: rect(pad, 204 - shift, right, 230 - shift),
        }
    }

    fn hit_test(&self, x: i32, y: i32) -> Option<Control> {
        self.controls
            .iter()
            .find(|(_, r)| x >= r.left && x < r.right && y >= r.top && y < r.bottom)
            .map(|(control, _)| *control)
    }
}

/// XInput read straight from System32, only while a card is open.
#[repr(C)]
#[derive(Default)]
struct XInputGamepad {
    buttons: u16,
    left_trigger: u8,
    right_trigger: u8,
    thumb_lx: i16,
    thumb_ly: i16,
    thumb_rx: i16,
    thumb_ry: i16,
}

#[repr(C)]
#[derive(Default)]
struct XInputState {
    packet_number: u32,
    gamepad: XInputGamepad,
}

type XInputGetStateFn = unsafe extern "system" fn(u32, *mut XInputState) -> u32;

struct Pads {
    _lib: libloading::Library,
    get_state: XInputGetStateFn,
    previous: [u16; 4],
}

impl Pads {
    fn load() -> Option<Self> {
        let mut system = std::path::PathBuf::from(
            std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into()),
        );
        system.push("System32");
        let lib = ["xinput1_4.dll", "xinput9_1_0.dll"]
            .into_iter()
            .find_map(|dll| {
                // SAFETY: Loading a standard System32 XInput DLL by full path.
                unsafe { libloading::Library::new(system.join(dll)).ok() }
            })?;
        // SAFETY: `XInputGetState` has the C ABI signature `(u32, *mut XInputState) -> u32`.
        let get_state: XInputGetStateFn = unsafe {
            let symbol: libloading::Symbol<'_, XInputGetStateFn> =
                lib.get(b"XInputGetState\0").ok()?;
            *symbol
        };
        let mut pads = Self {
            _lib: lib,
            get_state,
            previous: [0; 4],
        };
        // Buttons already held when the card opens never count as a press.
        for slot in 0..4u32 {
            pads.previous[slot as usize] = pads.read(slot);
        }
        Some(pads)
    }

    fn read(&self, slot: u32) -> u16 {
        let mut state = XInputState::default();
        // SAFETY: `slot < 4` and `state` is valid storage for `XInputGetState`.
        if unsafe { (self.get_state)(slot, &mut state) } == 0 {
            state.gamepad.buttons
        } else {
            0
        }
    }

    fn poll(&mut self) -> Vec<JoinInput> {
        let mut inputs = Vec::new();
        for slot in 0..4u32 {
            let current = self.read(slot);
            inputs.extend(decode_pad(self.previous[slot as usize], current));
            self.previous[slot as usize] = current;
        }
        inputs
    }
}

struct WindowState {
    model: JoinPopupState,
    layout: Layout,
    scale: f32,
    pads: Option<Pads>,
    shown_seconds: u64,
    hotkeys: bool,
    on_answer: Option<Box<dyn FnOnce(JoinOutcome) + Send>>,
}

impl WindowState {
    /// Apply one input; `true` when the card is done and the window must go.
    fn dispatch(&mut self, hwnd: HWND, input: JoinInput) -> bool {
        let tick = matches!(input, JoinInput::Tick(_));
        if let Some(outcome) = self.model.handle(input) {
            if let Some(answer) = self.on_answer.take() {
                answer(outcome);
            }
            return true;
        }
        let seconds = self.model.remaining_seconds(Instant::now());
        if !tick || seconds != self.shown_seconds {
            self.shown_seconds = seconds;
            // SAFETY: `hwnd` is this thread's live window.
            unsafe {
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
        }
        false
    }
}

fn run_window(
    request: JoinRequest,
    stack_index: i32,
    on_answer: Box<dyn FnOnce(JoinOutcome) + Send>,
) {
    let id = request.request_id;
    let still_wanted = || open_slots().get(&id) == Some(&Slot::Pending);
    if !still_wanted() {
        on_answer(JoinOutcome::Cancelled);
        return;
    }
    // Show on the desktop the user sees, as the pairing popup does.
    let _ = crate::input::follow_input_desktop();

    let class_name = w!("RubylightGuestJoinPopup");
    // SAFETY: The window class, the window and the boxed `WindowState` live on this thread until
    // the message loop ends after `WM_DESTROY`, which clears `GWLP_USERDATA` first.
    unsafe {
        let Ok(module) = GetModuleHandleW(None) else {
            open_slots().remove(&id);
            on_answer(JoinOutcome::Cancelled);
            return;
        };
        let class = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wnd_proc),
            hInstance: HINSTANCE(module.0),
            hCursor: LoadCursorW(None, IDC_HAND).unwrap_or_default(),
            lpszClassName: class_name,
            ..Default::default()
        };
        // Fails harmlessly when an earlier card registered the class.
        let _ = RegisterClassW(&class);

        let kind = request.kind;
        let scale = (GetDpiForSystem().max(96) as f32) / 96.0;
        let width = (CARD_W as f32 * scale).round() as i32;
        let height = (card_height(kind) as f32 * scale).round() as i32;
        let margin = (MARGIN as f32 * scale).round() as i32;
        let mut work = RECT::default();
        let have_work_area = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some((&mut work as *mut RECT).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .is_ok();
        if !have_work_area {
            work = RECT {
                left: 0,
                top: 0,
                right: GetSystemMetrics(SM_CXSCREEN),
                bottom: GetSystemMetrics(SM_CYSCREEN),
            };
        }
        let x = work.right - width - margin;
        let y = (work.bottom - (height + margin) * (stack_index + 1)).max(work.top + margin);

        let now = Instant::now();
        let model = JoinPopupState::new(
            id,
            request.device_name,
            kind,
            request.default_permission,
            request.max_permission,
            now,
            request.timeout,
        );
        let mut state = Box::new(WindowState {
            shown_seconds: model.remaining_seconds(now),
            model,
            layout: Layout::compute(scale, kind),
            scale,
            pads: Pads::load(),
            hotkeys: false,
            on_answer: Some(on_answer),
        });

        let Ok(hwnd) = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class_name,
            match kind {
                JoinKind::Join => w!("Rubylight: a device wants to join"),
                JoinKind::Connect => w!("Rubylight: a device wants to connect"),
            },
            WS_POPUP,
            x,
            y,
            width,
            height,
            None,
            None,
            Some(HINSTANCE(module.0)),
            Some((&mut *state as *mut WindowState).cast()),
        ) else {
            open_slots().remove(&id);
            if let Some(answer) = state.on_answer.take() {
                answer(JoinOutcome::Cancelled);
            }
            return;
        };

        // Show only if no dismiss came while the window was made.
        let attached = {
            let mut open = open_slots();
            match open.get_mut(&id) {
                Some(slot @ Slot::Pending) => {
                    *slot = Slot::Open(hwnd.0 as isize);
                    true
                }
                _ => false,
            }
        };
        if !attached {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            let _ = DestroyWindow(hwnd);
            if let Some(answer) = state.on_answer.take() {
                answer(JoinOutcome::Cancelled);
            }
            return;
        }

        state.hotkeys = RegisterHotKey(
            Some(hwnd),
            HOTKEY_LET_IN,
            MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
            VK_Y,
        )
        .is_ok();
        if state.hotkeys
            && RegisterHotKey(
                Some(hwnd),
                HOTKEY_DENY,
                MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
                VK_N,
            )
            .is_err()
        {
            let _ = UnregisterHotKey(Some(hwnd), HOTKEY_LET_IN);
            state.hotkeys = false;
        }

        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        let _ = MessageBeep(MB_ICONASTERISK);
        SetTimer(Some(hwnd), POLL_TIMER_ID, POLL_INTERVAL_MS, None);

        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }

        {
            let mut open = open_slots();
            if open.get(&id) == Some(&Slot::Open(hwnd.0 as isize)) {
                open.remove(&id);
            }
        }
        if let Some(answer) = state.on_answer.take() {
            answer(JoinOutcome::Cancelled);
        }
        drop(state);
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: The `WindowState` pointer is set in `WM_NCCREATE` and stays valid until
    // `WM_DESTROY` clears `GWLP_USERDATA` and ends the loop, before `run_window` drops it.
    unsafe {
        if message == WM_NCCREATE {
            let create = &*(lparam.0 as *const CREATESTRUCTW);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, create.lpCreateParams as isize);
            return LRESULT(1);
        }
        if message == WM_MOUSEACTIVATE {
            // Clicks answer the card without taking focus from the game.
            return LRESULT(MA_NOACTIVATE as isize);
        }
        if message == WM_DESTROY {
            let _ = KillTimer(Some(hwnd), POLL_TIMER_ID);
            let _ = UnregisterHotKey(Some(hwnd), HOTKEY_LET_IN);
            let _ = UnregisterHotKey(Some(hwnd), HOTKEY_DENY);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            PostQuitMessage(0);
            return LRESULT(0);
        }
        let pointer = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
        if pointer.is_null() {
            return DefWindowProcW(hwnd, message, wparam, lparam);
        }
        let done = {
            let state = &mut *pointer;
            match message {
                WM_ERASEBKGND => return LRESULT(1),
                WM_DISMISS_POPUP => state.dispatch(hwnd, JoinInput::ExternalCancel),
                WM_HOTKEY => match wparam.0 as i32 {
                    HOTKEY_LET_IN => state.dispatch(hwnd, JoinInput::LetIn),
                    HOTKEY_DENY => state.dispatch(hwnd, JoinInput::Deny),
                    _ => false,
                },
                WM_TIMER if wparam.0 == POLL_TIMER_ID => {
                    let inputs = state.pads.as_mut().map(Pads::poll).unwrap_or_default();
                    let mut done = false;
                    for input in inputs {
                        if state.dispatch(hwnd, input) {
                            done = true;
                            break;
                        }
                    }
                    done || state.dispatch(hwnd, JoinInput::Tick(Instant::now()))
                }
                WM_LBUTTONUP => {
                    let x = (lparam.0 & 0xFFFF) as i16 as i32;
                    let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                    state
                        .layout
                        .hit_test(x, y)
                        .is_some_and(|control| state.dispatch(hwnd, JoinInput::Tap(control)))
                }
                WM_PAINT => {
                    paint(hwnd, state);
                    false
                }
                _ => return DefWindowProcW(hwnd, message, wparam, lparam),
            }
        };
        if done {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            let _ = DestroyWindow(hwnd);
        }
        LRESULT(0)
    }
}

unsafe fn font(height: i32, weight: i32) -> HFONT {
    // SAFETY: Plain GDI font creation with a static face name; the caller deletes it.
    unsafe {
        CreateFontW(
            height,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            0,
            w!("Segoe UI"),
        )
    }
}

unsafe fn text(
    hdc: HDC,
    value: &str,
    mut rect: RECT,
    color: u32,
    font: HFONT,
    format: DRAW_TEXT_FORMAT,
) {
    // SAFETY: The caller passes a live paint `HDC` and `HFONT`; the old font is put back.
    unsafe {
        let previous = SelectObject(hdc, HGDIOBJ(font.0));
        SetBkMode(hdc, TRANSPARENT);
        SetTextColor(hdc, COLORREF(color));
        let mut wide: Vec<u16> = value.encode_utf16().collect();
        let _ = DrawTextW(
            hdc,
            &mut wide,
            &mut rect,
            format | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        SelectObject(hdc, previous);
    }
}

unsafe fn fill(hdc: HDC, rect: RECT, color: u32, border: u32) {
    // SAFETY: The caller passes a live paint `HDC`; both brushes are deleted here.
    unsafe {
        let brush = CreateSolidBrush(COLORREF(color));
        FillRect(hdc, &rect, brush);
        let _ = DeleteObject(HGDIOBJ(brush.0));
        let edge = CreateSolidBrush(COLORREF(border));
        FrameRect(hdc, &rect, edge);
        let _ = DeleteObject(HGDIOBJ(edge.0));
    }
}

unsafe fn draw(hdc: HDC, client: RECT, state: &WindowState) {
    // SAFETY: The caller passes a live `HDC`; every font made here is deleted before returning.
    unsafe {
        fill(hdc, client, BG_CARD, BORDER_ACCENT);
        let px = |v: i32| -((v as f32 * state.scale).round() as i32);
        let title_font = font(px(20), 700);
        let body_font = font(px(15), 400);
        let button_font = font(px(16), 600);
        let hint_font = font(px(12), 400);
        let inset = (10.0 * state.scale).round() as i32;

        let kind = state.model.kind;
        let (verb, asking) = match kind {
            JoinKind::Join => ("join", "Asking to join the game you're playing"),
            JoinKind::Connect => ("connect", "Asking to see and use your screen"),
        };
        text(
            hdc,
            &format!("{} wants to {verb}", state.model.device_name),
            state.layout.title,
            TEXT_PRIMARY,
            title_font,
            DT_LEFT,
        );
        text(
            hdc,
            &format!(
                "{asking} · {}s",
                state.model.remaining_seconds(Instant::now())
            ),
            state.layout.subtitle,
            TEXT_MUTED,
            body_font,
            DT_LEFT,
        );

        for (control, rect) in &state.layout.controls {
            let (background, label, format) = match control {
                Control::Permission => (
                    BG_BUTTON,
                    format!("Can use:  {}   ›", permission_label(state.model.permission)),
                    DT_LEFT,
                ),
                Control::Stay => (
                    BG_BUTTON,
                    format!("Stay:  {}   ›", state.model.stay.label_for(kind)),
                    DT_LEFT,
                ),
                Control::Block => (BG_DENY, "Block".to_owned(), DT_CENTER),
                Control::Deny => (BG_BUTTON, "Deny".to_owned(), DT_CENTER),
                Control::LetIn => (BG_APPROVE, "Let in".to_owned(), DT_CENTER),
            };
            fill(hdc, *rect, background, BORDER_SUBTLE);
            let inner = RECT {
                left: rect.left + inset,
                right: rect.right - inset,
                ..*rect
            };
            let face = if format == DT_LEFT {
                body_font
            } else {
                button_font
            };
            text(hdc, &label, inner, TEXT_PRIMARY, face, format);
        }

        let hint = if state.hotkeys {
            "Ctrl+Alt+Y let in · Ctrl+Alt+N deny · Controller: hold View + A / B"
        } else {
            "Controller: hold View + A to let in, View + B to deny"
        };
        text(hdc, hint, state.layout.hint, TEXT_MUTED, hint_font, DT_LEFT);

        for made in [title_font, body_font, button_font, hint_font] {
            let _ = DeleteObject(HGDIOBJ(made.0));
        }
    }
}

unsafe fn paint(hwnd: HWND, state: &WindowState) {
    // SAFETY: `BeginPaint`/`EndPaint` pair, drawing to an offscreen bitmap that is restored and
    // deleted before returning.
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let hdc = BeginPaint(hwnd, &mut ps);
        let mut client = RECT::default();
        let _ = GetClientRect(hwnd, &mut client);
        let w = (client.right - client.left).max(1);
        let h = (client.bottom - client.top).max(1);
        let memory = CreateCompatibleDC(Some(hdc));
        let bitmap = CreateCompatibleBitmap(hdc, w, h);
        if !memory.is_invalid() && !bitmap.is_invalid() {
            let previous = SelectObject(memory, HGDIOBJ(bitmap.0));
            draw(memory, client, state);
            let _ = BitBlt(hdc, 0, 0, w, h, Some(memory), 0, 0, SRCCOPY);
            SelectObject(memory, previous);
        } else {
            draw(hdc, client, state);
        }
        if !bitmap.is_invalid() {
            let _ = DeleteObject(HGDIOBJ(bitmap.0));
        }
        if !memory.is_invalid() {
            let _ = DeleteDC(memory);
        }
        let _ = EndPaint(hwnd, &ps);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_hits_each_control_and_nothing_between() {
        let layout = Layout::compute(1.0, JoinKind::Join);
        assert_eq!(layout.hit_test(30, 90), Some(Control::Permission));
        assert_eq!(layout.hit_test(30, 130), Some(Control::Stay));
        assert_eq!(layout.hit_test(30, 170), Some(Control::Block));
        assert_eq!(layout.hit_test(CARD_W / 2, 170), Some(Control::Deny));
        assert_eq!(layout.hit_test(CARD_W - 30, 170), Some(Control::LetIn));
        assert_eq!(layout.hit_test(30, 20), None, "the title is not a button");
        let scaled = Layout::compute(1.5, JoinKind::Join);
        assert_eq!(scaled.hit_test(45, 255), Some(Control::Block));
    }

    #[test]
    fn connect_layout_has_no_permission_row_and_fits_its_card() {
        let layout = Layout::compute(1.0, JoinKind::Connect);
        assert!(
            layout
                .controls
                .iter()
                .all(|(control, _)| *control != Control::Permission)
        );
        assert_eq!(layout.hit_test(30, 90), Some(Control::Stay));
        assert_eq!(layout.hit_test(30, 132), Some(Control::Block));
        assert_eq!(layout.hit_test(CARD_W - 30, 132), Some(Control::LetIn));
        assert!(layout.hint.bottom <= CARD_H_CONNECT);
        assert!(
            layout
                .controls
                .iter()
                .all(|(_, r)| r.bottom <= layout.hint.top)
        );
    }

    #[test]
    fn dismiss_before_the_window_exists_keeps_it_from_showing() {
        open_slots().insert(990_001, Slot::Pending);
        dismiss(990_001);
        assert_eq!(open_slots().get(&990_001), None);
    }
}
