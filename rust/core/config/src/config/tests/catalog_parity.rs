//! Parity and snapshot tests verifying generated tables and typed accessors match `settings.toml`.
use super::*;
use std::collections::BTreeSet;

#[test]
fn config_default_snapshot_covers_all_generated_typed_accessors() {
    let c = Config::default();
    assert!(c.hardware_metrics());
    assert_eq!(c.hardware_metrics_interval(), 1000);
    assert!(c.hdr_dynamic_metadata());
    assert!(c.phase_lock());
    assert!(c.keyboard_follows_focus());
    assert!(!c.text_input_surrounding_text());
    assert!(!c.webrtc_server());
    assert!(!c.file_transfer());
    assert!(!c.usb_forwarding());
    assert_eq!(c.usb_max_devices(), 4);
    assert!(c.couch_menu());
    assert_eq!(c.file_transfer_dir(), None);
    assert_eq!(c.file_transfer_max_bytes(), 4096 * 1024 * 1024);
    assert!(c.clipboard_image());
    assert_eq!(c.clipboard_image_max_bytes(), 16 * 1024 * 1024);
    assert_eq!(c.webrtc_port(), WEBRTC_PORT);
    assert_eq!(c.webrtc_media_port(), WEBRTC_MEDIA_PORT);
    assert!(!c.dsu_server_lan());
    assert_eq!(c.remove_remote_monitor(), RemoveRemoteMonitor::Never);
    assert_eq!(c.bitrate_adaptation(), BitrateAdaptation::On);
    assert_eq!(c.updates(), UpdatesMode::TellMe);
    assert!(c.pen_barrel_roll());
    assert_eq!(c.touch_mode(), TouchMode::Client);
    assert_eq!(c.touch_sensitivity(), 100);
    assert!(c.touch_gestures());
    assert!(c.client_cursor());
    assert_eq!(c.dd_rotation_option(), DisplayAdjust::Disabled);
    assert_eq!(c.dd_manual_rotation(), 0);
    assert_eq!(c.nucleus_path(), None);
    assert_eq!(c.nucleus_coop_players(), 4);
    assert_eq!(c.game_exit_grace_secs(), 5);
    assert_eq!(c.privacy_curtain_mode(), PrivacyCurtainMode::Off);
    assert!(!c.steam_big_picture());
}

#[test]
fn game_exit_grace_secs_clamps_to_zero_through_sixty() {
    assert_eq!(Config::default().game_exit_grace_secs(), 5);
    assert_eq!(
        Config::parse("game_exit_grace_secs = 0\n")
            .unwrap()
            .game_exit_grace_secs(),
        0
    );
    assert_eq!(
        Config::parse("game_exit_grace_secs = -5\n")
            .unwrap()
            .game_exit_grace_secs(),
        0
    );
    assert_eq!(
        Config::parse("game_exit_grace_secs = 25\n")
            .unwrap()
            .game_exit_grace_secs(),
        25
    );
    assert_eq!(
        Config::parse("game_exit_grace_secs = 120\n")
            .unwrap()
            .game_exit_grace_secs(),
        60
    );
}

#[test]
fn generated_tables_match_settings_toml_counts_and_uniqueness() {
    let toml = include_str!("../../../settings.toml").replace("\r\n", "\n");
    let mut toml_keys = BTreeSet::new();
    let mut toml_overrides = BTreeSet::new();
    let mut toml_restarts = BTreeSet::new();
    for block in toml.split("\n[[setting]]\n").skip(1) {
        let key = block
            .lines()
            .find_map(|line| line.strip_prefix("key = \"")?.strip_suffix('"'))
            .expect("every [[setting]] block has a key");
        assert!(
            toml_keys.insert(key),
            "duplicate key in settings.toml: {key}"
        );
        if block.lines().any(|line| line == "override_allowed = true") {
            toml_overrides.insert(key);
        }
        if block.lines().any(|line| line == "restart = true") {
            toml_restarts.insert(key);
        }
    }
    assert_eq!(toml_keys.len(), 233);

    let generated_overrides: BTreeSet<&str> = super::super::catalog_gen::OVERRIDE_ALLOWED
        .iter()
        .copied()
        .collect();
    assert_eq!(
        generated_overrides.len(),
        super::super::catalog_gen::OVERRIDE_ALLOWED.len()
    );
    assert_eq!(generated_overrides, toml_overrides);
    assert_eq!(generated_overrides.len(), 103);
    for key in &generated_overrides {
        assert!(override_allowed(key), "{key}");
        assert!(!retired_name(key), "{key} is retired yet overridable");
    }

    let generated_restarts: BTreeSet<&str> = RESTART_KEYS.iter().copied().collect();
    assert_eq!(generated_restarts.len(), RESTART_KEYS.len());
    assert_eq!(generated_restarts, toml_restarts);
    assert_eq!(generated_restarts.len(), 30);

    assert_eq!(HARDWARE_METRICS.len(), 15);
    assert_eq!(SETTINGS_30.len(), 10);
    assert_eq!(RETIRED_VALUES.len(), 3);
    assert_eq!(RENAMED_KEYS.len(), 3);
    assert_eq!(REMOVED_KEYS.len(), 109);
    assert_eq!(REMOVED_PREFIXES.len(), 2);
    assert_eq!(FOLDED_KEYS.len(), 10);
    assert_eq!(REMOVED_APP_KEYS.len(), 1);
    assert_eq!(RENAMED_APP_SWITCHES.len(), 1);
}

#[test]
fn generated_restart_keys_match_host_web_config() {
    let web_config = include_str!("../../../../../host/web/src/web/config.rs");
    let block = web_config
        .split("const RESTART_KEYS: &[&str] = &[")
        .nth(1)
        .and_then(|rest| rest.split("];").next())
        .expect("RESTART_KEYS in host/web/src/web/config.rs");
    let web_keys: Vec<&str> = block
        .lines()
        .map(|line| line.split("//").next().unwrap_or(line))
        .filter_map(|line| {
            let start = line.find('"')? + 1;
            let end = line[start..].find('"')? + start;
            Some(&line[start..end])
        })
        .collect();
    assert_eq!(RESTART_KEYS, web_keys.as_slice());
}
