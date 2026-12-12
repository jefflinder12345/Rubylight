# Configuration

[Rubylight docs](README.md) › [Reference](README.md#reference) · [Getting started](getting-started.md) · [Troubleshooting](troubleshooting.md)

Rubylight is configured in its web console, at **https://localhost:47990** on the host PC. The client chooses the resolution, frame rate, bitrate, codec and HDR of each stream; the host's settings decide how it captures, encodes, paces and delivers what the client asks for. The defaults suit a typical setup, and upgrades keep the values you have saved.

This guide covers each feature's settings by topic. [All settings](#all-settings) at the end lists every setting in the console with its configuration key and default.

| Area | Sections |
| --- | --- |
| Basics | [How configuration works](#how-configuration-works) · [Defaults and why](#defaults-and-why) · [Stream presets](#stream-presets) |
| Picture and displays | [Capture and video](#capture-and-video) ([capture](#graphics-card-and-capture-method) · [codecs and HDR](#codecs-full-chroma-and-hdr) · [PyroWave](#pyrowave) · [packet pacing](#packet-pacing) · [AMD AMF](#amd-amf-encoder-settings) · [encoder focus](#encoder-focus) · [NVIDIA NVENC](#nvidia-nvenc)) · [Displays and RTSS](#displays-and-rtss) |
| Network | [Adaptive bitrate](#adaptive-bitrate) · [Error correction chosen by the device](#error-correction-chosen-by-the-device) · [Roaming](#roaming) |
| Sound | [Game-only audio](#game-only-audio) · [System audio except one app](#system-audio-except-one-app) · [PCM and Dolby Digital audio](#pcm-and-dolby-digital-audio) · [Surround, night mode and headphone surround](#surround-night-mode-and-headphone-surround) |
| Input | [Keyboard, touch, pen and cursor](#keyboard-touch-pen-and-cursor) · [Controllers](#controllers) · [MoonDeck](#moondeck) · [Couch menu](#couch-menu) |
| Games | [Close apps on disconnect](#close-apps-on-disconnect) · [When a Playnite game closes](#when-a-playnite-game-closes) · [Playnite launch focus](#playnite-launch-focus) · [ROM folders](#rom-folders) · [Launch focus](#launch-focus) · [Radeon settings per game](#radeon-settings-per-game) · [Managed game files](#managed-game-files) · [Game settings per device](#game-settings-per-device) · [Neural Rendering](#neural-rendering) · [Background streaming](#background-streaming) |
| Apps and devices | [Settings for one app or device](#settings-for-one-app-or-device) · [Host control, session actions and Radeon settings](#host-control-session-actions-and-radeon-settings) |
| Sharing and browsers | [Clipboard, files and USB](#clipboard-files-and-usb) · [File transfer](#file-transfer) · [Shared folders](#shared-folders) · [WebRTC server](#webrtc-server) |
| Running the host | [Multiple instances](#multiple-instances) · [Updates](#updates) · [Settings backup and restore](#settings-backup-and-restore) |
| Reference | [All settings](#all-settings) · [Further reference](#further-reference) |

## How configuration works

The **Settings** page shows the few settings most people change, in four sections named like the first four tabs of All settings: **This PC** (its name, **Wake this PC from a device**, and **Updates** with the **Updates** choice, **Check now** and the release status), **Picture** (stream preset, virtual display, stream resolution, and what your monitors do while you stream), **Sound & controls** (stream audio, the device microphone and controllers) and **Games** (closing the app when the last device disconnects). Each section's **More settings** opens its tab in All settings, and the search field at the top finds every other setting.

**All settings**, under **Advanced** in the sidebar, has every setting in six tabs: **This PC**, **Picture**, **Sound & controls**, **Games**, **Network** and **Advanced**. Each tab lists its settings in groups, the ones people look for first at the top. Groups that matter only for troubleshooting (Capture troubleshooting, AMD AMF, NVIDIA NVENC, Mode substitutions, RTSS, Key remapping, Ports and addresses, Console, Debug switches) come last and start collapsed. Groups most people leave alone keep their place and start collapsed too: HDR, Frame pacing, Frame limiter, After a stream, Capture, Remote monitors, the launchers' options, Playnite, Playnite launch focus, Game folders, ROM folders, Lossless Scaling and Steam Deck and back grips. A group opens when one of its settings is customized, and a link to one of its settings opens it. **Show config keys** shows each setting's configuration key. **Advanced** also holds **Sign-in and security**: the signed-in browsers, **Change password**, and links to **API tokens** and **Webhooks**. Paths in this guide name the page, the tab, usually the group, and the setting, such as **All settings → Picture → Frame limiter → Frame limit**.

**Help**, the last page in the sidebar, has connection help for devices, **Log analysis** and the support bundle. **Troubleshoot**, under **Advanced** in the sidebar, restarts or quits Rubylight and holds the saved display layout, the Windows session after Remote Desktop, the Nucleus Co-op status and crash reports. **Ctrl+K** (or **Search** in the sidebar) finds pages, games, devices, settings and actions such as **Pair a device** from anywhere in the console.

A game in **Games** and a device in **Devices** can override many of these settings for themselves; see [Settings for one app or device](#settings-for-one-app-or-device). Resolution, frame rate, bitrate, codec and HDR are requested by the client for each stream.

### Find and review settings

Search includes settings hidden by another choice, advanced options and configuration keys. Each hidden result explains when it applies. For example, search `amd_quality` to change AMD quality while keeping **Encoder → Automatic**; the value applies whenever Automatic selects AMF. Changing the encoder is not required just to find its options.

Use **Review changes** to see pending edits across all tabs, including settings hidden after another edit. If saving is blocked by an invalid value, **Review errors** opens the fields to correct. Switching tabs or clearing the search keeps your edits. **Reset to default** removes the saved override when you save; **Undo** restores the value from before the edit. **Customized only**, at the top of **All settings**, lists only the settings that differ from their defaults.

### Save, reconnect and restart

Select **Save changes** to write the configuration. Changing a control or switching tabs does not save it. Saved stream settings are read when a new stream starts; an existing stream generally keeps its current configuration.

The console shows **“Saved. Some changes apply after the host restarts.”** only when the save includes a setting the host reads when it starts, marked **Applies after a restart**: the ports and listen address, local network discovery and the PC name it advertises, port mapping and the ports it maps, Play over the internet, the WebRTC server, the DSU motion server, the tray icon, the log file, the codec support settings and the graphics card and display the startup encoder check uses, and NVIDIA's power profile. Use **Restart now** after disconnecting: restarting the host disconnects active streams.

The app library needs no restart. Rubylight reads `apps.json` again whenever it has changed, before it lists or starts an app, so an app that another program or a hand edit adds appears at once. An entry with `null` for its command, working directory, or prepare and undo commands does not make the file unreadable, and a file that cannot be read keeps the apps already loaded.

For file-based configuration, the file is still named `sunshine.conf` for compatibility:

| Installation | Default profile folder |
| --- | --- |
| Windows service | `%ProgramData%\Butterpollo\config` |
| Portable host | A `config` folder beside the executable if there is one, otherwise `%LocalAppData%\ButterpolloRust\config` |
| Explicit profile | Folder passed to `butterpollo.exe --config-dir <folder>` |

The format is `key = value`, one setting per line. Stop the host before editing files directly, then start it again to load them. Prefer the console for ordinary changes; old or unknown keys are kept in the file even when the host does not use them.

### Settings outside the console

These keys are read from the configuration file (`sunshine.conf` in the profile folder) but have no field in the console. The `absolute_left_release_delay` key can also be set in device and app overrides:

| Key | Default | What it does |
| --- | --- | --- |
| `video_slice_delivery` | `auto` | Sends H.264 and HEVC P-frames in 2 or 4 FEC blocks as their slices leave the encoder; `auto` uses 4 for pictures of 4K size. See [Capture and video](#capture-and-video). |
| `webrtc_pacing`, `webrtc_rtx` | `true` | Send pacing and retransmission for the WebRTC server. |
| `webrtc_loss_permille` | `0` | Drops WebRTC video packets on purpose, in thousandths, for tests. Leave it at 0. |
| `gamepad_feedback_fast_poll` | `false` | After a game's rumble, lights or trigger effects, polls the virtual pads every 2 ms instead of 8 ms for 250 ms, so the next change reaches the device sooner. On a VHF pad it cut the median from about 4.6 to 1.6 ms, but the gamepad thread used about twice the CPU while rumble flowed ([November 8](../rust/PERFORMANCE.md#november-8-gamepad-feedback-touch-and-input-under-load)); leave it off. |
| `gamepad_driver_host_priority` | `false` | While a VHF pad is plugged in, runs the Windows process that hosts the gamepad driver (WUDFHost) at high priority, so a busy game delays controller input less. It changes another process, and other drivers Windows hosts in the same one run raised too; the host log names them. |
| `amd_output_prediction` | `false` | AMF skips an output query while its oldest frame cannot be done yet, judged by the fastest encode it has returned, instead of waiting up to 1 ms in it. Measured with no consistent gain under GPU load; leave it off. Applies only with `amd_output_thread` off. |
| `amd_output_thread` | `true` | AMF's output query runs on a thread of its own, so a new captured picture goes to the encoder at once instead of waiting until that query on the stream thread returns (under GPU load up to 7 % of pictures waited, for up to 2.2 ms). It costs about 1 to 1.5 % of one CPU core; end to end latency was no better. Overrides `amd_output_prediction`. Leave it on. |
| `nvenc_output_event` | `true` | NVENC on a D3D12 device wakes the stream as each frame is written instead of on its next 100 µs output poll. `false` goes back to the poll alone. |
| `absolute_left_release_delay` | `10` ms | See [Keyboard, touch, pen and cursor](#keyboard-touch-pen-and-cursor). |
| `file_state`, `file_apps`, `vibeshine_file_state`, `credentials_file`, `cert`, `pkey` | `sunshine_state.json`, `apps.json`, `vibeshine_state.json`, the console sign-in file, `credentials/cacert.pem`, `credentials/cakey.pem` | Where the profile's paired devices, apps, app ids, console sign-in, certificate and private key are kept. A relative path is inside the profile folder. Leave them unset unless you share files with another installation. |

Webhooks have their own console page; see [Webhooks](webhooks.md).

## Defaults and why

<a id="defaults-in-300"></a><a id="defaults-worth-knowing"></a>

Each default below is what a fresh install uses, checked against the host code. The set was chosen for 3.0.0. The stream preset **Balanced** is exactly this set; nothing in the table needs changing for a normal setup.

| Setting — key | Default | Why |
| --- | --- | --- |
| **Capture and encoding** | | |
| Capture method — `capture` | `auto` | On a virtual display Rubylight created, each frame comes straight from Rubylight's display driver, with no capture copy. Elsewhere Windows Graphics Capture (WGC), with Desktop Duplication (DDX) when WGC is unavailable — or, on Automatic only, when an exclusive-fullscreen app freezes WGC's picture. |
| Copy and convert on a compute queue — `gpu_compute_conversion` | `true` | Copy and colour conversion run on a compute queue beside the game instead of waiting behind its graphics work ([October 4](../rust/PERFORMANCE.md#october-4-capture-copies-and-conversion-beside-a-game)). |
| Encode from GPU memory — `wgc_direct_encoder_input` | `true` | Captured frames stay on the GPU; nothing goes through system memory. |
| Encoder — `encoder` | `auto` | The graphics card's own encoder for H.264, HEVC and AV1 (AMD AMF on Radeon, NVIDIA NVENC on GeForce), and PyroWave's own encoder for PyroWave. There is no software encoder and no fallback, so a failure is reported instead of hidden. |
| Stream preset — `stream_preset` | `balanced` | Balanced is every default in this table. See [Stream presets](#stream-presets). |
| Usage — `amd_usage` | `ultralowlatency` | AMD's lowest-latency profile; the driver also turns on its internal low-latency mode, and the lowest latency for AV1. The other profiles queue frames. |
| Quality preset — `amd_quality` | `speed` | The lowest encode time. With these two defaults the encode stage of a 1080p60 AV1 stream took a median 2.26 ms, and the whole path from capture to the client's present 5.89 ms, on loopback ([October 26](../rust/PERFORMANCE.md#october-26-300-rc2-against-the-published-numbers)). |
| Long-term reference frames — `amd_ltr_frames` | `4` | A device that lost frames recovers from a reference it still has, on H.264, HEVC and AV1, and the host sends a keyframe only where that would be smaller. Over the measured gaps that sent 0.86 to 0.92 of the keyframe bytes ([October 28](../rust/PERFORMANCE.md#october-28-ltr-recovery-on-h264-and-hevc-with-header-rewrites-on-by-default)). One device can set its own value under **Devices** → device → **Encoder overrides**, such as Off for a decoder that freezes on them. |
| Maximum frame size — `amd_max_frame_size` | `auto` | Keeps every frame inside what error correction can still protect, and encodes a scene cut that comes out too large again as a keyframe. Lost scene cuts went from 16 and 15 to 0 and 0, and freezes from 15 to 0 ([October 28](../rust/PERFORMANCE.md#october-28-oversize-scene-cuts-encoded-again-as-keyframes)). |
| Encoder focus — `encoder_focus` | `off` | Favouring still areas makes scene cuts larger, so it is a choice for text-heavy desktops, not a default. See [Encoder focus](#encoder-focus). |
| HEVC / AV1 support — `hevc_mode`, `av1_mode` | `0` (Automatic) | Profiles the encoder fails at host start are never offered. |
| PyroWave — `pyrowave` | `true` | Offered only to devices that ask for it; others never see it. |
| **Frame rate and pacing** | | |
| Frame pacing — `frame_pacing` | `arrival` | Each new frame is encoded as soon as it is captured, limited to the requested stream rate. |
| Phase lock — `phase_lock` | `true` | Times captures to a Nightjar device's display refresh when the stream matches the screen refresh. Turn off globally, per device or per app to keep fixed-interval host pacing. |
| Frame Warp — `frame_warp` | `true` | A Nightjar device that turns Frame Warp on shows camera turns on its next refresh. The host does the work only for a device that asks. See [Frame Warp](frame-warp.md). |
| Use the launch frame rate — `limit_framerate` | `false` | The stream runs at the rate the stream request asks for, which is what Artemis's Warp frame pacing expects. |
| Packet pacing — `packet_pacing` | `auto` | `auto`: a device that says it is on Wi-Fi or cellular gets adaptive pacing from the first frame on H.264, HEVC and AV1 (on a real laptop over Wi-Fi this cut unrecoverable frames from 61 to 15.7, [October 25](../rust/PERFORMANCE.md#october-25-wi-fi-pacing-hint-on-a-real-laptop)); the rest keep the route policy: fast wired pacing, twice the encoder bitrate on a host Wi-Fi route, capped by a device's reported link speed. `always`: adaptive pacing for every stream, PyroWave included. `off`: route policy only. A number is a fixed rate in kbps. |
| Slow down after video loss — `keyframe_loss_pacing` | `true` | Only loss that lasts slows packet delivery; the bitrate stays. |
| Adaptive bitrate — `bitrate_adaptation` | `on` | On acts only on loss error correction cannot repair, so a healthy link never changes. On, and react to network delay (`delay`) is not the default until its A/B on our Wi-Fi devices shows lower latency without fewer frames or more drops. See [Adaptive bitrate](#adaptive-bitrate). |
| Prioritize stream traffic (DSCP) — `dscp_tagging` | `true` | Marked video and audio go first on Wi-Fi; turn it off for a router that mishandles marked packets. |
| Bandwidth test — `bandwidth_probe` | `true` | Lets a paired device time a short download before it picks a bitrate. The device decides whether to run it. |
| Virtual display refresh — `virtual_display_refresh` | `legacy` | Accepted values are `legacy` (2× stream rate, default), `enabled` (4× stream rate), `480hz` (fixed 480 Hz without 1000 Hz desktop side effects), `vrr` (fixed 1000 Hz, spacing a capped game's frames more evenly — [November 16](../rust/PERFORMANCE.md#november-16-virtual-display-refresh-and-a-capped-games-frame-spacing); an October run measured it about 1 ms slower than twice the stream rate at 60 fps), and `disabled` (match stream rate and turn off automatic frame limiting). Arbitrary Hz strings such as `120hz` are unsupported: use `disabled` to match the stream rate or `legacy` for 2×. A display that refuses its refresh uses the fastest refresh it offers below it. |
| Limit every stream — `frame_limiter_enable` | `false` | Physical monitors keep the game's own frame rate; virtual displays are limited automatically. The automatic limit switches off while the stream's display refreshes below one and a half times the limit (60 Hz under a 60 FPS limit: a game in exclusive fullscreen set its own mode, or the display could not get a faster one), where the display's refresh paces the game, and comes back when the display is fast again; the host log names both changes. |
| Limiter — `frame_limiter_provider` | `auto` | RTSS when it is installed. |
| **Displays and HDR** | | |
| Virtual display — `virtual_display_mode` | `per_client` on Windows 11 23H2 or later, `disabled` on earlier Windows | Each device gets a display at its own resolution and refresh; only Stream here too shares the display the running game is on. Earlier Windows lacks the driver interface the virtual display needs. |
| Virtual display layout — `virtual_display_layout` | `exclusive` | The other monitors turn off while you stream, so games open on the streamed display. See [Displays and RTSS](#displays-and-rtss). |
| Monitor setup — `dd_configuration_option` | `verify_only` | A physical monitor is only checked to be on, and no monitor is switched on or off. Its resolution, refresh rate and HDR still follow their settings; only `disabled` leaves those alone too. |
| Display HDR — `dd_hdr_option` | `auto` | The streamed display's HDR follows the stream. |
| Rotate the display — `dd_rotation_option` | `disabled` | The display keeps its orientation unless you ask it to follow the device. |
| HDR dynamic metadata — `hdr_dynamic_metadata` | `true` | HDR10+ and HDR Vivid let a capable display tone-map scene by scene; others ignore it. |
| HLG — `hdr_hlg` | `true` | Offered only to devices that ask for it. |
| Dolby Vision — `hdr_dolby_vision` | `true` | Offered only to devices that ask for it; others get the HDR10 or HLG stream underneath. |
| Windows HDR Calibration on virtual displays — `virtual_display_hdr_calibration` | `false` | That profile describes your monitor, not the device you stream to. |
| **Sound and input** | | |
| Stream audio — `stream_audio` | `true` | The host's sound goes to the device. |
| Audio to stream — `audio_capture_mode` | `system` | The selected playback device. [Game only](#game-only-audio) is a choice. |
| PCM and Dolby Digital audio — `audio_passthrough` | `true` | Offered only to devices that ask for it, for TVs and receivers that decode it themselves. |
| 7.1.4 surround — `audio_surround_714` | `true` | Offered only to devices that ask for it. |
| Use the device microphone — `stream_mic` | `true` | A device sends its microphone only when you turn it on there. |
| Controllers — `controller` | `true` | Devices can use game controllers on the host. |
| Haptics from game audio — `audio_haptics` | `false` | A matter of taste, so you turn it on. |
| Keyboard follows text fields — `keyboard_follows_focus` | `true` | The device's keyboard opens when a text field on the PC gets the focus. |
| Keyboard layout — `keyboard_layout` | `client` | Keys map with the layout the device reports. |
| Touch — `touch_mode` | `client` | Touches arrive as the device sends them. |
| Device-drawn cursor — `client_cursor` | `true` | A device that can draw the cursor itself moves it without waiting for video. |
| **Network, pairing and access** | | |
| Allow pairing — `enable_pairing` | `true` | New devices can pair. Turn it off once yours are paired. |
| Pair with a QR code — `qr_pairing` | `true` | Always on. Nightjar scans the code on Home or Devices instead of typing a PIN. |
| Local network encryption — `lan_encryption_mode` | `0` (Off) | Encryption costs performance on slower devices; the local network is yours. |
| Internet encryption — `wan_encryption_mode` | `1` (When the device supports it) | Streams leaving your network are encrypted whenever the device can; a device that cannot encrypt still streams, with a warning in the console. Tailscale counts as your network, and Tailscale encrypts it. |
| Client roaming — `client_roaming` | `true` | A phone moving from Wi-Fi to mobile data keeps its stream. See [Roaming](#roaming). |
| Console access — `origin_web_ui_allowed` | `lan` | The console and its API answer only on your local network. |
| **Permissions and sharing** | | |
| USB forwarding — `usb_forwarding` | `false` | A USB device on the PC is a real device; you choose to allow it, and each device needs its own permission. See [Clipboard, files and USB](#clipboard-files-and-usb). |
| File transfer — `file_transfer` | `false` | Off until you turn it on; each device also needs its own permission. |
| Shared folders — `shared_folders` | none | Nothing is shared until you add a folder and give it to a device. |
| Copy images — `clipboard_image` | `true` | Devices you allow to use the clipboard get images as well as text. |
| Host control, Sleep PC, USB devices, files and clipboard, per device | off | Granted per device under **Devices**; pairing never grants them. |
| Approve new devices, per device | first device with a certificate paired on, unless paired as **Watch only** | Pairs other devices from this one and nothing else. A browser can't use it, so one paired earlier doesn't count. Later devices get it only under **Devices**; an upgrade changes no device. |
| Can join co-op games, per device — `coop_join` | follows **Launch apps** | Joining a co-op game launches it, so a device that may launch apps may join until you take it away. |
| WebRTC server — `webrtc_server` | `false` | Only TVs and browsers that speak the Moonlight WebRTC protocol need it. |
| **Games, power and updates** | | |
| Close the app when the last device disconnects — `terminate_on_pause` | `false` | The game keeps running so you can reconnect. |
| Steam library — `steam_enabled` | `true` | Steam games appear with their covers. Every other launcher you install adds its games the same way. |
| Co-op players — `nucleus_coop_players` | `4` | The game's handler and the free controller slots can allow fewer. |
| When another device joins the running game — `guest_join` | `off` | Your own devices join or resume the running game as before; choose Ask the player to let guests in yourself. |
| What a guest may do — `guest_permission` | `controller` | A guest plays with its own controller; the keyboard and mouse stay yours until you hand them over. |
| Sleep after idle — `sleep_after_idle_minutes` | `0` (off) | The PC sleeps only when you ask it to. |
| Lock Windows when the last device leaves — `lock_on_last_disconnect` | `false` | Locking changes what you find at the PC after a stream, so it waits for you to ask. |
| Updates — `updates` | `tell_me` | The host checks for a new release and tells you; you install it when you choose. |
| Check how often — `update_check_interval` | `86400` seconds | Once a day. |
| Daily check time — `update_check_time` | empty | The interval decides when the host checks, not a time of day. |
| Include pre-releases — `notify_pre_releases` | `false` | Release candidates are offered only when you ask for them. |

These are defaults for **unset** keys, not a list of values you must copy into a configuration file.

Under **All settings → Advanced → Debug switches** are the capture options that matter only when a capture or encoder problem needs isolating: `wgc_direct_encoder_input`, `gpu_compute_conversion` and `idd_push_fence_ring`, and the capture timing diagnostics `capture_poll_interval_us`, `capture_predictive_poll`, `wgc_slot_aligned_publish` and the send batch size `video_max_batch_size_kb`. **Use the launch frame rate** (`limit_framerate`, under **All settings → Picture › Frame pacing**) and **Follow client size and frame rate changes** (`stream_reconfigure`, in Debug switches) matter only to Artemis's Warp frame pacing and to Rubylight clients. `minimum_fps_target` is **Still-picture resend rate**: how often an unchanged picture is sent again, not a floor on a game's frame rate.

**Adaptive bitrate** (`bitrate_adaptation`) holds both bitrate controllers: **On** lowers the bitrate on loss error correction cannot repair, **On, and react to network delay** also from rising delay (the lower bitrate wins), and a device that sets its own bitrate takes over from both. A fixed **Packet pacing** rate (`packet_pacing`) turns off adaptive pacing and **Slow down after video loss**, and adaptive pacing (**Always**, or **Automatic** on a Wi-Fi device) turns off **Slow down after video loss**. The earlier **Adapt bitrate on this PC** (`host_adaptive_bitrate`) is retired: a saved value is dropped when the host loads it, and a script or client that still sends it is accepted and ignored.

## Stream presets

`stream_preset` names a set of defaults for the stream presets' AMD encoder settings and their NVIDIA NVENC counterparts: Lowest latency (`lowest_latency`), Balanced (`balanced`, the default) and Reference quality (`reference`). A preset only fills the covered settings that nobody set. A value in the settings file, in a device's overrides or in an app's overrides always wins, so you can pick a preset and still change one setting by hand. The preset's values are not written to the file; changing or clearing the preset changes the ones you did not set. Saving a covered setting in the console stores it, even if it equals the preset's value, so it stays when you pick another preset.

| Setting | Lowest latency | Balanced | Reference quality |
| --- | --- | --- | --- |
| `amd_max_frame_size` | `1` (one frame's share of the bitrate) | `auto` | `0` (driver default, no limit) |
| `amd_quality` | `speed` | `speed` | `speed` |
| `amd_preanalysis` | `false` | `false` | `false` |
| `nvenc_vbv_increase` | `0` (a one-frame VBV) | `0` | `400` (a five-frame VBV, the loosest) |
| `nvenc_preset` | `1` | `1` | `1` |
| `nvenc_temporal_aq` | `false` | `false` | `false` |
| `nvenc_split_encode` | `enabled` (forced) | `auto` | `auto` |

On NVIDIA each NVENC setting stands in for the AMD one above it: NVENC holds every frame, keyframes included, to its VBV and always has one, so Reference quality loosens it as far as NVENC allows instead of removing it. NVENC's split-frame mode has no AMD counterpart in these presets: AMF decides split through `amd_split_frame`. The measurements below were made with AMF; the NVENC values have not been measured on NVIDIA hardware.

- **Lowest latency** limits every frame, recovery keyframes included, to one frame's share of the bitrate, and on NVIDIA it asks NVENC to split HEVC and AV1 frames across its engines where supported: encoding is faster, and some picture quality is lost. In [the October 7, 2026 recovery run](../rust/PERFORMANCE.md#october-7-2026-amf-rate-control-and-recovery-keyframes) a one-frame cap cut the largest 4K40 HEVC recovery frame by 66% with the same steady frame sizes and encode time. It names the cheapest quality preset and pre-analysis off as well, which are the defaults, so it changes nothing there. A value you set for either still applies and adds its measured cost (1.0 ms for HEVC and 12 ms for AV1 per 4K60 frame for the quality preset; 25 ms against 5-6 ms for pre-analysis).
- **Reference quality** removes the size limit on recovery keyframes (`amd_max_frame_size=0`, the driver default). No picture quality gain from that has been measured, so the preset claims none. What was measured is the cap itself: in the same recovery run a one-frame cap cut the largest 4K40 HEVC recovery frame by 66% and the encoded payload from 64 to 51 Mbps in the 63 Mbps run. Without the cap, recovery keyframes are larger on the wire, so use it on a fast, steady link. That run measured HEVC; H.264 with a one-frame cap was not measured separately (H.264 and AV1 were only checked at a two-frame cap, for compatibility). Pre-analysis, the quality presets and the quality rate-control modes stay off: the measurements show no consistent picture gain for their encode time. Packed 4:4:4 is not part of any preset: on a Radeon 780M (8-bit HEVC) it improved still text and UI above about 5 Mbit/s of actual bitrate, but scrolling at 5 Mbit/s was 0.8 dB worse and the first frame was worse below 20 Mbit/s; it added 1.2 to 2.1 ms of encode time and 0.7 to 1.2 ms of hardware decode, and was worse at 2 Mbit/s, so it stays the separate **Full chroma** choice ([measurements](../rust/PERFORMANCE.md#october-23-420-against-packed-444-on-text-and-ui-and-afmf-capture-b3-b7-measured-on-the-780m)). On an RX 7900 XT with six text and UI scenes the picture gain held (3 to 17 dB on still text from a 5 Mbit/s target), and so did the encode cost: 1.2 ms more at 1080p and 2.0 ms at 1440p ([measurements](../rust/PERFORMANCE.md#november-1-packed-444-as-the-reference-default-rx-7900-xt)).
- **Why no preset sets `amd_rc`.** Setting it makes the encoder require that mode and fail loudly if it is unavailable. Constant bitrate is not a quality setting either: in the [AMF quality sweep](../rust/PERFORMANCE_WORK.md#amf-settings-per-codec-quality-at-a-given-bitrate) it scored slightly higher on the first clip only because it spends more of the budget, the 99th-percentile frame grew by 30-67%, and the 48 HDR encodes found no reason to change the rate control. Rate control stays at the default in every preset.

The console shows the selector as **Stream preset** under **Settings → Picture** and in the **Preset** group of **All settings → Picture**, and, below it, which covered settings have a value of their own ("Custom"), including one equal to the preset's. The Settings page adds one sentence about the chosen preset and marks Balanced as recommended. Settings the preset covers show its values as their defaults, and Reset returns to them. A name the host does not know still loads, and the host uses Balanced; the console shows the stored name with an error instead of showing Balanced.

A device or an app can name its own preset with `stream_preset` in its overrides (`config_overrides` for a device, `config-overrides` for an app). The most specific name wins (an app's settings for the device, then app, then device, then host; see [one game on one device](#one-game-on-one-device)), and it fills only the three settings that no layer set: an explicit value of the host, the device or the app is never replaced by a preset. The host refuses to save a device or app preset name it does not know, or one that is not text. The device editor has a **Stream preset** control for the device's own name; the app editor sets it through the app's overrides, and for one device in its **Per device** panel.

## Capture and video

### Graphics card and capture method

**Graphics card** (`adapter_name`) lists all hardware GPUs reported by Windows DXGI, including GPUs with no attached monitor on hybrid systems. **Automatic** uses the GPU that owns the captured display. A GPU appearing in the list does not confirm encoder or codec support; that still depends on its hardware and driver. With a GPU selected, virtual displays are created to render on that GPU. WGC can capture a display that another GPU renders; Desktop Duplication cannot, so when it is the capture path in use and the display renders elsewhere (a physical monitor on the integrated GPU, or a driver that ignored the request), the stream captures and encodes on the display's GPU and the stream card says so.

**Keep Capture method on Automatic and compute conversion enabled** for normal use. On Radeon and NVIDIA graphics cards whose driver supports it, the compute path lets capture and colour conversion run alongside graphics work. Unsupported textures can fall back to the graphics path. The internal `wgc_compute_copy` switch also defaults to `true`; it is primarily useful for controlled troubleshooting.

**Frames from Rubylight's display driver.** On a virtual display Rubylight created, Automatic captures from the driver itself: it copies each frame Windows composes into textures it shares with the host, so neither WGC nor Desktop Duplication runs, and the compute conversion reads those textures in place (`idd_push_zero_copy`, default `true`). To select it explicitly, set **All settings → Picture → Capture method** to **Direct driver push** (`capture = idd-push`). It applies to Rubylight's own virtual displays and falls back to WGC when unavailable, including on a physical monitor. Choosing WGC or Desktop Duplication explicitly requests those methods. The stream captures with WGC instead, and the stream card says why, when the driver is not installed, when another stream with different capture settings already captures that display, or when the display's frame push failed twice before delivering a picture. A display that failed is tried again once it is recreated or renders on another GPU. Save and end all streams using the display before starting a new session to compare capture methods; simultaneous streams may share an already-open capture.

**GPU fence transport** (`idd_push_fence_ring`, default `true`) is the transport for direct driver push with compute conversion and in-place capture enabled. It uses D3D12-owned shared textures and GPU fences while the display driver continues using D3D11. Set it to `false` to use the keyed-mutex ring instead. It requires a compatible Rubylight display driver; missing support, failed setup or failed synchronization uses the keyed-mutex ring and shows a warning. A rejected fence transport stays rejected through capture restarts on that display. Recreate the virtual display or restart the host to retry. Save and end all streams using the display before changing it. WGC and Desktop Duplication remain available. This option does not require the new native D3D12 IddCx swap-chain API.

**Downscaling uses an antialias filter automatically.** Supported GPU conversion paths average each output pixel's covered source pixels for reductions up to 8× per axis. This helps when the desktop and stream sizes differ, including fractional reductions. Native resolution, enlargement and aligned 2× reduction keep the existing filter. Larger reductions retain the previous filter to bound GPU work. Existing HDR transfer handling, cursor composition and aspect-ratio handling remain in the same conversion pass.

**AMD Direct Capture** (`capture = amd`) reads the picture the Radeon driver presents on a display connected to a Radeon graphics card, through AMF's display capture. It waits for each present instead of sampling the screen, up to the display's refresh rate (at most 200 frames per second, AMF's limit). Frame generation's extra frames, such as AMD Fluid Motion Frames, are not streamed: they reach no capture method, this one included. It needs a Radeon driver with AMF 1.4.30 or newer and captures the desktop pointer into the picture. On another GPU, an older driver or any setup failure, capture falls back to Windows Graphics Capture and the console shows a `capture_backend` warning. Automatic never selects it; choose it under **All settings → Picture → Capture method**. The log says `AMD Direct Capture started` with the display and rate, and `AMD Direct Capture stopped` with the presents seen and missed.

The installed service runs WGC through a helper in the signed-in user's session. WGC can fall back to DDX when unavailable. Selecting a particular capture method is useful when investigating a problem; check **Logs** to see which path actually opened.

**A frozen picture on an exclusive-fullscreen app.** Windows Graphics Capture reads what Windows composes for the screen. An app in exclusive fullscreen, as some games and emulators are, presents past that composition: the picture stops while the app keeps running, and nothing reports an error. On **Automatic**, when a streamed display has sent no picture for 2 seconds while another program's window in front covers the whole display and Windows reports an exclusive-fullscreen app, the stream captures that display with Desktop Duplication instead, which reads what the display shows, and the stream card says so. Desktop Duplication costs what it costs elsewhere: timing and HDR can differ, and a turned monitor or a display another GPU renders is not duplicated (that stream stays on Windows Graphics Capture and the card says why). The rest of that session stays on Desktop Duplication, and the next stream starts on **Automatic** again. A named method is never changed, so choosing **Windows Graphics Capture** compares the two across reconnects and choosing **Desktop Duplication** starts there. A static desktop, a paused borderless game and a windowed app are not moved.
**Constant-rate capture** (`capture = wgcc`) captures with Windows Graphics Capture, and publishes a picture every stream frame: when the game has no new picture ready for one, the last picture is sent again, stamped when it is sent. A 90 fps game on a 180 fps stream then keeps a full 180 frames a second instead of the encoder repeating a still picture between the game's frames, and a new game frame is never held back for its slot. Every repeat is encoded like any other frame, so the stream spends its bitrate between the game's frames too, and the still-picture resend rate no longer decides those frames; leave it off on a mostly still picture. Use it when a game is capped below the stream's frame rate. It applies to the launched app's window as well, which Windows Graphics Capture always streams and which never falls back to Desktop Duplication; on a display, Desktop Duplication takes over when Windows Graphics Capture is unavailable and keeps the same rate. Automatic and Windows Graphics Capture stay variable-rate. The setting is off by default: choose it under **All settings → Picture → Capture method**, or set `capture = wgcc`; a configuration that already says `capture = wgcc` (an imported Vibepollo name) now selects this mode, and `capture = wgc` stays variable-rate.

### The app's window in place of a display

**What to stream** (`capture_window`, default `display`) set to `window` streams only the launched app's window. Set it for one app on the app's **Display** panel in **Games**, for one app on one device in its **Per device** panel, or for every app under **All settings → Picture → Capture**. A device can also set it in its own `config_overrides`.

- **Which window.** The largest shown window of the programs the app started, and of everything those started (the same process tree game-only audio follows). Dialogs, tool windows and windows smaller than 64 × 64 pixels are skipped, and the window being streamed stays while it qualifies. **Window's program** (`capture_window_exe`, such as `game.exe`, in any case, with or without `.exe`) takes only that program's windows, and also finds it when a launcher handed the game to a process it did not start; a copy the app started wins over one started at the PC. **Window title contains** (`capture_window_title`) takes only windows whose title contains the text, in any case. Both are empty by default.
- **Window's frame** (`capture_window_frame`, default `full`) chooses what the capture keeps: `full` is the whole window as Windows Graphics Capture takes it, title bar and borders included; `client` crops them, so only the game's content is streamed, and a game that draws its own title bar keeps it. Set it the same way as **What to stream**: for one app, for one app on one device, or for every app. Leave it on `full` unless the game runs windowed and you want only its content.
- **Capture.** Windows Graphics Capture captures the window, on the graphics card and in the colour space (SDR or HDR) of the display that shows most of it. A capture method set to Desktop Duplication or direct driver push captures whole displays only, so such a stream uses WGC and the stream card says so; Automatic needs no change. The mouse pointer is drawn into the picture while it is over the window. Windows 10 version 1903 or later is needed.
- **Picture.** The window keeps its shape: the GPU conversion scales it to the stream's size, with black bars where the shapes differ. Resizing, a DPI change, switching between windowed, borderless and fullscreen, and moving the window to another monitor (and with it to that monitor's HDR or SDR) reopen the capture at the window's new size or on its new display, which takes a moment.
- **Input.** Absolute mouse, touch and pen input map onto the window: a point on the stream, black bars excluded, is the same point of the part of the window the stream shows (its visible frame, or its content with `capture_window_frame = client`) on the PC's desktop, wherever the window is; a point on a bar lands on the window's edge. The window's position is read again every 100 ms. Relative mouse, keyboard and controllers work as on a display.
- **When there is no window.** Until the window appears, while it is minimised, and for 5 seconds after it closed (a splash screen giving way to the game), the stream shows the stream's display and the device shows why. **When the window closes** (`capture_window_closed`) then either keeps showing the display (`display`, the default) or ends the stream with the reason (`end`). A window that comes back is streamed again. When the streamed window's process exits, though, the stream ends whatever `capture_window_closed` says.
- **Following the focus.** `capture_window = window_focus` (**The app's window, the display while it's in the background**) streams the app's window while it is in front, and the stream's display while another program, the desktop or the Alt+Tab switcher is: a windowed game that lets the pointer reach the desktop, or Alt+Tab, shows the display and the program you switch to, and the game in front again shows its window, all without restarting the stream. Another window must stay in front for a second before the stream switches, so a launcher or store client that takes the focus for a moment at launch never moves it; the game coming back to the front switches at once. A game that opened behind its store client is streamed as with `window` until it first comes to the front (Rubylight brings it forward itself for the first minute). The app's other windows follow the focus too: one that stays in front for a second takes the stream over. Only the app's own windows are ever streamed: anything else in front, a dialog of the game, a program running as administrator or the Windows sign-in and UAC screens, shows the stream's display, also when the game's window is on another monitor. While the game is minimised the stream shows the display without a warning, since that is what this value asks for. The switch is the one a minimised window makes: the stream keeps its size and the picture keeps the window's or the display's shape, with black bars where they differ.
- **Apps without a program of their own.** The desktop and detached commands start nothing the host can follow: name the program, or the stream shows the display and says so. Steam and Playnite games use the game the host tracks.
- **Co-op players** stream their own game window already and ignore these settings.

### Codecs, full chroma and HDR

H.264, HEVC and AV1 depend on the encoder and client. For `hevc_mode` and `av1_mode`, the choices are `0` Automatic, `1` Off, `2` SDR only and `3` SDR and HDR. Restart after changing advertised codec support. AMD's encoder makes 4:2:0 only, so stock Moonlight gets 4:4:4 from an AMD host through PyroWave alone. On an NVIDIA GPU the host also streams native 4:4:4 in H.264 (8-bit) and HEVC (8-bit and 10-bit) to a device with its YUV 4:4:4 option on, where the GPU's encoder reports 4:4:4 support. The startup check encodes each mode and advertises the ones that work, and the console's host readiness lists them; there is no host setting. AV1 4:4:4 is not available on NVIDIA. A device that asks for a 4:4:4 mode the host did not advertise gets an error naming the reason, never a 4:2:0 stream instead. For full chroma over HEVC or AV1, keep **Full chroma** (`packed_444`, on by default; it only offers the modes, and a stream uses one only when its client asks) on under **All settings → Advanced → Debug switches**, and set Nightjar's **Sharper colored text** to **Automatic**. The host then packs each 4:4:4 frame into an ordinary 4:2:0 picture and Nightjar puts it back together; stock Moonlight never sees the packed layout.

For **native HDR**, enable HDR in the client and use an HDR-capable display and encoder path. Leave **Display HDR** on Automatic so Rubylight can set the source display appropriately. **10-bit SDR instead of HDR** (`prefer_sdr_10bit`, default `false`) deliberately keeps the stream in SDR; leave it off when you want HDR. A client can also ask for 10-bit SDR itself: when it negotiates a 10-bit format (`dynamicRangeMode=1`) and sends `hdrMode=0` (on /launch or /resume), Rubylight streams 10-bit SDR and leaves the display in SDR, whatever this option says. Without `hdrMode`, or with `hdrMode=1`, a 10-bit format stays HDR unless `prefer_sdr_10bit` is on. The stream's HDR10 metadata carries the content's light levels (`MaxCLL` and `MaxFALL`); Windows reports only the display's peak and full-frame brightness, so those stand in when the content reports none, instead of zeros that some HDR TVs treat as unknown brightness and wash out.

**HDR dynamic metadata** (`hdr_dynamic_metadata`, default `true`) adds per-frame brightness statistics to HDR streams: HDR10+ (SMPTE ST 2094-40) in HEVC and AV1, and on HEVC also HDR Vivid (CUVA 005.1). Displays that tone-map with HDR10+ can then follow each scene; clients without it ignore the metadata. HDR10+ is written as profile A, without a target display, and the first frames, before any measurement, carry values from the stream's static HDR10 levels. They are measured on the GPU from the captured picture while the frame encodes, behind the compute conversion (`gpu_compute_conversion`) and the D3D11 conversion alike; PyroWave carries none. Packed 4:4:4 streams carry static HDR10 only, from the control channel: the device unpacks the picture in its own shader, so no decoder would read the statistics, and the host logs that and runs no statistics pass. If the statistics pass does not start or fails during a stream, the stream goes on with static HDR10 only and the web UI says why. Static HDR10 metadata is the same either way. One switch covers both formats: turn it off if a display handles brightness worse with it. A device can turn it off for one stream (Nightjar's **HDR format** set to **HDR10 only**, the `rlHdrDynamic=0` launch parameter, offered as `HdrDynamicControl`); it never turns it on over this setting, and a Dolby Vision stream still measures its frames for the RPUs.

**Keep HDR highlights in SDR streams** (`hdr_sdr_tone_map`, default `false`) converts an HDR desktop for an SDR stream with ITU-R BT.2446-1 Method B, in the stream's BT.601, BT.709 or BT.2020 colors: highlights above SDR white are compressed instead of cut off, neutral light of 1000 nits and above is white, 203 nits is about 86 % signal, and colors outside the stream's gamut lose chroma at the same hue. SDR white (SDR windows, the desktop and the mouse pointer) therefore streams below full white: about 86% signal at 203 nits, and lower at a low Windows SDR content brightness (about 65% at the slider's minimum, 80 nits). The couch menu stays at full white. Windows' SDR content brightness no longer changes how a given light is coded; it still decides how bright Windows draws SDR windows and the pointer inside the HDR desktop. It costs GPU time on every frame of such a stream: on an RX 7900 XT about 0.05 ms per 4K frame of grey content and about 0.5 ms of saturated content with the compute conversion (`gpu_compute_conversion`), about 0.9 ms without it ([numbers](../rust/PERFORMANCE.md#november-26-hdr-desktop-to-sdr-stream-bt2446-method-b-conversion-cost)), more on smaller GPUs, so it is off by default. Off, SDR white streams at full white and highlights above it are clipped. HDR streams, SDR displays and SDR captures are unaffected, and a change applies from the next stream.

**HLG** (`hdr_hlg`, default `true`) offers HLG (ARIB STD-B67) on HEVC, AV1 and PyroWave HDR streams to devices that ask for it (`HdrFormats` in serverinfo, `x-rl-video.hdrFormats` in DESCRIBE, only while an HEVC, AV1 or PyroWave Main10 encoder is there; PyroWave adds the offer flag 128, since older hosts refuse HLG on PyroWave). The host then encodes the captured picture with the BT.2100 HLG curve, graded for a fixed 1000-nit display, and signals transfer 18 in the bitstream; the device's screen tone-maps from there, and light above 1000 nits keeps the little headroom the signal has before it clips. Devices that do not ask, stock Moonlight among them, get HDR10 as before. HEVC HLG streams carry HDR Vivid statistics while **HDR dynamic metadata** is on, capped at 1000 nits like the picture; HDR10+ describes HDR10 streams only, and AV1 has no HDR Vivid. Packed 4:4:4 streams stay HDR10, and the host logs why.

**Dolby Vision** (`hdr_dolby_vision`, default `true`) offers Dolby Vision profile 8.1 on HEVC HDR streams and profile 10.1 on AV1 HDR streams to devices that ask for it (`HdrFormats` in serverinfo, `x-rl-video.hdrFormats` in DESCRIBE, only while an HEVC or AV1 Main10 encoder is there), and profile 8.4 on HEVC while **HLG** is on. Each frame then carries a Dolby Vision RPU built from the same per-frame statistics as HDR10+, over the stream's HDR10 base layer (HLG for 8.4): on HEVC in a NAL unit at the end of the frame, on AV1 in a metadata OBU before it. Devices without Dolby Vision and stock Moonlight see the HDR10 or HLG stream underneath. Until the first sample, or if the statistics stop, the RPUs carry the stream's static light levels and the web UI says so. Packed 4:4:4 streams carry static HDR10 instead: the device unpacks the packed picture itself, so a Dolby Vision decoder would tone-map the packed layout; the host logs this and the web UI shows the reason.

### PyroWave

**PyroWave needs a compatible client** and much more bandwidth than conventional codecs. Desktop and game test scenes on AMD give two warning levels. The floor is the rate below which those test scenes lost detail; the recommendation is where they kept it. Passing the floor alone does not mean a clean picture; below it, text and textures may lose detail.

| Stream | Test-scene detail floor | Recommended |
| --- | ---: | ---: |
| 720p60 | 139 Mbps | 277 Mbps |
| 1080p60 | 187 Mbps | 399 Mbps |
| 4K60 | 747 Mbps | 1593 Mbps |

These values are rounded up to whole Mbps. Below 1080p the floor/recommendation are 2.5/5 bits per pixel per frame; at 1080p and above they are 1.5/3.2. The smaller desktop's one-pixel text needed more bits per pixel. Rates scale with pixel count and frame rate within each band: halve them at 30 fps, double them at 120 fps. Other sizes are estimates; actual quality depends on text size, textures and the picture. The console stream card uses red below the floor and amber below the recommendation, and the log distinguishes both. The [October 12, 2026 Rubylight 2.2.9 validation](../rust/PERFORMANCE.md#pyrowave-decoded-pictures-and-quality-budgets) rechecked these budgets on synthetic desktop and game pictures; it measures decoded quality, not sustained network throughput. [Original October 7 method and criteria](../rust/PERFORMANCE.md#october-7-pyrowave-bitrate-from-representative-pictures).

**A PyroWave stream below its floor is warned about, not stopped.** The floor is the rate below which the project's test scenes lost detail; it is not a guarantee for every picture. Under it, the stream still starts at the rate the client asked for, and the console's stream card, the host log and Nightjar's stream notice say that text and textures may lose detail. The resolution and frame rate a client asks for change the floor, so 1080p60 needs 187 Mbps while 4K120 needs 1493 Mbps. Raise the client bitrate with network headroom, lower the resolution or frame rate, or use HEVC or AV1. Link-rate adaptation cuts such a no-room stream to half its bitrate at most instead of holding it in a queue (see [Lower bitrate when the link cannot carry it](#lower-bitrate-when-the-link-cannot-carry-it)).

The PyroWave bitrate you set in the client is the stream's total on the wire, as in Vibeshine. The host keeps audio with its parity and 500 kbps for control. With record framing (Nonary's Moonlight, Nightjar, Aurora), each picture then gets what fits after packet overhead and one block of critical FEC, so a rate the client calibrated is never exceeded. The picture therefore gets about 15–20% less than the number you set; set the bitrate to what your network carries, not to the picture rate you want. The 4K60 recommendation needs more than gigabit Ethernet. Client and host limits still apply: stream setup allows up to 2 Gbps, while the client's runtime `/bitrate` endpoint caps changes at 500 Mbps. If the client or network cannot carry the recommended rate, use HEVC or AV1. Enabling PyroWave does not force ordinary Moonlight clients to use it.

### Size and frame rate changes, and VRR

**A Rubylight client can change the stream's resolution and frame rate without reconnecting**, for example when a foldable phone opens its inner screen. The encoder restarts at the new size with a keyframe and pacing follows the new rate; the PC's display keeps its mode and the picture is scaled to fit. `stream_reconfigure` (default `true`) turns this off for the host, a device or an app; clients that never ask are unaffected. [Control messages](control-messages.md) describes the request.

**Maximum stream resolution** (`max_stream_resolution`, `native` by default) caps the picture every stream is encoded at, whatever size a device asks for. It fits the picture inside the cap, keeping its shape, with black bars where the shapes differ, while the PC's display still runs at the size the device asked for: games and text are still rendered at that size, and only the coded picture is smaller. The cost is sharpness: the device scales the smaller picture up, so fine detail softens; each coded pixel does get more of the bitrate. It applies to Moonlight and browser streams, and a saved value applies from the next connection. The console's stream card, its warning and the host log name the coded and display sizes; a Nightjar overlay keeps showing the size it negotiated until its stream changes size. A Nightjar device that changes its size mid-stream (a fold, a resized window) can keep the smaller coded size as its next request, and the PC's display then starts at that size until the resolution is chosen again; keeping its display size through that needs a client change, and a fixed resolution in the device's display settings keeps the display at that size whatever the device asks. A value outside `native` or 320x200 to 7680x4320 stops a save with the reason. Leave it at `native` unless your network needs a smaller picture; it is not a per-device setting.

**VRR is client-negotiated.** A VRR request can use a 1000 Hz virtual display when automatic virtual refresh is enabled. That is the host's virtual display rate, not a claim that your TV or monitor refreshes at 1000 Hz. Client and display support still matter.

### Packet pacing

**Packet pacing limits video bursts.** The default remains the existing route-based policy: with `packet_pacing` set to `auto` or `off`, H.264, HEVC and AV1 use up to 800 Mbps on wired or unknown routes. Confirmed host Wi-Fi uses twice the encoder bitrate, with at least 25% headroom above packetized demand. A known physical Ethernet link limits pacing to 80% of its reported speed. Hyper-V vSwitches use their physical adapter when Windows exposes an unambiguous binding. The host's link speed does not establish the capacity of the client or the rest of the path.

**Repeated video loss slows packet delivery** (`keyframe_loss_pacing = true`). The guard activates when the client reports a keyframe it could not repair, asks again for the keyframe it was just sent, or reports three distinct unrecoverable frames within two seconds. A client that announces FEC status (`x-ml-general.featureFlags` 0x01: Moonlight, Artemis, Nightjar) reports every frame it lost, so its repeated keyframe request is its decoder asking again, not loss: it is logged as "video loss evidence not counted" and does not activate the guard. Frames the host could not send whole because the network send buffer was full are loss too: three of them within two seconds, or one keyframe, activate it, named "lost on send" in the log, and the client's report of the same frame is not counted a second time. When only the host saw that loss (the host's network adapter stalled, the client reported nothing), the slower pace lifts after 10 clean seconds and 120 frames like a lost first keyframe; more of it while the pace is slow restarts the 10 seconds. In a stream that already slowed down once (an earlier lift, or a route remembered from a previous session) it holds for the rest of the stream at once. Loss only the host saw is never saved, and a repeated request for a keyframe the host's socket refused is the host's loss too. Reports for several blocks of the same frame count once. Nothing the host did itself counts: a keyframe the host sent on its own (Alt+Tab, a bitrate change, a restarted capture or encoder) is not a keyframe the client "asked again" for, even if the client asked just before it, and requests and ordinary-frame reports within one second after it are set aside. The same goes for the first half second after the stream's first keyframe (a client that has not shown a picture yet asks again within about 100 ms). Keyframes sent to recover from loss open no such window. The log says what set it off (the frame numbers) and what was set aside. Stale ordinary-frame reports, isolated losses and fully repaired frames do not trigger it. The stream is then paced like a confirmed Wi-Fi route for the rest of the session: twice the encoder bitrate, at least 1.25 times wire demand, within the route ceiling. The encoder bitrate does not change. With the default sender thread enabled, loss feedback received before sender selection moves the next output to that thread, avoiding a slow inline send on capture.

Sustained loss the client reported is saved with the paired device's authenticated identity, its IP address, the host network interface the route leaves by, and the client's own link speed when it reports one (Nightjar does on wired links), at stream end. Loss that was only the stream's first keyframe, with nothing else seen, holds the slower pace for that stream until it has been clean for 10 seconds, and is not saved; a second latch in the same stream, or more loss the client reports while it holds, is sustained (loss only the host saw while it holds restarts the 10 seconds). The next eligible session at that address starts at the slower pace, including its first recovery frame; the one after tries the ordinary route pace again. A different host interface (another network adapter; the adapter is told apart, not the network it is joined to) or a different client link starts without history, and records saved by earlier releases are ignored. A completed probe with at least five seconds and 120 sent frames and no new loss clears that route's history. Entries expire 24 hours after observed loss; simply reusing remembered pacing does not extend that lifetime. **Devices → Reset network history** clears the device's stored routes for subsequent streams, without changing a running stream. A different address starts independently. A client that reports its wired link (`x-ss-video[0].pyrowaveLinkMbps`) caps conventional-codec pacing at 4/5 of the slower of the two network ports from the first packet: a 1 GbE client stays at 800 Mbps, a 100 Mbps client gets 80. A hint below the encoder bitrate does not pace the stream under it: the pace is then 1.1 times the bitrate, and the host log carries one warning naming both values. Only the stream's first keyframe, and a keyframe the client asks for within a second of it, count as the start; a keyframe lost later, such as one from an encoder rebuild, is not provisional. The 10 clean seconds are counted from the last loss. Manual pacing, either adaptive controller, disabled loss pacing, and PyroWave do not use this memory.

Every frame gets the configured `fec_percentage` (default 20%), for every codec, PyroWave included. The earlier **Adapt error correction** (`adaptive_fec`) is retired: it saved traffic but gave the picture no bitrate, so a saved value is dropped when the host loads it. A device that wants error correction to follow its loss asks for Automatic.

The original keyframe guard was measured through a 100 Mbps loopback bottleneck with a 16 or 64 KiB queue: 1440p60 AV1 and HEVC streams at 40 and 60 Mbps went from no frame received whole in 20 seconds to all but the first few. Those historical measurements do not measure the newer repeated-frame trigger or remembered routes. [Measurements](../rust/PERFORMANCE.md#october-14-keyframe-loss-on-a-slow-port).

**`packet_pacing = always`** gives every stream the adaptive controller, PyroWave included; it is for connections with burst-related loss when a fixed rate is inconvenient. It starts each conventional stream at twice the encoder bitrate or 1.25 times wire demand, whichever is higher, within the route ceiling. A suitable fixed limit is simpler when the constrained path is known.

**Wi-Fi clients get it automatically** (`packet_pacing = auto`, the default). The host sees only its own link, so a wired host cannot tell that the client sits behind an access point. A client that reports a Wi-Fi or cellular route to the host with the optional SDP attribute `x-rl-video[0].clientWireless:1` (Nightjar does; absent or `0` means unknown and changes nothing) gets the adaptive controller below on H.264, HEVC and AV1, even though Always is not set. The controller starts at twice the encoder bitrate (at least 1.25 times wire demand), so the first keyframe is not sent as a line-rate burst. It then probes up in steps of at most 12.5% while the link stays clean, up to the host route's ceiling, and backs off on loss, exactly as for `always`. Keyframe-loss slowdown and its remembered routes are off for such a stream, because the controller owns pacing, and the encoder's keyframe size cap follows the controller's rate as it does for `always`. Where the controller does not own an H.264, HEVC or AV1 stream (`packet_pacing = off` or host adaptive bitrate), the hint instead applies the Wi-Fi route policy from the first frame (twice the encoder bitrate, at least 1.25 times wire demand, no probing), which also gives the smaller keyframe cap of a Wi-Fi host. A fixed pacing rate always wins; the hint changes nothing there. For PyroWave the hint only stops the client's wired-link hint from setting the starting rate, so it starts from the demand-based rate instead, and a pace the client calibrated still wins.

During startup, busy video, recent standard client pings and stable nonzero RTT allow tentative increases of up to 12.5%, separated by at least half a second and a feedback-delay guard. A new loss report during a probe restores the preceding rate and switches to slower recovery. There is no timer-only jump to the maximum. Each reconnect starts conservatively again: a client can move between Ethernet and Wi-Fi without changing its identity or the host's route. Startup pacing adds transmission time, especially to a large first keyframe; with a 40 Mbps encoder and continuously healthy traffic, reaching an 800 Mbps ceiling takes about ten seconds.

Outside tentative probes, the optional controller reduces bursts after repeated, validated client FEC reports show substantial loss. It changes packet spacing without lowering encoder bitrate or FPS. A half-second sample needs two distinct failed frames, or multiple recovered frames with at least 2% of sent packets missing. Old and duplicate reports cannot repeatedly penalize a replacement rate. The rate stays at least 25% above current packetized video demand, including FEC, minimum parity, encryption and network headers, unless the route ceiling is already lower. This floor prevents pacing itself from creating a persistent backlog; it cannot make an overloaded path carry the stream.

Recovery needs recent standard client pings, active video traffic, stable RTT and an initial eight-second clean hold. Small rate increases are tentative; a failed probe restores the previous rate and extends the next recovery hold, up to a minute. Paused video, absent standard pings or missing RTT does not authorize a faster rate. Stock Moonlight does not acknowledge every successfully received video frame: control pings establish activity, not video-path capacity. Loss during probing remains possible, and clients without loss reports cannot trigger loss-based rollback. The session API exposes `packet_pacing`, including startup state, and rate changes appear in the host log. The separate **Host adaptive bitrate** option keeps its existing opt-in quality/bandwidth controller and disables this additional burst controller.

Conventional video batches contain at most about one millisecond of traffic at the selected rate, or one datagram if it takes longer. Above 120 fps a batch holds at most a quarter of the frame period (still one millisecond at 144 and 240 Hz, about half a millisecond at 480 Hz), and **On, and react to network delay** groups packets within half a frame instead of 5 ms, so frames of a 240 or 480 Hz stream are never treated as one burst. At 120 fps and below nothing changes. `video_max_batch_size_kb` remains an additional payload limit (16, 32 or 64 KiB; default 64). With `video_send_thread` enabled (the default), adaptive packet pacing reserves the dedicated video sender from the start so pacing waits do not block capture. Large keyframes can still take multiple frame periods. Startup and steady-state timing are reported separately in the measurement record.

`video_send_mmcss_only` (default `false`) runs the video packetizer and paced sender with the multimedia scheduler's boost alone, as the input thread does, without the thread priority that otherwise cancels it. It is for measuring under CPU load and is off by default.

`video_send_early_blocks` (default `true`) hands a frame to an idle paced sender one FEC block at a time, each as soon as its parity and encryption are done, so the first packets leave while the rest of the frame is still being built. This applies to PyroWave and to H.264, HEVC and AV1 frames on the dedicated sender; a busy sender still gets whole frames, which a newer PyroWave frame or a keyframe can replace. At 4K60 with frames of about 790 KB the first packet left about 0.55 ms sooner on HEVC and AV1; a frame that fits one block gains nothing ([November 8](../rust/PERFORMANCE.md#november-8-sending-fec-and-amf-output-after-390)). Set it to `false` to build every block before the first leaves.

`pacing_follow_client_link` (default `true` for all codecs) controls whether wired multi-gigabit routes scale above 1 GbE when the device reports its own link (`pyrowaveLinkMbps`). On H.264, HEVC and AV1, when enabled it lifts the 800 Mbps ceiling to 80% of the slower of the host's and the device's link (never less than 800 Mbps); setting it to `false` holds them at the 800 Mbps ceiling. On PyroWave, >1 GbE wired routes pace up to 95% of the slower link; setting it to `false` holds uncalibrated PyroWave streams whose wire demand fits within 1 GbE to 1 GbE's 950 Mbps ceiling unless `packet_pacing` or a calibrated client pace overrides it.

`fec_gfni` (default `true`) computes error-correction parity with the GFNI instructions on processors that have them (AMD Zen 4 and newer, Intel Ice Lake and newer); the bytes are the same as with the AVX2 path, which `false` forces. On a Ryzen 7 8845HS packetizing with error correction was 2 to 4 % faster on large frames ([November 8](../rust/PERFORMANCE.md#november-8-sending-fec-and-amf-output-after-390)).

`video_slice_delivery` (`auto`, `off`, `2` or `4`; default `auto`) sends an H.264 or HEVC P-frame in that many FEC blocks, each as soon as the encoder's slices for it have left AMF, instead of after the whole frame. `auto` uses 4 blocks when the stream's picture has at least three quarters of the pixels of 4K (3840x2160, 4096x2160 or 5120x1440, not 3440x1440 or smaller) and the stream does not use the intra refresh its client asked for; otherwise it is off. A mid-stream size change decides again when the encoder is rebuilt, and the send path follows it. The gain is the time between the encoder's first slice and the whole frame, which grows with the picture: a 4K60 picture arrived about 1.4 ms sooner, a 1080p one no measurably sooner. It is set in the configuration file only, not in the console. Keyframes, recovery frames and AV1 always go out whole, and a stock Moonlight or Nightjar client reassembles the frames unchanged. Turning it on asks AMF for slice output with at least one slice per block and turns intra refresh off. A stream with its own send thread (current or adaptive pacing) streams the same way: the packetizer thread builds each block as the units arrive and the paced sender sends it. If a frame ever passes the byte cap its blocks were planned for, the host logs a warning, counts it in `slice_delivery_overflows`, requests a recovery frame and sends whole frames for the rest of the stream. `BUTTERPOLLO_TEST_SEND_LOSS=percent:seed[:air]` drops video datagrams at random for tests; unset it otherwise.

Set `packet_pacing` to a number in **kbps** to override automatic burst control, including for PyroWave. For example, `120000` paces at 120 Mbps. Conventional video retains its floor of 110% of the stream bitrate and ceiling of 80% of a known Ethernet link. PyroWave treats the setting, the client's calibrated pace and 95% of either endpoint's reported link as hard ceilings: stream demand cannot raise them. The host warns if the wire budget exceeds the resulting rate. Reconnect after saving. [Measurements and pacing math](../rust/PERFORMANCE.md#october-14-conventional-video-pacing).

PyroWave starts unmeasured and wireless paths at 1.25 times their estimated wire demand (at least 110% of the stream bitrate before that headroom), within the ceilings above. A wired host alone does not select line-rate bursts. A client reporting its wired link can retain fast wired pacing. Opt-in adaptive packet pacing also applies to PyroWave; the loss guard and Wi-Fi adaptive pacing do not. Loss that error correction cannot repair lowers PyroWave's bitrate as for every codec, but not below its test-scene detail floor (see [Lower bitrate when the link cannot carry it](#lower-bitrate-when-the-link-cannot-carry-it)). The pace comes down with it only where it follows the stream's demand: a client pace hint, a fixed `packet_pacing` rate or a client's reported wired link keeps setting it. Calibration and streaming use the same segmented sends, retry handling and batches of at most one millisecond of wire traffic, 64 packets and 65507 payload bytes. PyroWave's error correction is the configured `fec_percentage` like every codec's (a `pyrowave_critical_fec_percentage` kept because it differed takes its place); clients without reports keep that configured protection. Record-capable clients protect the coarse picture. Legacy clients use standard whole-frame parity within their four-block limit; large frames may receive less protection and show a warning. Their parity uses some of the existing picture budget; set PyroWave error correction to 0 to retain the unprotected format. Every encoded frame is limited to one nominal frame budget, including the first frame after a pause.

### AMD AMF encoder settings

**Leave AMF's low-latency mode and AV1 latency mode on Driver default.** In the [October 12, 2026 Rubylight 2.2.9 property sweep](../rust/PERFORMANCE.md#retained-amf-property-sweeps-october-12), default ultra-low-latency usage already read back internal low latency for H.264/HEVC and AV1 latency mode 3 on the RX 7900 XT. Explicitly forcing the same settings produced similar timings across three runs, not exact equality or a demonstrated speedup. With Low latency or Transcoding usage, single auto/forced pairs changed the readbacks from off to on and showed mean reductions of 0.30-0.31 ms for HEVC and 1.01-1.37 ms for AV1. These are eight-second synthetic 1440p120/20 Mbps component tests, not full-stream latency measurements. The [October 7 audit](../rust/PERFORMANCE.md#october-7-amf-low-latency-mode-and-av1-latency-mode) documents earlier measurements and the RX 9000 HEVC-freeze concern; forcing these settings remains opt-in.

**Adaptive quantization (`amd_vbaq`) is off for H.264 and on for HEVC and AV1 when unset.** In the [October 12, 2026 Rubylight 2.2.9 settings comparison](../rust/PERFORMANCE_WORK.md#current-amf-quality-settings-comparison), explicitly turning H.264 AQ on reduced VMAF in all four cases: by 1.44 and 11.89 points on the two clips at 1440p120/20 Mbps, and by 0.06 and 0.41 at 50 Mbps. Turning AQ off gave mixed HEVC results, while AV1 VMAF rose in all 14 tested cases by 0.0009-0.2301 points in SDR and 0.0051-0.4822 in converted HDR. Those small AV1 gains do not establish a universal visual-quality benefit; the HDR scores also use converted SDR footage. Set AQ to On or Off to compare your own content, or Driver default to leave it to the driver. The [October 8 findings](../rust/PERFORMANCE_WORK.md#amf-settings-per-codec-quality-at-a-given-bitrate) remain a separate historical result.

The [current default-quality results](../rust/PERFORMANCE_WORK.md#current-amf-default-quality) cover 32 cases; the [settings comparison](../rust/PERFORMANCE_WORK.md#current-amf-quality-settings-comparison) adds 116 alternatives for quality preset, rate control, AQ, usage and high-motion boost. Each case encoded and scored exactly 180 frames, with no minimum VMAF pass threshold. CBR increased p99 frame size in every tested case; its score changes depended on codec and content. Ten high-motion-boost requests completed but lacked effective-setting readback, so their application is unverified. Encode-time deltas use earlier baselines rather than randomized matched trials. HDR rows convert SDR footage with 203-nit white and do not establish native-HDR perceptual quality.

**Leave split-frame encoding on Automatic.** AMF can split one HEVC or AV1 frame across a Radeon's two encoder engines (`amd_split_frame`), and the driver decides whether it does. Automatic asks for it only when the GPU has two engines and the driver has it off; On asks whenever there are two engines, and Off disables the property. In the [October 12, 2026 Rubylight 2.2.9 sweep](../rust/PERFORMANCE.md#retained-amf-property-sweeps-october-12), RX 7900 XT readbacks were 1 for Automatic/On and 0 for Off. Identical-input synthetic throughput was similar: for example, two-run means for 4K HEVC were 197.32 / 197.37 / 197.36 FPS respectively. This does not mean every frame had identical timing or prove how the driver used its engines. The sweep completed 708/720 calls; twelve pre-analysis cases failed and remain documented. It did not assess decoded quality. H.264 has no split-frame property; single-engine GPUs get no property write. [Historical October 7 measurements](../rust/PERFORMANCE.md#october-7-amf-split-frame-encoding) remain separate.

**Hardware color conversion** (`amd_vpe`, default off) converts and scales captured frames with AMF's video converter instead of Rubylight's shaders, on the Video Processing Engine where the graphics card has one and on the driver's compute fallback where it does not. It runs on the encoder's graphics device and hands its output to the encoder without a copy, so the stream does not use the compute queue while it is on. It covers SDR, HDR10 and HLG streams with YUV 4:2:0; frames with the desktop pointer or couch menu drawn by Rubylight, HDR brightness scaling, full-chroma (4:4:4) streams and NVIDIA NVENC keep the shaders, frame by frame. A failure to start or convert returns the stream to the shaders with an `encoder_vpe` warning, and a converter that keeps refusing pictures is left off for the rest of the stream. Every 10 seconds the log line `vpe_conversion` reports how many frames each converter took, their conversion times and the capture-to-submit time; the stream timing line's `capture_age_at_submit_ms` gives the same measure with the setting on or off, for comparing it with the shaders. The default stays off until the offline comparison and live timings in the [hardware matrix](hardware-matrix.md) show equal or better quality and equal or lower latency on a card.

**AMF automatically sizes recovery frames to packet pacing.** In the collapsed **AMD AMF** group of **All settings → Picture**, the controls below use the stream's encoder bitrate and frame rate. Peak bitrate and VBV remain at driver defaults; maximum frame size defaults to `auto` when unset. Existing explicit settings, including `0` and the previous `2` default when saved explicitly, are preserved. Reconnect after saving. Initial values appear in the `AMF encoder settings` log line; each recovery picture reports its submitted cap after runtime adjustments.

| Key | Values | Meaning |
| --- | --- | --- |
| `amd_peak_bitrate_ratio` | `0`, or `1`–`2` | Peak bitrate as a multiple of the stream bitrate; the console offers 1×, 1.5× and 2×. This is not an individual-frame cap. |
| `amd_vbv_buffer_frames` | `0`, or `0.5`–`2` | Rate-control buffer in nominal frame budgets. One budget is bitrate divided by frame rate, including fractional rates. |
| `amd_max_frame_size` | `auto`, `0`, or `1`–`8`; default `auto` | Automatic budgets about two frame periods at the live packet pace, allowing 2–8 nominal frames after FEC/header allowance. It also stays within the largest frame that keeps its full FEC percentage in Moonlight's four FEC blocks (about 1.17 MB at 20% with 1392-byte packets; under `rlFecPercentage=auto` the percentage chosen for that frame; without FEC the four-block packet limit, about 1.40 MB), unless 2 nominal frames are already larger. AMF does not hold an inter frame to the cap, so with `auto` an inter frame past that full-FEC limit (a scene cut) is encoded once more as a keyframe, which is sent instead (only where the cap keeps that limit, and not with `video_slice_delivery`). PyroWave needs no cap: its rate control gives every picture, a scene cut included, at most one frame's budget. Explicit numeric values retain their fixed nominal-frame budgets; `0` leaves the property to the driver. Uses `MaxAUSize` for H.264, `HevcMaxAUSize` for HEVC and `Av1MaxCompressedFrameSize` for AV1. |

Automatic frame caps are applied before the first encoded picture and reconsidered as pace, bitrate or frame period changes. Recovery FEC and conservative packet/encryption overhead are included. Small increases of at most 10% avoid repeated driver writes; decreases apply immediately. The driver can reject or exceed this soft limit, and the two-frame minimum can exceed the intended transmission window on an undersized link. Existing profiles that explicitly saved `2` retain it; choose **Automatic** to use the new policy.

Each recovery picture logs `video recovery frame` with its encoded size, the driver-read cap associated with its submission, actual packetized wire budget, pace, estimated wire time and pacing reason. `sender_work_ms` measures work in the selected sender (including interleaved packetization in inline mode), not receiver decoding or display latency. The counters can be compared with the stream's `fec_unrecoverable_frames` diagnostics. Missing cap readback is left unknown rather than reported as an applied limit.

These are encoder bit budgets, not extra queued frames or packet-pacing settings. A smaller budget trades picture quality for smaller frames. Intra refresh remains client-negotiated for H.264 and HEVC and does not replace an explicit recovery-keyframe request. AV1 never uses it: a lost AV1 frame is recovered with an invalidated reference frame, or a keyframe when `amd_ltr_frames` is `0` ([measurement](../rust/PERFORMANCE.md#october-27-av1-intra-refresh-and-recovery-after-a-lost-frame)). See the [rate-control measurements](../rust/PERFORMANCE.md#october-7-2026-amf-rate-control-and-recovery-keyframes) before changing these controls.

`amd_rc` remains `vbr_latency` by default. A tight frame limit reduces large recovery bursts and the resulting send queue; it can reduce picture quality, especially during recovery or complex scene changes. [The historical 4K119.88 SDR comparison](../rust/PERFORMANCE.md#existing-amf-frame-size-limit-at-the-observed-pace) measured substantially smaller IDRs with a fixed 2× cap at 70.77 Mbps; it does not establish native HDR game quality or the quality of the new Automatic policy. Compare your content and select `0` for the driver's own behavior, or a fixed multiplier for a consistent budget.

Frame-size limits are best-effort: encoded frames can exceed them. If the driver rejects, ignores or clamps a requested cap during setup or a runtime update, the stream continues with its effective limit and reports an `encoder_frame_size` warning. Explicit peak-bitrate and VBV requests still report an AMF setting error if unsupported. Malformed or out-of-range values remain invalid. Explicit positive frame limits scale with host bitrate adjustments; Automatic recomputes from pacing, and `0` adds no frame-cap request even if the driver has a nonzero default. These settings affect AMD AMF only.

### Encoder focus

**Encoder focus** (`encoder_focus`, under **All settings → Picture → Encoder**) is off unless you choose it. On AMF, measured on the RX 7900 XT, a scene cut on a frame with a focus map came out about twice the size of the same cut without one, which is why it is a choice and not a default. `static` (Still areas) attaches a focus map (an AMF ROI map, or NVENC's QP delta map) that gives blocks which stayed still for a few frames, such as text and HUDs, more bits than moving ones; `centre` (Still areas and centre) also favors the middle of the screen and the cursor. The stream stays a normal H.264, HEVC or AV1 stream for every client. It runs only on codecs the startup encoder check verified on this GPU (the host log's `encoder focus check:` line); otherwise the stream shows the `encoder_focus` warning and focus stays off. There is no automatic value. App and device overrides work as for the other encoder keys. Design and measurement plan: [docs/encoder-focus-design.md](encoder-focus-design.md).

### NVIDIA NVENC

On an NVIDIA GPU, **Encoder → Automatic** encodes H.264, HEVC and AV1 with NVENC. Its settings are in the collapsed **NVIDIA NVENC** group of **All settings → Picture**, which shows while NVENC is the encoder in use (search finds them otherwise, as it does the AMD AMF ones), listed with their keys and defaults under [All settings, Picture](#picture); the stream presets set `nvenc_vbv_increase`, `nvenc_preset` and `nvenc_temporal_aq` as shown in [Stream presets](#stream-presets). **Rate control** (`nvenc_rate_control`) defaults to constant bitrate; with variable bitrate (`vbr`), **Peak bitrate** (`nvenc_peak_bitrate_ratio`, 1× to 3×, default 1.5×) sets how far busy scenes may go above the stream bitrate, at the cost of larger bursts on the network. **Full GPU clocks while streaming** (`nvenc_latency_over_power`, on by default) sets NVIDIA's power management to Prefer maximum performance in a driver profile that covers the host alone; turn it off to keep the driver's own power management. [NVENC](nvenc.md) describes how the host drives NVENC and how it matches the AMF path. The AMD AMF settings above do not apply to it.

### RTX HDR and RTX Video enhancement

Two NVIDIA image enhancements run on the PC's GeForce RTX graphics card before the encoder once the **NVIDIA components** are installed. On a PC with an NVIDIA graphics card, **All settings → Picture → Integrations → NVIDIA components → Download** fetches Rubylight's NVIDIA adapter and NVIDIA's RTX Video files, one archive of about 17 MB from this version's release, and checks every file; **Remove** deletes them, and the signed installer carries neither. After a host update the host fetches the new version's archive in the background and keeps the installed one until that succeeds. The settings show only where the host offers them; elsewhere the console's settings search lists them without their controls, tagged "Needs an NVIDIA graphics card", "Needs the NVIDIA components" or, where the check fails, "Not available on this PC". After the install and at each start the host checks each enhancement on the streaming GPU, in a process of its own so that a failing check never stops the host, and reports what it offers in serverinfo's `NvidiaEnhancements` (bit 1 RTX HDR, bit 2 RTX Video enhancement). Where a check fails, the NVIDIA components panel and the console's app page say why, and a stream that asks for an enhancement the PC cannot run gets a visible warning and streams without it.

- **RTX HDR** (`rtx_hdr`, default `false`, in **All settings → Picture → RTX HDR**) turns a game's SDR picture into HDR with NVIDIA's RTX HDR model when a device streams in HDR. Turning it on enables RTX HDR by default unless overridden per device, app, or stream. The streamed display then stays in SDR, `prefer_sdr_10bit` does not apply, and the HDR picture uses `hdr_peak_brightness`. `rtx_hdr_sdr_brightness` (0 to 100, default `0`), `rtx_hdr_contrast` and `rtx_hdr_saturation` (−100 to 100, default `0`) and `rtx_hdr_middle_gray` (10 to 100, default `50`) tune it; a value in the game's own NVIDIA driver profile (set in the NVIDIA app) wins, polled every 250 ms while it runs.
- **RTX Video enhancement** (`rtx_video`, default `false`, in **All settings → Picture → RTX Video enhancement**) runs NVIDIA's RTX Video Super Resolution on the stream picture before encoding, cleaning up compression artefacts and sharpening SDR and 16-bit HDR captures (not 10-bit capture). `rtx_video_intensity` (0 to 100, default `100`) maps to its four quality levels; 0 leaves the picture unchanged. `rtx_video_scale` (50 to 100% in 5% steps, default `100`) runs the model on a downsampled proxy below 100% and resolves only the matched-sample residual back onto the native picture to cut GPU cost while keeping native text sharp. Toggling RTX Video or changing its strength or scale mid-stream swaps surfaces over a GPU fence without rebuilding the encoder when format and shareability stay constant. When both are on for an HDR stream of an SDR game, RTX HDR runs.

Each device and app can turn either on or off and set its own values in the console (**NVIDIA image enhancement**). A client's per-PC or per-game choice in Nightjar (launch parameters `rlRtxHdr` and `rlRtxVideo`) can turn an enhancement on or off unless the host explicitly set it to **Off** for that device or app, in which case the host's explicit **Off** wins. Both add GPU work to every frame while they run and nothing while they are off. NVIDIA's DLSS denoiser is not offered: [NVENC](nvenc.md#rtx-hdr-and-rtx-video-enhancement) says why.

## Stream DVR and clips

**Instant Replay** (`dvr_enabled`, default `false`, under **All settings → Picture → Stream DVR and clips**) keeps the last `dvr_ring_seconds` (30, 60, 90 or 120; default 60) of a stream's encoded video and Opus sound in memory, so **Clips** in Nightjar's Control Center, the console's **Clips** page (**Advanced → Clips**) or a companion through the [native API](native-api.md#stream-dvr-streamdvr) can save them as a clip, or start and stop a recording, without encoding anything again. With it off nothing of it runs: no memory, no worker, no extra keyframes.

- **What it costs.** The replay buffer holds at most `dvr_max_ram_mb` (512 MiB by default, 128 to 2048; not in the console), which shortens the replay at very high bitrates. While it runs the encoder makes a keyframe every 4 seconds, since a clip can only start on one; streams otherwise send keyframes only after loss. Copying each encoded frame and sound packet to the DVR worker never waits: when the worker is behind, the copy is dropped and counted, and the clip resumes at the next keyframe. The worker runs at below-normal priority and writes after you press Save.
- **Clips.** MP4 files (fragmented MP4: H.264, HEVC or AV1 with Opus sound, HDR streams with their colour and mastering metadata) that play in browsers, VLC, Windows' players and Discord. They go to `dvr_directory`, or `clips` in the configuration folder when it is empty, each with a `.json` beside it naming the game, size and length. A clip is written under a `.tmp` name and renamed when complete; after a crash the host deletes torn files at start, and keeps a recording's complete part as `-recovered`.
- **Space.** Clips may use `dvr_quota_gb` (5 to 500, default 20). When a new clip would exceed it, the oldest replay clips are deleted first; recordings are never deleted for room. The host also keeps 1 GiB free on the drive and refuses a clip that would go below.
- **What cannot be clipped.** PyroWave streams (their wavelet pictures cannot go into MP4 without encoding again) and streams with passthrough sound (PCM, AC3, E-AC3): the device and the console show why. Only the stream's owner with **Launch apps** saves or records; a guest cannot.
- **Recording.** A recording writes a fragment every 2 seconds and ends when you stop it or the stream ends; a change of resolution, codec or HDR mid-stream starts a new part.

## Displays and RTSS

Under **All settings → Picture → Streamed display**, select a physical display, or a virtual display for each device or one shared by all devices. **Virtual display layout** (`virtual_display_layout`) defaults to **Exclusive**, which switches the other monitors off. The **Extend** layouts keep the existing desktop active, with the PC's display or the virtual display as primary; the **Isolate** layouts also place the virtual display far from the other monitors, so the mouse cannot wander onto it. With **Extend — make virtual display primary** (or its Isolate form) the host keeps the virtual display primary while the stream runs: the desktop and taskbar stay there and games open on the stream. Windows rearranges the desktop when a display arrives or leaves, after the lock screen and on a session switch, and can leave the primary on a monitor; the host puts the virtual display back within about a second. Where Windows refuses, or accepts the layout without moving the primary, the stream's card says so and suggests **Exclusive**. A primary you pick yourself in Windows while the displays stay as they are stays yours, and so does one a game picks; resuming or reconnecting lays the layout out again. If Windows keeps taking the primary back after display changes, the host leaves it where Windows puts it for the rest of the stream and says so.

A Remote Monitor follows the layout while it streams: exclusive turns the other displays off and makes it primary, the primary layouts make it primary, and it keeps the place the remote monitor layout gives it. Choose an Extend layout to use a remote monitor beside your own. A layout you pick for a device under Devices overrides the host setting, and the host never replaces it. A device without one of its own keeps the layout you leave a stream's display in, such as Windows' "Show only on 2", and uses it from the next stream; the device page says **Learned from your last stream** when it does, and **Clear** there (or setting the layout back to the host setting) forgets it. A stream that meant to make the virtual display primary never learns the primary moving back to a monitor: Windows or a game did that, not you, so the device keeps following the host setting. A layout changed through the clients update API (`/api/clients/update`) counts as set by you; send `virtual_display_layout_set_by_user: true` to mark one without changing it.

**Windows HDR Calibration on virtual displays** (`virtual_display_hdr_calibration`, default `false`) gives an HDR stream's new virtual display the profile the Windows HDR Calibration app made for your HDR monitor (the primary one first), and gives the display its own profile back after the stream. It is off by default because the profile describes that monitor, not the device you stream to. A profile chosen for the device (`hdr_profile`) comes first; with none found, the host log says so and the stream stays uncalibrated.

Resolution and refresh policies default to `auto` (`dd_resolution_option`, `dd_refresh_rate_option`). Virtual refresh follows the frame-limiting policy unless a manual or device display mode overrides it. To leave a **physical** monitor's resolution, refresh and HDR unchanged, select Disabled for `dd_configuration_option`.

A device's **Display mode** (`display_mode`, `WIDTHxHEIGHTxREFRESH`) sets its virtual display's resolution and refresh (the refresh only when **Virtual display refresh** is 2×, 4× or Off; at 1000 Hz the display runs at 1000 Hz) while the stream keeps the size and frame rate the client asks for, so a game can render at 1440p on a 4K stream. A display mode changed while the device's stream is paused applies from its next launch, since resuming keeps the display the game runs on; the frame limiter, the device's HDR profile and **Keep monitors off while paused** (`dd_hold_layout_while_paused`) changed meanwhile apply when it resumes, and a resume at another frame rate keeps the display and raises its refresh where it can. To pick just the resolution from Windows instead, leave the display mode empty and turn on **Devices → (device) → Remember the resolution and scale I pick** (`remember_display_mode`): change the stream's virtual display resolution in Windows display settings during a stream, and when the device's last stream disconnects Rubylight keeps it (`remembered_resolution`), puts it back if the stream resumes, and creates the display at it from the next stream ([#36](https://github.com/RamazanKara/Rubylight/issues/36)). The Windows display scale you set on that display during the stream is kept the same way (`remembered_scale`, in percent, for example 200) and applied after the display is at its mode, so a 1440p display comes back at 200% too. A **Virtual display scale** set in the host settings (`dd_virtual_display_scale`, a percentage or Recommended) wins over a kept scale, and a scale the device asks for at launch (`rlDisplayScale`, Nightjar's **PC display scaling**) wins over both: then that scale is applied and no scale is kept. A scale the device asks for at launch that is too large for the display's resolution is lowered to the largest Windows offers there, with a warning, and one Windows refuses is a warning too: the stream goes on at the scale Windows shows. The device's **Display scale** set in the console is applied as set. A scale Windows refuses is logged as a warning and the stream goes on at the scale Windows shows, and only a scale Windows actually shows is kept. What is kept is the scale the display shows at the end, and Windows derives it from the recommended scale for the resolution, so a resolution change on its own (a game going exclusive fullscreen, say) can also be kept as a changed scale. The scale is put back when a paused stream resumes, so a change made at the PC while it was paused is not kept. The refresh is not kept: the stream's rate always wins, so the refresh follows the stream and **Virtual display refresh** as usual, including VRR's 1000 Hz, and a refresh Windows refuses falls back at the kept resolution. It applies to a device's own virtual display, not a shared one. Nothing is kept from a stream whose resolution Windows did not take, since the display then shows Windows' choice rather than yours. Turning the option off forgets the kept resolution and scale.

**Rotate the display** (`dd_rotation_option`, default `disabled`) gives the streamed display the device's portrait or landscape shape. Set it in **All settings → Picture › Streamed display** or for one device under **Devices → (device) → Display overrides**. **Match the device** (`auto`) makes a device's own virtual display in the stream's shape, so a phone streaming in portrait gets a portrait display; a virtual display is never turned, since a turned one would reach the encoder sideways. A monitor gets the stream's mode in the shape it shows, then turns to the stream's shape. When the device turns during the stream and asks for the turned size (Nightjar's Orientation → Rotate), the virtual display changes shape or the monitor turns, off the stream loop; a display that cannot follow logs a warning and the stream's picture is scaled to the new size. **Choose below** (`manual`) turns the display to **Rotation** (`dd_manual_rotation`: `0`, `90`, `180` or `270` degrees clockwise); a virtual display is made in the turned shape instead. A monitor is turned back when the stream ends, and after a crash when the host next starts. A monitor another stream is using keeps its rotation. A turned monitor needs Windows Graphics Capture: Desktop Duplication refuses it with an error. A device's own **Display scale** (`dd_virtual_display_scale` in its overrides) also scales a monitor and is put back the same way; the host-wide Virtual display scale sets only virtual displays.

A disconnect leaves the app running but restores its displays by default: `dd_disconnect_behavior=restore`, after `dd_config_revert_delay` (default `3000` ms). Exclusive layouts use that delay even with `dd_disconnect_behavior=keep_while_paused`, so the physical monitors do not stay disabled while nobody is streaming; with `dd_hold_layout_while_paused=true` the user chose to keep them off, so with `keep_while_paused` the lifetime below applies to them too, and a **Restore hotkey**, once set, still brings the monitors back. Other layouts are kept for reconnection with `keep_while_paused`; `dd_paused_virtual_display_timeout_secs` then controls their lifetime (default `7200` seconds; `0` keeps them until the app closes). Earlier profiles' `dd_config_revert_on_disconnect=false` becomes `keep_while_paused`. Restoration waits for the last stream using a layout. If that layout disabled an original display, the original layout is restored even after a Win+P change; other layouts preserve later user changes. A failed restoration remains in the recovery journal and the next stream retains its original baseline. A device remembers eligible layout changes only at its last stream's disconnect; later local changes during the pause do not become its streaming default. A client that sends nothing for `ping_timeout` (default `10000` ms) ends its stream. **Advanced → Troubleshoot** saves and restores a display layout and removes the virtual displays Rubylight created.

**Virtual display → Default (by Windows version)** leaves the choice to the host: one virtual display per device on Windows 11 23H2 or later, none on earlier Windows. **Activate a virtual display** (`dd_activate_virtual_display`) is shown while Virtual display is unset or Off, or while it is on. It gives streams a virtual display when the mode is off, and it also overrides a device's or app's own Off.

In the **Frame limiter** group of **All settings → Picture** (**Frame limit** and the limiter choice) and, in the same tab, the **Frame limiter** (**Virtual display refresh**) and **RTSS** groups:

- Keep **Limiter** on Automatic, or select RTSS. Set **RTSS folder** (`rtss_install_path`) only if detection fails; an empty value searches Program Files.
- Rubylight starts RTSS when a limit is needed and restores the previous limit after disconnect. If RTSS requires administrator access, the installed service can use the signed-in administrator's token; otherwise start RTSS with the required access yourself.
- **Frame limit** (`frame_limiter_fps_limit`) defaults to `0`, meaning the stream rate. RTSS preserves fractional rates such as 59.94 FPS.
- **Virtual display refresh** offers 2× (`legacy`, the default), 4× (`enabled`), 1000 Hz (`vrr`) or Off (`disabled`); 2× and 4× stop at 1000 Hz, the fastest a display mode may be. At 2× or 4×, a game capped at the stream rate can land its frames in alternate refresh slots while the cap's timer drifts onto the display's refresh; at 1000 Hz a frame waits at most 1 ms ([measured](../rust/PERFORMANCE.md#november-16-virtual-display-refresh-and-a-capped-games-frame-spacing)). Turning **Limit every stream** off does not disable the automatic virtual-display limit. Choose **Limiter → None** (`frame_limiter_provider = none`) to disable all limiting.
- **RTSS sync mode** (`rtss_frame_limit_type`, default `auto`) offers Automatic, Asynchronous, Front edge sync, Back edge sync and NVIDIA Reflex. **Automatic** uses NVIDIA Reflex on NVIDIA virtual displays and frame-generation games, Front edge sync on other GPUs, and Asynchronous on physical displays. Choosing any explicit mode globally or in a device/game override takes precedence over automatic selection. On a GPU other than NVIDIA, NVIDIA Reflex limits with front edge sync and the log says so.
- `frame_limiter_queue_clamp` (default `false`; host config file only) dynamically lowers a single-stream RTSS frame limit to 97% of rendered FPS (down to a 30 FPS floor) when the stream's GPU is at least 97% busy and rendered FPS dips below 96% of the nominal limit, draining the game's render queue during GPU-bound scenes, and restores the nominal limit once GPU utilization drops below 93% or rendered FPS reaches 97%. It stands down while multiple streams share RTSS or while a virtual display's slow-refresh stand-down is active.

## Adaptive bitrate

**All settings → Picture › Bitrate and network → Adaptive bitrate** (`bitrate_adaptation`) has three choices: **Off** (`off`) keeps the bitrate the stream was set to, so a link that cannot carry it freezes or breaks up the picture; **On** (`on`, the default) lowers the bitrate when the link cannot carry it, below; **On, and react to network delay** (`delay`) does that and also adapts to network congestion, below. A device or an app can choose its own. Earlier releases saved two switches instead, `link_rate_adaptation` (on by default) and `congestion_control` (off by default); the host folds them into this setting when it reads them, in the configuration file and in each app's and device's settings: `congestion_control = true` becomes `delay`, `link_rate_adaptation = false` without it becomes `off`, and anything else `on`. A value saved under `bitrate_adaptation` wins.

### Lower bitrate when the link cannot carry it

**On** (and **On, and react to network delay**) lowers the encoder bitrate when the network cannot carry the stream, for example 150 Mbps requested on a 100 Mbps link. It acts only on loss that error correction cannot repair, so a link that carries the stream sees no change at all: no bitrate change, no pacing change, and no reaction to round-trip time alone.

- **What counts.** Three unrecoverable frames within two seconds; at least 5% of the packets the host sent reported missing in two consecutive half-second windows (FEC repairs less than that, so 0.5% random loss on Wi-Fi never triggers it); three frames the host could not send whole; or three network-caused keyframe requests from a client that sends no FEC status. A keyframe request caused by the decoder or by the host itself does not count. A client asks to invalidate frames again for every frame it cannot decode until the repair arrives; requests that continue the same frame range within half a second of the first count once. A client that announces FEC status (`x-ml-general.featureFlags` 0x01) is judged by its reports from the first frame, not by its requests; one that announces it but never sends a valid report gets no reaction to its requests either, except while a probe step is unconfirmed or after a pacing latch. Under those two, every repeated request counts.
- **What it does.** One cut to 85% of the rate the link delivered, never below half the current rate for a first cut. Reports about frames sent before the cut took effect are ignored, so the queue left over from the old rate cannot trigger a second cut. A second cut within two seconds of the first is not held to half (it goes to 85% of the delivered rate, no lower than 1 Mbps of wire rate), so a drop from 80 to 10 Mbps takes two cuts; a stream only a little above its link needs one.
- **A calm picture.** A menu, a still scene or a slow one needs a fraction of the stream's bitrate, and loss during it is not the bitrate's doing. A cut that would land at or above what the stream sent, on average and in the largest frame around the loss, is not made: three frames lost to one Wi-Fi gap in a menu used to halve the bitrate, which then met the game when it moved again and climbed back in steps of 12.5%. The host remembers such a cut for ten seconds as the rate the next one starts from, so loss that goes on halves that rate with each round until a cut lowers what is sent, and that one is made. A large frame among the calm ones (a keyframe, a scene change) may be what the link lost to, so loss in one or within six frames after one is cut; the keyframe that repairs a loss is sent because of it and does not count unless it is lost too. Cuts are made as before with a queue standing in the path, for the PC's own refused sends, after a failed pacing latch, for a probe step that fails, and for PyroWave, whose pictures shrink with every cut. `link_held_cuts` in the `stream timings` line counts them.
- **When the PC cannot send fast enough.** When the PC's socket refuses video packets (its CPU or its network adapter fell behind; a switch that pauses the adapter behind a full uplink looks the same to the host), the sender waits for room until about one frame period after the frame began (at most 20 ms), and at least 4 ms after the first refusal, then gives up the rest of that one picture instead of leaving holes in the pictures after it. Those frames lower the bitrate like other send losses. Three refused frames within two seconds also stop probes for five seconds. Refusals with no loss reported by the device and no queue in the path are the PC's limit and teach the host nothing about the network; refusals that come with lost frames or a queue count as the network's.
- **Pacing follows.** Packet pacing follows the bitrate, so a cut also lowers the route pacing, and it rises again with each probe step. `keyframe_loss_pacing` is separate and slows pacing on its own evidence.
- **Coming back.** After two seconds the host raises the bitrate in steps of 12.5% (5% close to the rate that failed), and each step is confirmed after two seconds without evidence. A step that fails goes back to the last good rate and the next try waits twice as long, up to eight seconds. When steps keep failing at the same rate (a link with a fixed limit), the wait under that rate doubles up to 30 seconds and probes stay under 90% of it, so a fixed link pays about one failed probe every 45 seconds instead of one every 9. Probes are sent, and steps confirmed, only while the picture moves. After ten seconds at the requested bitrate the stream is back to normal.
- **A limit the path keeps hitting.** A first failure at a new rate is handled as described above. When a cut or a failed step comes again within 10% of the rate that last failed, the rate it landed on becomes a learned ceiling: probes climb back to it and stop there. After a wait, one step of 5% past it is tried, alone; the wait is 10 seconds after the second failure at that limit and doubles with each further one, up to five minutes. A step past it that stays clean near the failed rate raises the ceiling, and the next one follows; one that stays clean well under it (a dip that passed) removes the ceiling, and probes climb at the usual pace. Every loss or queue cut lowers the ceiling to where it landed. Once the path has shown a queue, a step counts as clean only after the time its overshoot would need to fill the deepest queue seen (up to 10 seconds) and only while the round trip has not risen by 15 ms; a queue that stays after a loss cut is cut too. Back at the requested bitrate, or after a minute clean near the failed rate, the limit is forgotten, so a later dip is handled as the first was. A link that never fills up learns no ceiling.
- **What you see.** The first cut writes a WARN line to the host log (`the network to this device cannot carry the stream; lowering the video bitrate`, or `the PC could not send the stream fast enough (its socket refused video packets)` when only the PC's own socket refused and the round trip stayed flat (reason `send_losses`; refusals with a queue in the path are reported as the network's, reason `send_losses_queued`), with the evidence and the old and new bitrate), later changes are INFO lines with `link_rate_change`, and the console's stream card shows "Bitrate limited by the network" (or "Bitrate limited by the PC (it could not send fast enough)") with the current and requested bitrate while the stream is below the requested rate. The session API has a `link_rate` object (`state`, `ceiling_kbps`, `current_kbps`, `delivered_kbps`, `steps_down`, `probes`) and the five-second `stream timings` line carries the same as `link_*` fields. The `link_rate` object also has `bad_kbps` (the rate that last failed), `learned_kbps` (the learned ceiling, 0 while there is none), `host_limited` (the PC's socket refused frames in the last five seconds), `encoder_floor_kbps` and `last_change_ms_ago`. The warning gives the lowest bitrate of the episode ("as low as"), the card the current one. If even the lowest bitrate the host uses cannot be carried, the warning says so and tells you to check the network path.
- **An encoder that will not go lower.** Some encoders stay above the bitrate they are asked for on some pictures (H.264 on AMD sends about 14 Mbps on noisy content at 1080p60 and about 5 Mbps on milder content). When the stream stays more than 20% above the new target in two rounds, the host takes what the encoder sends as its floor, stops cutting below it, says so in the warning and on the card, and probes upward from there instead of cutting down to 2 Mbps.
- **PyroWave.** PyroWave streams have it too. Only a lost coarse block loses a PyroWave picture: detail blocks carry no parity while the picture moves, so a lost detail packet blurs part of one picture and counts only toward the loss share. Its keyframe requests count for nothing (every picture is intra), so it is judged by its FEC status alone. The cuts stop at PyroWave's test-scene detail floor for the stream (the table above, 187 Mbps at 1080p60) instead of 2 Mbps, and when even that is too much the warning says to use HEVC or AV1 for the device. A stream whose floor is at or above its own requested rate (200 Mbps at 1080p120 is under the 373 Mbps floor, 800 Mbps at 4K120 under about 1490) has no usable floor of its own: it is cut down to half its bitrate at most, and at that point the warning says this link loses PyroWave and suggests HEVC or AV1. A PyroWave client that sends no FEC status gets no reaction at all. The ceiling is the requested bitrate up to 2 Gbps (500 Mbps for the other codecs).
- **When it is off.** `bitrate_adaptation = off`, and a session in which the client has set the bitrate through `/bitrate` (Nightjar's Automatic bitrate does).

### Adapt to network congestion

**Adaptive bitrate → On, and react to network delay** (`bitrate_adaptation = delay`) turns it on for the next connection. It is off by default. It needs a device that reports packet arrival times (Nightjar does, to a host that offers it) and a bitrate the device does not control itself: Nightjar's **Automatic bitrate** sets the bitrate through `/bitrate`, and then this stays off.

- **What it reads.** About every 50 ms the device sends the arrival time of each video packet since its last report (control message `0x5547`, [control messages](control-messages.md#0x5547-transport-feedback-20-bytes-and-the-entries)), a few hundred bytes. The host pairs each arrival with the time it sent that packet. When packets take longer and longer to arrive, a queue is building at the slowest link on the way, typically a Wi-Fi access point shared with a download, and the delay grows before anything is lost.
- **What it does.** It follows the delay-based and loss-based controller of the IETF's Google Congestion Control draft with WebRTC's constants: packets are grouped every 5 ms, a trend line over the last 20 groups says whether the delay is rising, and an adaptive threshold decides when that is overuse. On overuse the bitrate goes to 85% of what arrived, at most once a round trip and never below half at once. While the delay holds, the bitrate grows by 8% a second, and in small steps once it is near the rate that last failed. Loss above what error correction repairs (at least 10%) cuts it as well; lower loss is left to error correction. When packets arrive more slowly than they were sent, video is paced at that measured rate (with room above the bitrate), so bursts do not fill the queue.
- **Bounds.** It never raises the bitrate above the one requested (or `max_bitrate`) and never cuts below 2 Mbps (or PyroWave's test-scene detail floor, or half the bitrate when that floor is above the stream). The link-rate cuts above run as well; the lower of the two applies, and when both let go the requested bitrate comes back. If reports stop for two seconds, its limit and pacing are released.
- **What you see.** A cut writes a WARN line `congestion control` to the host log with the kind (`overuse` or `loss`), the old and new rate, the rate that arrived and the loss; a release is an INFO line. The stream card shows "Bitrate limited by the network" as for link-rate adaptation. The session API has a `congestion` object (state, target, arrived rate, loss, trend, queueing delay, cuts, recovery times), the five-second `stream timings` line has the same as `cc_*` fields with the queueing delay p50/p95 of those five seconds, and the end of the stream logs a `congestion summary`.
- **When it is off.** `bitrate_adaptation` `on` (the default) or `off`, a device that does not report arrivals, and a session in which the device has set the bitrate.


## Error correction chosen by the device

A device that supports it (Nightjar) chooses its own share of error-correction packets for each stream, a fixed percentage or automatic (`rlFecPercentage`), and reports its loss to the host. The most it may choose is fixed at 50 %, half the video packets (the earlier `fec_max_percentage` setting is retired and dropped when the host loads it). Devices that choose nothing get the PC's configured percentage. A device's share takes the place of the PC's percentage in the stream's bitrate: the picture gets the bitrate it gets with the PC's own error correction, and less only when the device asks for a larger share than the PC's percentage leaves room for (more than 25 % at the default 20 %). The automatic frame cap follows the share chosen for each frame, so a scene cut stays inside what that share can protect. On shaped Wi-Fi links the device's automatic share cut median loss from 2.37 to 0.26 % and freezes from 21 to 1 against the host's adaptive share ([October 27](../rust/PERFORMANCE.md#october-27-client-error-correction-and-a-link-test-before-the-first-bitrate-nuc)). Nightjar's automatic share keeps at least 10 % recovery data rather than dropping to none after a clean second: on a Retroid Pocket 6 over real Wi-Fi it lost 14 frames in six runs without that floor and none in four runs with it ([November 1](../rust/PERFORMANCE.md#november-1-client-error-correction-on-real-wi-fi-retroid)).

**Bandwidth test** (`bandwidth_probe`, default `true`) lets a paired device time a short download from the host (`GET /bandwidth-probe`) before it picks a bitrate. The device decides whether to run it; with the setting off the host refuses the download.

## Roaming

**Client roaming** (`client_roaming`, default `true`) lets a device whose address changes, such as a phone moving from Wi-Fi to mobile data, keep its stream. The device proves the new address with the stream key first; the host then sends there and drops what arrives from the old address. Only devices that support it (Nightjar) use it; other Moonlight clients stream as before. Off, the host neither offers it nor answers roaming datagrams. Turning it off applies at once; turning it on applies from the next stream.

## Prioritize stream traffic (DSCP)

**Prioritize stream traffic (DSCP)** (`dscp_tagging`, under **All settings → Network › Streams**, default `true`) marks the stream's packets for devices on the local network, when the device asks for it as Moonlight does there: video as audio-video traffic (DSCP 40, 802.1p 5) and audio as voice (DSCP 56, 802.1p 7), through Windows' qWAVE service. Wi-Fi sends marked packets from its video and voice queues, ahead of other traffic, and switches that honour the marks do the same. Devices outside the local network ask for no marks and get none.

Turn it off when sound crackles or the picture stutters with one router and not another: some consumer routers drop or delay marked packets. Off, the host marks neither video nor audio and asks Windows for no qWAVE flow, whatever the device asks for; the device's own marks on what it sends are its own setting. It applies from the next stream.

## Game-only audio

Game-only audio uses the normal audio stream and works with every client.

**All settings → Sound & controls → Sound → Audio to stream** defaults to **System audio**, which keeps
the existing playback-device capture and routing. Select **Game only**
(`audio_capture_mode = game`) to capture the launched game's process tree using
[Windows application loopback](https://learn.microsoft.com/en-us/samples/microsoft/windows-classic-samples/applicationloopbackaudio-sample/).
Reconnect to apply; this setting also supports app and device overrides.

Direct executable launches
follow their owned process job. Steam library entries use the game's existing
process tracker; Playnite uses its confirmed game path and excludes processes
present before launch. Creation times and held process handles prevent PID
reuse from selecting another application. If a launcher exits, its remaining
verified game child becomes the capture root.

Game-only audio currently captures stereo, mapped to the negotiated layout.
Unless the client asks to play sound on the PC too, the game's processes play
on a virtual playback device nobody hears (Steam Streaming Speakers, or
`virtual_sink`), as Windows' Volume mixer would set it per app; nothing else
changes device or volume. Without a virtual device the game stays audible on
the PC and the stream warns. A Nucleus Co-op game moves as its instance starts;
each co-op player's choice holds for their own instance, unless the instances
run one program (Windows keeps one device per program), which the stream says.
Windows doesn't move sound a game already opened, so a game that opened it
before the move plays on the PC until it next starts (the stream says so).
The game goes back to its own device when Rubylight closes it or the stream
ends; one that quit or outlived a host crash goes back as soon as it next
starts (the host watches programs start; if Windows can't tell it, the host
logs an error and looks every 2 s instead). The game's voice chat stays on the
PC's communications device; the stream's warning counts only sound on the
PC's default device or the game's own, and names voice chat as a cause when
the communications device is one of those.
Windows sets a game's device only while it runs, so uninstalling Rubylight
while a game still waits leaves it on the virtual device: pick its device in
Volume mixer, or use its **Reset**. The host keeps that list in
`audio-app-recovery.json` in its config folder (an unreadable one is moved to
`audio-app-recovery.unreadable.json`). Other independent
applications and system notifications are excluded; audio from children the
game itself launches is included by Windows' process-tree capture.

Dedicated USB controller speaker forwarding is suppressed in this mode because
that endpoint has no process identity. Captured game sound still routes to a
connected controller headset, and waveform haptics and microphone permissions
remain independent. Process loopback includes all of the game's render outputs;
games rendering actuator signals as audio may also put those signals in the
capture. If that happens, use System audio on the normal playback endpoint.

Desktop entries, detached or unconfirmed launches, several independent game
process trees, unsupported Windows versions and capture errors send silence
and an actionable session warning. They never switch to system capture.
Choose a direct executable entry or explicitly select System audio to resolve
those cases. Arbitrary multi-application selection and separate volume mixing
are not available.

## System audio except one app

*Fork addition, not in upstream Rubylight: `rust/host/stream/src/stream/except_audio.rs`.*

**Audio source → System audio except one app** (`audio_capture_mode = except`)
streams all of the PC's sound except one program's, named in **App to leave
out** (`audio_exclude_app`, default `Discord.exe`), together with every process
it starts. A friend in your voice call then hears your game but not
themselves. It works with **Desktop** and with games you start yourself, where
Game only has no game to follow. Reconnect to apply.

It uses [Windows application loopback](https://learn.microsoft.com/en-us/samples/microsoft/windows-classic-samples/applicationloopbackaudio-sample/)
in its exclude mode, so it needs Windows build 20348 or newer and captures
stereo, mapped to the negotiated layout. Windows leaves out one process tree per
capture, so one app: the earliest started copy whose parent has another name.
While that app isn't running, the stream carries all sound, and it leaves the app
out again within about two seconds of the app starting; a restart of the app does
the same. Routing is System audio's: unless the client asks to play sound on the
PC too, the PC's default playback device moves to the virtual device, the left-out
app with it. A capture that fails sends silence and an `audio_except` warning
and retries; it never switches to another mode.

## PCM and Dolby Digital audio

**PCM and Dolby Digital audio** (`audio_passthrough`, default `true`) offers
three formats besides Opus to clients that pick one, for TVs, soundbars and
receivers that decode the sound themselves. Stock Moonlight clients never see
the offer and keep Opus.

| Format | Channels | Rate |
| --- | --- | --- |
| PCM (16-bit, 48 kHz) | stereo, 5.1, 7.1, 7.1.4 | about 1.5 Mbit/s per stereo pair |
| Dolby Digital (AC3) | stereo, 5.1 | 192 or 640 kbit/s |
| Dolby Digital Plus (E-AC3) | stereo, 5.1 | 256 or 768 kbit/s |

Dolby Digital and Dolby Digital Plus are encoded by FFmpeg's libraries, which
the installer puts beside `butterpollo.exe`; without them the host offers PCM
only and logs why. Dolby frames are 32 ms of sound each, so they arrive a little
later than Opus. A client that asks for a format or layout this PC cannot encode,
such as Dolby Digital Plus 7.1, is refused with the reason when the stream
starts, and never gets other audio than it picked.

## Surround, night mode and headphone surround

**7.1.4 surround** (`audio_surround_714`, default `true`) offers 7.1.4 sound to devices that ask for it. The four height channels stay silent unless the captured playback device has them.

Two sound options work on the host's audio before it is encoded, and change nothing while they are off:

| Key | Default | What it does |
| --- | --- | --- |
| `audio_night_mode` | `false` | Evens out loud and quiet passages, so explosions stay bearable and voices stay clear at low volume. |
| `audio_headphone_surround` | `false` | For a stereo device, captures the PC's surround channels and renders them for headphones, so sound keeps its direction. |

Both are under Sound & controls › Sound in the console. They can be set per device or app in their overrides, and switched during a stream from the couch menu or a native client.

## Keyboard, touch, pen and cursor

Under **All settings → Sound & controls**, **Keyboard layout** and **Touch** are in the **Keyboard** and **Mouse, pen and touch** groups; the other settings here (keyboard follows text fields, native pen and touch, mouse input method, touchpad gestures, device-drawn cursor) are in the same groups:

- **Keyboard follows text fields** (`keyboard_follows_focus`, default `true`) opens the device's keyboard when a text field on the PC gets the focus and hides it after, on devices that support it. **Send the text around the cursor** (`text_input_surrounding_text`, default `false`) gives the device's keyboard the text around the cursor for its suggestions; it never sends text from password fields.
- **Keyboard layout** (`keyboard_layout`, default `client`) turns the device's keys into scan codes with the layout the device reports; `us` uses US English, or enter a Windows layout id.
- **Native pen and touch** (`native_pen_touch`, default `true`) passes pen and touch to Windows as pen and touch. **Touch** (`touch_mode`, default `client`) takes touches as the device sends them, as a mouse, or as a trackpad, with **Touch sensitivity** (`touch_sensitivity`, `100` %) and **Touch gestures** (`touch_gestures`, two-finger scroll and right-click, default `true`). **Pen barrel roll** (`pen_barrel_roll`, default `true`) passes on how far a stylus is turned, for pens that report it.
- **Mouse input method** (`mouse_mode`, default `auto`) chooses how this PC moves its mouse for a device. `virtual_mouse` plugs in a virtual USB mouse (relative motion, wheel with fine steps, horizontal scroll, five buttons, and absolute positions on a single display) that Windows and games read like a real one, polled every millisecond; `injection` uses Windows input injection, which some games and anti-cheat ignore and which raw input marks as injected. `auto` uses the virtual mouse when usbip-win2, the driver the setup installs with **USB audio and haptics**, is present, and injection otherwise. `vmouse` and `sendinput` are read as `virtual_mouse` and `injection`. When the virtual mouse cannot be plugged in, input falls back to injection and the log says why; with `virtual_mouse` chosen, the stream says so too. A game or device can choose its own method (see [Settings for one app or device](#settings-for-one-app-or-device)). [Virtual mouse](virtual-mouse.md) has the comparison with injection and how to measure it.
- **Touchpad gestures from devices** (`native_touchpad`, default `true`) offers devices the touchpad packets: a device with a physical touchpad (a tablet's keyboard cover, a laptop running Nightjar) sends its fingers, and this PC replays them on a virtual Windows precision touchpad, so Windows' two-finger scroll, three- and four-finger gestures and the touchpad settings work. It needs the same usbip-win2 driver; without it, or with the setting off, devices keep their touchpad as a mouse, and a device that sent fingers anyway gets a stream message.
- **Device-drawn cursor** (`client_cursor`, default `true`) lets a device draw the mouse cursor itself, so it moves without waiting for the video. It works with Desktop Duplication capture (`capture = ddx`) and with Rubylight's virtual display driver push (`capture = idd-push`, or `capture = auto` on a Rubylight virtual display) when the installed `rubylight-vdisplay` driver supports hardware cursor separation; with other capture or an older virtual display driver, the OS cursor stays in the video. `wgc_cursor_capture` (default `true`; config file only) controls whether Windows Graphics Capture composites the OS pointer into captured frames; setting it to `false` keeps Windows' hardware cursor plane active on physical monitors, at the cost of hiding the OS pointer in WGC video when no in-game cursor is drawn.
- `absolute_left_release_delay` (milliseconds, default `10`, at most `1000`; config file and device or app overrides only) holds a left-button release back that long after absolute mouse, touch or pen input, as Sunshine does, so a long press can right-click before the left click lands. Windows buttons act on the release, so every such click waits this long; `0` sends the release at once and gives up the long-press right-click.
- **Live monitor switching** (`Ctrl + Alt + Shift + F1`–`F12`): during a primary Moonlight/GameStream desktop or game stream (not in background mode, Remote Monitor, Input-Only, Nucleus Co-op, or configured single-window capture, by a device allowed keyboard input and while the couch menu is closed), pressing `Ctrl + Alt + Shift + F1` through `F12` switches capture live between currently active displays (ordered naturally with `\\.\DISPLAY1`, `\\.\DISPLAY2`, … first) without disconnecting or tearing down the stream. Out-of-range keys and unavailable displays do nothing; when an exclusive virtual display hides all other monitors, only `F1` exists. If the selected display disappears mid-stream, capture returns automatically to the stream's prepared display. Modifier keys pass through so held keys never stick, while the matched `F1`–`F12` press and release are swallowed.

## Controllers

**All settings → Sound & controls → Controllers → Controller type** controls which virtual controller games see. Standard profiles use the VHF gamepad driver included in the installer. Composite DualSense waveform haptics and native Steam Deck controllers use the optional usbip-win2 driver, bundled in the installer as **Steam Deck and DualSense USB audio and haptics**.

`gamepad = auto` matches each client's controller. PlayStation clients get a DualSense, the only pad with adaptive triggers; it also carries motion, battery, touchpad, lightbar and rumble. A game's trigger effects reach the player only if the client forwards them to a real DualSense. A client's Switch 2 Pro Controller gets a Switch 2 Pro Controller when usbip-win2 is installed (see below); other Nintendo clients get a Switch Pro. Other clients get an Xbox Series pad, or a DualSense when they have motion sensors or a touchpad and `motion_as_ds4` or `touchpad_as_ds4` is enabled. Both preferences default to enabled, so a Steam Deck reporting motion gets a DualSense. A touchpad never makes a DualSense of a controller that also announces grip or stick touch, as Nightjar's on-screen Steam Controller controls do (older versions announced a touchpad with them): a DualSense has none of their back buttons or grips, and games that read only Xbox controllers would lose the controller. Its motion sensors still make it a DualSense. The exception also reaches a physical controller of another type with a touchpad of its own while it shares player 1 with those controls: its touchpad cannot be told from the one older versions announced, so it plays as an Xbox Series pad unless its motion sensors select a DualSense. When the stream's app starts through Steam and Steam was running as such a controller connected, it gets a Steam Controller instead (see **Steam Controller** below).

Some games read the controller's name rather than its reports. The VHF DualSense reports the virtual gamepad driver's name and has no USB parent, so such a game can treat it as an unknown controller and the camera or cursor can drift with no input. For that game, choose **DualSense with waveform haptics (USB/IP)** in its app settings, which publishes Sony's USB identity (`054C:0CE6`) and needs usbip-win2, or choose **Xbox Series**. Automatic is unchanged; this is a per-game choice, not a reason to change every controller.

`vhf_xbox`, `vhf_xbox_one`, `vhf_ds4`, `vhf_ds5` and `vhf_switch` give every client that pad: `vhf_ds5` a DualSense, `vhf_ds4` a DualShock 4 without adaptive triggers. Logs name the profile for each connected controller.

**Steam Controller** (`gamepad = vhf_steam`) gives every client a 2026 Steam Controller (`HID\VID_28DE&PID_1302`), which Steam drives as the real one: both trackpads, back grips, capacitive grip and stick touch, motion and battery. A client with two touchpads has one per pad; a single touchpad is split into a left and a right pad. A client that has a real Steam Controller and says so gets Steam's pad haptics and settings writes for it, and its explicit pad and trigger clicks and firmware attributes reach the virtual one; any other client gets rumble made from the haptics, and its virtual controller reports firmware Steam does not offer to update. `forward_rumble` withholds both kinds of haptics. A Steam Controller client keeps the virtual Steam Controller rather than a Steam Deck. With `gamepad = auto`, a controller carrying Nightjar's on-screen Steam Controller controls (grip or stick touch on a controller that is no PlayStation, Nintendo or Steam controller) gets this Steam Controller only when the stream's app starts through Steam (the Steam Big Picture entry, an app whose command or detached command is a `steam://` link or runs `steam.exe`, such as `steam.exe -applaunch 570`, or a game imported from the Steam library), Steam was running as the controller connected, and the driver has the profile. A virtual Steam Controller has no Xbox controller path of its own: games see it only through Steam Input, which applies to the games Steam starts, while Steam gives every other program its desktop layout. Any other app, the Desktop included, keeps the Xbox-type pad, and so does a Nucleus Co-op stream, whose game Nucleus Co-op starts itself, a Steam game's too. So does a game from Playnite's library, one from its Steam library included: Playnite starts it, and how is up to Playnite. Steam starting later changes nothing until the controller connects again; when a Steam app gets no Steam Controller because Steam was not running or the driver is older, the stream says why. Never start a controller firmware update from Steam while streaming: it would target the virtual controller, not the real one. The profile needs the virtual gamepad driver from this release; with an older driver the stream says the profile is unavailable.

**Xbox 360 (ViGEmBus)** (`gamepad = vigem_x360`) gives every client, Steam Decks and co-op and background streams included, an Xbox 360 pad on [ViGEmBus](https://github.com/nefarius/ViGEmBus/releases), which you install yourself: it appears as a USB device (`USB\VID_045E&PID_028E`), for tools that look for USB controllers and may not see a VHF pad, which Windows lists only as a HID device. ViGEmBus is retired upstream, with no more updates, and this pad has no motion, touchpad or battery, so choose it only when a tool needs it. Without ViGEmBus the host never swaps in another pad: controllers stop working and the stream says why.

**DualShock 4 (ViGEmBus)** (`gamepad = vigem_ds4`) is the same for a PlayStation pad: every client gets a DualShock 4 on ViGEmBus, a USB device (`USB\VID_054C&PID_05C4`) that tools such as reWASD can see and remap, with its touchpad, gyro and accelerometer, battery, rumble and lightbar. A colour a game or tool gives the lightbar reaches the client's real controller where the client can set one, as with the other PlayStation pads; ViGEmBus reports the colour with every rumble, so the host sends it only when it changes. Back also clicks the touchpad, for controllers without a touchpad button, unless `ds4_back_as_touchpad_click` is off. It has no adaptive triggers; the DualSense types keep those. Co-op and background streams give each player ViGEmBus's Xbox 360 pad instead, since those games read Xbox controllers.

Earlier releases also offered Xbox 360 (`x360`) and DualShock 4 (`ds4`) through ViGEmBus. Rubylight changes those settings to `vhf_xbox_one` and `vhf_ds4` when it loads them, in the host configuration, app and device overrides, and configurations imported from Sunshine, Apollo or Vibepollo. ViGEmBus is used only for `vigem_x360` and `vigem_ds4`; otherwise an installed copy can be uninstalled.

### Switch 2 Pro Controller

A Nightjar client tells the host which controller it has (USB vendor and product). When that is a Switch 2 Pro Controller (`057E:2069`) and usbip-win2 is installed, Automatic attaches a virtual Switch 2 Pro Controller over USB/IP: the C button, both grip buttons (GL and GR), both sticks, gyro and accelerometer, battery, player lights and rumble back to the client. SDL 3 and Steam read it as the real controller, with Steam's own Switch 2 controller support. **Switch 2 Pro (USB/IP)** (`gamepad = usbip_switch2`) gives every controller one. Without usbip-win2, Automatic keeps the Switch Pro and the console says why; with `usbip_switch2` the controller does not work until the driver does. Moonlight and other clients, which do not say which controller they have, keep today's choice. Start the game after connecting the controller.

### DualSense waveform haptics

With a waveform-capable client and usbip-win2 installed on the host, Automatic can expose a DualSense with its matching USB audio endpoint. The explicit **DualSense with waveform haptics (USB/IP)** choice (`gamepad = usbip_ds5`) works with any client: it publishes Sony's USB identity and exposes the audio endpoint, while native actuator waveforms still need a client that supports them. Games can then send their native actuator waveforms alongside ordinary rumble and adaptive triggers. See [setup and current limitations](dualsense-haptics.md).

**Haptics from game audio** (`audio_haptics`, off by default) feeds such a client's DualSense waveform haptics made from the game's bass and impacts while the game sends it none, with `audio_haptics_strength` (0 to 200 %), `audio_haptics_curve` (`linear`, `soft`, `punchy`) and `audio_haptics_gate` (-80 to -10 dBFS). It needs no USB/IP and stops as soon as the game vibrates the controller itself. See [haptics from game audio](dualsense-haptics.md#haptics-from-game-audio).

**DualSense haptics strength** (`dualsense_haptics_gain`, 0 to 4 times, `1` by default) scales the waveforms a game sends to that controller's two actuators, and nothing else: ordinary rumble, the lightbar and adaptive triggers keep the game's own values, and controller speaker and headset sound are not scaled. A device or an app can set its own under Devices or Games, and a saved value takes effect from the next connection. See [haptics strength](dualsense-haptics.md#haptics-strength).

### Motion server for emulators (DSU)

**Motion server for emulators (DSU)** (`enable_dsu_server`, off by default) serves each streamed controller's gyroscope and accelerometer, buttons, sticks, triggers, touchpad and battery over the DSU (cemuhook) protocol, which Cemu, Dolphin, Citra, Yuzu and other emulators read for motion controls. In the emulator, choose DSU or cemuhook motion with server `127.0.0.1` and port `dsu_server_port` (26760 by default, 1024 to 65535). Controllers take slots 1 to 4 in the order they connect, from any streaming device, and leave them when they disconnect; a fifth controller gets none. The server starts with the host; changing these settings takes effect after a host restart. If the port is taken, the console says so and streams work without it.

The server listens only on this PC (`127.0.0.1`), where an emulator on the same PC finds it, and has no password: any device that reaches the port can read the streamed controllers' input, and pad data goes to whoever asks for it. For an emulator on another PC, turn on **Motion server on the local network** (`dsu_server_lan`, off by default); the installer's firewall rule for the host already covers the port. Turn it on only on a network you trust, because the server then accepts pad data requests from every device that can reach the host. At most 16 clients and four controller addresses per client are served, so a flood of requests cannot grow the server without bound or hold up controller input.

### Steam Deck

A Steam Deck can reach the host as a **real Steam Deck controller**: Rubylight serves the Deck's own USB controller (Valve 28de:1205) over USB/IP on the host's loopback address, and [usbip-win2](https://github.com/vadimgrn/usbip-win2) attaches it with its signed driver, so Windows sees a Steam Deck plugged into a USB port. Steam on the host then recognises a Steam Deck and applies the Deck's Steam Input layout, with both trackpads, the gyro, the back grips (L4, R4, L5, R5), the Steam and "…" buttons and rumble. Games see whatever Steam Input makes of it, as on a Deck.

- **All settings → Sound & controls → Steam Deck and back grips → Steam Deck controller** (`steam_deck_controller`): **Automatic** (`auto`, the default) attaches a Steam Deck when usbip-win2 is installed and Steam is running on the host when the controller connects; **Steam Deck** (`steam_deck`) attaches one whenever usbip-win2 is installed, even without Steam, where only SDL-based games see it; **Virtual controller** (`virtual_pad`) always uses the virtual DualSense or Xbox pad below.
- **Install USB audio and haptics support on the host.** The installer bundles usbip-win2 0.9.8.1 as the optional **Install USB audio and haptics support** component; install it when reconnecting USB devices is convenient. Setup can reconnect USB hubs and require a restart. Rubylight finds `usbip.exe` through its registered installation, `C:\Program Files\USBip`, or `PATH`. Nothing listens beyond `127.0.0.1`.
- If usbip-win2 is missing or the attach fails, the Deck falls back to the virtual pad, and the stream card says why when **Steam Deck** was chosen or an attach failed.

Moonlight passes on the Deck's own controls only when Steam Input is off for Moonlight on the Deck. With it on, Steam on the Deck turns the controls into a virtual pad first: the host still gets a Steam Deck with the buttons, sticks and triggers, but no gyro, trackpads or back grips, because Moonlight never receives them. On the Deck, open Moonlight's controller settings in Steam, choose to disable Steam Input, and reconnect. If the paired device's name says Steam Deck (SteamOS calls it `steamdeck`) and its controller arrives without a gyro, the stream card says this.

Moonlight sends trackpad touches from builds whose SDL reads the Deck's trackpads (SDL 3).

With the virtual pad (no usbip-win2, or **Virtual controller**), Moonlight's Steam controller with gyro gets a DualSense:

- **Gyro and accelerometer** are the pad's motion sensors.
- **Trackpads** share the pad's one touch surface: the left trackpad is its left half and the right trackpad its right half. Clicking the right trackpad is the touchpad click.
- **Back grips** (L4, R4, L5, R5): the virtual pads have no back buttons, so each grip presses what **All settings → Sound & controls → Steam Deck and back grips** sets for it: a face button, bumper, a fully pulled trigger, a stick click, Back, Start, Guide, a d-pad direction, the touchpad click or Share/Mute (`back_grip_l4`, `back_grip_r4`, `back_grip_l5`, `back_grip_r5`; values `a`, `b`, `x`, `y`, `lb`, `rb`, `lt`, `rt`, `l3`, `r3`, `back`, `start`, `guide`, `dpad_up`, `dpad_down`, `dpad_left`, `dpad_right`, `touchpad`, `misc`). They default to nothing, and pressing an unmapped grip shows a hint on the stream card. The same settings map an Xbox Elite's paddles (P1 is R4, P3 is L4, P2 is R5, P4 is L5) and a DualSense Edge's back buttons.
- **Steam and "…" buttons** become the PS button and the DualSense's mute button (the touchpad click on a DualShock 4), when Steam on the Deck lets them through to Moonlight.
- **Rumble and battery level** are passed on.

Setting `motion_as_ds4` and `touchpad_as_ds4` both off keeps a Deck's virtual pad an Xbox pad, without its gyro and trackpads.

## MoonDeck

[MoonDeck](https://github.com/FrogTheFrog/moondeck) works with Rubylight. It launches Steam games from the Steam Deck through Moonlight, with [MoonDeck Buddy](https://github.com/FrogTheFrog/moondeck-buddy) managing Steam on the host. You only need one host app for MoonDeck; you do not need to add each Steam game to Rubylight.

1. Install MoonDeck on the Steam Deck and [MoonDeck Buddy on the Windows host](https://github.com/FrogTheFrog/moondeck-buddy/wiki/Buddy-installation-guide). Keep Buddy running, pair it through MoonDeck's settings, and [pair Moonlight with Rubylight](getting-started.md#pair-a-device-and-start-desktop).
2. In Rubylight's **Games**, choose **Add manually** and add an app with **Name** set to `MoonDeckStream` and **Command** pointing to `"<BuddyInstallDirectory>\bin\MoonDeckStream.exe"`. Replace `<BuddyInstallDirectory>` with Buddy's actual installation folder and keep the quotes around the path.
3. Under the app's **Behavior**, turn off **Keep the stream when a launcher exits within 5 seconds** (`auto-detach`) and save. **Wait for every process the app starts** (`wait-all`) can stay enabled. These correspond to the options in MoonDeck's [host setup guide](https://github.com/FrogTheFrog/moondeck-buddy/wiki/Sunshine-setup).
4. In Buddy's `settings.json`, next to its executable on Windows, set `sunshine_apps_filepath` to the full path of Rubylight's `apps.json`, then restart Buddy. For a standard installed service, the JSON entry is `"sunshine_apps_filepath": "C:\\ProgramData\\Butterpollo\\config\\apps.json"`. For a portable or custom profile, use `apps.json` in the [active profile folder](getting-started.md#bring-an-existing-profile), unless `file_apps` points elsewhere. Buddy's automatic lookup looks for Sunshine and can otherwise find the wrong installation or no app list. See **Sunshine apps filepath** in [Buddy configuration](https://github.com/FrogTheFrog/moondeck-buddy/wiki/Buddy-configuration).
5. Select the Rubylight host in MoonDeck and use `MoonDeckStream` as its host app. The name must match the app saved in Rubylight.

### Controls with MoonDeck

Moonlight carries controller, keyboard and mouse input to Rubylight. MoonDeck launches a separate Steam shortcut for the stream, so configure the **running MoonDeck shortcut's** controller layout on the Deck; settings on the standalone Moonlight shortcut do not configure it.

- **Deck-side layouts.** Keep Steam Input enabled on the Deck for that shortcut and choose a gamepad layout, or edit it for the game. Map L4/R4/L5/R5 to buttons or keys, and map gyro or trackpads to mouse or stick movement as needed. Moonlight sends the resulting inputs; these mappings do not send the raw motion sensors, separate trackpad touches or back-grip identities to the host.
- **Community layouts.** In MoonDeck's **Game Session** settings, enable **Automatic title switch to AppId (MoonDeck app only)** to access the game's community controller layouts. You can also toggle **AppId as game title** in MoonDeck's right-side quick-access panel during a stream. With this enabled, use **Exit MoonDeck** in that panel to stop the session; Steam's left-side exit button does not work. Opening side panels can temporarily lose controller focus. These options and limitations are described in [MoonDeck's Game Session settings](https://github.com/FrogTheFrog/moondeck/blob/main/src/components/gamesessionview/gamesessionview.tsx).
- **External controllers.** MoonDeck's **Game Session → Selected Steam Input option → Disable Steam Input** lets Moonlight see the actual external controller, including supported motion input. MoonDeck documents this option for external controllers; do not assume it disables Steam Input for the Deck's built-in controls.

For **host-side Steam Input with the Deck's own controls**, follow the [Steam Deck controller setup](#steam-deck): install usbip-win2 on the host, use a client that exposes the required controls, and disable client-side Steam Input for the shortcut MoonDeck actually launches. Start Steam on the host before connecting when using **Steam Deck controller → Automatic**. This mode depends on the client sending raw controls; a working button layout alone does not confirm gyro, trackpad or back-grip passthrough.

If controls do nothing, check the paired device's **Controllers** permission under **Devices** and the console's stream warnings. Keyboard and mouse mappings also need their respective device permissions. See [input troubleshooting](troubleshooting.md#a-controller-or-other-input-does-nothing) for permissions and the VHF gamepad driver.

## Couch menu

The couch menu is a host menu drawn into the stream, so any Moonlight client can reach it ([design](couch-menu-design.md)). It opens by holding L3+R3 on a controller, pressing Ctrl+Alt+Backspace, or holding the top-left corner. These settings, in the console under Sound & controls › Couch menu, in the configuration file or in a device's or app's overrides, choose how it opens:

| Setting | Default | Values |
| --- | --- | --- |
| `couch_menu` | `true` | Off means no menu: no chord is watched and native clients are not offered it. |
| `couch_menu_open_with` | `controller,keyboard,touch` | Which ways open it; leave one out to turn that way off. |
| `couch_menu_controller_chord` | `l3+r3` | The buttons one pad holds, joined by `+`: `select`, `l3`, `r3`, `l1`, `r1`, `guide`, `x`, `y`, `paddle1` to `paddle4`, `touchpad`, `misc`. One button alone works, such as `select`. |
| `couch_menu_hold_ms` | `1000` | How long the pad holds the chord, 300 to 3000 ms. |
| `couch_menu_corner_hold_ms` | `1500` | How long a touch, pen or mouse button holds the top-left corner, 500 to 3000 ms. |
| `couch_menu_keyboard_chord` | `ctrl+alt+backspace` | `ctrl+alt+backspace`, `ctrl+alt+home`, `ctrl+alt+end` or `ctrl+alt+insert`. |

The pad must hold exactly the chord's buttons; sticks and triggers do not count, another button cancels the hold, and the same chord closes the menu. The game sees the chord's presses before the menu opens.

Moonlight clients keep some buttons for themselves, so the host refuses a chord that contains any of these:

- Start+Select+L1+R1, which quits the stream;
- Start, because holding it for 750 ms toggles mouse mode;
- Start+Select, which becomes Guide on pads without a Home button;
- Select+L1+R1+X, which shows the statistics;
- Select+Guide and Select+L1, which moonlight-qt and Moonlight Android turn into a clickpad press.

It also refuses A, B and the D-pad directions, because the open menu reads them: holding a chord with A to close the menu would also press the focused row, such as Disconnect.

`guide` is accepted with a warning: many clients hand Guide to their OS (Android TV's home, the Steam button, iOS), so the hold may never reach the host, and where it does, the Guide press reaches Windows too and opens Xbox Game Bar. A chord with `select` gets a warning when `back_button_timeout` (Hold Back to press Guide) is 0 or more and shorter than `couch_menu_hold_ms`: the host presses Guide before the menu opens. Set `back_button_timeout` to -1 or to at least the hold; a device's override of either setting counts too.

The keyboard chords leave out Ctrl+Alt+Shift, which Moonlight keeps for its shortcuts, and letters, which AltGr types on many layouts. The modifiers can be written in any order, so `alt+ctrl+home` is `ctrl+alt+home`. Holding the keys down does not toggle the menu again; let go of the key and press it again.

`couch_menu_open_with` and the four chord and hold settings can be set per device or app in their overrides, so a phone can open the menu by touch and a TV only by controller. A value the host refuses to save is refused with a message; one edited into the file by hand is reported in the host log and its default is used.

The menu offers Back to game, the [PC commands](#stream-menu-commands) the device may run, Disconnect (the game keeps running), End session and Close game. Each runs with the device's permissions as the console has them then, the same checks as the native API's session actions; End session, Close game and every PC command ask for a second press within 5 s. While the menu is open the game gets no input, and everything the pad, keyboard, mouse and touch held is released when it opens. B or Esc on the top page, the chord again, a tap outside the panel or Back to game close it. Nightjar and other native clients open and close it with `POST /api/native/v1/session/couch-menu` when the host lists `session.couch_menu`.

Input-only sessions and the read-back encode path (`wgc_direct_encoder_input = false`) have no picture the host draws on, so the menu stays closed there and the host log says why; so does a stream too small for the panel.

## Stream menu commands

A device with the **PC commands** permission (**Devices** → device → **Permissions**) lists commands it can run on this PC from its stream menu: **PC commands** on the **PC** page of Nightjar's Control Center, Artemis's server commands, and the rows above Disconnect in the [couch menu](#couch-menu). The list has two parts, in this order:

1. **PC commands from Settings** (`server_cmd`, under **Settings → Games → Commands from devices**): available in every app.
2. **The running app's own commands** (`menu-cmd`, the app's **Stream menu commands** panel): listed only while that app runs. Each has a name, a command line, an optional **undo** and **As administrator**. The app's commands run in its working folder with its environment, so they can use the same `$(SUNSHINE_…)` variables as its preparation commands.

An app's **Hide the PC commands from Settings** (`exclude-global-menu-cmd`, default off) lists only its own commands while it runs. An app with **Run devices' connect and disconnect commands** turned off (`allow-client-commands = false`) runs no PC commands at all.

**Undo.** When an app closes (quit from a device, End session, Close game, the game exiting or the host stopping), the undo of each of its menu commands that ran during that run runs once, the most recently run first, before the app's preparation undo commands. A command run twice is undone once. Commands from Settings have no undo: they belong to no app run.

A device runs a command by its place in the list, so a device that read the list before an app started or closed may be asked to reconnect: Nightjar and the couch menu check the name first and refuse a command whose place now holds another. A device may run one command a second. The couch menu asks for a second press within 5 s before it runs one.

The host checks an app's `menu-cmd` when it is saved: a list of at most 64 entries, each with a `name` and a `cmd`, an optional `undo` string and an optional `elevated` boolean. Apps imported from Foundation Sunshine keep their command `id`.

```json
"menu-cmd": [
  { "name": "Desktop pet", "cmd": "C:\\Tools\\pet.exe", "undo": "taskkill /im pet.exe", "elevated": false }
]
```

## Device connect and disconnect commands

Each paired device can run its own commands on this PC: **Devices** → device → **Commands**. **Connect** commands (`do`) run when that device starts streaming, **Disconnect** commands (`undo`) when its stream ends, including a stream that drops. Each command can run **As administrator** (`elevated`); otherwise it runs as the signed-in user. They run for every stream of the device, once per connection, without waiting for each other, and a disconnect command uses the environment its connect commands had, even if the app closed in between.

Commands can use `$(SUNSHINE_CLIENT_NAME)`, `$(SUNSHINE_CLIENT_UUID)`, `$(SUNSHINE_CLIENT_WIDTH)`, `$(SUNSHINE_CLIENT_HEIGHT)`, `$(SUNSHINE_CLIENT_FPS)` and `$(SUNSHINE_CLIENT_HDR)` (also as `APOLLO_…`), plus the running app's own variables. The width and height are the size the device asked for, which its display keeps when Maximum stream resolution caps only the picture. Typical uses: switch the room's lights or a TV input for one device, start a program only a handheld needs, change the PC's sound output for one device.

- **Run connect and disconnect commands** (the device's `allow_client_commands`, default on) turns a device's commands off without deleting them.
- **Run devices' connect and disconnect commands** in an app's **Behavior** (`allow-client-commands`, default on) skips every device's commands while that app runs; it also turns off [PC commands](#stream-menu-commands) for that app. Input-only connections (a second controller device) run none.
- The host checks both lists when they are saved, at most 64 commands each, each with a command line ([API](api.md)). A list in an imported or hand-edited state file that the host cannot read is reported in the host log, and the device streams without its commands, so no connect command runs without its disconnect command.

**Which commands run when.** Rubylight has five kinds of commands and one kind of notification; pick by the moment you need:

| Kind | Set in | Runs when | For |
| --- | --- | --- | --- |
| Preparation commands | `global_prep_cmd`, an app's `prep-cmd` | Before the app starts (`do`) and after it closes (`undo`), whichever device started it. A failing `do` stops the launch. | Getting the PC ready for any game: a display mode, a mod, a service. |
| Pause and resume commands | `global_state_cmd`, an app's `state-cmd` | When the app's stream resumes (`do`) and pauses (`undo`). | Pausing a game while nobody watches. |
| Device connect and disconnect commands | A device's `do` and `undo` | When that device connects and when its stream ends, for every app. | Things one device needs, whichever game it plays. |
| PC commands | `server_cmd`, an app's `menu-cmd` | When a device picks one in its stream menu; an app's undo runs when the app closes. | Actions on demand during a stream. |
| Detached commands | An app's `detached` | With the app, not waited for. | Helper programs that run beside a game. |
| Webhooks | **Advanced → Webhooks** | Devices pair, apps start and stop, streams begin and end ([Webhooks](webhooks.md)). | Telling another system; a webhook runs nothing on this PC. |

A program that a preparation command, its undo or a PC command's undo starts and leaves running keeps running once the command has ended; close it in the undo command if it should end with the stream. A preparation command that fails, and any command that is stopped or runs past its time limit, is ended together with everything it started.

## Close apps on disconnect

**Settings → Games → Close the app when the last device disconnects** (`terminate_on_pause`, default `false`) closes the running app after its last streaming device leaves. When off, the app stays running so a device can reconnect. Input-only connections do not keep the app running. The setting takes effect the next time an app starts, including apps started before Windows sign-in.

Each app's **Behavior → Close the app when the last device disconnects** offers **Use global default**, **On** and **Off**. Existing explicit choices, including imported choices, still override the global setting; select **Use global default** to make such an app follow it again. Apps without a saved choice follow the global default, including newly added and automatically synced games.

Closing an app runs its normal shutdown and cleanup; unsaved progress may be lost. This setting controls what happens when a device disconnects. Ending the stream when a game exits remains governed by app process tracking, **Keep the stream when a launcher exits within 5 seconds** and **Wait for every process the app starts**.

## Quick Suspend

**Settings → Games → Quick Suspend** (`quick_suspend`, default `off`) lets a device pause the running game and resume it later, also from another device, so the PC stays cool and quiet meanwhile. With **When a device asks** (`manual`), the **Power** page of Nightjar's Control Center and the console's Home page offer **Suspend game**: the game's own processes stop until **Resume**, the next stream of the game, another app replacing it, End session, Close game, the game's stop or the host's shutdown. The stream stays connected and shows the game's last frame. After its device disconnects, a paused game keeps its displays and session for the paused-display timeout (`dd_paused_virtual_display_timeout_secs`, 2 hours by default) instead of the usual few seconds, so it can be resumed later from the console or another device; when that runs out it is resumed and the session ends. Only the device that owns the session, one with Host control, or the console may suspend or resume.

Only the app's verified game processes and what they started are paused, children first. An anti-cheat running anywhere on the PC, whenever it started, refuses the whole suspend, as do a protected or system process, the host itself, guests and co-op sessions; launchers, their helpers and console hosts keep running. A refusal says why and changes nothing, and a process that refuses midway gets everything resumed again. A process that cannot be resumed stays in the journal: the console warns, the watchdog and the next start try again, and nothing new is paused until it runs. Leave it off for online games and games that disconnect when paused.

Before the first process stops, the host writes `quick-suspend.json` to the profile and starts a watchdog beside itself, outside the service's job: if the host crashes or is ended, the watchdog resumes the game, and the next host start resumes whatever is left (after a reboot nothing is). The watchdog logs to `logs/quick-suspend-watch.log`.

## Launch curtain

**Settings → Games → Launch curtain** (`launch_curtain`, default off) lets Nightjar keep the game's cover over the stream while a game starts, instead of the Windows desktop, store windows and splash screens. Only a launch that asks for it (`rlLaunchCurtain=1`) gets one; Moonlight, other clients, guests and co-op players see the stream as before. The stream runs underneath the curtain the whole time: the curtain adds no delay to it.

While a curtain is up the host looks at the PC four times a second, instead of every 2 seconds, and lifts the curtain once the game's window has been in front for two looks. It brings a minimised game, or one behind its store's window, to the front as before (issue #131), just sooner. A launcher that wants a sign in or an update (Steam, Epic Games, the EA app, Ubisoft Connect, the Xbox app, Battle.net, GOG Galaxy, the Riot Client) and Windows' administrator prompt turn the curtain into a card with **Show PC screen**; the host never clicks or types into them. The curtain always lifts: when the launched app closes, when the device shows the PC's screen, and 45 seconds after the launch whatever the PC shows, with a line saying the game is still starting. A launch that starts no game window (the desktop, a launcher's own window, a Playnite or background launch) and a resume have no curtain.

## When a Playnite game closes

The stream of a tracked Steam, launcher, or Playnite game ends once no process in the game's folder has run for **Game exit grace delay** (`game_exit_grace_secs`, default `5` seconds, range `0` to `60`, under **Settings → Games › App behavior**). The wait keeps the stream open while a launcher hands over to its game or a game restarts itself; until it is over, the stream shows the desktop. Lower it to leave sooner, or set `0` to end the stream at the first check after the game closed; raise it if a stream ends while a game is still starting. It applies to the next game started.

**App shutdown timeout** (`exit_timeout`, default `10` seconds) is a different wait: how long an app gets to close cleanly when you manually quit it before Rubylight forces it closed.

## Playnite launch focus

When launching a Playnite game or fullscreen menu, Rubylight can bring its window to the front so controller input reaches it. Under **All settings → Games › Playnite launch focus**, **Confirm game focus** (`playnite_focus_attempts`, default `3`) sets the number of successful focus confirmations. Rubylight checks once a second, for at most **Stop focusing after** (`playnite_focus_timeout_secs`, default `15` seconds).

If launch keeps interrupting a window you are using on the host, set **Confirm game focus** (`playnite_focus_attempts`) to `1` to stop after the first confirmation, or set either numeric limit to `0` to disable focus management. Stopping early lets a launcher or splash screen take focus back; increase the timeout when a slow launch otherwise leaves the game behind another window. Save and launch again to apply these settings.

## ROM folders

Alongside Steam, Epic, GOG, Game folders, and Playnite sync, you can scan generic folders of emulated ROM files using **ROM folder profiles** (`library_rom_profiles`) under **Games → Where your games come from → ROM folders** (or **All settings → Games → ROM folders**). Each profile defines a name, an emulator `.exe`, a CLI arguments template containing `{rom}`, a ROM directory, file extensions (for example `.nsp, .xci, .iso, .chd, .gba`), and optional subfolder scanning.

Discovered ROMs appear in your library with common region, language, and version tags (such as `(USA)`, `[!]`, `(v1.0)`) stripped for display titles and SteamGridDB cover lookups, and launch the emulator directly with `{rom}` safely quoted as a single argument. Playnite sync remains separate and unchanged; if Playnite already manages a game with the same title, Rubylight avoids duplicating it.

## Launch focus

A game that switches the streamed display to another exclusive-fullscreen resolution can be left minimised, or behind the Steam window that started with it: the stream then shows a quarter of the game, or the desktop, until the game is clicked in the taskbar. For the minute after a launched game's window first appears, Rubylight brings it back to the front the way that click does, at most three times, three seconds apart. It never takes the front from a program you opened on the PC, and it leaves a [background stream's](#background-streaming) game alone. There is no setting: it is part of launching a game.

## Radeon settings per game

An app can ask for graphics driver settings while it runs, on Radeon and on NVIDIA graphics cards. On the app's page in **Games**, **Graphics driver → Driver preset** picks a profile:

| Profile | Writes on Radeon | Writes on NVIDIA |
|---|---|---|
| Competitive | Radeon Anti-Lag on | Low Latency Mode at Ultra |
| Smoothness | Frame Rate Target Control on, at the stream's frame rate | Max frame rate at the stream's frame rate |
| Quality | Anisotropic filtering on and the driver's "enhance application settings" anti-aliasing | 16x anisotropic filtering and high-quality texture filtering |
| Custom | Up to 24 settings you list (ids as in `GET /api/native/v1/radeon`; a feature's `.enabled` toggle goes first) | The same |

Each preset lists both drivers' settings, and the host writes only those of the driver it streams with.

The table is `rust/core/src/radeon_profiles.json`. The app stores the choice as two top-level keys of the app, `radeon-profile` and, for Custom only, `radeon-settings` (an object of setting ids and values, such as `{ "anti_lag.enabled": true }`). The host refuses to save an unknown profile, `radeon-settings` with any profile but Custom (or Custom with none), an id that is not lower-case words joined by dots, a value that is not a boolean, a whole number or a short text, or more than 24 custom settings. At launch the host applies the settings through the Radeon control path of the Session API (validated, journaled, read back, undone on failure), and restores them with the other Radeon changes when the session ends or the host restarts after a crash. The app's config is the administrator's consent, so the device needs no Host control for its game's profile; the device's own Radeon writes (the Session API's panel) still do. The settings are written on a thread of their own, so a launch never waits for the driver, and a game launched from another device first has the earlier device's settings put back, so the new profile's originals are the PC's own. Starting another game on the same device puts back only the settings the earlier profile wrote, not what the device changed itself; Disconnect keeps the profile, and it goes with the session's end (or a launch that never connects). A setting the GPU does not list is refused before anything is written, a profile that follows the stream's frame rate is refused when the launch states none, and both are reported in the session's `radeon_profile.message` and in the host log; the game still starts.

## Managed game files

Some games and mods keep a frame limit or similar setting in an `.ini` file of their own: OptiScaler's `FramerateLimit`, for example. An app can have the host set such keys for a stream and put them back when the session ends. On the app's page in **Games**, the **Managed game files** panel lists them as rows of file, section, key and value. A device can have its own rows in the **Per device** panel ([one game on one device](#one-game-on-one-device)).

The app stores them in `game-files`, a list of up to 32 entries:

```json
"game-files": [
  { "path": "OptiScaler.ini", "section": "Framerate", "key": "FramerateLimit", "value": "{stream_fps-1}" }
]
```

**What the fields hold**

- **`path`.** An existing `.ini` file. A relative path starts in the app's working directory, else in its program's folder.
- **`section`.** The name between `[` and `]`. Leave it empty for keys before the first section.
- **`value`.** Fixed text or a number, or `{stream_fps}`. `{stream_fps}` is the stream's frame rate rounded to a whole number, as for RTSS. It takes an optional whole offset, so `{stream_fps-1}` writes 119 for a 120 fps stream.

**What the host changes**

Only the listed keys change. Every other byte of the file stays as it was, including line endings, a byte order mark, comments and key order. Files in UTF-8 or UTF-16 with a byte order mark are read. Section and key names are matched without regard to case, and the first match counts.

If the file, the section or the key is missing, the host logs a warning and the game still starts. The host never adds a key.

When a frame-limit key (a name with `fps`, `framerate` or `limit`) gets a value other than the host's RTSS frame limit, the host logs a warning: two limiters at different rates cap the game at the lower one.

**When**

The keys are written for a stream from a device, just before the game starts. A launch from the console writes none. The original values go back:

- when the session ends: End session, Close game, or the disconnect grace period running out;
- when the device is unpaired or disabled;
- when the host shuts down;
- at the next start after a crash.

Disconnect keeps them for the suspended session.

**How the restore works**

Before the file is written, the original value of each key and the value written are recorded in `game-files-journal.json` in the config folder. A restore puts the original back only while the key still holds the host's value. A value you changed in the meantime (in the game's own menu, for example) is yours and stays. Restores run on a thread of their own, so a slow file never holds up a session. A restore that fails stays in the journal and is retried: within 5 seconds of a sign-in when nobody is signed in to Windows, otherwise after 30 seconds and then less often, and again at the next start. A game folder deleted since takes its entries with it. When another device's stream changed the same key and its restore is still pending, that restore runs before the new stream writes.

**Which files the host writes**

The host runs as SYSTEM, but it reads and writes game files as the signed-in Windows user, so a link put in a game's folder cannot lead it to a file the user could not change. With nobody signed in, nothing is written, and restores wait. A file the user may not change (often the case under `Program Files`) is skipped with a warning. It writes only:

- an existing `.ini` file of at most 1 MiB;
- inside the app's working directory, its program's folder or its Steam install folder, after every link and junction is resolved.

It refuses:

- `..` in a path;
- network and device paths;
- a link or junction that leads outside these folders;
- a drive's root or the Windows folder as an app's folder.

The host checks the files when the app is saved and again at every launch. While it reads and writes a file, it holds the folders from the app's folder down to the file open, so none can be swapped for a link meanwhile. A file is written to a temporary file beside it and swapped in, so the game never reads a half-written file, and the file keeps its permissions and attributes. A read-only file is not changed.

## Game settings per device

A game's own settings files, such as its resolution and quality, can be kept for each device: the TV keeps its 4K settings and the handheld its 1080p ones ([#72](https://github.com/RamazanKara/Rubylight/issues/72), [#69](https://github.com/RamazanKara/Rubylight/issues/69)). On the app's page in **Games**, the **Game settings per device** panel lists the files with **Add settings file**. The app stores them in `game-settings-files`, a list of up to 16 full paths, such as `%LOCALAPPDATA%\Game\Saved\Config\GameUserSettings.ini`. `%LOCALAPPDATA%`, `%APPDATA%`, `%USERPROFILE%` and other variables of the signed-in Windows user work. A path starts with a drive letter; `..`, folders, network and device paths are refused when the app is saved. The host does not find a game's settings files by itself.

- **At launch.** When a device starts the game, the host keeps the PC's own files and puts that device's saved copy in their place. A device's first launch keeps the files as they are.
- **When the app stops** (End session, Close game, the game exiting), the files, with whatever the game changed, are saved as the device's copy and the PC's own files go back. While one of the game's processes still runs (a launcher kept it open, or the host restarted), nothing is put back until it closes, or until you press **Put back now** in the panel. After a host restart, a game it left running is shown to the devices as the running game, so any device can quit it; the files go back when it closes. An app that starts its game with detached commands puts the files back when the stream ends, even if the game still runs.
- **Continue here.** When another device takes the game over and its stream runs, the files as they are then are saved as the previous device's copy, and what the game holds when the app stops is saved for the new device. The files stay in place under the running game.
- **Failures.** A missing, locked or unreadable file, or one larger than 16 MiB, stops the launch with the reason before the game starts. A file cannot be both a [managed game file](#managed-game-files) and a per-device settings file.
- **Where the copies live.** The PC's files and every device's copies are kept in the `game-settings` folder of the host's config folder, with a journal that lets the host finish a swap a crash interrupted. A device's previous copy stays beside its new one, and the last three PC files put back stay as backups. The panel shows which devices have a copy.

The host reads and writes the files as the signed-in Windows user, as for managed game files.

## Neural Rendering

**Neural Rendering** is a game's **Frame generation** switch on its page in **Games**, and on a paired Nightjar device (Android's game menu, the desktop game page) whose device has **Host control**. It puts a third-party frame generation mod into the game's folder and takes it out again: turn on DLSS frame generation in the game, and the mod takes its place, also on GPUs without NVIDIA's own frame generation. Its effect on frame rate and delay is not measured. Final Fantasy XVI's first launch after turning it on spent about 10 minutes compiling its shaders; that launch also followed a driver update, so how much of the wait comes from frame generation is not measured. It is off for every game. Leave it off for online games: one may treat a mod as cheating.

- **Requirements.** AMD Radeon RX 5000 and newer graphics (RDNA, the Radeon 780M among them) or NVIDIA GeForce GTX 16, RTX 20 and newer, and the Microsoft Visual C++ 2015-2022 Redistributable (x64), in Windows or beside the game's program; the switch sees it as soon as it is installed. The GPU Rubylight streams with counts first. When only another GPU of the PC qualifies, such as a laptop's NVIDIA card beside the integrated graphics that drive its display, the switch names that GPU and says frame generation runs when the game renders on it: Rubylight can't tell which GPU a game renders on. When Rubylight can't find the GPU it streams with, the PC's other GPUs still count, without that note. When Rubylight can't identify a GPU, the switch says so instead of guessing. Intel graphics are not offered. Without the Visual C++ runtime, the switch and the devices say to install it on the PC.
- **Games.** Only games that ship DLSS frame generation: `nvngx_dlssg.dll` or Streamline's `sl.dlss_g.dll` in the install or beside the game's program. Games with a known anti-cheat in their install, games Steam lists Valve Anti-Cheat for, and games that carry another upscaler or frame generation mod are refused. The game page and a Nightjar device say so, and grey out the switch, before you turn it on.
- **First use.** A notice explains that the mod is not made or endorsed by AMD or NVIDIA and that an online game may still treat a mod as cheating; **Cancel** is the default. The switch turns on and off only while nothing is streaming: a streamed game may hold the mod loaded.
- **First launch.** Final Fantasy XVI's first launch after turning it on once spent about 10 minutes compiling its shaders before the title screen, on a Radeon RX 7900 XT, right after a driver update; a later first launch after turning it on again compiled for 16 seconds. How much of a long wait comes from frame generation (the mod presents the GPU to the game differently) is not measured.
- **Download.** The host downloads one pinned release from its authors' GitHub release, about 14 MB, and checks it against the pinned and the published checksums. It never updates by itself. [Privacy](privacy.md#third-party-services) lists what GitHub receives.
- **Where it goes.** Beside the game's own program, never a launcher's. When the host cannot tell which program is the game, the page asks for the game's `.exe`, and a device says to choose it in the console. A game that already has OptiScaler, installed by the user, gets only the frame generation add-on, and the three `[FrameGen]` values it changes in `OptiScaler.ini` are put back exactly on removal. A game that uses only Vulkan loads it as `winmm.dll` or `version.dll`, never `dxgi.dll`. It never overwrites a file.
- **Removal.** Turning the switch off, or deleting or uninstalling the game, removes the files Rubylight put there and what frame generation writes into its own folder while a game runs (its logs and its copy of the Vulkan loader); the settings files it put there go however they were changed. A file changed since, anything someone else put in a folder Rubylight made, and a folder Rubylight made that a program still holds open are left, and the page names them. Turning the switch on again over such a folder takes it over when only frame generation's own files and its settings are in it, and otherwise names what is in the way, saying which files an earlier install left. Settings it finds there are yours: frame generation uses them as they are, and turning it off leaves them, with the folders around them, and names them. A folder on a drive that is not connected is retried every 10 minutes. A game that is running holds frame generation's files: turning it off then changes nothing in the game's folder and says to close the game.
- **The earlier neural upscaling.** Rubylight 3.0's neural upscaling is no longer offered. A game that still has it shows it on its page with **Remove**, which takes out only the earlier upscaling and leaves frame generation as it is; turning frame generation on removes it first, once the game has passed every check frame generation's install makes: a game that is refused keeps the earlier upscaling as it was. When its removal would leave something in the game's folder (a file of it that changed since, or anything else in its folders), turning frame generation on changes nothing and names it: move it out and turn it on again. The host deletes that upscaling's own download (about 1 GB) when it starts; game folders keep their copies until you remove them.

## Background streaming

Background streaming lets a device play while someone keeps using the PC, for
example a child gaming on a tablet while a parent works at the desk
([#43](https://github.com/RamazanKara/Rubylight/issues/43)). Turn on
**Devices → (device) → Play in the background → Stream in the background**
for every stream of that device (`background_stream`), or **Games → (app) → Behavior → Stream in the
background** for one app (`background-stream`). Either one is enough; it applies
from the next launch.

Nucleus Co-op runs every background stream: the game runs as a
[Nucleus Co-op](nucleus-coop.md) instance whose window is captured on its own,
away from the PC's monitors. There is no mode to choose; a `background_mode`
line an earlier build wrote reads as Nucleus Co-op. A background launch
Nucleus Co-op cannot run, such as a game with anti-cheat, is refused with the
reason and never streams the PC's monitors instead.

A background stream:

- **Leaves the PC's displays alone.** The PC's monitors, layout and primary
  display stay as they are, and the PC user keeps the keyboard and mouse
  focus.
- **Accepts only controllers from the device.** Its keyboard, mouse, touch and
  pen would type and click into whatever the PC user has focused, so they are
  off, as is the clipboard. The virtual controllers work as usual.
- **Streams only the game's sound** ([Game-only audio](#game-only-audio)), so the
  PC user's calls and music stay private. The game plays on a virtual device,
  so it stays off the PC's speakers, even when the device asks to play audio on
  the PC: that setting still applies to its normal streams. Without a virtual
  device the game stays audible on the PC and the stream warns.

A game needs no handler from Nucleus Co-op's handler hub for this: without
one, the host writes its own one-player handler. The app's command must be the
game's .exe or a Steam link; a Steam game starts with its Steam app id, so it
doesn't restart through Steam, and a game the Epic Games Launcher installed
starts with the arguments that say which game it is, without its sign-in, and
none of its launcher's own options (the app's arguments can add them). A game
that insists on that sign-in may still restart on the PC's monitor, and the
stream says so. Other launchers' links, launchers' .exe files,
games with anti-cheat and games on a network share are refused, and some games
pause anyway when their window is not
in front ([Games without a handler](nucleus-coop.md#games-without-a-handler)).
Co-op still needs a hub handler. Nucleus Co-op needs the host running as the
Windows service; co-op, hub handlers and games that need administrator rights
also need an administrator account signed in on the PC
([Without administrator rights](nucleus-coop.md#without-administrator-rights)).
[Nucleus Co-op](nucleus-coop.md) has the install, the limits, and co-op for
several devices at once. Two settings under
**All settings → Games → Play together** shape it:
**Nucleus Co-op folder** (`nucleus_path`, the folder you unpacked Nucleus
Co-op 2.4.2 into, checked at each launch; empty: an earlier Rubylight's
install, if any) and **Co-op players** (`nucleus_coop_players`, default
`4`; the game's handler and the free controller slots can allow fewer). Which
devices may join a co-op game is the per-device **Can join co-op games**
(`coop_join`); a device that may launch apps may join until you take it away.

### Background streaming from a Hyper-V VM

When the device needs keyboard, mouse or focus-dependent games, run Rubylight
inside a Windows 11 virtual machine instead. Hyper-V GPU partitioning (GPU-PV)
shares the host's Radeon with the VM, and AMF encoding works there, so the VM
is an ordinary Rubylight host with its own session, input and focus while
the PC user keeps the physical desktop.

1. On the host (Windows 10/11 Pro or Enterprise), enable Hyper-V and reboot:
   `Enable-WindowsOptionalFeature -Online -FeatureName Microsoft-Hyper-V -All`.
2. Create a Generation 2 VM with Windows 11, turn off checkpoints and dynamic
   memory, and give it at least 4 cores and 8 GB.
3. With the VM off, add a GPU partition from an elevated PowerShell:

   ```powershell
   $vm = "Rubylight"
   Add-VMGpuPartitionAdapter -VMName $vm
   Set-VMGpuPartitionAdapter -VMName $vm -MinPartitionVRAM 80000000 -MaxPartitionVRAM 100000000 -OptimalPartitionVRAM 100000000 -MinPartitionEncode 80000000 -MaxPartitionEncode 100000000 -OptimalPartitionEncode 100000000 -MinPartitionDecode 80000000 -MaxPartitionDecode 100000000 -OptimalPartitionDecode 100000000 -MinPartitionCompute 80000000 -MaxPartitionCompute 100000000 -OptimalPartitionCompute 100000000
   Set-VM -VMName $vm -GuestControlledCacheTypes $true -LowMemoryMappedIoSpace 1GB -HighMemoryMappedIoSpace 32GB
   ```

4. Copy the host's AMD driver into the VM: the `C:\Windows\System32\DriverStore\FileRepository\u0*.inf_amd64_*`
   folders of the installed Radeon driver go to
   `C:\Windows\System32\HostDriverStore\FileRepository\` in the guest, and
   the `amd*` DLLs from the host's `C:\Windows\System32` (including
   `amfrt64.dll`) go to the guest's `C:\Windows\System32`. Do not install
   Adrenalin in the guest. Repeat this after every host driver update.
5. Start the VM, install Rubylight in it and pair the device with the VM's IP
   address. Use an external virtual switch so the device reaches the VM
   directly. Rubylight's virtual display gives the VM a screen to capture.

Games with anti-cheat that refuses virtual machines will not start in the VM.

## Covers from SteamGridDB

**Settings → Games → Covers → SteamGridDB API key** (`steamgriddb_api_key`, unset by default) fetches a 600x900 cover from [SteamGridDB](https://www.steamgriddb.com/) for each app that has none. The cover becomes the app's own, so Moonlight, Nightjar, the browser player and the console all show it through the host's usual cover path. Create the key in your SteamGridDB account's preferences and paste it here; the key is yours, and SteamGridDB's terms of use apply to your use of it and of its images.

- **Which apps.** Only an app without a cover, or with Steam's placeholder logo, gets one, and only once. A cover you chose, a launcher's cover and Playnite's are never replaced. The app remembers that its cover came from SteamGridDB (`steamgriddb-cover`), so a launcher or Playnite sync that later finds its own cover for the game replaces it, and a SteamGridDB cover you clear or replace is never put back.
- **How an app is found.** By its Steam app ID when it has one (a Steam app, or a `steam://rungameid/` command), then by its name: SteamGridDB's search must return a game of the same name, ignoring case and punctuation, or one whose name begins with the app's name as whole words or the other way round. A name that matches no game gets no cover rather than a wrong one. Only static PNG or JPEG grids of 600x900 are taken, without images tagged NSFW, humor or epilepsy, the best-voted first.
- **What it sends.** The key, in the `Authorization` header of the API requests only, and the names or Steam app IDs of the apps it looks up. Images are downloaded from SteamGridDB's own servers without the key, and only an image whose first bytes are a PNG's or a JPEG's, and that the server did not label as something other than an image, becomes a cover.
- **When.** Off the request path, from the host's 30-second housekeeping loop: at most eight apps per pass, 1.5 seconds between requests, a pass when the library or settings change and otherwise every ten minutes while apps still miss covers. An app whose lookup failed (no game found, a request SteamGridDB refused for that app, an image that is not one) is asked about again after ten minutes, an hour, then once a day, and the pass goes on with the next app. When SteamGridDB answers 429 (too many requests), every lookup waits as long as its `Retry-After` asks, at least a minute, or else twice the last wait up to an hour, and the next pass runs as soon as the wait is over. No answer, a server error or a 403 pauses every lookup five minutes, and the app it happened to waits as after a failure, so the next pass starts with the app after it. A refused key (401) stops the lookups until the key changes, and the console shows a warning on Home meanwhile. Failures are logged with the app's name, never the key, and never hold up the library.
- **The key is a secret.** The console saves it in the profile's `credentials` folder (`credentials\steamgriddb_api_key`), which the service keeps to SYSTEM and Administrators, not in `sunshine.conf`, which every local user can read. The console shows a saved key as `********`, and sending that back keeps it. It is never logged, and a [settings backup](#settings-backup-and-restore) holds it only with secrets. A key typed into `sunshine.conf` by hand works too. When the host runs as the service (SYSTEM), it moves to the `credentials` folder at the next start or the next save on the Settings page; until then, and on a host that does not run as SYSTEM, every local user can read it there. Emptied, no more covers are fetched; covers already fetched stay in the profile's `covers` folder as `sgdb_<app id>.png`.

Covers only: the host has no place for SteamGridDB's heroes, logos or icons. The images are made by SteamGridDB's community and served by SteamGridDB; its terms of use ask applications for no on-screen credit, so the console names it only in this setting.

## Guests from other devices

A second paired device that joins the game another device plays (Nightjar's **Join**, or a Moonlight client starting or resuming the running app) becomes that device's guest: the same picture and sound with an encoder of its own, its own controller, and the keyboard and mouse only if granted ([Guests from other devices](multiclient.md)). Two settings under **All settings → Games → Play together** shape it:

- **When another device joins the running game** (`guest_join`, default `off`). **Off** streams it beside the game with its device permissions, as before guests: one person moving between their own devices needs no answer. **Ask the player** waits up to 45 seconds for the device playing, or the console's Home, to let it in. **Let in without asking** admits it at once. A friend's device paired from an [invite](multiclient.md#invite-a-friend-over-the-internet) is always asked about, whatever this says.
- **What a guest may do** (`guest_permission`, default `controller`). **View only**, **Controller**, or **Controller, keyboard and mouse**. This is used when nobody chooses for the guest; the player can change it for each guest.

Both apply to the next join. Guests changed in the console or Nightjar take effect at once.

## Settings for one app or device

Open an app in **Games** or a paired device in **Devices** to set its display, HDR and other overrides. Leave an override unset to inherit the host configuration.

For general configuration overrides, Rubylight applies **host settings → device overrides → app overrides → the app's overrides for that device**. Only supported stream, input, display and encoder keys are accepted; host-wide network, identity and path settings cannot be overridden per stream.

Display selection has dedicated rules: a device's explicit virtual-display mode takes priority over the app's mode, and its **display mode** (`WIDTHxHEIGHTxREFRESH`) overrides the host's resolution/refresh policy. This does not change the frame rate requested for the encoded stream.

### One game on one device

An app can have settings of its own for one paired device, such as a 60 fps frame limit on the TV and 120 on a handheld. On the app's page in **Games**, the **Per device** panel adds a paired device and sets its **Stream preset**, **Frame limit** (`frame_limiter_fps_limit`, 0 for the stream's frame rate), **What to stream** (`capture_window`: the display or [the game's window](#the-apps-window-in-place-of-a-display)), **Radeon preset** and [managed game files](#managed-game-files). "Same as the game" leaves the app's own setting in place.

The app stores them in `device-overrides`, an object keyed by the device's id (its uuid in `GET /api/clients/list`). Each block holds the app's own keys for that device: `config-overrides`, `radeon-profile` with `radeon-settings`, and `game-files`.

```json
"device-overrides": {
  "0123abcd-...": {
    "config-overrides": { "stream_preset": "reference", "frame_limiter_fps_limit": 60 },
    "radeon-profile": "smoothness",
    "game-files": [ { "path": "OptiScaler.ini", "section": "Framerate", "key": "FramerateLimit", "value": 60 } ]
  }
}
```

The block wins everywhere the host resolves a stream's settings: **the app's block for the device → app → device → host**.

- **General settings.** A key of the block's `config-overrides` replaces the app's; an empty value leaves the app's.
- **Radeon profile.** A `radeon-profile` in the block, `""` for Off, replaces the app's profile together with its settings.
- **Game files.** An entry replaces the app's entry for the same file, section and key; the block's other entries are added.

The host checks a block when the app is saved, as it checks the app. It refuses:

- a key a block cannot hold;
- a host-wide setting, such as a port or a path;
- an unknown preset or Radeon profile;
- a game file entry the host would not write.

A block for a device that is not paired, or no longer paired, is kept and ignored. The console shows it as such, and it applies again if a device with that id pairs.

### Display choice from the client

A client can choose, for one stream, what the PC's displays do. [Nightjar](https://github.com/RamazanKara/nightjar) sets it per PC under **PC settings… → Display on the PC**. The client sends `hostDisplay` with `/launch` or `/resume`:

| `hostDisplay` | What the stream gets |
| --- | --- |
| `exclusive` | A virtual display, and the PC's other displays switch off for the stream. |
| `extended_primary` | A virtual display beside the PC's displays, made the primary display so games open on it. |
| `extended` | A virtual display beside the PC's displays; the primary display stays as it is. |
| `extended_isolated`, `extended_primary_isolated` | The isolated layouts of **Virtual display layout**. |
| `physical` | No virtual display; the stream shows the physical display the host and app settings select. |
| missing, `default` or anything else | The host decides from its settings, as for an older client. |

The choice comes before the host, device and app settings for virtual display mode and layout, including a device's **Always use a virtual display**. `virtualDisplay=0`, which some clients send whenever their own virtual display option is off, is not a choice and follows the host settings, as an omitted `virtualDisplay` does. Two cases still get a virtual display after `physical`: a PC with no active display, and an output that names the virtual display itself. A virtual display needs its driver; without it the stream shows the physical display with a warning, as for any other request. When another stream already holds the display layout, a second stream joins that layout. The layout from before the stream comes back when the stream ends, as with the host's own settings. A display kept for reconnection is reused only when the next launch asks for the same choice, or asks for nothing. Remote Monitor and Remote Input ignore the parameter. Older Rubylight hosts and other hosts ignore it, so Nightjar also sends `virtualDisplay=1` with the virtual choices, which those hosts honour where they support a virtual display.

## Host control, session actions and Radeon settings

A paired client such as [Nightjar](https://github.com/RamazanKara/nightjar) uses these through the [native API](native-api.md). Stock Moonlight and Artemis do not use them and keep working as before.

### Host control for a device

**Host control** (`host_control`) lets one paired device close games and change graphics driver settings (Radeon or NVIDIA). It is not part of the other permissions. Open **Devices**, open the device, then under **Permissions → Custom permissions → Other** tick **Host control: change graphics driver settings, close games, install a Rubylight update and manage guests from this device** and save.

- It is off for every device, including new pairings and devices imported from Apollo or Vibepollo. Only the console turns it on; nothing on the streaming port can.
- Turning it off applies on the device's next request. It does not end a running stream.
- A device also needs the **List apps**, **View streams** and **Launch apps** permissions for what it does. Reading the graphics driver state needs View or Launch only.

### Sleep PC and sleep after idle

**Sleep PC** (`allow_sleep`, off for every device) is set in **Devices → device → Custom permissions → Other**. It lets that device put this PC to sleep through Vibepollo's `/power-actions/v1` requests while nothing is streaming or running: a single-use token valid for 30 s, then the suspend once the answer is sent and the connection closed. It needs a PC with S1, S2 or S3 sleep, as most desktops have. Windows has no call to enter Modern Standby, so on a PC with only Modern Standby the host advertises no Sleep PC, refuses the request, and the console shows why instead of the setting; the host log says so at startup and names the sleep states the PC reports. The console grants it as `true`; a device imported from Vibepollo with `allow_sleep: true` keeps it.

**Sleep after idle** (`sleep_after_idle_minutes`, under **All settings → This PC → Sleep and wake**, default `0`, off) puts the PC to sleep when nobody has streamed or used it for that many minutes, 5 to 1440. **Sleep with a suspended stream** (`sleep_while_suspended`, default `false`) also lets it sleep while a stream is suspended or an app launched from a device still runs. A paired device can wake the PC again with Wake-on-LAN; [Privacy](privacy.md#your-own-devices) lists what it reads for that.

### Lock Windows when the last device leaves

**Lock Windows when the last device leaves** (`lock_on_last_disconnect`, under **All settings → This PC → Privacy**, default `false`) locks the signed-in Windows session once no device has been connected for 10 seconds: no stream, launch, browser stream or controller session. The PC is then not left signed in for whoever sits at it.

- It never locks during a stream. A device that moves the stream with **Continue here**, roams or reconnects within the 10 seconds keeps the PC unlocked, and the host checks again right before it locks.
- It locks once each time the last device leaves, and only after a device was connected: starting the host or turning the setting on locks nothing.
- The lock runs as the signed-in user in their session (`LockWorkStation`). With nobody signed in there is nothing to lock.
- To get back in, start a stream: the lock screen streams like the desktop, so the device unlocks the PC with the Windows password or PIN ([Features](features.md#capture)). Signing in at the PC works as always. A game left running keeps running behind the lock screen.

### Session actions

A session has a state the host keeps: idle, preparing, launching, streaming, suspended or stopping. A client with the right permissions can end it in three ways:

| Action | Stream | Game | Virtual display | Radeon changes |
| --- | --- | --- | --- | --- |
| **Disconnect** | Stops now. The session is suspended for the disconnect grace period and can be resumed. | Keeps running | Kept for the grace period | Kept |
| **End session** | Ends. | Keeps running | Released | Put back |
| **Close game** | Ends. | Quits | Released | Put back |

Disconnect and End session need the device to own the session. **Close game** also needs host control. A repeated or racing request is answered once, not doubled. Other devices' streams are not touched. If the grace period runs out, the host ends the session as End session does. If the host stops in the middle of a session, it reports that at the next start. Stock Moonlight's Quit still stops every stream and closes the game, as before. The grace period is `dd_config_revert_delay` when displays are restored on disconnect, and `dd_paused_virtual_display_timeout_secs` otherwise ([displays](#displays-and-rtss)). The states, transitions and errors are in [native-api.md](native-api.md#session).

### Radeon settings with restore

A device with host control that owns a running or suspended session can read and change Radeon settings of the GPU the host encodes on, for example Anti-Lag, Radeon Chill, Radeon Boost, Image Sharpening, Enhanced Sync, a frame rate target, vertical sync, AFMF and RSR sharpness. The host reads them through AMD's ADLX interface and offers a setting only if its write was proven on the installed driver. Each setting is in one of five states, and a client shows only what it can do:

| State | Meaning |
| --- | --- |
| Configurable | The host can change it. A write to this driver was proven on real hardware. |
| Read only | The host can read it but not change it. |
| Needs setup in AMD Software | Turn it on once in AMD Software: Adrenalin Edition first. |
| Not supported | This GPU or driver does not offer it. |
| Temporarily unavailable | The driver is busy or ADLX did not load. Try again later. |

Every change is written to a journal on disk before it is applied, and put back when:

- the session ends, the game is closed or the disconnect grace period runs out;
- the device is unpaired or disabled, or the host shuts down;
- the host starts again after a crash.

It is not put back at Disconnect: a suspended session keeps its settings until it resumes or ends. If you changed a setting on the PC in the meantime, your change stays and the host forgets its own. A restore that fails is logged and retried at the next start. Which settings each driver accepted is recorded for the RX 7900 XT in the [hardware matrix](hardware-matrix.md). The request and response shapes are in [native-api.md](native-api.md#radeon-state-and-writes).

On a host that streams with an NVIDIA graphics card, the same panel and the same restore cover NVIDIA's global 3D settings, read and written through NVAPI: Low Latency Mode, Max frame rate, Vertical sync, Power management mode, Texture filtering quality, Anisotropic filtering and Smooth Motion (driver 571.86 or newer). Nightjar shows them on the **PC** page of its Control Center, and a game's **Graphics driver** panel in the console offers them for that game's [driver preset](#radeon-settings-per-game). A value the panel cannot put back exactly, such as one set with NVIDIA Profile Inspector, shows as read only and is left alone.

**Force VSync on for virtual display streams** (`nvidia_virtual_display_vsync`, default `false`) is for games that are captured below their frame rate on a virtual display, as some with DLSS frame generation are. When a launch or resume streams to the virtual display from an NVIDIA graphics card, the host sets NVIDIA's global Vertical sync to Force on before the game starts and reads it back; a game that was already running needs a restart to take it. It is put back, through the same journal as above, when the last such stream's session ends (a suspended session keeps it until its grace period ends), when a launch fails and after a host restart. A Vertical sync value in the game's driver preset wins, a custom value is left alone, and a change you make on the PC during the stream stays. If another session's value is only put back after the game started, the console says the game needs a restart, and a restore that only succeeds when the host retries it does not force Vertical sync on again. If NVIDIA's driver cannot be read or written, the stream starts anyway and the console and the log say why.

## Clipboard, files and USB

Each of these needs a permission you give a device on **Devices**; pairing never grants them, and **Everything** leaves the file, folder and USB ones as they are.

- **Clipboard.** A device with the clipboard permissions copies text to and from this PC, and images too while **Copy images** (`clipboard_image`, default `true`) is on, up to **Largest image** (`clipboard_image_max_mb`, `16` MiB as PNG) in each direction. Background streams have no clipboard.
- **Files and shared folders.** See [File transfer](#file-transfer) and [Shared folders](#shared-folders) below.
- **USB devices.** **USB forwarding** (`usb_forwarding`, default `false`, under **All settings → Sound & controls → USB devices**) lets devices with **USB devices** attach the USB devices plugged into them to this PC during a stream, up to **USB devices at once** (`usb_max_devices`, default `4`). It needs usbip-win2 on the host; [USB forwarding](usb-forwarding.md) has the setup.

[Privacy](privacy.md#your-own-devices) describes what each permission lets a device read or change.

## File transfer

Off by default. With **File transfer** (`file_transfer`) on, paired devices can send files to this PC and download them again over the streaming HTTPS port ([Native API, Files](native-api.md#files)). Each device also needs **Upload files** or **Download files** under its permissions on **Devices**; no device has them until you tick them, and **Full control** leaves them as they are. Files are written as the Windows user who is signed in; with nobody signed in, transfers are refused.

| Key | Default | What it means |
| --- | --- | --- |
| `file_transfer` | `false` | Turns file transfer on. Applies to the next request. |
| `file_transfer_dir` | empty | The folder uploads go to and downloads come from, as an absolute path. Empty means `Downloads\Rubylight` of the signed-in user. |
| `file_transfer_max_mb` | `4096` | The largest upload in MiB, refused before it starts. |
| `file_transfer_stream_mbps` | `50` | While a stream runs or starts, all uploads and downloads together move at this many Mbit/s. `0` lets them run at full speed. Applies to running transfers within a second. |

## Shared folders

None by default. **Shared folders** (`shared_folders`, under **All settings → Network → Shared folders**) lists folders of this PC that paired devices may browse, download from and upload to over the streaming HTTPS port ([Native API, Shared folders](native-api.md#shared-folders)). **Add folder** adds a row with a name, which devices show, and a path, typed or picked with **Browse**. The path must be a folder on a drive of this PC, such as `D:\Games`: a network share, a relative path, `.` or `..` is refused. The console shows what is wrong beside the field (no name, two folders with one name, a path the host refuses) and saves nothing until it is fixed.

Each folder gets an id when it is first saved, from its name and four random letters, such as `games-k2fq`; devices' grants name it. Renaming a folder or changing its path keeps the id, and so what devices may do with it; a folder removed and added again gets a new id, so it is shared with no device until you share it again. The setting is stored as a JSON list such as `[{"id": "games", "name": "Games", "path": "D:\\Games"}]`, where `id` is 1 to 64 letters, digits, `-` or `_`; to edit it by hand, keep each id. A list that isn't valid is reported in the log and shares nothing, and the console says it can't read it.

A device sees a folder only once you share it with that device: on **Devices**, open the device's **Settings**, then **Shared folders**, and choose **Read** (browse and download) or **Read and write** (also upload) for each folder. **Full control** and the file transfer permissions don't share any folder. A grant for a folder no longer shared is listed as no longer shared, and **No access** removes it. Taking a folder away from a device, or write access to it, disconnects it and ends its running transfers. File transfer doesn't need to be on, but its size limit and speed while streaming apply. Files are read and written as the Windows user who is signed in, only inside each folder: links and junctions inside it are neither listed nor followed.

## WebRTC server

Off by default. With **WebRTC server** (`webrtc_server`) on, Rubylight listens for TVs and browsers that speak the Moonlight WebRTC protocol (version 2). They can find the PC, pair, sign in, list its apps and stream. [WebRTC server](webrtc.md) has the setup, what streams and the protocol extensions for client authors.

| Key | Default | What it means |
| --- | --- | --- |
| `webrtc_server` | `false` | Turns the server on. Needs a restart; **Turn on** on the console's **Stream in the browser** page saves it and restarts in one step. |
| `webrtc_port` | `8000` | TCP port of the WebSocket, announced in the discovery reply. 1024 to 65535. Discovery itself always listens on UDP 8000, where TVs send their broadcast. |
| `webrtc_media_port` | `8001` | UDP port for WebRTC video, audio and input. 1024 to 65535. Guests of the console's stream use the next four ports ([guests](browser-guests.md#what-must-be-reachable)). |

- Pairing: the TV shows a four-digit PIN and the request appears on **Devices** next to Moonlight's, with a WebRTC badge. Enter the PIN there. The TV then holds a client ID and a secret; the secret is stored in `sunshine_state.json` and is never shown in the console. Paired TVs are listed on **Devices** with a WebRTC badge, where you can disable or unpair them. A disabled or unpaired TV is disconnected at once. At most 32 TVs stay paired; the oldest go first.
- Signalling is plain `ws://`, not encrypted. Signing in keeps other devices from using or interrupting a stream; it does not hide what is sent on the network. Only peers on the local network are served: loopback, private (RFC 1918), link-local, unique-local IPv6 and carrier-grade NAT (100.64.0.0/10) addresses. Anything else is closed before its first message and logged. Do not forward these ports on your router.
- At most 8 connections may sit unauthenticated at once (the oldest is closed for a ninth) and 32 paired devices connected.
- If another program holds the port, the console shows a `webrtc_server` warning, the log has the error and the server does not run. The port never moves on its own.
- `--bind` applies to both the WebSocket and the discovery socket. The installer's Windows Firewall rule allows `butterpollo.exe` inbound on every port, so TCP 8000, UDP 8000 and UDP 8001 (or the ports you chose) need no extra rule.

## Play over the internet

Devices away from home reach the PC in this order: its IPv6 address, a forwarded IPv4 port, then a direct path both sides punch through their routers ([Play over the internet](internet-play.md)). On the local network nothing changes.

**Automatic port forwarding** (`upnp`, **All settings → Network → Discovery and internet**) asks the router to forward every streaming port, through UPnP, PCP or NAT-PMP, and to open the IPv6 firewall for them through UPnP or PCP. It renews the mappings while the host runs and removes them when it stops. Browser guests' ports (TCP 47991 and UDP 8002-8005 by default) are forwarded only while an invite link works or a guest watches, and an invite link made for guests **On the internet** forwards them also while this setting is off ([Guests in the browser](browser-guests.md#what-must-be-reachable)). **Internet status** (**Settings → Network**) shows what the router mapped, each port it refused and why, and the public address. Stock Moonlight reaches a forwarded port at the PC's public address, which paired serverinfo reports as `ExternalIP`.

**Play over the internet** (`internet_play`) lets Nightjar reach the PC where no port can be forwarded, such as behind carrier-grade NAT. The host finds its public address through public STUN servers and meets each paired device through a public peer-to-peer directory (the Mainline DHT), where it leaves only encrypted notes. Nothing is downloaded or shared through it, and neither the project nor anyone else runs a server for it ([Privacy](privacy.md#third-party-services)). A device learns the way once while it is on the PC's network. With it off, an [invite to a friend](multiclient.md#invite-a-friend-over-the-internet) still turns the rendezvous on, only for unused invites and the devices paired from them, until their time ends. Two routers that both change ports per destination cannot be punched; then only a forwarded port or IPv6 reaches the PC.

| Key | Default | What it means |
| --- | --- | --- |
| `upnp` | `false` | Automatic port forwarding through UPnP, PCP or NAT-PMP, and IPv6 pinholes. Browser guests' ports follow their invite links instead. |
| `internet_play` | `false` | Play over the internet for paired Nightjar devices. Needs a restart. |
| `internet_play_stun_servers` | empty | STUN servers for the public address, `host:port` separated by commas or spaces. Empty uses `stun.moonlight-stream.org:3478` and `stun.cloudflare.com:3478`. Needs a restart. |

### Away wake relay

A sleeping PC cannot answer from the internet, so a device that is away cannot wake it by itself. **Away wake relay** (`away_wake_relay`, **All settings → Network → Discovery and internet**, needs Play over the internet) lets an always-on paired device on the PC's network do it: a Nightjar desktop client left running on a mini PC or a home server enrolls as a relay while the PC is awake, and when a paired device that is away taps **Wake**, it asks that relay over the same direct path as Play over the internet, and the relay sends the PC's Wake-on-LAN packets on the local network.

The PC gives each relay only what it needs: the network adapters' MAC addresses and broadcast addresses to wake, and a key per paired device that may wake it. A relay sends a wake only for a device paired with this PC that may start games, only to those MAC addresses on its own network, at most one short burst per request and one every ten seconds per PC, and never twice for a repeated request. Enrolling needs Host control from a device on the PC's network. Unpairing a device, revoking a relay or rotating the keys in **Settings → Network → Away wake relay** stops it within five minutes, as soon as each relay refreshes while the PC is awake.

| Key | Default | What it means |
| --- | --- | --- |
| `away_wake_relay` | `false` | Paired devices on this network may enroll as wake relays, and paired devices that are away may ask them to wake this PC. Needs Play over the internet and Wake-on-LAN. |

## Multiple instances

Give each instance its own profile folder and base port. An explicit `--config-dir` takes precedence over the portable defaults. From the extracted package, run these commands in separate PowerShell windows, one in each intended Windows session:

```powershell
.\butterpollo.exe --config-dir C:\RubylightProfiles\Seat1 --port 48123
.\butterpollo.exe --config-dir C:\RubylightProfiles\Seat2 --port 48323
```

The consoles are at **https://localhost:48124** and **https://localhost:48324**. These base ports also keep the instances' streaming ports separate from each other and from the default installed host. To make the port choice persist when using **Start Rubylight.exe**, save `port = 48123` or `port = 48323` in the corresponding profile's `sunshine.conf`. The launcher accepts `--config-dir`; `--port` is a host option.

For copied portable packages, create a separate `config` folder beside each copy of `butterpollo.exe` and set a different `port` in each folder's `sunshine.conf` before launching. Without an adjacent folder or explicit path, copies running as the same account share the per-user default, including SYSTEM's systemprofile location. Start with fresh profiles for independent identities and pair each instance separately; copying a populated profile also copies its identity and paired devices.

For multiseat use, launch each process in its intended Windows session through your multiseat software, using that session's SYSTEM token if required by your setup. The installer manages one Windows service for Rubylight, whether it [replaces another host or installs alongside it](getting-started.md#keep-another-host-and-install-alongside). Separate-profile startup has been smoke-tested with two simultaneous hosts.

## Updates

**Updates** (`updates`) is `off`, `tell_me` (the default) or `install`. **Tell me** checks automatically and tells you about a new release; **Install automatically** also installs it; **Off** stops the automatic checks. Earlier versions kept this in `auto_update` and an `update_check_interval` of `0`: a saved `auto_update = true` becomes `install`, and an interval of `0` becomes `off`. **Settings → Updates** shows the release status, checks on request (**Check now**) and installs an offered update. **Include pre-releases** (**All settings → This PC → Updates**) also offers release candidates.

If you choose **Install automatically**, the installed Windows service waits for one minute without active streams, pending connections, remote-monitor sessions or running host apps. The updater validates the selected installer against the release's size and SHA-256. A download that a stream pauses, or that breaks off, goes on from where it stopped the next time (an HTTP range request, for the same installer only; a server that does not resume it gets a fresh download), and it counts as broken off only after 60 seconds without data, so a slow link finishes in time. An automatic installation that fails, also one setup rolled back, shows a warning in the console with the reason until you dismiss it; that release is not tried again automatically, and **Install when idle** or **Install now** on **Settings → Updates** installs it. Portable installations use the release download page instead.

**Check how often** (`update_check_interval`, default `86400` seconds, at least `3600`) sets how often the host checks; it shows unless Updates is **Off**. With Updates **Off** there are no scheduled checks and no automatic installation; manual checks remain available.

To check at a time of day instead, choose **Daily at a set time** under **Check how often** (**All settings → This PC → Updates**) and enter a time on the 24-hour clock such as `03:00`; it is stored in `update_check_time`. The host then checks once a day, at the first moment it is free at or after that time on the PC's own clock, and with Updates on **Install automatically** a new release installs after that check under the same idle rule. If the PC is off, asleep or streaming at that time, the check runs as soon as it can afterwards, not a day later. The time follows the PC's time zone and daylight saving time. While a time is set the interval's length is not used, and Updates **Off** still turns scheduled checks off. A value that is not a time (`3am`, `25:00`) is reported in the host log and ignored, and the interval decides. An empty value, the default, keeps the interval.

## Settings backup and restore

**Advanced → Troubleshoot → Settings backup** saves the host's settings as one ZIP file and restores such a file, on this PC or another one. The tray offers the same: **Back up settings** saves a file without secrets to the signed-in user's `Documents\Rubylight` folder and shows where, and **Restore settings...** opens the console's panel.

A backup holds `sunshine.conf` (every setting, webhooks included), the app list, the covers, app aliases, each paired device's own settings (names, display modes, commands and the other per-device overrides) and the game settings files kept per device. A `backup.json` inside lists every file with its size and SHA-256.

**Include pairing identity and sign-in** is off by default. Only with it on does the file hold secrets: this PC's pairing certificate and key, the paired devices with their certificates and permissions, the console sign-in, API tokens, webhook secrets and the SteamGridDB API key. Anyone with such a file can pose as this PC to the paired devices and sign in to the console, so the console asks again before it downloads one. Without secrets, a sign-in password, token or API key kept in `sunshine.conf` is left out and each webhook's secret is emptied.

Restoring works in steps:

1. **Check.** The console uploads the file and the host checks it: a Rubylight settings backup of a version it reads, every file as the manifest lists it, only files a backup holds, secrets only when the backup says it has them, and settings, apps and device files it can read. Nothing changes yet.
2. **Review.** The panel lists what changes: the settings that differ, apps added, removed and changed, covers and game settings files written, devices restored or skipped, and whether the pairing identity and sign-in stay or are replaced.
3. **Restore.** Refused while a device streams or connects. The host saves the current settings, with their secrets, as `backups\before-restore-<time>.zip` in its data folder (the newest five stay), then restarts and applies the backup before it loads anything else. A failed restore keeps the previous settings and shows a notice in the console; the file stays as `backups\restore-failed.zip`.

A backup without secrets keeps this PC's pairing identity, paired devices, permissions, sign-in and API tokens: device settings go only to the devices paired here (matched by their ID), and a webhook this PC does not have gets a new secret, which its receiver then needs. A backup with secrets replaces them, so a device paired since the backup was made must pair again. Covers and game settings files only this PC has stay. The API is in [the API reference](api.md#console-only-routes).

## All settings

Every setting in the console, with its key and the default an unset key uses, in the console's tabs. Each topic tab shows all of its settings, in groups; groups most people leave alone start collapsed. The settings that are on for everyone and the troubleshooting ones are under Advanced, in Debug switches, and show in their topic tab once changed. A launcher's options (Steam, Epic Games and the others) are on the Games page. Settings on the **Settings** home are in bold. Keys without a console field are under [Settings outside the console](#settings-outside-the-console). Search the console for a key to find its field; search finds every setting.

<!-- BEGIN GENERATED SETTINGS -->
### This PC

| Setting | Key | Default | What it does |
| --- | --- | --- | --- |
| **Name and language: PC name** | `sunshine_name` | empty | Name shown to client devices. Leave empty to use the Windows computer name; discovery updates after a restart. |
| Name and language: Console language | `locale` | `en` (English) | Language for the fallback HTML console and connected tools. The main web console is English only. |
| **Updates: Automatic updates** | `updates` | `tell_me` (Notify only) | Notify checks for new releases and alerts you. Install automatically downloads and installs verified updates while idle. |
| Updates: Update check frequency | `update_check_interval` | `86400` s | How often to check for new releases, or check daily at a set time. |
| Updates: Daily check time | `update_check_time` | empty | Local time (24-hour clock) for the daily update check when Update check frequency is set to daily. |
| Updates: Include pre-releases | `notify_pre_releases` | `false` | Check for beta and pre-release builds. They receive fixes earlier but may contain bugs. |
| Sleep and wake: Sleep after idle | `sleep_after_idle_minutes` | `0` min | Minutes of inactivity before putting this PC to sleep (0 disables). |
| Sleep and wake: Allow sleep while paused | `sleep_while_suspended` | `false` | Allow idle sleep even while a stream is suspended or a launched app is still running. |
| Privacy: Lock PC after streaming | `lock_on_last_disconnect` | `false` | Lock Windows 10 seconds after the last device disconnects so the PC is not left unlocked. |
| Privacy: Physical monitor privacy curtain | `privacy_curtain_mode` | `off` (Off) | Cover physical monitors with a black screen or poster while streaming, hidden from stream capture. Press Ctrl+Alt+Esc or the restore hotkey to dismiss. |
| Privacy: Privacy poster image | `privacy_curtain_image` | empty | Local PNG, JPEG, or BMP image shown on physical monitors in Privacy poster mode. Falls back to a built-in dark poster if empty or unreadable. |
| Tray: System tray icon | `system_tray` | `true` | Show a Rubylight icon in the Windows system tray with a quick link to this console. |
| Tray: Hide tray stop controls | `hide_tray_controls` | `false` | Hide Disconnect, Restart, and Quit from the tray menu so local users cannot stop Rubylight from the tray. |
| Hardware metrics: Hardware metrics | `hardware_metrics` | `true` | Allow streaming clients to display this PC's CPU and GPU load, temperatures, and power in their overlay. |
| Hardware metrics: Metrics update interval | `hardware_metrics_interval` | `1000` ms | Minimum interval between hardware metric updates, from 500 to 10000 ms. |
| Hardware metrics: Metrics filter | `hardware_metrics_selection` | none | Limit which hardware sensors are sent. Leave empty to send all supported metrics. |

### Picture

| Setting | Key | Default | What it does |
| --- | --- | --- | --- |
| **Preset: Stream preset** | `stream_preset` | `balanced` (Balanced) | Choose between lowest latency, balanced defaults, or maximum keyframe quality. Any individual setting changed below overrides the preset. |
| Streamed display: Physical display | `output_name` | empty | Physical monitor to stream when not using a virtual display (empty uses primary). Supports `window:<hwnd>/<pid>@<display>` for automated testing. |
| **Streamed display: Virtual display** | `virtual_display_mode` | empty (Automatic (per device on Win 11 23H2+)) | Create a virtual screen matching your client's resolution and refresh rate instead of streaming a physical monitor. |
| **Streamed display: Monitor layout while streaming** | `virtual_display_layout` | `exclusive` (Exclusive (monitors off)) | Exclusive turns physical monitors off during the stream so games open on the virtual display. Extend keeps your monitors on. |
| Streamed display: Virtual display scaling | `dd_virtual_display_scale` | `0` (Keep) | Windows text and app scaling for virtual displays. Client display scaling requests take priority (set Nightjar to "PC's own" to use this). |
| Streamed display: Physical monitor action | `dd_configuration_option` | `verify_only` (Verify monitor is on) | Controls how Rubylight adjusts physical monitors when streaming one directly. Changes revert when the stream ends. |
| Streamed display: Force virtual display | `dd_activate_virtual_display` | `false` | Always create a virtual display even if Virtual display is turned off globally, per device, or per app. |
| Streamed display: Display rotation | `dd_rotation_option` | `disabled` (Keep current) | Match device rotates the streamed display to match portrait or landscape clients automatically. Restores physical monitors after streaming. |
| Streamed display: Fixed rotation angle | `dd_manual_rotation` | `0` (0°) | Clockwise rotation angle applied to the streamed display when Display rotation is set to Choose below. |
| **Resolution and refresh rate: Display resolution** | `dd_resolution_option` | `auto` (Match device) | Match device switches the streamed display to the client's requested resolution and restores it afterward. |
| Resolution and refresh rate: Fixed resolution | `dd_manual_resolution` | empty | WIDTHxHEIGHT, for example 2560x1440. The width can be 320 to 7680 and the height 200 to 4320. |
| Resolution and refresh rate: Display refresh rate | `dd_refresh_rate_option` | `auto` (Match stream) | Match stream sets the streamed display to the client's requested FPS and restores it afterward. |
| Resolution and refresh rate: Fixed refresh rate | `dd_manual_refresh_rate` | empty | Required when Display refresh rate is set to Fixed refresh rate (empty fails streams). Enter Hz, such as 60 or 59.94. |
| Resolution and refresh rate: Fallback stream mode | `fallback_mode` | `1920x1080x60` | Fallback resolution and FPS (WIDTHxHEIGHTxFPS) when a client omits them. |
| Resolution and refresh rate: Max encode resolution | `max_stream_resolution` | `native` | Cap encoded video resolution (`native` or WIDTHxHEIGHT from 320x200 to 7680x4320). |
| HDR: Windows HDR mode | `dd_hdr_option` | `auto` (Match stream) | Controls Windows HDR switching on the streamed display: `auto` (match stream), `force_on`, `force_off`, or `disabled` (do not change). |
| HDR: Virtual display peak brightness | `hdr_peak_brightness` | `1000` nits | HDR peak brightness (in nits) reported by virtual displays. Match your client screen's maximum brightness. |
| HDR: Prefer 10-bit SDR over HDR | `prefer_sdr_10bit` | `false` | When a client requests HDR, send 10-bit SDR instead for smoother gradients without enabling HDR mode. |
| HDR: Vulkan HDR on virtual displays | `vulkan_hdr_layer` | `true` | Registers a Vulkan layer so Vulkan games can output HDR on virtual displays. Turn off only if Vulkan games crash. |
| HDR: Use PC HDR calibration on virtual display | `virtual_display_hdr_calibration` | `false` | Apply your physical monitor's Windows HDR Calibration profile to virtual displays. Leave off since client screens differ from your PC monitor. |
| HDR: HDR dynamic metadata | `hdr_dynamic_metadata` | `true` | Embed per-scene HDR10+ brightness metadata so compatible HDR displays tone-map more accurately. Turn off if brightness flickers. |
| HDR: HDR-to-SDR tone mapping | `hdr_sdr_tone_map` | `false` | Preserve bright HDR highlights when streaming an HDR desktop to an SDR device. Makes whites slightly dimmer and adds minor GPU load. |
| RTX HDR: RTX HDR | `rtx_hdr` | `false` | Convert SDR games to HDR via NVIDIA RTX HDR by default unless overridden per device, app, or stream. |
| RTX HDR: RTX HDR brightness | `rtx_hdr_sdr_brightness` | `0` | Boost SDR brightness in RTX HDR streams (0-100). |
| RTX HDR: RTX HDR contrast | `rtx_hdr_contrast` | `0` | RTX HDR contrast (-100 to 100; per-game NVIDIA profile overrides). |
| RTX HDR: RTX HDR saturation | `rtx_hdr_saturation` | `0` | RTX HDR saturation (-100 to 100; per-game NVIDIA profile overrides). |
| RTX HDR: RTX HDR mid-tones | `rtx_hdr_middle_gray` | `50` | RTX HDR mid-tone brightness (10-100; per-game NVIDIA profile overrides). |
| RTX Video enhancement: RTX Video enhancement | `rtx_video` | `false` | Sharpen and enhance stream video before encoding using NVIDIA RTX Video. |
| RTX Video enhancement: Enhancement strength | `rtx_video_intensity` | `100` | Intensity of RTX Video enhancement (0 to 100). Set to 0 for no effect. |
| RTX Video enhancement: Processing scale | `rtx_video_scale` | `100` % | Percentage of stream resolution processed by RTX Video (50 to 100%). Lower values reduce GPU load while preserving native sharpness. |
| Bitrate and network: Maximum bitrate | `max_bitrate` | `0` Kbps | Upper bitrate limit in Kbps (for example, 50000 for 50 Mbps). Set to 0 to let each client choose freely. |
| Bitrate and network: Error correction (FEC) | `fec_percentage` | `20` % | Extra recovery data sent to repair lost network packets. Higher values handle packet loss better but reduce video quality at the same bitrate. |
| Bitrate and network: PyroWave error correction | `pyrowave_critical_fec_percentage` | follows `fec_percentage` | Legacy PyroWave error correction override; reset to follow Error correction (FEC). |
| Bitrate and network: Packet pacing | `packet_pacing` | `auto` | Controls how evenly video packets are spaced on the network. Set a fixed Kbps limit only for networks that drop traffic bursts. |
| Bitrate and network: Adaptive bitrate | `bitrate_adaptation` | `on` | Automatically lowers bitrate on congestion and restores it when stable: `off`, `on` (packet loss), or `delay` (packet loss + rising latency). See [Adaptive bitrate](#adaptive-bitrate). |
| Frame limiter: Frame limiter | `frame_limiter_enable` | `auto` (Automatic (virtual displays)) | Automatic caps virtual displays with RTSS while leaving physical monitors uncapped. Always caps both; Off never touches RTSS even on high-refresh virtual displays. |
| Frame limiter: Custom FPS cap | `frame_limiter_fps_limit` | `0` fps | Fixed FPS limit applied while streaming. Set to 0 to match the stream's frame rate automatically (supports decimals like 59.94). |
| Frame limiter: Virtual display refresh rate | `virtual_display_refresh` | `legacy` (2× stream rate) | Virtual display refresh mode: `legacy` (2× stream rate, default), `enabled` (4×), `480hz` (fixed 480 Hz), `vrr` (fixed 1000 Hz), or `disabled` (match stream rate and turn off automatic FPS capping). Arbitrary Hz values such as `120hz` are unsupported; use `disabled` to match the stream rate or `legacy` for 2×. |
| Encoder: Video encoder | `encoder` | `auto` (Automatic) | Warning: selecting an encoder your GPU lacks causes all streams to fail. Automatic picks your GPU's native encoder (AMD AMF or NVIDIA NVENC). |
| Encoder: Graphics card | `adapter_name` | empty | GPU used for capture and video encoding. Automatic uses the GPU driving the streamed display. |
| Encoder: Static area sharpening | `encoder_focus` | `off` (Off) | Allocate extra bitrate to static regions such as text and HUDs. See [Encoder focus](#encoder-focus). |
| Stream DVR and clips: Instant replay & clips | `dvr_enabled` | `false` | Buffer recent gameplay in RAM so you can save clips or record without re-encoding. |
| Stream DVR and clips: Replay buffer length | `dvr_ring_seconds` | `60` (60 seconds) | Seconds of recent gameplay kept in RAM for Instant replay (subject to Replay buffer memory limit). Use 30 seconds on PCs with 16 GB RAM or less. |
| Stream DVR and clips: Clips storage limit | `dvr_quota_gb` | `20` GB | Maximum disk space for saved clips. When full, the oldest replay clips are deleted while manual recordings are kept. |
| Stream DVR and clips: Clips folder | `dvr_directory` | empty | Folder where saved clips and recordings are stored. Leave empty for the default clips folder next to Rubylight's config. |
| Encoder: Graphics card device ID | `adapter_pnp_id` | empty | Windows device instance ID for picking between identical GPUs; takes precedence over Graphics card name. |
| Capture: Capture target | `capture_window` | `display` (Entire display) | Stream the whole display, only the launched app's window, or the window while focused and the display in the background (`window_focus`). See [The app's window in place of a display](#the-apps-window-in-place-of-a-display). |
| Capture: Window capture area | `capture_window_frame` | `full` (Full window) | Capture the full window including borders, or only the inner client content. |
| Capture: When app window closes | `capture_window_closed` | `display` (Show display) | Action when a captured app window closes for more than 5 seconds. The stream always ends when the process exits. |
| Capture: Capture method | `capture` | `auto` (Automatic) | Automatic uses direct driver push on virtual displays and WGC on physical monitors (falling back to Desktop Duplication on stalled exclusive fullscreen). AMD Direct Capture (`amd`) reads Radeon output directly. |
| Capture: Target executable | `capture_window_exe` | empty | Restrict window capture to a specific executable name (such as game.exe). Leave empty to match any window launched by the app. |
| Capture: Window title filter | `capture_window_title` | empty | Restrict window capture to windows whose title contains this text (case-insensitive). Leave empty to match any title. |
| After a stream: On device disconnect | `dd_disconnect_behavior` | `restore` | Restore displays after the delay (`restore`) or keep the stream display active while paused (`keep_while_paused`). |
| After a stream: Paused display timeout | `dd_paused_virtual_display_timeout_secs` | `7200` s | Seconds to keep a disconnected virtual display active while paused (0 keeps until app exits). |
| After a stream: Keep monitors off while paused | `dd_hold_layout_while_paused` | `false` | With Exclusive layout, keep physical monitors off while a device is disconnected until reconnect or timeout. |
| After a stream: Display restore delay | `dd_config_revert_delay` | `3000` ms | Wait time after disconnect before restoring your monitors, allowing quick reconnects without screen flicker. |
| After a stream: Excluded displays | `dd_snapshot_exclude_devices` | none | JSON list of display device IDs skipped when restoring the saved layout. |
| After a stream: Emergency restore hotkey | `dd_snapshot_restore_hotkey` | empty | Key (F1-F24, letter, or digit) that ends all streams and restores your monitors if displays ever get stuck. |
| After a stream: Restore hotkey modifiers | `dd_snapshot_restore_hotkey_modifiers` | `ctrl+alt+shift` | Modifier keys held with the emergency restore hotkey (ctrl, alt, shift, win joined with +). Set to none for a single-key trigger. |
| Remote monitors: Mute remote monitors | `remote_monitor_mute_audio` | `false` | Send video and input without audio when a device connects as an extra remote monitor. |
| Remote monitors: Remove remote monitor | `remove_remote_monitor` | `never` | Choose when to remove a remote monitor from Windows: never, when the stream ends, or immediately on disconnect. |
| Codecs: HEVC (H.265) codec | `hevc_mode` | `0` (Enabled) | Allow clients to stream with HEVC (H.265) and HDR over HEVC when your GPU supports them. |
| Codecs: AV1 codec | `av1_mode` | `0` (Enabled) | Allow clients to stream with AV1 and HDR over AV1 when your GPU supports them. |
| Frame pacing: Frame pacing | `frame_pacing` | `arrival` (On arrival (lowest latency)) | On arrival encodes each frame immediately for lowest latency. Fixed grid encodes on a fixed timer, which adds delay. |
| Frame pacing: Display phase lock | `phase_lock` | `true` | Sync host capture timing to the client's display refresh so frames arrive right before scanout. Turn off if a client's refresh is unstable. |
| Frame pacing: Static screen refresh rate | `minimum_fps_target` | `20` fps | How often to re-send an unchanged screen (does not limit game FPS). Lower values save bandwidth on static desktops. |
| Frame pacing: Lock to launch frame rate | `limit_framerate` | `false` | Encode at the FPS requested at app launch instead of higher stream rates requested afterward. Keep off so 120/240 Hz clients work. |
| AMD AMF: Quality preset | `amd_quality` | `speed` (Speed) | Balances encode speed against image quality. Speed gives lowest latency; Quality slows 4K encoding significantly, especially on AV1. |
| NVIDIA NVENC: Quality preset | `nvenc_preset` | `1` (P1 (fastest)) | Higher presets (P1-P7) improve compression at the same bitrate but add encode latency. P1 is fastest. |
| RTSS: RTSS install folder | `rtss_install_path` | empty | Folder where RivaTuner Statistics Server (RTSS) is installed. Leave empty to auto-detect in Program Files. |
| RTSS: RTSS sync mode | `rtss_frame_limit_type` | `auto` (Automatic) | RTSS frame-limiting timing mode (`auto` picks NVIDIA Reflex on NVIDIA virtual displays, Front edge sync on other virtual displays, and Asynchronous on physical displays; explicit choices override it). |

### Sound & controls

| Setting | Key | Default | What it does |
| --- | --- | --- | --- |
| **Sound: Stream audio** | `stream_audio` | `true` | Send this PC's audio to the client device. Turn off for video-only remote monitor streams. |
| Sound: Keep PC audio playing | `play_audio_on_pc` | `false` | Keep audio playing on this PC's speakers while streaming instead of muting them with virtual speakers. |
| Sound: Audio source | `audio_capture_mode` | `system` (System audio) | System audio captures all PC sound. Game only captures just the launched game; System audio except one app leaves out one app, such as Discord. |
| Sound: App to leave out | `audio_exclude_app` | `Discord.exe` | The program whose sound System audio except one app leaves out of the stream, with everything it starts: its file name, such as Discord.exe. |
| Audio devices: Audio output device | `audio_sink` | empty | Windows playback device to capture when PC audio stays active or no virtual speakers are used. Leave empty for the Windows default. |
| Audio devices: Virtual audio device | `virtual_sink` | empty | Virtual speakers set as the Windows default during a stream so your PC stays silent. Leave empty to use Steam Streaming Speakers. |
| Audio devices: Capture without switching default | `audio_sink_capture_only` | `false` | Capture the chosen Audio output device without making it the Windows default. Only apps routed to that device will be heard. |
| Audio devices: Follow default audio device | `auto_capture_sink` | `true` | Automatically switch capture if the Windows default playback device changes mid-stream. |
| Sound: Night mode | `audio_night_mode` | `false` | Reduces loud spikes and boosts quiet dialogue for comfortable low-volume listening. |
| Sound: Headphone surround | `audio_headphone_surround` | `false` | Converts PC surround sound into directional stereo audio for headphones. Turn off when using speakers. |
| **Microphone: Client microphone** | `stream_mic` | `true` | Allow streaming devices to send their microphone to this PC. Devices only transmit audio when mic forwarding is turned on there. |
| Input devices: Keyboard input | `keyboard` | `true` | Allow connected devices to send keyboard input to this PC. |
| Input devices: Mouse input | `mouse` | `true` | Allow connected devices to control the mouse on this PC. Also required for pen and touch input. |
| **Input devices: Controller input** | `controller` | `true` | Allow connected devices to use virtual game controllers on this PC. |
| Input devices: Remote Input app entry | `enable_input_only_mode` | `false` | Add a Remote Input entry to the app list so devices can send keyboard, mouse, and controller input without video. |
| Keyboard: Keyboard layout | `keyboard_layout` | `client` | Layout used to translate incoming keys to scan codes. Use client to match the device, us for US English, or an 8-digit Windows layout ID. |
| Keyboard: Send hardware scan codes | `always_send_scancodes` | `true` | Send physical key scan codes instead of virtual keys, which many games require. Turn off only if a device types wrong characters. |
| Keyboard: Right Alt as Windows key | `key_rightalt_to_key_win` | `false` | Map the right Alt key to the Windows key for devices without one. Disables right Alt / AltGr typing. |
| Keyboard: Key repeat delay | `key_repeat_delay` | `500` ms | Delay in milliseconds before a held key starts repeating. Set to 0 to disable key repeat. |
| Keyboard: Key repeat rate | `key_repeat_frequency` | `24.9` Hz | Number of repeats per second while holding a key. Decimals allowed; 0 uses the default. |
| Keyboard: Auto-open device keyboard | `keyboard_follows_focus` | `true` | Automatically open the client's on-screen keyboard when a text field is focused on this PC and hide it afterward. |
| Keyboard: Send text context for suggestions | `text_input_surrounding_text` | `false` | Share text around the cursor with the client's keyboard for autocomplete. Never reads password fields. |
| Mouse, pen and touch: Touch input mode | `touch_mode` | `client` (Native touch) | Send client touch input directly to Windows, or emulate a mouse or trackpad for games that lack touch support. Requires Native pen and touch. |
| Mouse, pen and touch: High-resolution scrolling | `high_resolution_scrolling` | `true` | Forward smooth, fine-grained scroll wheel steps. Turn off if older apps scroll too fast. |
| Mouse, pen and touch: Native pen and touch | `native_pen_touch` | `true` | Send stylus and touchscreen input directly to Windows as native pen and touch events. Turn off to fall back to mouse emulation. |
| Mouse, pen and touch: Mouse driver mode | `mouse_mode` | `auto` (Automatic) | How mouse movement is sent to Windows: auto (Virtual mouse when usbip-win2 is installed), virtual_mouse, or injection. |
| Mouse, pen and touch: Native touchpad gestures | `native_touchpad` | `true` | Forward client touchpad input as a Windows precision touchpad for native scrolling and gestures. |
| Mouse, pen and touch: Stylus barrel roll | `pen_barrel_roll` | `true` | Forward stylus rotation angle for pens and devices that report barrel roll. Requires Native pen and touch. |
| Mouse, pen and touch: Touch sensitivity | `touch_sensitivity` | `100` % | Pointer and two-finger scroll speed percentage in Trackpad touch mode. |
| Mouse, pen and touch: Touch gestures | `touch_gestures` | `true` | In Mouse or Trackpad touch mode, use two fingers to scroll and two-finger tap to right-click. |
| Mouse, pen and touch: Client-rendered cursor | `client_cursor` | `true` | Let the client draw the mouse cursor locally for zero cursor lag. Requires Desktop Duplication capture; otherwise the cursor stays in the video. |
| Controllers: Virtual controller type | `gamepad` | `auto` (Automatic) | Virtual controller model shown to games. Automatic matches each device's controller; USB/IP and ViGEmBus types require their respective drivers. |
| Controllers: Emulator motion server (DSU) | `enable_dsu_server` | `false` | Expose controller gyro, buttons, and touch to emulators via DSU/Cemuhook on this PC only. Turn off unless you use emulators. |
| Controllers: Controller vibration | `forward_rumble` | `true` | Send game rumble and vibration effects back to the client controller. |
| Controllers: Audio-to-haptics | `audio_haptics` | `false` | Convert game bass and impacts into DualSense haptics when a game sends no rumble of its own. Applies immediately. |
| Controllers: Audio haptics strength | `audio_haptics_strength` | `100` % | Intensity of audio-driven haptics (0 disables). Values above 100% boost quiet effects but may clip loud hits. |
| Controllers: Use DualSense for motion | `motion_as_ds4` | `true` | When Virtual controller type is Automatic, emulate a DualSense if the controller has a gyro so games receive motion input. Turn off for Xbox-only games. |
| Controllers: Back button clicks touchpad | `ds4_back_as_touchpad_click` | `true` | When using DualShock 4 (ViGEmBus), pressing Back also clicks the touchpad for controllers that lack a touchpad button. |
| Controllers: Keyboard shortcut for Guide button | `guide_button_hotkey` | Off (`""`) | Optional keyboard key or chord (`F13`, `ScrollLock`, `Ctrl+Alt+G`, etc.) bound to the virtual controller's Guide/Home button. |
| Controllers: Use DualSense for touchpads | `touchpad_as_ds4` | `true` | With Automatic controller type, emulate a DualSense when a touchpad is present so games can read it. Turn off for Xbox-only games. |
| Controllers: Motion server port | `dsu_server_port` | `26760` | UDP port for the DSU motion server (1024-65535). Requires a restart. |
| Controllers: Allow LAN access to motion server | `dsu_server_lan` | `false` | Warning: unauthenticated. Allows emulators on other PCs on your local network to read controller input over DSU. |
| Couch menu: Couch menu | `couch_menu` | `true` | On-screen overlay menu rendered by this PC so any client can change audio and stream options mid-game. |
| Couch menu: Couch menu triggers | `couch_menu_open_with` | `controller,keyboard,touch` | Enabled input methods for opening the couch menu (controller, keyboard, touch). |
| Couch menu: Controller shortcut | `couch_menu_controller_chord` | `l3+r3` | Controller buttons held together to open the couch menu, joined with `+` (default `l3+r3`). |
| Couch menu: Controller hold duration | `couch_menu_hold_ms` | `1000` ms | How long to hold the controller shortcut before opening the couch menu (300 to 3000 ms). |
| Couch menu: Corner hold duration | `couch_menu_corner_hold_ms` | `1500` ms | How long to hold the top-left corner with touch, pen, or mouse before opening the couch menu (500 to 3000 ms). |
| Couch menu: Keyboard shortcut | `couch_menu_keyboard_chord` | `ctrl+alt+backspace` | Keyboard shortcut for the couch menu (`ctrl+alt+backspace`, `ctrl+alt+home`, `ctrl+alt+end`, or `ctrl+alt+insert`). |
| Steam Deck and back grips: Steam Deck controller mode | `steam_deck_controller` | `auto` (Automatic) | Automatic passes a Steam Deck through natively when Steam is running so Steam Input works, and uses a virtual controller otherwise. |
| Steam Deck and back grips: Back grip L4 | `back_grip_l4` | `none` (Nothing) | Button mapped to the upper-left back paddle on Steam Deck, Xbox Elite, or DualSense Edge controllers. |
| Steam Deck and back grips: Back grip R4 | `back_grip_r4` | `none` (Nothing) | Button mapped to the upper-right back paddle on Steam Deck, Xbox Elite, or DualSense Edge controllers. |
| Steam Deck and back grips: Back grip L5 | `back_grip_l5` | `none` (Nothing) | Button mapped to the lower-left back paddle on Steam Deck, Xbox Elite, or DualSense Edge controllers. |
| Steam Deck and back grips: Back grip R5 | `back_grip_r5` | `none` (Nothing) | Button mapped to the lower-right back paddle on Steam Deck, Xbox Elite, or DualSense Edge controllers. |
| USB devices: USB forwarding | `usb_forwarding` | `false` | Let permitted devices attach their USB peripherals to this PC during a stream. Requires the usbip-win2 driver. |
| USB devices: Max USB devices | `usb_max_devices` | `4` | Maximum number of forwarded USB devices connected to this PC at the same time. |
| Virtual speakers: Keep virtual speakers default | `keep_sink_default` | `true` | Switch back to virtual speakers if Windows or another app changes the default audio device mid-stream. |
| Virtual speakers: Keep virtual speakers while paused | `hold_sink_while_paused` | `true` | Keep virtual speakers active when you disconnect mid-game so audio does not burst out of your PC speakers and games keep sound on reconnect. |
| Virtual speakers: Auto-install Steam audio drivers | `install_steam_audio_drivers` | `true` | Automatically install Steam Streaming Speakers and Microphone when Steam is present and a stream needs them. |
| Key remapping: Key remapping (JSON) | `keybindings` | none | Remap incoming keys using paired Windows virtual-key codes in JSON, such as ["0x10", "0xA0"]. |

### Games

| Setting | Key | Default | What it does |
| --- | --- | --- | --- |
| App behavior: Confirm before replacing running app | `remote_monitor_confirm_app_replacement` | `true` | Require a second confirmation before another device can close the active game to launch a different app. |
| **App behavior: Close app on disconnect** | `terminate_on_pause` | `false` | Closes the running game when the last device disconnects (unsaved progress may be lost). Keep off to resume later. |
| App behavior: Allow instant quit from other devices | `remote_monitor_terminate_on_first_request` | `false` | Let another paired device quit the running game immediately without confirmation. When off, it must confirm within 60 seconds. |
| App behavior: App shutdown timeout | `exit_timeout` | `10` s | Seconds an app gets to exit cleanly when you quit it before Rubylight forces it closed. Set to 0 to force-close immediately. |
| App behavior: Game exit grace delay | `game_exit_grace_secs` | `5` s | Seconds to wait after a tracked game exits on its own before ending the stream. Set to 0 to end immediately. |
| App behavior: Quick Suspend | `quick_suspend` | `off` (Off) | Allow devices to pause a running game's process and resume it later, even from another device. Disabled automatically when anti-cheat is detected. |
| App behavior: Launch curtain | `launch_curtain` | `false` | Show the game's cover art on Nightjar while launching instead of the desktop and splash screens, and bring the game window to front. |
| App behavior: Stream-scoped Steam Big Picture | `steam_big_picture` | `false` | Enter Steam Big Picture before launching Steam library games and exit it cleanly when the game closes. Leave off for desktop Steam. |
| Library sync: Auto-sync libraries | `library_auto_sync` | `true` | Automatically check enabled game launchers and folders for new or removed games. When off, update manually with Sync now. |
| Library sync: Remove uninstalled games | `library_autosync_remove_uninstalled` | `true` | Automatically remove synced entries when a game is uninstalled. Manually added apps are never removed. |
| Library sync: Sync all installed games | `library_sync_all_installed` | `true` | Import every installed game from supported launchers. Turn off to sync only your most recently played games. |
| Library sync: Recent games limit | `library_recent_games` | `10` | Maximum number of recently played games to import when Sync all installed games is off (0 disables). |
| Library sync: Recent games max age | `library_recent_max_age_days` | `30` days | Only import games played within this many days. Set to 0 to include all games regardless of last played date. |
| Playnite: Playnite integration | `playnite_enabled` | `true` | Sync and launch games through Playnite using the Rubylight Playnite plugin. Turning off stops Playnite-linked games from launching. |
| Playnite: Included categories | `playnite_sync_categories` | none | Additional Playnite categories to sync as a JSON list, e.g. ["Couch", "Racing"]. |
| Playnite: Excluded games | `playnite_exclude_games` | none | JSON list of Playnite game IDs to exclude from sync. Deleting a game on the Games page also excludes it. |
| Playnite: Remove unplayed after (days) | `playnite_autosync_delete_after_days` | `14` days | Automatically remove synced Playnite apps that are not played within this many days. Set to 0 to keep indefinitely. |
| Playnite: Playnite Fullscreen app | `playnite_fullscreen_entry_enabled` | `false` | Add a Playnite (Fullscreen) entry to your library so you can browse and launch games directly from your device. |
| Playnite: Included library plugins | `playnite_sync_plugins` | none | Additional Playnite library plugin IDs to sync as a JSON list. |
| Playnite: Excluded categories | `playnite_exclude_categories` | none | JSON list of Playnite category names to exclude from sync. |
| Playnite: Excluded library plugins | `playnite_exclude_plugins` | none | JSON list of Playnite library plugin IDs to exclude from sync. |
| Playnite: Replace older recent games | `playnite_autosync_require_replacement` | `true` | Keep the recent-games list at a fixed size by removing older synced games when new ones are added. |
| Game folders: Game folders | `library_local_folders` | none | Folders containing one game per subfolder (such as D:\Games) for games not managed by a launcher. |
| Game folders: Excluded folders | `library_local_exclude` | none | Subfolders inside your Game folders to skip during scanning, by name or full path. |
| ROM folders: ROM folder profiles | `library_rom_profiles` | none | Emulator profiles that scan folders for matching ROM files and add them to your library. Playnite sync remains separate. |
| Covers: SteamGridDB API key | `steamgriddb_api_key` | none | Automatically fetch cover art from SteamGridDB for apps without covers. Sends app names or Steam IDs to SteamGridDB. |
| Play together: Co-op helper folder | `nucleus_path` | empty | Folder containing the unpacked co-op helper 2.4.2 (under C:\Program Files) required for multi-instance co-op and background streaming. |
| Play together: Max co-op players | `nucleus_coop_players` | `4` | Maximum players in a multi-instance co-op session (1 to 4). Actual limit depends on the game handler and available controllers. |
| Play together: Guest join behavior | `guest_join` | `off` (Off (join normally)) | Controls whether another paired device joining an active game becomes a guest (`off`, `ask`, or `allow`). |
| Play together: Default guest permissions | `guest_permission` | `controller` (Controller only) | Default input access for guests unless changed per guest. Controller is safest for co-op; full input allows operating Windows. |
| Lossless Scaling: Lossless Scaling path | `lossless_scaling_path` | empty | Path to LosslessScaling.exe or its install folder. Leave empty to auto-detect in Steam and standard locations. |
| Commands around every app: Global prep commands | `global_prep_cmd` | none | Commands run before any app starts (do) and after it exits (undo). If a do command fails, the app will not launch. |
| Commands around every app: Global pause/resume commands | `global_state_cmd` | none | Commands run whenever any stream resumes (do) or pauses (undo), before the app's own state commands. |
| Commands from devices: Quick PC commands | `server_cmd` | none | Custom commands devices with PC commands permission can run from their stream menu ([stream menu commands](#stream-menu-commands)). |

Earlier releases kept these five options once for each launcher, under `<launcher>_auto_sync`, `<launcher>_autosync_remove_uninstalled`, `<launcher>_sync_all_installed`, `<launcher>_recent_games` and `<launcher>_recent_max_age_days` (`steam`, `epic`, `battlenet`, `microsoft`, `ea`, `ubisoft`, `gog`, `library_local` and `playnite`). Rubylight folds them into the shared settings when it loads a configuration: the shared value is the one every launcher agreed on, and a launcher whose value differed keeps its own key, which the sync still reads in place of the shared value. Saving a different value for a shared setting applies it to every launcher again.

#### Launcher options (on the Games page)

The Games tab lists these as one row, Game sources, with a link to the Games page; a link to a launcher's group, or to one of these settings, opens the group in full, and a changed one shows by itself.

| Setting | Key | Default | What it does |
| --- | --- | --- | --- |
| Steam options: Steam library | `steam_enabled` | `true` | Sync installed Steam games and cover art into your library, and end the stream when the game exits. |
| Steam options: Include Steam tools & DLC | `steam_include_tools` | `false` | Also import Steam tools, runtimes, and redistributables alongside games. |
| Steam options: Include non-Steam shortcuts | `steam_include_shortcuts` | `false` | Also import non-Steam games and shortcuts added to Steam. |
| Steam options: Excluded games | `steam_exclude_games` | none | JSON list of Steam app IDs or game names to exclude from sync, e.g. ["570", {"name": "Dota 2"}]. |
| Epic Games options: Epic Games library | `library_epic_enabled` | `true` | Sync installed Epic Games titles and cover art into your library, and end the stream when the game exits. |
| Epic Games options: Excluded games | `epic_exclude_games` | none | JSON list of Epic Games names or IDs to exclude from sync, e.g. [{"name": "Fortnite"}]. |
| Battle.net options: Battle.net library | `library_battlenet_enabled` | `true` | Sync installed Battle.net games into your library and end the stream when the game exits. |
| Battle.net options: Excluded games | `battlenet_exclude_games` | none | JSON list of Battle.net game names or IDs to exclude from sync, e.g. [{"name": "Overwatch 2"}]. |
| Microsoft Store and Xbox options: Microsoft Store and Xbox library | `library_microsoft_enabled` | `true` | Sync installed Xbox app and Microsoft Store games into your library and end the stream when the game exits. |
| Microsoft Store and Xbox options: Excluded games | `microsoft_exclude_games` | none | JSON list of Microsoft Store or Xbox game names or IDs to exclude from sync, e.g. [{"name": "Halo Infinite"}]. |
| EA app options: EA app library | `library_ea_enabled` | `true` | Sync installed EA app games into your library and end the stream when the game exits. |
| EA app options: Excluded games | `ea_exclude_games` | none | JSON list of EA app game names or IDs to exclude from sync, e.g. [{"name": "Apex Legends"}]. |
| Ubisoft Connect options: Ubisoft Connect library | `library_ubisoft_enabled` | `true` | Sync installed Ubisoft Connect games into your library and end the stream when the game exits. |
| Ubisoft Connect options: Excluded games | `ubisoft_exclude_games` | none | JSON list of Ubisoft Connect game names or IDs to exclude from sync, e.g. [{"name": "Assassin's Creed Mirage"}]. |
| GOG options: GOG library | `library_gog_enabled` | `true` | Sync installed GOG Galaxy and standalone GOG games into your library and end the stream when the game exits. |
| GOG options: Excluded games | `gog_exclude_games` | none | JSON list of GOG game names or IDs to exclude from sync, e.g. [{"name": "Cyberpunk 2077"}]. |

### Network

| Setting | Key | Default | What it does |
| --- | --- | --- | --- |
| Pairing: Allow new pairings | `enable_pairing` | `true` | Allow new devices to pair with this PC. Already paired devices continue working when turned off. |
| Pairing: Full-screen pairing PIN prompt | `pairing_pin_popup` | `false` | Show a full-screen PIN prompt on this PC when a local network device asks to pair, navigable by keyboard, touch, or gamepad. |
| Discovery and internet: Automatic port forwarding | `upnp` | `false` | Forward streaming ports automatically through UPnP, PCP, or NAT-PMP for remote play. [Play over the internet](#play-over-the-internet) |
| Discovery and internet: Play over the internet | `internet_play` | `false` | Let paired Nightjar devices connect over the internet without port forwarding using STUN and a public DHT. Requires a restart. [Play over the internet](#play-over-the-internet) |
| Discovery and internet: Local network discovery | `enable_discovery` | `true` | Broadcast this PC on your local network (mDNS) so clients find it automatically. When off, add this PC by IP address. |
| Discovery and internet: STUN servers | `internet_play_stun_servers` | empty | Comma-separated STUN servers (host:port) for public IP detection. Empty uses built-in defaults. Requires a restart. |
| Discovery and internet: Remote wake relay | `away_wake_relay` | `false` | Allow an always-on paired Nightjar device on your LAN to wake this PC over the internet. Requires Play over the internet. [Away wake relay](#away-wake-relay) |
| Streams: Local network encryption | `lan_encryption_mode` | `0` (Off) | Encrypts stream traffic on your local network (including Tailscale). Off avoids extra CPU work on slower clients; Required blocks unencrypted clients. |
| Streams: Internet encryption | `wan_encryption_mode` | `1` (Optional (when supported)) | Encrypts streams outside your local network. Off sends unencrypted video over the internet; Required blocks clients without encryption. |
| Streams: Disconnect timeout | `ping_timeout` | `10000` ms | How long to wait without a response from a client before ending its stream. Longer waits survive brief drops but hold sessions open longer. |
| Streams: Prioritize stream traffic (DSCP) | `dscp_tagging` | `true` | Marks local stream packets so supported routers and Wi-Fi prioritize video and audio. Turn off if your router stutters or drops marked packets. |
| WebRTC: WebRTC server | `webrtc_server` | `false` | Allow local TVs and browsers using the Moonlight WebRTC protocol to connect. Off by default because setup traffic is unencrypted. |
| WebRTC: WebRTC signaling port | `webrtc_port` | `8000` | TCP port used by WebRTC clients for connection setup. Discovery always uses UDP 8000. |
| WebRTC: WebRTC media port | `webrtc_media_port` | `8001` | UDP port for WebRTC video, audio, and input. Change only if another program uses it. |
| File transfer: File transfer | `file_transfer` | `false` | Allow paired devices to upload and download files on this PC. Requires per-device upload or download permission. |
| File transfer: File transfer folder | `file_transfer_dir` | empty | Folder used for uploads and downloads. Leave empty to use Downloads\Rubylight. |
| File transfer: Max file size | `file_transfer_max_mb` | `4096` MiB | Maximum allowed size for uploaded files. Larger uploads are rejected before transfer starts. |
| File transfer: Transfer speed limit while streaming | `file_transfer_stream_mbps` | `50` Mbit/s | Caps combined upload and download speed during active streams so file transfers do not cause stutter. Set to 0 for unlimited speed. |
| Shared folders: Shared folders | `shared_folders` | none | PC folders that paired devices can browse and access. Grant access per device on the Devices page. |
| Clipboard: Clipboard images | `clipboard_image` | `true` | Allow devices with clipboard permission to copy and paste images in addition to text. |
| Clipboard: Max clipboard image size | `clipboard_image_max_mb` | `16` MiB | Maximum PNG size allowed for clipboard image sync in either direction. |
| Ports and addresses: Base port | `port` | `47989` | Starting network port used by Moonlight and Rubylight services. Change only if another program conflicts; moves this console's port too. |
| Ports and addresses: IP protocol | `address_family` | `ipv4` (IPv4 only) | Choose IPv4 only or IPv4 and IPv6. Ignored when a specific Listen address is set. |
| Ports and addresses: Listen address | `bind_address` | empty | Restrict connections and discovery to one local IP address on this PC. Leave empty to listen on all network interfaces. |

### Advanced

| Setting | Key | Default | What it does |
| --- | --- | --- | --- |
| Console: Web console access | `origin_web_ui_allowed` | `lan` (Local network) | Controls which networks can open this console and its API. Local network is recommended; Any network exposes the console to the internet. |
| Console: Trusted web origins | `csrf_allowed_origins` | none | Extra web origins allowed to modify settings when accessing this console through a reverse proxy. |
| Console: Sign-in token lifetime | `session_token_ttl_seconds` | `7200` s | How long a console sign-in token lasts before automatic browser renewal. |
| Console: Remembered sign-in duration | `remember_me_refresh_token_ttl_seconds` | `604800` s | How long Keep me signed in stays active in a browser (up to 366 days). Lower on shared PCs. |
| Logging: Log level | `min_log_level` | `info` (Information) | Detail level written to the Rubylight log. Applies immediately; use Debug when reporting issues. |
| Logging: Log file path | `log_path` | `logs/butterpollo.log` | File path for the Rubylight log. Relative paths are stored inside the configuration folder. |
<!-- END GENERATED SETTINGS -->

## Further reference

- [Features](features.md)
- [Measured performance and testing conditions](../rust/PERFORMANCE.md)
- [Console settings definitions](../rust/web/src/lib/settings-schema.ts), including [video](../rust/web/src/lib/schema/video.ts), [display](../rust/web/src/lib/schema/display.ts) and [general settings](../rust/web/src/lib/schema/basics.ts)
- [Configuration parser](../rust/core/config/src/config.rs) and [allowed overrides](../rust/core/config/src/config/overrides.rs)
- [Historical C++ configuration reference](https://github.com/RamazanKara/Rubylight/blob/2.0.0-rc.23/docs/legacy/configuration-cpp.md) — preserved for older installations; its defaults and platform advice do not describe the current Rust host.
