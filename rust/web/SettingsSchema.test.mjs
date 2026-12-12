import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createTestServer } from './test-server.mjs';

const server = await createTestServer({ configFile: false });
const { schema } = await server.ssrLoadModule('/src/lib/settings-schema.ts');
const types = await server.ssrLoadModule('/src/lib/settings-types.ts');
const values =await server.ssrLoadModule('/src/components/settings/values.ts');
const { computeChanges, describeDefault, differsFromDefault, effective, numberError, toServerCommands } = values;
const { matchesSetting, searchWords } = await server.ssrLoadModule('/src/components/settings/search.ts');
const { settings: pending } = await server.ssrLoadModule('/src/lib/schema/extensions.ts');
const { ALWAYS_ON } = await server.ssrLoadModule('/src/lib/schema/main.ts');
const shipped = new Map(schema.settings.map(setting => [setting.key, setting]));
// An always-on setting ships in Debug switches with a troubleshooting description; these tests are
// about each setting's own definition, so they read it from its part file (the Debug switch itself
// is checked in SettingsHome.test.mjs).
const parts = (await Promise.all(['basics', 'video', 'display', 'library', 'extensions']
  .map(name => server.ssrLoadModule(`/src/lib/schema/${name}.ts`)))).flatMap(part => part.settings);
const own = new Map(parts.map(setting => [setting.key, setting]));
const settings = new Map(schema.settings.map(setting => [
  setting.key,
  ALWAYS_ON.includes(setting.key) ? { ...own.get(setting.key), advanced: setting.advanced } : setting,
]));
const categoryOf = setting => schema.categories.find(category => category.id === setting.category);

test('disconnect behavior defaults to restore and the paused timeout shows when keeping', () => {
  assert.equal(settings.get('dd_disconnect_behavior').default, 'restore');
  assert.equal(settings.get('dd_config_revert_delay').visibleWhen, undefined);
  assert.equal(settings.get('dd_config_revert_on_disconnect'), undefined);
  assert.equal(settings.get('dd_hold_layout_while_paused').default, false);
  const retention = settings.get('dd_paused_virtual_display_timeout_secs');
  assert.equal(retention.visibleWhen({}), false);
  assert.equal(retention.visibleWhen({ dd_disconnect_behavior: 'keep_while_paused' }), true);
});

test('one error correction percentage serves every codec', () => {
  // The host's decay and the cap on a device's choice are retired; PyroWave follows Error correction.
  assert.equal(settings.has('adaptive_fec'), false);
  assert.equal(settings.has('fec_max_percentage'), false);
  assert.match(settings.get('fec_percentage').details, /PyroWave included/);
  const pyrowave = settings.get('pyrowave_critical_fec_percentage');
  assert.equal(pyrowave.visibleWhen({}), false);
  assert.equal(pyrowave.visibleWhen({ pyrowave_critical_fec_percentage: 20 }), false);
  assert.equal(pyrowave.visibleWhen({ fec_percentage: 30, pyrowave_critical_fec_percentage: 30 }), false);
  assert.equal(pyrowave.visibleWhen({ pyrowave_critical_fec_percentage: 40 }), true);
});

test('HDR dynamic metadata defaults on and ships HDR Vivid as a normal feature', () => {
  const setting = settings.get('hdr_dynamic_metadata');
  assert.equal(setting.default, true);
  assert.equal(setting.control.kind, 'toggle');
  assert.deepEqual([setting.category, setting.group], ['hdr', 'HDR']);
  assert.match(setting.details, /HEVC streams also carry HDR Vivid/);
  // Stock Moonlight strips HEVC SEI, so the reach is stated, not implied.
  assert.match(setting.details, /Moonlight drops them from HEVC before the decoder; Nightjar keeps them/);
  assert.doesNotMatch(`${setting.label} ${setting.description} ${setting.details}`, /experimental/i);
  assert.equal(differsFromDefault(setting, {}, {}), false);
  assert.equal(differsFromDefault(setting, {}, { hdr_dynamic_metadata: false }), true);
});

test('descriptions stay to two short sentences and keep the finer points behind More', () => {
  for (const setting of schema.settings) {
    assert(setting.description.length <= 180, `${setting.key}: ${setting.description.length} characters`);
    assert((setting.description.match(/[.!?](\s|$)/g) ?? []).length <= 2, setting.key);
    if (setting.details !== undefined) assert(setting.details.trim().length > 20, setting.key);
  }
  for (const category of schema.categories) assert(category.description.length <= 48, category.id);
});

test('search finds words that moved behind More, and configuration keys', () => {
  const find = (query, key) => matchesSetting(settings.get(key), categoryOf(settings.get(key)), searchWords(query));
  assert.equal(find('usbip-win2', 'gamepad'), true);
  assert.equal(find('fec_percentage', 'fec_percentage'), true);
  assert.equal(find('fec percentage', 'fec_percentage'), true);
  assert.equal(find('amd quality', 'amd_quality'), true);
  assert.equal(find('nvenc preset', 'nvenc_preset'), true);
  assert.equal(find('amd quality', 'nvenc_preset'), false);
});

test('the default is shown only when the saved value would differ from it', () => {
  const fec = settings.get('fec_percentage');
  assert.equal(differsFromDefault(fec, {}, {}), false);
  assert.equal(differsFromDefault(fec, {}, { fec_percentage: 20 }), false);
  assert.equal(differsFromDefault(fec, {}, { fec_percentage: '"20"' }), false);
  assert.equal(differsFromDefault(fec, {}, { fec_percentage: 30 }), true);
  assert.equal(differsFromDefault(fec, { fec_percentage: 30 }, {}), true);
  // Clearing the field or resetting goes back to the default.
  assert.equal(differsFromDefault(fec, { fec_percentage: '' }, { fec_percentage: 30 }), false);
  assert.equal(differsFromDefault(fec, { fec_percentage: null }, { fec_percentage: 30 }), false);
  // Spellings the host reads as the default.
  assert.equal(differsFromDefault(settings.get('stream_audio'), {}, { stream_audio: 'enabled' }), false);
  assert.equal(differsFromDefault(settings.get('hevc_mode'), {}, { hevc_mode: '0' }), false);
  assert.equal(differsFromDefault(settings.get('hevc_mode'), {}, { hevc_mode: 3 }), false);
  assert.equal(differsFromDefault(settings.get('hevc_mode'), {}, { hevc_mode: 1 }), true);
});

test('spellings the host reads as an option show as that option', () => {
  const shown = (key, stored) => values.normalise(settings.get(key), stored);
  for (const [key, stored, option] of [
    // framegen.rs reads letters and digits only.
    ['virtual_display_refresh', 'fixed-480hz', '480hz'],
    ['virtual_display_refresh', 'fixed-480-hz', '480hz'],
    ['virtual_display_refresh', 480, '480hz'],
    ['virtual_display_refresh', '8x', '480hz'],
    ['virtual_display_refresh', 'fixed-1000hz', 'vrr'],
    ['virtual_display_refresh', 'fixed-1000-hz', 'vrr'],
    ['virtual_display_refresh', 1000, 'vrr'],
    ['virtual_display_refresh', 'fixed_2x', 'legacy'],
    ['virtual_display_refresh', 'Smooth', 'enabled'],
    ['virtual_display_refresh', false, 'disabled'],
    ['rtss_frame_limit_type', 'front-edge-sync', 'front edge sync'],
    ['rtss_frame_limit_type', 'back_edge_sync', 'back edge sync'],
    ['rtss_frame_limit_type', 'nvidia-reflex', 'nvidia reflex'],
    ['hevc_mode', '2', '0'],
    ['hevc_mode', '3', '0'],
    ['av1_mode', 2, '0'],
    // config.rs log_level; the fallback console writes numbers.
    ['min_log_level', 0, 'verbose'],
    ['min_log_level', 'trace', 'verbose'],
    ['min_log_level', 2, 'info'],
    ['min_log_level', '3', 'warning'],
    ['min_log_level', 'WARN', 'warning'],
    ['min_log_level', 5, 'error'],
    ['min_log_level', 6, 'none'],
    ['min_log_level', 'Debug', 'debug'],
    ['encoder', 'amdvce', 'amf'],
    ['encoder', 'amdvce_experimental', 'amf'],
    ['encoder', 'amdvce_ffmpeg', 'amf'],
    ['encoder', 'amdvce_legacy', 'amf'],
    ['encoder', 'nvenc_experimental', 'nvenc'],
    ['encoder', 'nvenc_legacy', 'nvenc'],
    ['capture', 'dxgi', 'ddx'],
    ['capture', 'DDX', 'ddx'],
    ['frame_pacing', 'fixed', 'grid'],
    ['virtual_display_layout', 'Extended-Primary', 'extended_primary'],
    ['virtual_display_layout', 'ensure_only_display', 'exclusive'],
    ['gamepad', 'ds5', 'vhf_ds5'],
    ['gamepad', 'x360', 'vhf_xbox_one'],
    ['locale', 'pt-br', 'pt_BR'],
    ['locale', 'DE', 'de'],
  ]) {
    assert.equal(shown(key, stored), option, `${key} = ${JSON.stringify(stored)}`);
  }
  // Where the host compares exactly, or does not read a spelling, it stays as saved.
  for (const [key, stored] of [
    ['encoder', 'AMDVCE'],
    ['gamepad', 'DS5'],
    ['min_log_level', '7'],
    ['virtual_display_refresh', '4x'],
  ]) {
    assert.equal(shown(key, stored), stored, `${key} = ${stored}`);
  }
});

test('every alias names one of its setting\'s options', () => {
  for (const setting of schema.settings) {
    if (!setting.aliases) continue;
    assert.equal(setting.control.kind, 'select', setting.key);
    const options = new Set(setting.control.options.map(option => option.value));
    for (const [spelling, option] of Object.entries(setting.aliases.spellings ?? {})) {
      assert(options.has(option), `${setting.key}: ${spelling} -> ${option}`);
      assert(!options.has(spelling), `${setting.key}: ${spelling} is an option`);
    }
  }
});

test('a saved alias is written back only when the edit means something else', () => {
  const encoder = settings.get('encoder');
  // Choosing the option the alias already means sends nothing.
  assert.deepEqual(computeChanges(settings, { encoder: 'amf' }, { encoder: 'amdvce' }), {});
  assert.deepEqual(computeChanges(settings, { min_log_level: 'info' }, { min_log_level: 2 }), {});
  assert.deepEqual(computeChanges(settings, { encoder: 'nvenc' }, { encoder: 'amdvce' }), { encoder: 'nvenc' });
  assert.deepEqual(computeChanges(settings, { encoder: null }, { encoder: 'amdvce' }), { encoder: null });
  // An alias of the default is the default.
  assert.equal(differsFromDefault(settings.get('virtual_display_refresh'), {}, { virtual_display_refresh: 'legacy' }), false);
  assert.equal(differsFromDefault(settings.get('virtual_display_refresh'), {}, { virtual_display_refresh: '2x' }), false);
  assert.equal(differsFromDefault(settings.get('virtual_display_refresh'), {}, { virtual_display_refresh: 'enabled' }), true);
  assert.equal(differsFromDefault(settings.get('virtual_display_refresh'), {}, { virtual_display_refresh: 'vrr' }), true);
  assert.equal(differsFromDefault(settings.get('min_log_level'), {}, { min_log_level: 2 }), false);
  assert.equal(differsFromDefault(encoder, {}, { encoder: 'amdvce' }), true);
  // Visibility follows what the host reads.
  const current = values.currentValues(schema.settings, {}, { encoder: 'amdvce' });
  assert.equal(current.encoder, 'amf');
  assert.equal(settings.get('amd_quality').visibleWhen(current), true);
});

test('each encoder group shows for its encoder, and Automatic shows the one for this PC\'s GPUs', () => {
  const { NATIVE_ENCODERS } = types;
  const groups = { amf: 'AMD AMF', nvenc: 'NVIDIA NVENC' };
  for (const [backend, group] of Object.entries(groups)) {
    const members = [...settings.values()].filter(setting => setting.group === group);
    assert(members.length >= 1, group);
    for (const setting of members) {
      assert.match(setting.inactiveHint ?? '', backend === 'amf' ? /AMD AMF/ : /NVIDIA NVENC/, setting.key);
      const shown = (values) => setting.visibleWhen(values);
      // Chosen by name, including Apollo's and Vibepollo's names, whatever the GPUs.
      for (const encoder of backend === 'amf' ? ['amf', 'amdvce', 'amdvce_legacy'] : ['nvenc', 'nvenc_experimental', 'nvenc_legacy']) {
        assert.equal(shown({ encoder, [NATIVE_ENCODERS]: ['amf', 'nvenc'] }), true, `${setting.key} with ${encoder}`);
        assert.equal(shown({ encoder, [NATIVE_ENCODERS]: [] }), true, `${setting.key} with ${encoder}`);
      }
      // Naming the other vendor's encoder hides it.
      assert.equal(shown({ encoder: backend === 'amf' ? 'nvenc' : 'amf', [NATIVE_ENCODERS]: ['amf', 'nvenc'] }), false, setting.key);
      // Automatic (and PyroWave, automatic for other codecs) follows the GPUs.
      for (const encoder of [undefined, 'auto', 'pyrowave']) {
        assert.equal(shown({ encoder, [NATIVE_ENCODERS]: [backend] }), true, `${setting.key} with ${encoder}`);
        assert.equal(shown({ encoder, [NATIVE_ENCODERS]: [backend === 'amf' ? 'nvenc' : 'amf'] }), false, `${setting.key} with ${encoder}`);
        assert.equal(shown({ encoder, [NATIVE_ENCODERS]: ['amf', 'nvenc'] }), true, `${setting.key} with ${encoder}`);
      }
      // Before the GPUs are known, AMF shows as before and NVENC waits.
      assert.equal(shown({ encoder: 'auto' }), backend === 'amf', setting.key);
    }
  }
});

test('encoder focus shows in the Encoder group for AMF and for NVENC', () => {
  const { NATIVE_ENCODERS } = types;
  const focus = settings.get('encoder_focus');
  assert.equal(focus.group, 'Encoder');
  assert.match(focus.inactiveHint, /AMD AMF or NVIDIA NVENC/);
  for (const encoder of ['amf', 'nvenc']) {
    assert.equal(focus.visibleWhen({ encoder, [NATIVE_ENCODERS]: ['amf', 'nvenc'] }), true, encoder);
  }
  for (const native of [['amf'], ['nvenc']]) {
    assert.equal(focus.visibleWhen({ encoder: 'auto', [NATIVE_ENCODERS]: native }), true, native[0]);
  }
});

test('Automatic uses AMF on AMD and NVENC on NVIDIA GPUs, or on the chosen graphics card', () => {
  const gpu = (name, vendor, pnp_id = null) => ({ name, vendor, dedicated_memory: 0, luid: [1, 0], pnp_id });
  const radeon = gpu('AMD Radeon RX 7900 XT', 0x1002, 'PCI\\VEN_1002&DEV_744C\\1');
  const geforce = gpu('NVIDIA GeForce RTX 4090', 0x10de, 'PCI\\VEN_10DE&DEV_2684\\1');
  // As encoder_gpu.rs: by vendor ID; Intel has no native encoder.
  assert.deepEqual(values.nativeEncoders([radeon, gpu('Intel(R) Arc(TM) A770', 0x8086)], ''), ['amf']);
  assert.deepEqual(values.nativeEncoders([radeon, geforce], ''), ['amf', 'nvenc']);
  assert.deepEqual(values.nativeEncoders([radeon, geforce], 'nvidia geforce rtx 4090'), ['nvenc']);
  // The device ID wins over the name, as on the host.
  assert.deepEqual(values.nativeEncoders([radeon, geforce], 'NVIDIA GeForce RTX 4090', 'pci\\ven_1002&dev_744c\\1'), ['amf']);
  assert.deepEqual(values.nativeEncoders([radeon], 'Unavailable GPU'), []);
  assert.deepEqual(values.nativeEncoders(null, ''), []);
});

test('the encoders offered are Automatic, AMD AMF, NVIDIA NVENC and PyroWave', () => {
  assert.deepEqual(settings.get('encoder').control.options.map(option => option.value), ['auto', 'amf', 'nvenc', 'pyrowave']);
  assert.deepEqual(Object.keys(settings.get('encoder').aliases.spellings).sort(), ['amdvce', 'amdvce_experimental', 'amdvce_ffmpeg', 'amdvce_legacy', 'nvenc_experimental', 'nvenc_legacy']);
  assert.deepEqual(settings.get('rtss_frame_limit_type').control.options.map(option => option.value), ['auto', 'async', 'front edge sync', 'back edge sync', 'nvidia reflex']);
  for (const setting of schema.settings) assert.doesNotMatch(setting.key, /^(qsv_|sw_)|^(min_threads|frame_limiter_disable_vsync|dd_wa_dummy_plug_hdr10)$/, setting.key);
});

test('the NVENC group holds exactly the settings the NVENC encoder reads, with its defaults', async () => {
  const { readFile } = await import('node:fs/promises');
  // The encoder's settings, the GPU priority it runs at and the driver's power profile.
  const source = (await Promise.all(['../core/media-policy/src/nvenc.rs', '../windows/graphics/src/gpu_priority.rs', '../windows/graphics/src/nvidia_profile.rs']
    .map(path => readFile(new URL(path, import.meta.url), 'utf8')))).join('\n');
  const read = [...new Set([...source.matchAll(/"(nvenc_[a-z0-9_]+)"/g)].map(match => match[1]))].sort();
  const shown = [...settings.values()].filter(setting => setting.key.startsWith('nvenc_'));
  assert.deepEqual(shown.map(setting => setting.key).sort(), read);
  assert(shown.every(setting => setting.group === 'NVIDIA NVENC' && setting.category === 'encoders'));
  assert.equal(settings.get('nvenc_preset').default, '1');
  for (const setting of shown) assert.doesNotMatch(`${setting.label} ${setting.description} ${setting.details ?? ''}`, /experimental|FFmpeg/i, setting.key);
});

test('frame rates the host parses reject a fourth decimal place', () => {
  // framegen.rs Rate::parse: a fixed refresh rate with four decimals fails every stream.
  for (const key of ['dd_manual_refresh_rate', 'frame_limiter_fps_limit']) {
    const setting = settings.get(key);
    assert.equal(numberError(setting, '59.9401'), 'Enter at most three decimal places.', key);
    assert.equal(numberError(setting, '59.94'), '', key);
    assert.equal(numberError(setting, '119.880'), '', key);
    assert.equal(numberError(setting, '120'), '', key);
  }
  assert.equal(numberError(settings.get('key_repeat_frequency'), '24.95'), '');
});

test('a fixed resolution must be WIDTHxHEIGHT within the host limits', () => {
  assert.equal(typeof values.textError, 'function');
  const setting = settings.get('dd_manual_resolution');
  for (const ok of ['', '2560x1440', ' 1920 x 1080 ', '320x200', '7680x4320']) assert.equal(values.textError(setting, ok), '', ok);
  for (const bad of ['2560*1440', '2560X1440', '2560x', 'x1440', '2560x1440x60']) {
    assert.equal(values.textError(setting, bad), 'Enter WIDTHxHEIGHT, for example 2560x1440.', bad);
  }
  for (const bad of ['319x200', '7681x1080', '1920x199', '1920x4321']) {
    assert.match(values.textError(setting, bad), /width from 320 to 7680/, bad);
  }
  assert.equal(values.textError(settings.get('fallback_mode'), 'anything'), '');
  assert.equal(setting.requiredWhen({ dd_resolution_option: 'manual' }), true);
  assert.equal(setting.requiredWhen({ dd_resolution_option: 'auto' }), false);
  assert.equal(settings.get('dd_manual_refresh_rate').requiredWhen({ dd_refresh_rate_option: 'manual' }), true);
});

test('restore hotkey modifiers hide while the hotkey is off in any spelling the host accepts', () => {
  const setting = settings.get('dd_snapshot_restore_hotkey_modifiers');
  for (const off of ['', '0', 'none', 'OFF', ' disabled ']) {
    assert.equal(setting.visibleWhen({ dd_snapshot_restore_hotkey: off }), false, off);
  }
  assert.equal(setting.visibleWhen({ dd_snapshot_restore_hotkey: 'F12' }), true);
});

test('editing commands keeps fields the console does not show', () => {
  const prep = { do: 'a.cmd', undo: 'b.cmd', elevated: false, timeout_ms: 500 };
  const changes = computeChanges(settings, { global_prep_cmd: [{ ...prep, do: ' c.cmd ' }] }, { global_prep_cmd: [prep] });
  assert.deepEqual(changes, { global_prep_cmd: [{ ...prep, do: 'c.cmd' }] });
  const host = { name: 'Lock', cmd: 'lock.cmd', elevated: false, icon: 'lock' };
  assert.deepEqual(computeChanges(settings, { server_cmd: [{ ...host, name: 'Lock PC' }] }, { server_cmd: [host] }), {
    server_cmd: [{ ...host, name: 'Lock PC' }],
  });
});

test('host commands are shown as elevated only when the host would elevate them', () => {
  // stream.rs reads elevated with as_bool: the text "true" is not elevated.
  assert.equal(toServerCommands([{ name: 'a', cmd: 'a', elevated: 'true' }])[0].elevated, false);
  assert.equal(toServerCommands([{ name: 'a', cmd: 'a', elevated: true }])[0].elevated, true);
});

test('an unset virtual display mode keeps the OS-dependent default without hiding an explicit per-device choice', () => {
  const key = 'virtual_display_mode';
  const setting = settings.get(key);
  assert.equal(effective(setting, {}, {}), '');
  assert.equal(describeDefault(setting).text, 'One for each device on Windows 11 23H2 or later, otherwise a monitor');
  assert.deepEqual(computeChanges(settings, { [key]: 'per_client' }, {}), { [key]: 'per_client' });
  assert.deepEqual(computeChanges(settings, { [key]: '' }, { [key]: 'disabled' }), { [key]: null });
});

test('settings for one client or capture quirk stay out of the basic view', () => {
  assert.equal(settings.get('limit_framerate').advanced, true);
  assert.equal(settings.get('stream_preset').advanced, false);
  assert.equal(settings.get('max_bitrate').advanced, false);
});

test('foldStatus counts customized and unsaved settings and opens for unsaved ones', () => {
  const { foldStatus } = values;
  const group = [...settings.values()].filter(setting => setting.group === 'Frame pacing');
  const none = foldStatus(group, {}, {}, new Set());
  assert.deepEqual(none, { customized: 0, unsaved: 0, mustOpen: false });
  const stored = foldStatus(group, {}, { phase_lock: false }, new Set());
  assert.deepEqual(stored, { customized: 1, unsaved: 0, mustOpen: false });
  const edited = foldStatus(group, { phase_lock: false }, {}, new Set(['phase_lock']));
  assert.deepEqual(edited, { customized: 1, unsaved: 1, mustOpen: true });
  const reverted = foldStatus(group, { phase_lock: true }, { phase_lock: false }, new Set(['phase_lock']));
  assert.deepEqual(reverted, { customized: 0, unsaved: 1, mustOpen: true });
});

test('bitrate and pacing controllers say which one wins', () => {
  // The finer points live behind More; descriptions are capped at two short sentences.
  const says = (key, pattern) => assert.match(settings.get(key).details, pattern, key);
  says('bitrate_adaptation', /Client-managed bitrate overrides this/);
  says('packet_pacing', /fixed pacing cap/);
  // The retired host bitrate controller no longer switches the others off.
  for (const key of ['packet_pacing', 'bitrate_adaptation']) {
    const setting = settings.get(key);
    assert.doesNotMatch(`${setting.details} ${setting.inactiveHint ?? ''}`, /Adapt bitrate on this PC/, key);
    assert.equal(setting.visibleWhen?.({ host_adaptive_bitrate: true }) ?? true, true, key);
  }
});

test('the still-picture resend rate is not named like a floor on game frame rate', () => {
  const setting = settings.get('minimum_fps_target');
  assert.equal(setting.label, 'Static screen refresh rate');
  assert.match(setting.description, /unchanged screen/);
});

test('activating a virtual display is offered only where it changes the stream', () => {
  // display_session.rs: a virtual display is configured when the mode is not "disabled" or this is on.
  const activate = settings.get('dd_activate_virtual_display');
  assert.equal(activate.visibleWhen({}), true, 'unset is off before Windows 11 23H2');
  assert.equal(activate.visibleWhen({ virtual_display_mode: '' }), true);
  assert.equal(activate.visibleWhen({ virtual_display_mode: 'disabled' }), true);
  assert.equal(activate.visibleWhen({ virtual_display_mode: 'per_client' }), false);
  assert.equal(activate.visibleWhen({ virtual_display_mode: 'shared' }), false);
  // A device or app set to Off still gets a virtual display while this is on, so the row stays.
  assert.equal(activate.visibleWhen({ virtual_display_mode: 'per_client', dd_activate_virtual_display: true }), true);
  assert.equal(activate.visibleWhen({ virtual_display_mode: 'shared', dd_activate_virtual_display: 'true' }), true);
  assert.equal(activate.visibleWhen({ virtual_display_mode: 'shared', dd_activate_virtual_display: false }), false);
  assert.ok(activate.inactiveHint);
});

test('library counts and time limits reject fractions instead of saving values the host would ignore', () => {
  // These are Config::integer inputs in core/src/steam.rs and core/src/playnite.rs.
  for (const key of [
    'library_recent_games', 'library_recent_max_age_days', 'playnite_autosync_delete_after_days',
  ]) {
    const setting = settings.get(key);
    assert.equal(numberError(setting, '2.5'), 'Enter a whole number.', key);
    assert.equal(numberError(setting, '2'), '', key);
    assert.equal(numberError(setting, '0'), '', key);
    assert.equal(numberError(setting, ''), '', key);
  }
});

test('Epic and GOG scans default on, game folders default empty and their exclusions follow them', () => {
  // The host's defaults, in library::Settings::from_config (core/src/library.rs).
  assert.equal(settings.get('library_epic_enabled').default, true);
  assert.equal(settings.get('library_gog_enabled').default, true);
  const folders = settings.get('library_local_folders');
  assert.equal(folders.control.kind, 'list');
  assert.deepEqual(folders.default, []);
  const exclude = settings.get('library_local_exclude');
  assert.equal(exclude.control.kind, 'list');
  assert.equal(exclude.visibleWhen({}), false);
  assert.equal(exclude.visibleWhen({ library_local_folders: [] }), false);
  assert.equal(exclude.visibleWhen({ library_local_folders: ['D:\\Games'] }), true);
  assert.equal(exclude.visibleWhen({ library_local_folders: '["D:\\\\Games"]' }), true);
  assert.ok(exclude.inactiveHint);
  for (const key of ['library_epic_enabled', 'library_gog_enabled', 'library_local_folders', 'library_local_exclude']) {
    assert.equal(settings.get(key).category, 'library', key);
  }
});

test('every launcher has its switch and games to leave out in a group of its own, and the sync options are one shared group', () => {
  // The host's defaults: library::Options::from_config (core/src/library.rs) and core/src/steam.rs.
  const names = { epic: 'Epic Games', battlenet: 'Battle.net', microsoft: 'Microsoft Store and Xbox', ea: 'EA app', ubisoft: 'Ubisoft Connect', gog: 'GOG' };
  for (const [id, name] of Object.entries(names)) {
    const group = `${name} options`;
    const enabled = settings.get(`library_${id}_enabled`);
    assert.equal(enabled.label, `${name} library`);
    assert.match(enabled.description, /^Sync installed .+ into your library/, id);
    assert.equal(enabled.group, group, id);
    assert.equal(enabled.default, true, id);
    const exclude = settings.get(`${id}_exclude_games`);
    assert.equal(exclude.group, group, id);
    assert.equal(exclude.visibleWhen({}), true, id);
    assert.equal(exclude.visibleWhen({ [`library_${id}_enabled`]: false }), false, id);
    // The sync options are the shared Library sync group now (config/retired.rs fold_library_sync).
    for (const option of ['auto_sync', 'autosync_remove_uninstalled', 'sync_all_installed', 'recent_games', 'recent_max_age_days']) {
      assert.equal(settings.get(`${id}_${option}`), undefined, `${id}_${option}`);
    }
  }
  for (const option of ['auto_sync', 'autosync_remove_uninstalled', 'sync_all_installed', 'recent_games', 'recent_max_age_days']) {
    assert.equal(settings.get(`steam_${option}`), undefined, `steam_${option}`);
    assert.equal(settings.get(`playnite_${option}`), undefined, `playnite_${option}`);
    assert.equal(settings.get(`library_local_${option}`), undefined, `library_local_${option}`);
    assert.equal(settings.get(`library_${option}`).group, 'Library sync', option);
  }
  assert.equal(settings.get('library_auto_sync').default, true);
  assert.equal(settings.get('library_autosync_remove_uninstalled').default, true);
  assert.equal(settings.get('library_sync_all_installed').default, true);
  assert.equal(settings.get('library_recent_games').default, 10);
  assert.equal(settings.get('library_recent_max_age_days').default, 30);
  const recent = settings.get('library_recent_games');
  assert.equal(recent.visibleWhen({}), false);
  assert.equal(recent.visibleWhen({ library_sync_all_installed: false }), true);
  assert.equal(settings.get('library_recent_max_age_days').visibleWhen({ library_sync_all_installed: false }), true);
  assert.equal(settings.get('steam_enabled').default, true);
});

test('integer tuning steps reject fractions without forcing multiples of the arrow increment', () => {
  // Both are Config::integer inputs, in host/src/stream.rs and host/src/state.rs.
  for (const key of ['dd_config_revert_delay']) {
    const setting = settings.get(key);
    assert.equal(numberError(setting, '501.5'), 'Enter a whole number.', key);
    assert.equal(numberError(setting, '501'), '', key);
  }
  for (const [key, value] of [
    ['key_repeat_frequency', '24.9'],
    ['minimum_fps_target', '12.5'],
    ['frame_limiter_fps_limit', '59.94'],
    ['dd_manual_refresh_rate', '119.88'],
  ]) assert.equal(numberError(settings.get(key), value), '', key);
});

test('file transfer is off by default, its options show once it is on, and the draft round-trips', () => {
  const transfer = settings.get('file_transfer');
  assert.equal(transfer.default, false);
  assert.doesNotMatch(transfer.label, /Experimental/);
  assert.equal(transfer.advanced, false);
  const defaults = { file_transfer_dir: '', file_transfer_max_mb: 4096, file_transfer_stream_mbps: 50 };
  for (const [key, value] of Object.entries(defaults)) {
    const setting = settings.get(key);
    assert.equal(setting.default, value, key);
    assert.equal(setting.category, 'network', key);
    assert.equal(setting.visibleWhen({}), false, key);
    assert.equal(setting.visibleWhen({ file_transfer: 'enabled' }), true, key);
    assert.equal(differsFromDefault(setting, {}, {}), false, key);
  }
  assert.equal(settings.get('file_transfer_dir').control.browse, 'directory');
  // 0 is a valid rate: uploads run unpaced.
  assert.equal(numberError(settings.get('file_transfer_stream_mbps'), '0'), '');
  assert.notEqual(numberError(settings.get('file_transfer_max_mb'), '0'), '');
  const saved = { file_transfer: 'disabled' };
  const draft = { file_transfer: true, file_transfer_dir: 'D:\\Inbox', file_transfer_max_mb: 1024, file_transfer_stream_mbps: 0 };
  const sent = computeChanges(settings, draft, saved);
  assert.deepEqual(sent, draft);
  assert.deepEqual(computeChanges(settings, draft, { ...saved, ...sent }), {});
  assert.deepEqual(computeChanges(settings, { file_transfer: null }, sent), { file_transfer: null });
});

test('USB forwarding is live, unlabelled and off, and takes 1 to 16 devices once it is on', () => {
  const forwarding = settings.get('usb_forwarding');
  assert.deepEqual([forwarding.category, forwarding.group, forwarding.default, forwarding.advanced], ['input', 'USB devices', false, false]);
  assert.doesNotMatch(forwarding.label, /Experimental/);
  assert.equal(pending.some(setting => setting.key.startsWith('usb_')), false);
  const devices = settings.get('usb_max_devices');
  assert.deepEqual([devices.category, devices.group, devices.default], ['input', 'USB devices', 4]);
  assert.equal(devices.visibleWhen({}), false);
  assert.equal(devices.visibleWhen({ usb_forwarding: 'enabled' }), true);
  // core/src/config.rs: 1 to 16.
  for (const ok of ['1', '16']) assert.equal(numberError(devices, ok), '', ok);
  for (const bad of ['0', '17']) assert.notEqual(numberError(devices, bad), '', bad);
});

test('sleep after idle takes 0 or 5 to 1440 minutes, as the host does, and its suspended option follows it', () => {
  const minutes = settings.get('sleep_after_idle_minutes');
  assert.deepEqual([minutes.category, minutes.group, minutes.default, minutes.advanced], ['general', 'Sleep and wake', 0, false]);
  // core/src/config.rs: 0 (off) or between 5 and 1440.
  for (const ok of ['0', '5', '30', '1440', '']) assert.equal(numberError(minutes, ok), '', ok);
  for (const bad of ['3', '4']) assert.equal(numberError(minutes, bad), 'Enter 0 (off) or 5 to 1440 minutes.', bad);
  assert.equal(numberError(minutes, '1441'), 'Enter a number from 0 to 1440.');
  assert.equal(numberError(minutes, '7.5'), 'Enter a whole number.');
  const suspended = settings.get('sleep_while_suspended');
  assert.equal(suspended.default, false);
  assert.equal(suspended.visibleWhen({}), false);
  assert.equal(suspended.visibleWhen({ sleep_after_idle_minutes: '30' }), true);
  assert.equal(suspended.visibleWhen({ sleep_after_idle_minutes: 0 }), false);
});

test('the keyboard follows text fields without their text, typing with the device layout', () => {
  const follows = settings.get('keyboard_follows_focus');
  const surrounding = settings.get('text_input_surrounding_text');
  const layout = settings.get('keyboard_layout');
  assert.deepEqual([follows.default, surrounding.default, layout.default], [true, false, 'client']);
  assert.doesNotMatch(surrounding.label, /Experimental/);
  assert.doesNotMatch(surrounding.description, /Experimental/);
  for (const setting of [follows, surrounding, layout]) {
    assert.equal(setting.group, 'Keyboard', setting.key);
    assert.equal(setting.visibleWhen({ keyboard: false }), false, setting.key);
    assert.equal(setting.visibleWhen({}), true, setting.key);
  }
  assert.match(surrounding.description, /Never reads password fields/);
  assert.equal(surrounding.visibleWhen({ keyboard_follows_focus: false }), false);
});

test('image clipboard is on by default, unlabelled, and its limit follows it as the host checks it', () => {
  const images = settings.get('clipboard_image');
  assert.equal(images.default, true);
  assert.doesNotMatch(images.label, /Experimental/);
  const limit = settings.get('clipboard_image_max_mb');
  assert.deepEqual([limit.category, limit.group, limit.default], ['network', 'Clipboard', 16]);
  assert.equal(limit.visibleWhen({}), true);
  assert.equal(limit.visibleWhen({ clipboard_image: 'disabled' }), false);
  // core/src/config.rs: 1 to 64 MiB.
  for (const ok of ['1', '16', '64']) assert.equal(numberError(limit, ok), '', ok);
  for (const bad of ['0', '65', '1.5']) assert.notEqual(numberError(limit, bad), '', bad);
});

test('shared folders are a live list beside file transfer, empty by default', () => {
  const folders = settings.get('shared_folders');
  assert.deepEqual([folders.category, folders.group, folders.default], ['network', 'Shared folders', '[]']);
  assert.doesNotMatch(folders.label, /Experimental/);
  // Shared folders don't need File transfer on.
  assert.equal(folders.visibleWhen, undefined);
});

// The 3.0 settings whose features have shipped (settings30.rs keeps the same list).
const live = [
  'dd_rotation_option',
  'dd_manual_rotation',
  // Input: pen barrel roll, the device-drawn cursor and touch profiles.
  'pen_barrel_roll',
  'client_cursor',
  'touch_mode',
  'touch_sensitivity',
  'touch_gestures',
  // Nucleus Co-op.
  'nucleus_path',
  'nucleus_coop_players',
];

test('settings still pending stay out of the console, and shipped ones are in it', () => {
  assert.equal(pending.length, 10);
  for (const setting of pending) {
    const shipped = live.includes(setting.key);
    assert.equal(setting.pending === true, !shipped, setting.key);
    assert.equal(settings.has(setting.key), shipped, setting.key);
    assert.ok(schema.categories.some(category => category.id === setting.category), setting.key);
  }
});

test('touch profiles are unlabelled and their options show only as a mouse or trackpad', () => {
  const mode = settings.get('touch_mode');
  assert.doesNotMatch(mode.label, /Experimental/);
  assert.match(mode.description, /Requires Native pen and touch/);
  assert.equal(mode.default, 'client');
  for (const key of ['touch_sensitivity', 'touch_gestures']) {
    const setting = settings.get(key);
    assert.equal(setting.visibleWhen({}), false, key);
    assert.equal(setting.visibleWhen({ touch_mode: 'client' }), false, key);
    assert.equal(setting.visibleWhen({ touch_mode: 'mouse' }), true, key);
    assert.equal(setting.visibleWhen({ touch_mode: 'trackpad' }), true, key);
  }
});

test('display rotation is unlabelled, off by default, and its angle shows only when chosen', () => {
  const option = settings.get('dd_rotation_option');
  const angle = settings.get('dd_manual_rotation');
  for (const setting of [option, angle]) {
    assert.doesNotMatch(setting.label, /Experimental/, setting.key);
    assert.doesNotMatch(setting.description, /Experimental/, setting.key);
    assert.equal(setting.group, 'Streamed display', setting.key);
  }
  assert.equal(option.default, 'disabled');
  assert.deepEqual(option.control.options.map(o => o.value), ['disabled', 'auto', 'manual']);
  assert.deepEqual(angle.control.options.map(o => o.value), ['0', '90', '180', '270']);
  assert.equal(angle.visibleWhen({ dd_rotation_option: 'manual' }), true);
  assert.equal(angle.visibleWhen({ dd_rotation_option: 'auto' }), false);
  assert.equal(angle.visibleWhen({}), false);
});

test('pending keys are unique, and Foundation ports are neither credited in the console nor Experimental', () => {
  const keys = pending.map(setting => setting.key);
  assert.equal(new Set(keys).size, keys.length);
  for (const setting of pending) {
    assert.doesNotMatch(`${setting.label} ${setting.description} ${setting.details ?? ''}`, /Foundation|Annex/, setting.key);
  }
  for (const key of ['hdr_dynamic_metadata']) {
    const setting = settings.get(key) ?? pending.find(candidate => candidate.key === key);
    assert.doesNotMatch(`${setting.label} ${setting.description} ${setting.details ?? ''}`, /Experimental/, key);
  }
});

test('haptics from game audio are off by default, unlabelled, and their options follow the toggle', () => {
  const toggle = settings.get('audio_haptics');
  assert.equal(toggle.default, false);
  assert.doesNotMatch(toggle.label, /Experimental/);
  assert.equal(toggle.group, 'Controllers');
  assert.equal(toggle.visibleWhen({}), true);
  // Generated haptics go out with game vibration, so they hide with it.
  assert.equal(toggle.visibleWhen({ forward_rumble: false }), false);
  assert.equal(toggle.visibleWhen({ controller: 'disabled' }), false);
  const strength = settings.get('audio_haptics_strength');
  assert.equal(strength.default, 100);
  assert.equal(strength.category, 'input');
  assert.equal(strength.advanced, true);
  assert.equal(strength.visibleWhen({}), false);
  assert.equal(strength.visibleWhen({ audio_haptics: 'on' }), true);
  assert.equal(strength.visibleWhen({ audio_haptics: 'on', forward_rumble: 'off' }), false);
  assert.equal(differsFromDefault(strength, {}, {}), false);
  assert.equal(numberError(strength, '0'), '');
  assert.equal(numberError(strength, '200'), '');
  assert.notEqual(numberError(strength, '201'), '');
  const draft = { audio_haptics: true, audio_haptics_strength: 150 };
  const sent = computeChanges(settings, draft, {});
  assert.deepEqual(sent, draft);
  assert.deepEqual(computeChanges(settings, draft, sent), {});
});

test('every launcher adds every installed game unless the shared setting is false, and folds the recent-games mode', () => {
  const all = settings.get('library_sync_all_installed');
  assert.equal(all.default, true);
  const recent = settings.get('library_recent_games');
  assert.equal(recent.visibleWhen({}), false, 'an absent key means every installed game');
  assert.equal(recent.visibleWhen({ library_sync_all_installed: false }), true);
  assert.equal(settings.get('steam_exclude_games').advanced, true);
  assert.equal(settings.get('steam_enabled').group, 'Steam options');
  const shortcuts = settings.get('steam_include_shortcuts');
  assert.deepEqual([shortcuts.category, shortcuts.group, shortcuts.default, shortcuts.advanced], ['library', 'Steam options', false, true]);
  assert.equal(shortcuts.visibleWhen({}), true);
  assert.equal(shortcuts.visibleWhen({ steam_enabled: false }), false);
});

test('the host virtual display scale says a device that asks for its own scale gets it', () => {
  // rlDisplayScale (Nightjar's PC display scaling) wins over dd_virtual_display_scale.
  assert.match(settings.get('dd_virtual_display_scale').details, /Client display scaling requests take priority\./);
});

// Issue 56: a settings file with Usage and Quality preset on "Driver default" ran AMD's transcoding profile
// (AV1 latency mode off), and Maximum frame size 0 let keyframes outgrow error correction, with nothing
// in the console saying so.
const { withPreset } = await server.ssrLoadModule('/src/lib/stream-presets.ts');
const { caution, currentValues, handSetCautions } = values;
const amfValues = (described, config, native = ['amf']) => ({
  ...currentValues(described, {}, config),
  [types.NATIVE_ENCODERS]: native,
});
const costs = (config, native) =>
  handSetCautions(schema.settings, amfValues(schema.settings, config, native), {}, config).map(({ setting }) => setting.key);

test('AMF values that cost the stream say so; the defaults and costless choices say nothing', () => {
  assert.deepEqual(costs({}), []);
  assert.deepEqual(costs({ amd_quality: 'quality' }), ['amd_quality']);
  assert.match(caution(settings.get('amd_quality'), amfValues(schema.settings, { amd_quality: 'quality' })), /especially on AV1/);
  // AMF settings do not apply where Automatic uses NVENC.
  assert.deepEqual(costs({ amd_quality: 'quality' }, ['nvenc']), []);
  for (const config of [{ amd_quality: 'speed' }, { amd_quality: 'balanced' }, { amd_quality: 'auto' }]) {
    assert.deepEqual(costs(config), [], JSON.stringify(config));
  }
});

test('a value that exposes the PC, loses progress or adds delay says so; the defaults say nothing', () => {
  const risks = (config) =>
    handSetCautions(schema.settings, currentValues(schema.settings, {}, config), {}, config).map(({ setting }) => setting.key);
  assert.deepEqual(risks({}), []);
  for (const [config, key, text] of [
    [{ upnp: 'enabled' }, 'upnp', /exposed to the internet/],
    [{ wan_encryption_mode: 0 }, 'wan_encryption_mode', /without encryption/],
    [{ origin_web_ui_allowed: 'wan' }, 'origin_web_ui_allowed', /reachable from the internet/],
    [{ enable_dsu_server: 'enabled', dsu_server_lan: 'enabled' }, 'dsu_server_lan', /Unauthenticated/],
    [{ dd_configuration_option: 'ensure_only_display' }, 'dd_configuration_option', /monitors will turn off/],
    [{ terminate_on_pause: 'enabled' }, 'terminate_on_pause', /Unsaved game progress/],
    [{ exit_timeout: 0 }, 'exit_timeout', /force-closed immediately/],
    [{ guest_join: 'allow' }, 'guest_join', /without asking/],
    [{ frame_pacing: 'grid' }, 'frame_pacing', /Adds latency/],
  ]) {
    assert.deepEqual(risks(config), [key], JSON.stringify(config));
    assert.match(caution(settings.get(key), currentValues(schema.settings, {}, config)), text, key);
  }
  for (const config of [
    { wan_encryption_mode: 2 }, { origin_web_ui_allowed: 'pc' }, { dd_configuration_option: 'ensure_primary' },
    { exit_timeout: 30 }, { guest_join: 'ask' },
  ]) assert.deepEqual(risks(config), [], JSON.stringify(config));
});

test('the DSU server is on this PC unless local-network access is turned on', () => {
  const server = settings.get('enable_dsu_server');
  assert.equal(server.restart, true);
  assert.match(server.description, /Turn off unless you use emulators/);
  assert.match(server.details, /127\.0\.0\.1/);
  assert.match(server.details, /no password/);
  assert.match(server.details, /Enable LAN access below/);
  assert.equal(server.cautionWhen, undefined);
  const lan = settings.get('dsu_server_lan');
  assert.deepEqual([lan.category, lan.group, lan.default], ['input', 'Controllers', false]);
  assert.equal(lan.restart, true);
  assert.match(lan.description, /emulators on other PCs/);
  assert.match(lan.description, /unauthenticated/i);
  assert.match(lan.description, /read controller input/);
  assert.match(lan.details, /read controller input/i);
  assert.match(lan.details, /trusted networks/i);
  assert.match(lan.cautionWhen({ dsu_server_lan: 'enabled' }), /Unauthenticated/);
  assert.equal(lan.cautionWhen({ dsu_server_lan: 'disabled' }), undefined);
  // It only appears once controllers and the DSU server are on.
  assert.equal(lan.visibleWhen({}), false);
  assert.equal(lan.visibleWhen({ enable_dsu_server: 'enabled' }), true);
  assert.equal(lan.visibleWhen({ controller: false, enable_dsu_server: 'enabled' }), false);
});

test('a dismissed caution stays dismissed when another listed one is fixed, and a new costly value shows again', () => {
  const { cautionPairs, cautionsPending, dismissCautions } = values;
  const config = { amd_quality: 'quality', frame_pacing: 'grid' };
  const listed = handSetCautions(schema.settings, amfValues(schema.settings, config), {}, config);
  const pairs = cautionPairs(listed, amfValues(schema.settings, config));
  assert.deepEqual(pairs, ['frame_pacing=grid', 'amd_quality=quality']);
  assert.equal(cautionsPending(pairs, []), true);
  const dismissed = dismissCautions(pairs, []);
  assert.equal(cautionsPending(pairs, dismissed), false);
  // Quality fixed: the pacing caution the user already dismissed stays dismissed.
  assert.equal(cautionsPending(['frame_pacing=grid'], dismissed), false);
  // Another costly value, or a listed setting moved to another costly value, shows the banner again.
  assert.equal(cautionsPending([...pairs, 'upnp=enabled'], dismissed), true);
  assert.equal(cautionsPending(['amd_quality=quality', 'exit_timeout=0'], dismissed), true);
  assert.equal(cautionsPending([], dismissed), false);
  assert.deepEqual(dismissCautions(['upnp=enabled'], dismissed), [...pairs, 'upnp=enabled']);
});

test('retired PyroWave encode overlap and Playnite focus-exit-on-first settings are absent from the schema', () => {
  assert.equal(settings.has('pyrowave_encode_overlap'), false);
  assert.equal(settings.has('playnite_focus_exit_on_first'), false);
});

test('the mouse input method and device touchpads sit with the mouse, on Automatic and on', () => {
  const method = settings.get('mouse_mode');
  assert.deepEqual([method.category, method.group, method.default], ['input', 'Mouse, pen and touch', 'auto']);
  assert.deepEqual(method.control.options.map(option => option.value), ['auto', 'virtual_mouse', 'injection']);
  // input_policy.rs MouseMode::parse reads Foundation Sunshine's spellings.
  assert.deepEqual(method.aliases.spellings, { vmouse: 'virtual_mouse', sendinput: 'injection' });
  const touchpad = settings.get('native_touchpad');
  assert.deepEqual([touchpad.category, touchpad.group, touchpad.default], ['input', 'Mouse, pen and touch', true]);
  for (const setting of [method, touchpad]) {
    assert.doesNotMatch(`${setting.label} ${setting.description}`, /Experimental|beta|preview/i, setting.key);
    assert.equal(setting.visibleWhen({ mouse: false }), false, setting.key);
    assert.equal(setting.visibleWhen({}), true, setting.key);
  }
});

test('RTX HDR and RTX Video settings show only where the host offers them, with their defaults', () => {
  const { NVIDIA_COMPONENT, NVIDIA_ENHANCEMENTS, NVIDIA_REASONS, componentGate } = types;
  const expected = [
    ['rtx_hdr', 'rtx_hdr', false],
    ['rtx_hdr_sdr_brightness', 'rtx_hdr', 0],
    ['rtx_hdr_contrast', 'rtx_hdr', 0],
    ['rtx_hdr_saturation', 'rtx_hdr', 0],
    ['rtx_hdr_middle_gray', 'rtx_hdr', 50],
    ['rtx_video', 'rtx_video', false],
    ['rtx_video_intensity', 'rtx_video', 100],
    ['rtx_video_scale', 'rtx_video', 100],
  ];
  for (const [key, name, fallback] of expected) {
    const setting = settings.get(key);
    assert.equal(setting.default, fallback, key);
    assert.equal(setting.visibleWhen({}), false, key);
    assert.equal(setting.visibleWhen({ [NVIDIA_ENHANCEMENTS]: [] }), false, key);
    assert.equal(setting.visibleWhen({ [NVIDIA_ENHANCEMENTS]: [name] }), true, key);
    const other = name === 'rtx_hdr' ? 'rtx_video' : 'rtx_hdr';
    assert.equal(setting.visibleWhen({ [NVIDIA_ENHANCEMENTS]: [other] }), false, key);
    // Issue #103: found by search without what it needs, its switch was set and did
    // nothing: the tag names what is missing and the hint where to get it.
    assert.match(setting.inactiveHint, /NVIDIA components \(Settings › Picture › Integrations\)/, key);
    assert.equal(setting.hostGated({}), 'Needs the NVIDIA components', key);
    for (const state of ['missing', 'download', 'remove', 'failed']) {
      assert.equal(setting.hostGated({ [NVIDIA_COMPONENT]: state }), 'Needs the NVIDIA components', key);
    }
    assert.equal(setting.hostGated({ [NVIDIA_COMPONENT]: 'no_gpu' }), 'Needs an NVIDIA graphics card', key);
    assert.equal(setting.hostGated({ [NVIDIA_COMPONENT]: 'ready' }), 'Not available on this PC', key);
    // Issues #103 and #111: installed, and still not offered, the row says what NVIDIA's check said.
    const reasons = { [name]: "NVIDIA's check crashed (0xc0000005); update the NVIDIA driver" };
    assert.equal(
      setting.hostReason({ [NVIDIA_COMPONENT]: 'ready', [NVIDIA_REASONS]: reasons }),
      "NVIDIA's check crashed (0xc0000005); update the NVIDIA driver.",
      key,
    );
    assert.equal(
      setting.hostReason({ [NVIDIA_COMPONENT]: 'ready', [NVIDIA_REASONS]: { [name]: 'the GPU does not support it' } }),
      'The GPU does not support it.',
      key,
    );
    assert.equal(setting.hostReason({ [NVIDIA_COMPONENT]: 'ready', [NVIDIA_REASONS]: { [other]: 'x' } }), undefined, key);
    assert.equal(setting.hostReason({ [NVIDIA_COMPONENT]: 'missing', [NVIDIA_REASONS]: reasons }), undefined, key);
    assert.equal(setting.hostReason({ [NVIDIA_COMPONENT]: 'ready' }), undefined, key);
    assert.doesNotMatch(`${setting.description} ${setting.inactiveHint}`, /NVIDIA build|nvidia-setup/, key);
    assert.doesNotMatch(`${setting.label} ${setting.description} ${setting.details ?? ''}`, /experimental|beta|preview/i, key);
  }
  assert.equal(settings.get('rtx_hdr').category, 'hdr');
  assert.equal(settings.get('rtx_video').category, 'video');
  assert.equal(componentGate(undefined), 'missing');
  assert.equal(componentGate({ state: 'missing', nvidia_gpu: false }), 'no_gpu');
  assert.equal(componentGate({ state: 'failed', nvidia_gpu: false }), 'no_gpu');
  assert.equal(componentGate({ state: 'ready', installed: true, nvidia_gpu: false }), 'ready');
  assert.equal(componentGate({ state: 'download', nvidia_gpu: true }), 'download');
  // An installed component stays ready while the host fetches the next version's.
  assert.equal(componentGate({ state: 'download', installed: true, nvidia_gpu: true }), 'ready');
  assert.equal(componentGate({ state: 'failed', installed: true, nvidia_gpu: true }), 'ready');
  assert.deepEqual(values.nvidiaEnhancements({ pyrowave: true, rtx_hdr: false, rtx_video: true }), ['rtx_video']);
  assert.deepEqual(values.nvidiaEnhancements({ rtx_hdr: true, rtx_video: true }), ['rtx_hdr', 'rtx_video']);
  assert.deepEqual(values.nvidiaEnhancements(undefined), []);
});

/** The host's Rust sources without their tests, by path under `rust/`. */
async function hostSources() {
  const { readdir, readFile } = await import('node:fs/promises');
  const sources = new Map();
  for (const crate of ['core/crypto', 'core/config', 'core/media-policy', 'core/input-policy', 'core/session', 'host', 'host/stream', 'host/webrtc', 'host/web', 'windows/abi', 'windows/display', 'windows/graphics', 'windows/io', 'setup', 'service']) {
    const root = new URL(`../${crate}/src/`, import.meta.url);
    for (const name of await readdir(root, { recursive: true })) {
      const path = name.replaceAll('\\', '/');
      if (!path.endsWith('.rs') || /(^|\/|_)tests(\.rs$|\/)/.test(path)) continue;
      const text = await readFile(new URL(path, root), 'utf8');
      sources.set(`${crate}/src/${path}`, text.split(/^#\[cfg\(test\)\]\r?\nmod \w+ \{/m)[0]);
    }
  }
  return sources;
}

test('the host reads every switch and number with the default the console shows', async () => {
  // Checks of a value the file is known to hold, where the default never applies.
  const present = new Set(['core/config/src/config.rs port 0', 'core/config/src/config.rs hardware_metrics_interval 0', 'host/stream/src/library.rs steam_enabled false']);
  const wrong = [];
  let reads = 0;
  for (const [path, source] of await hostSources()) {
    for (const [, key, literal] of source.matchAll(/\.(?:boolean|integer)\(\s*"([a-z0-9_]+)"\s*,\s*(true|false|-?[0-9_]+)\s*\)/g)) {
      reads += 1;
      const shown = (settings.get(key) ?? pending.find(candidate => candidate.key === key))?.default;
      if (!['boolean', 'number'].includes(typeof shown) || present.has(`${path} ${key} ${literal}`)) continue;
      if (String(shown) !== literal.replaceAll('_', '')) wrong.push(`${key}: ${path} reads it with ${literal}, the console shows ${shown}`);
    }
  }
  assert(reads > 150, `only ${reads} reads found: the pattern no longer matches the code`);
  assert.deepEqual(wrong, []);
});

test('"Applies after a restart" marks exactly the settings the host answers a save of with a restart', async () => {
  const { readFile } = await import('node:fs/promises');
  // RESTART_KEYS in host/web/src/web/config.rs, which restart_required checks.
  const source = await readFile(new URL('../host/web/src/web/config.rs', import.meta.url), 'utf8');
  const list = source.match(/const RESTART_KEYS: &\[&str\] = &\[([\s\S]*?)\];/)?.[1] ?? '';
  const restartKeys = [...list.replace(/\/\/.*$/gm, '').matchAll(/"([a-z0-9_]+)"/g)].map(match => match[1]);
  assert(restartKeys.length > 20, `only ${restartKeys.length} keys found: the pattern no longer matches the code`);
  const marked = schema.settings.filter(setting => setting.restart).map(setting => setting.key).sort();
  assert.deepEqual(marked, restartKeys.filter(key => settings.has(key)).sort());
  // The profile's file paths are read once and have no row of their own.
  assert.deepEqual(restartKeys.filter(key => !settings.has(key)).sort(),
    ['cert', 'credentials_file', 'file_apps', 'file_state', 'pkey']);
  // Settings read where they are used save without the restart notice.
  for (const key of ['updates', 'locale', 'packed_444', 'stream_audio', 'min_log_level']) assert.equal(restartKeys.includes(key), false, key);
  assert(restartKeys.includes('port'));
});

test('the configuration guide names every setting the console shows', async () => {
  const { readFile } = await import('node:fs/promises');
  const guide = await readFile(new URL('../../docs/configuration.md', import.meta.url), 'utf8');
  assert.deepEqual(schema.settings.map(setting => setting.key).filter(key => !new RegExp(`\\b${key}\\b`).test(guide)), []);
});

test('a row that does nothing in the current setup says why', () => {
  const { VIRTUAL_DISPLAY_OS } = types;
  // [key, values that make it do nothing, values where it applies]
  for (const [key, inert, applies] of [
    ['auto_capture_sink', { virtual_sink: 'Speakers' }, {}],
    ['playnite_sync_categories', { playnite_enabled: true, library_auto_sync: true, library_sync_all_installed: true },
      { playnite_enabled: true, library_auto_sync: true, library_sync_all_installed: false }],
    ['playnite_sync_plugins', { playnite_enabled: true, library_auto_sync: true },
      { playnite_enabled: true, library_auto_sync: true, library_sync_all_installed: false }],
    ['dd_virtual_display_scale', { [VIRTUAL_DISPLAY_OS]: false }, { [VIRTUAL_DISPLAY_OS]: true }],
    ['vulkan_hdr_layer', { [VIRTUAL_DISPLAY_OS]: false }, {}],
    ['virtual_display_hdr_calibration', { [VIRTUAL_DISPLAY_OS]: false }, {}],
  ]) {
    const setting = settings.get(key);
    assert.ok(setting, key);
    assert.equal(setting.visibleWhen(inert), false, `${key} ${JSON.stringify(inert)}`);
    assert.equal(setting.visibleWhen(applies), true, `${key} ${JSON.stringify(applies)}`);
    const why = setting.hostGated?.() ?? setting.inactiveHint;
    assert.ok(why && why.length > 10, `${key} says why`);
  }
  assert.match(settings.get('vulkan_hdr_layer').hostGated(), /Windows 11 23H2/);
  // Read whatever the host's own value of what they seem to depend on: Check now and Install now read
  // pre-releases with checks off, a device or app can choose the exclusive layout, and the Radeon and
  // NVIDIA settings read the card's name beside its device ID.
  for (const key of ['notify_pre_releases', 'dd_hold_layout_while_paused', 'adapter_name']) {
    assert.equal(settings.get(key).visibleWhen, undefined, key);
  }
  // RTX HDR reads the peak brightness too, so it is not tied to the virtual display's Windows.
  assert.equal(settings.get('hdr_peak_brightness').hostGated, undefined);
});

test('Display HDR is one choice, and the folded request is no setting of its own', () => {
  const hdr = settings.get('dd_hdr_option');
  assert.deepEqual(hdr.control.options.map(option => option.value), ['auto', 'force_on', 'force_off', 'disabled']);
  assert.equal(hdr.default, 'auto');
  assert.equal(settings.has('dd_hdr_request_override'), false);
});

test('removed and renamed settings are gone from the console under their old names', () => {
  for (const key of ['touch_keyboard_digitizer', 'host_adaptive_bitrate', 'frame_limiter_auto_virtual_framegen', 'experimental_packed_444', 'dd_hdr_request_override']) {
    assert.equal(settings.has(key), false, key);
    assert.equal(pending.some(setting => setting.key === key), false, key);
  }
  assert.ok(settings.has('virtual_display_refresh'));
  assert.equal(settings.has('packed_444'), false);
  // NVIDIA Reflex warns where the host has no NVIDIA encoder: it limits with front edge sync there.
  const type = settings.get('rtss_frame_limit_type');
  const { NATIVE_ENCODERS } = types;
  assert.match(type.cautionWhen({ rtss_frame_limit_type: 'nvidia reflex', [NATIVE_ENCODERS]: ['amf'] }), /front edge sync/);
  assert.equal(type.cautionWhen({ rtss_frame_limit_type: 'nvidia reflex', [NATIVE_ENCODERS]: ['nvenc'] }), undefined);
  assert.equal(type.cautionWhen({ rtss_frame_limit_type: 'async', [NATIVE_ENCODERS]: ['amf'] }), undefined);
});

test('a select with a fixed choice reveals its value inside its own row', () => {
  for (const [key, fixed] of [
    ['dd_resolution_option', 'dd_manual_resolution'],
    ['dd_refresh_rate_option', 'dd_manual_refresh_rate'],
    ['dd_rotation_option', 'dd_manual_rotation'],
  ]) {
    const select = settings.get(key);
    assert.deepEqual(select.control.fixed, { value: 'manual', key: fixed }, key);
    assert(select.control.options.some(option => option.value === 'manual'), key);
    // The value keeps its own key and rules, but has no row of its own.
    assert.equal(settings.get(fixed).partOf, key, fixed);
  }
});

test('Updates is one choice with the check interval as a detail of the choices that check', () => {
  const updates = settings.get('updates');
  assert.deepEqual(updates.control.options.map(option => option.value), ['off', 'tell_me', 'install']);
  assert.equal(updates.default, 'tell_me');
  assert.deepEqual([updates.category, updates.group], ['general', 'Updates']);
  // The two retired switches are gone; the interval and the time stay.
  assert.equal(settings.has('auto_update'), false);
  const interval = settings.get('update_check_interval');
  assert.equal(interval.visibleWhen({}), true);
  assert.equal(interval.visibleWhen({ updates: 'install' }), true);
  assert.equal(interval.visibleWhen({ updates: 'off' }), false);
  assert.equal(interval.control.presets.some(preset => preset.value === 0), false);
  // Check now and Install now read pre-releases with checks off.
  assert.equal(settings.get('notify_pre_releases').visibleWhen, undefined);
});

test('the retired switches and minimum QPs have no row', () => {
  for (const key of ['compute_queue_realtime', 'amd_input_queue_size', 'amd_lowlatency_mode', 'nvenc_enable_min_qp', 'nvenc_min_qp_h264', 'nvenc_min_qp_hevc', 'nvenc_min_qp_av1']) {
    assert.equal(settings.has(key), false, key);
  }
});

test('the generated web schema matches the declarative TOML catalog in rust/core/config/settings.toml', async () => {
  const { readFile } = await import('node:fs/promises');
  const toml = await readFile(new URL('../core/config/settings.toml', import.meta.url), 'utf8');
  const blocks = toml.split(/^\[\[setting\]\]$/m).slice(1);
  const consoleKeys = [];
  const restartKeys = [];
  for (const block of blocks) {
    const key = block.match(/^key = "([^"]+)"$/m)?.[1];
    const part = block.match(/^part = "([^"]+)"$/m)?.[1];
    assert.ok(key && part, block.slice(0, 80));
    if (part !== 'outside_console') {
      consoleKeys.push(key);
      if (/^restart = true$/m.test(block)) restartKeys.push(key);
    }
  }
  assert.deepEqual(
    parts.map(setting => setting.key),
    consoleKeys,
    'web schema parts must match settings.toml console settings in exact order',
  );
  assert.deepEqual(
    parts.filter(setting => setting.restart).map(setting => setting.key).sort(),
    restartKeys.sort(),
    'restart flags must match settings.toml',
  );
  assert.equal(parts.length, 228);
});

test('stream-scoped Steam Big Picture and physical monitor privacy curtain default off and are overridable', () => {
  const sbp = shipped.get('steam_big_picture');
  assert.ok(sbp);
  assert.equal(sbp.default, false);
  assert.equal(sbp.control.kind, 'toggle');
  assert.deepEqual([sbp.category, sbp.group], ['library', 'App behavior']);

  const curtain = shipped.get('privacy_curtain_mode');
  assert.ok(curtain);
  assert.equal(curtain.default, 'off');
  assert.deepEqual(curtain.control.options.map(option => option.value), ['off', 'blank', 'poster']);
  assert.deepEqual([curtain.category, curtain.group], ['general', 'Privacy']);

  const poster = shipped.get('privacy_curtain_image');
  assert.ok(poster);
  assert.equal(poster.visibleWhen({}), false);
  assert.equal(poster.visibleWhen({ privacy_curtain_mode: 'blank' }), false);
  assert.equal(poster.visibleWhen({ privacy_curtain_mode: 'poster' }), true);
});

test('Phase lock is a visible Picture / Frame pacing toggle that defaults on and is overridable', () => {
  const setting = shipped.get('phase_lock');
  assert.ok(setting);
  assert.equal(setting.default, true);
  assert.equal(setting.control.kind, 'toggle');
  assert.deepEqual([setting.category, setting.group], ['video', 'Frame pacing']);
  assert.equal(ALWAYS_ON.includes('phase_lock'), false);
  assert.equal(differsFromDefault(setting, {}, {}), false);
  assert.equal(differsFromDefault(setting, {}, { phase_lock: false }), true);
});
