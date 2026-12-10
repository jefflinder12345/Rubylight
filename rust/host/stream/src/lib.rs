//! Rubylight host stream runtime: Moonlight HTTP/RTSP/ENet servers, session lifecycle,
//! capture/encode/audio/input workers, and hardware/process orchestration.
pub mod auto_lock;
/// Fork addition: asks on the PC before a device opens Desktop.
pub(crate) mod connect_ask;
pub mod continue_here;
pub mod controller_sessions;
pub mod couch_menu;
pub mod display_session;
pub mod dsu;
pub mod dvr_store;
pub mod extensions;
pub mod file_transfers;
pub mod game_files;
pub mod game_settings;
pub mod host_warnings;
pub mod hub_store;
pub mod internet_play;
pub mod invites;
pub mod launch_curtain;
pub mod launch_focus;
pub mod launcher_watch;
pub mod library;
pub mod locale;
pub mod logging;
pub mod lossless;
pub mod maintenance;
pub mod mic;
pub mod multiclient;
pub mod network;
pub mod network_path;
pub mod neural;
pub mod nucleus;
pub mod nvhttp;
pub mod nvidia_component;
pub mod nvidia_enhance;
pub mod pairing_approvals;
pub mod playnite;
pub mod power_action;
pub mod privacy_curtain;
pub mod process;
pub mod pyrowave_probe;
pub mod pyrowave_send;
pub mod quick_suspend;
pub mod radeon_profile;
pub mod radeon_session;
pub mod remote_display;
pub mod rtsp_server;
pub mod runtime;
pub mod session_actions;
pub mod session_control;
pub mod session_end;
pub mod session_history;
pub mod session_notes;
pub mod settings_backup;
#[cfg(any(debug_assertions, test))]
mod soak_fault;
pub mod stall_watch;
pub mod state;
pub mod steam;
pub mod steamgriddb;
pub mod stream;
pub mod stream_focus;

/// Reads a Windows display output's DPI scale in percent (e.g. `100`, `150`, `200`).
pub fn display_scale(output: &str) -> anyhow::Result<u32> {
    butterpollo_win_display::display::output_scale(output)
}
pub mod stream_notice;
pub mod telemetry;
#[cfg(any(test, feature = "test-support"))]
pub mod test_log;
pub mod timing_record;
pub mod tls;
pub mod updater;
pub mod usb_doctor;
pub mod usb_forward;
pub mod video_send;
pub mod wake;
pub mod wake_relay;
pub mod web_sessions;
pub mod webhooks;
pub mod webrtc_bridge;
pub mod win_bridge;
