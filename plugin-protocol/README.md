# hirari-plugin-protocol — AmeKit plugin worker protocol

Host-integration guide for AmeKit family hosts (Hirari, Kagari, …). Everything
below is traceable to the sources in this crate; file references are given so a
host engineer never has to read another application's code.

## What this crate is

- The **shared-memory mailbox protocol (v15)**: one `#[repr(C)]`
  `SharedAudioBlock` (`src/mailbox.rs`) that the host process and an isolated
  worker process both `MAP_SHARED`-map. Audio, MIDI, parameter changes,
  plugin state, ARA staging, editor-size fields and aux output buses all
  travel through this single block.
- The **isolated worker runtime**: `hirari-plugin-host-worker`
  (`src/bin/plugin_worker.rs` → `src/worker_main.rs` +
  `src/worker_runtime.rs`) loads one third-party plugin inside a locked-down
  child process, so a crashing plugin cannot take the host down. It hosts
  **CLAP** (Rust loader, `src/clap_loader.rs`), **AudioUnit v2** on macOS
  (`src/au_host.rs`), and **VST3** via the official SDK shim
  (`vst3/vst3_shim.cpp`, `vst3/vst3_adapter.hpp`) when the build has the SDK.
- Two one-shot **probes** (`--capabilities`, `--params`) used for discovery
  without a live mailbox session (see "Probing").

## What this crate is not

- **No GUI toolkit and no catalog.** There is no editor-window embedding
  toolkit, scan root, blacklist or registry here. Editor lifecycle/size data
  is *transported* in the mailbox (see "Editor-size fields"); the host owns
  the parent window and applies sizes. Discovery, catalog records and the
  bounded probe process management live in the sibling crate
  **`amekit-plugin-catalog`** (`../plugin-catalog`).
- **No sequencer, mixer or routing.** The worker publishes plugin latency and
  aux-bus planes; PDC, routing the aux planes into tracks, and audible
  rendering are host work.
- **VST3 is optional at build time.** Without `AMEKIT_VST3_SDK` the worker
  reports `"vst3":false` and fails VST3 loads closed with status `0xB4`.
  CLAP always works; AU exists only on macOS.

### Compatibility names (intentionally unchanged)

Renaming any of these would break existing Hirari deployments, so they keep
their historical spelling inside an otherwise generic crate:

| Name | Value |
|---|---|
| Crate | `hirari-plugin-protocol` (`Cargo.toml`) |
| Worker binary | `hirari-plugin-host-worker` |
| C ABI symbols | `hirari_plugin_*`, `hirari_clap_*`, `hirari_au_*`, `hirari_worker_vst3_*` |
| CLAP host identity seen by plugins | name `hirari-sandbox`, vendor `Hirari` (`src/clap_loader.rs`) |
| Shared-memory object names | host-chosen (passed as `--shared-name`); the worker hardcodes none |
| Build cfg / C++ defines | `vst3_sdk` cfg; `HIRARI_ENABLE_VST3_SDK`, `HIRARI_HAS_ARA_SDK` |

## Worker spawn contract

The binary is built with `--features worker-runtime`
(`src/bin/plugin_worker.rs` forwards `argc`/`argv` to
`worker_main::worker_entry`).

### Argv modes

| Mode | Invocation | Behaviour |
|---|---|---|
| Capabilities probe | `worker --capabilities` (exactly 2 args) | Writes `{"clap":bool,"au":bool,"vst3":bool}\n` to **stdout**, exits 0 (3 if the write fails). `au` is macOS-only; `vst3` reflects the build-time SDK. |
| Parameters probe | `worker --params <plugin-path>` | Loads the plugin by extension (`.vst3` / `.clap` / `.component`), applies the same hard limits as serve mode, prints one JSON line to **stdout** (`parameters`, `output_buses`, optional `vendor`/`version`/`arch`/`bitness`, ARA fields when applicable), exits. Exit codes: 0 ok, 2 load failure / unknown extension / no VST3 SDK, 3 stdout write failure, 11 limits or fd-policy failure. It **never maps the mailbox**. |
| Serve (live session) | `worker --control-fd N --status-fd N [--shared-fd N \| --shared-name NAME] --plugin PATH [options]` | The long-lived audio session described below. |

Serve-mode options (all `--name value` pairs, `src/worker_runtime.rs`
`hirari_plugin_worker_parse_args`): `--control-fd`, `--status-fd`,
`--shared-fd`, `--shared-name`, `--plugin` (required, non-empty),
`--format auto|builtin|clap|vst3|au` (default `auto`, resolved from the path
extension; an explicit format never falls back to a different adapter),
`--sample-rate` (default 44100, must be finite, `0 < r ≤ 384000`),
`--min-frames` (default 1, `1..=8192`), `--max-frames` (default 8192,
`min..=8192`), `--channels` (default 2, `1..=2`). A plugin path starting
with `builtin://` is the passthrough/no-adapter session. Invalid argv exits
2 and, with the debug env set, logs the parse diagnostic to stderr.

### File descriptors — the part hosts get wrong

- **Place the three IPC fds on numbers 10, 11 and 12 before exec** and pass
  those numbers in `--control-fd` / `--status-fd` / `--shared-fd`. In serve
  mode the worker preserves exactly `[10, 11, 12]` (plus stdio 0/1/2) and
  **closes every other inherited fd ≥ 3 before any plugin code runs**,
  fail-closed (exit 11) if the descriptor table cannot be inspected
  (`src/worker_main.rs` `preserved_ipc`; `src/worker_descriptor_policy.rs`).
  A `--control-fd 7` would be closed at startup. In probe modes **no** fd
  ≥ 3 is preserved — probes speak only on stdio.
- `--control-fd` (host → worker): 1-byte commands. `0xA2` = shutdown;
  `0xA4` = reset (re-initialise the plugin at the configured rate/block
  size). EOF or hangup on this fd also ends the session cleanly.
- `--status-fd` (worker → host): 1-byte status. `0xA1` = READY (see
  handshake); `0xB0` load error, `0xB1` ABI/version error, `0xB2` instance
  error, `0xB3` security/limits error, `0xB4` unsupported. Read the byte
  *and* reap the exit code — both carry the failure stage.
- `--shared-fd` / `--shared-name` (the mailbox): the worker first tries to
  `mmap` the inherited fd (`PROT_READ|PROT_WRITE`, `MAP_SHARED`); if that
  fails it falls back to `shm_open(--shared-name, O_RDWR)` (then sets
  `FD_CLOEXEC`). Mapping failure exits 5 (object too small / mmap refused)
  or 4 (nothing to map). The host creates and sizes the object and owns its
  lifecycle/unlink; `--shared-name` alone is valid when `--shared-fd` is
  absent/`-1`.
- **stdin** is never read by the worker in any mode — give it `/dev/null`.
  **stdout** carries protocol JSON only in probe modes. **stderr** is
  diagnostics only: the worker's own log lines appear there solely when
  `AMEKIT_PLUGIN_DEBUG` (fallback `HIRARI_PLUGIN_DEBUG`) is set, but
  untrusted plugin code inherits stdio and may write anything — never treat
  stderr as protocol, and pipe/null + cap it.

### Ready handshake (serve mode), in order

1. **Host**: create the shared object sized `size_of::<SharedAudioBlock>()`
   (13,732,544 bytes, 64-byte aligned), zero it, store
   `protocol_version = 15`, publish any pre-spawn fields (e.g. an ARA
   archive), scrub the environment, set `AMEKIT_PLUGIN_HOST_PID` to the
   host's own pid (serve mode only), dup the IPC fds onto 10/11/12, put the
   worker in its **own process group**, exec.
2. **Worker**: close unexpected fds → arm parent-death (below) → parse argv
   → apply hard limits (core dumps off, `RLIMIT_NOFILE` capped at 64, on
   Linux also `RLIMIT_AS` capped at 2 GiB; failure sends `0xB3`, exit 11) →
   map the mailbox → check `protocol_version == 15` (mismatch sends `0xB1`,
   exit 12) → load the plugin with the resolved adapter.
3. **Worker** stores `active_sample_rate`, `active_channels`,
   `midi_instrument`, `plugin_latency_samples` and `ara_session_active`
   into the mailbox *before* signalling, then writes the single byte
   `0xA1` (READY) to the status fd. The host may read those fields
   immediately after READY with no round-trip (latency feeds host PDC).
4. **Per block**: host fills `input`, `midi`, `parameter_change`, `frames`,
   `channels`, bumps `request_sequence` (Release). The worker polls the
   control fd every 1 ms, increments `heartbeat` every tick, runs queued
   state requests and the block, clears `parameter_changes`, and stores
   `completed_sequence = request_sequence` (Release). The host waits for
   `completed == request` with its own timeout/heartbeat watchdog.
5. **Teardown**: host writes `0xA2` on the control fd (or closes it); the
   loop breaks, the worker destroys the plugin, unmaps and exits 0. If the
   worker is wedged, escalate to killing the **process group** (`SIGTERM`,
   then `SIGKILL`) and reap it — see below.

### Parent-death semantics (serve mode only)

- Armed from `AMEKIT_PLUGIN_HOST_PID` (fallback `HIRARI_PLUGIN_HOST_PID`),
  parsed once; missing/malformed/non-positive values disable arming. Probe
  invocations must **not** receive this variable.
- On Linux the worker installs a `SIGTERM` handler first, then arms
  `PR_SET_PDEATHSIG` with `SIGTERM` (deliberately not `SIGKILL`:
  PDEATHSIG also fires when the *spawning thread* dies). The handler exits
  with status 64 only when `getppid()` no longer equals the injected host
  pid, so a thread death while the host lives is a no-op. A `getppid`
  recheck right after arming (and on every loop tick) rejects an
  already-orphaned worker with exit 64. Other Unix workers skip `prctl`
  but keep the rechecks.
- Plugin code can override `SIGTERM`, so this is defence-in-depth only.
  **The host-side process-group kill remains authoritative.**

### Process-group expectations

The worker never calls `setpgid`/`setsid` itself. The host must spawn it as
a process-group leader (e.g. `process_group(0)`) so teardown can signal the
whole group — a plugin may have spawned descendants that must not outlive
the session. On timeout, failure or shutdown: `kill(-pgid, SIGKILL)` (after
an optional graceful `0xA2`/`SIGTERM` window), then reap the leader. Do the
group kill *before* reaping the leader wherever possible, so the pgid
cannot be recycled onto an unrelated process mid-teardown.

## Mailbox (protocol v15)

- **Version**: `AUDIO_BLOCK_PROTOCOL_VERSION = 15`
  (`src/mailbox.rs`), mirrored as `kAudioBlockProtocolVersion` in
  `vst3/vst3_layout.hpp`. The field at offset 0 must equal it or the worker
  refuses to start (`0xB1`).
- **Canonical layout**: `SharedAudioBlock` in **`src/mailbox.rs`** is the
  single source of truth; `vst3/vst3_layout.hpp` is its byte-exact C++
  mirror for the VST shim. Both sides carry exhaustive `offset_of` /
  `static_assert` pins (Rust: `src/mailbox.rs` layout asserts; C++:
  `vst3_layout.hpp` trailing asserts) plus `size_of == 13_732_544` and
  `align == 64`, so a layout drift fails compilation on either side.
- **Bounds**: 8192 frames, 2 channels, 1024 MIDI events (256-byte payloads),
  4096 parameter changes, 4 MiB plugin state, 64 ARA note segments.
- **Aux output planes (v15)**: `aux_outputs[4]` + `aux_output_buses` at the
  tail. Plane *i* holds plugin output bus *i+1* of the last completed
  block; only stereo-configured buses are copied, other planes are
  zero-filled (never stale audio), and the worker publishes the count last
  with Release ordering. Host helpers: `aux_output_bus_count()` /
  `copy_aux_outputs_into()` clamp and zero-fill on the reading side.
- **Editor-size fields (v12–v14)**: `ara_editor_view_available/created/
  selection_notified` (lifecycle), `ara_editor_parent_handle` +
  `ara_editor_view_attached` (native parent, host-published before spawn),
  then `ara_editor_preferred_width/height` (worker's `getSize()`),
  `ara_editor_requested_width/height` + `ara_editor_resize_requested`
  (plugin `resizeView` requests; dirty flag stored last, host clears it
  after applying), and `ara_editor_content_scale_bits` (host-published
  `f32` bits, 0 = unknown; `ara_editor_content_scale()` sanitises
  unset/non-finite/non-positive to 0.0).
- **Versioning rule for future extensions**: append-only. New fields go at
  the end of `SharedAudioBlock` (v14 hid in tail padding; v15 grew
  `size_of` — both bumped the version, which is what rejects mismatched
  peers). Never reorder or insert mid-layout; bump
  `AUDIO_BLOCK_PROTOCOL_VERSION` + `kAudioBlockProtocolVersion`, and update
  both offset-assert blocks in the same change.

## Environment variables

Generic `AMEKIT_*` spelling first, legacy `HIRARI_*` second, everywhere —
existing Hirari deployments keep working unchanged. Presence-gated switches
treat an empty value as set (historical behaviour); `AMEKIT_PLUGIN_KIND`
skips empties, and an unparsable `AMEKIT_PLUGIN_HOST_PID` falls through to
the legacy value.

### Worker runtime (scrubbed per-spawn by the host)

| Generic (preferred) | Legacy fallback | Meaning |
|---|---|---|
| `AMEKIT_PLUGIN_KIND` | `HIRARI_PLUGIN_KIND` | CLAP feature filter: select the first plugin whose descriptor advertises this feature; no match = load failure. Empty = unset. |
| `AMEKIT_PLUGIN_DEBUG` | `HIRARI_PLUGIN_DEBUG` | Presence enables the worker's stderr debug log. |
| `AMEKIT_PLUGIN_HOST_PID` | `HIRARI_PLUGIN_HOST_PID` | Host pid for parent-death arming. **Serve mode only; never send to probes.** |
| `AMEKIT_PLUGIN_TEST_FAULTS` | `HIRARI_PLUGIN_TEST_FAULTS` | Gate for the two fault-injection variables below. Test builds only. |
| `AMEKIT_PLUGIN_WORKER_CRASH_AFTER_BLOCKS` | `HIRARI_PLUGIN_WORKER_CRASH_AFTER_BLOCKS` | With the gate set: `_exit(90)` after N processed blocks. Test only. |
| `AMEKIT_PLUGIN_WORKER_DELAY_MS` | `HIRARI_PLUGIN_WORKER_DELAY_MS` | With the gate set: sleep N ms before each block. Test only. |
| `AMEKIT_ARA_AUDIO_WAV` | `HIRARI_ARA_AUDIO_WAV` | **Probe only**: path to a 48 kHz PCM16 WAV whose first mailbox window serves the `--params` ARA probe session (otherwise a synthesised tone is served). |
| `AMEKIT_ARA_DEBUG` | `HIRARI_ARA_DEBUG` | Presence enables `[hirari-ara]` diagnostics on stderr in the VST3 shim. |

### Build time (`build.rs`)

| Generic (preferred) | Legacy fallback | Meaning |
|---|---|---|
| `AMEKIT_VST3_SDK` | `HIRARI_VST3_SDK` | Path to a Steinberg VST3 SDK checkout; enables the VST3 shim + `vst3_sdk` cfg (internal defines keep their `HIRARI_*` names). |
| `AMEKIT_ARA_API_DIR` | `HIRARI_ARA_API_DIR` | Celemony ARA_API include dir override; otherwise vendored `../third_party/ARA_SDK/ARA_API`, then the sibling Hirari checkout. Absent = ARA compiled out. |

### Tests in this crate

| Generic | Legacy | Meaning |
|---|---|---|
| `AMEKIT_VST3_FIXTURE` | `HIRARI_VST3_FIXTURE` | Effect-fixture `.vst3` path for `tests/vst3_smoke.rs`. |
| `AMEKIT_VST3_INSTRUMENT_FIXTURE` | `HIRARI_VST3_INSTRUMENT_FIXTURE` | Instrument-fixture `.vst3` path (never falls back to the effect env). |

## Probing from a host

Prefer the catalog crate's bounded helpers —
`probe_worker_parameters(path)` and `probe_worker_capabilities()` in
**`amekit-plugin-catalog** (`../plugin-catalog`) — over hand-rolling process
management. Their policy, which any hand-rolled probe must match:

- **Own process group** per candidate (`process_group(0)`), **stdin null**,
  stdout piped, **stderr null** (or capped — plugin output is untrusted).
- **Scrubbed environment**: `env_clear` + allowlist (locale/paths basics
  plus the `AMEKIT_PLUGIN_KIND`/`AMEKIT_PLUGIN_DEBUG`/fault variables in
  either spelling). Never forward `*_PLUGIN_HOST_PID` or the host's secrets
  / loader-injection variables to a probe.
- **Bounded timeout**: default 30 s, clamped to 100 ms–120 s
  (`AMEKIT_PLUGIN_PROBE_TIMEOUT_MS`, fallback `HIRARI_PLUGIN_PROBE_TIMEOUT_MS`
  — catalog-side knobs, not read by this crate).
- **Output cap**: 64 MiB per candidate; oversize output aborts the probe.
- **Group reap**: on deadline, oversize, or even clean exit, kill the whole
  process group (`SIGKILL` to `-pgid`) before/while reaping the leader, so a
  wedged worker *and* any detached descendant holding the stdout pipe die
  with the call; the final stdout drain is itself time-bounded. Accept the
  answer only on exit 0 with parseable JSON of the expected shape
  (`--capabilities`: at least one boolean of `clap`/`au`/`vst3`;
  `--params`: a `parameters` array).

Note the probe is still untrusted plugin execution: the worker applies its
hard limits before loading, closes all non-stdio fds, and never maps the
mailbox — but the host-side bounds above are what keep a hostile plugin
from hanging the scan.

## Minimal host checklist

1. Build/link the worker with `--features worker-runtime`; decide at build
   time whether VST3 is in (`AMEKIT_VST3_SDK`) by asking `--capabilities`.
2. For a live session: allocate the 13,732,544-byte mailbox, zero it, set
   `protocol_version = 15`, publish pre-spawn fields.
3. Scrub the child environment (allowlist style); set
   `AMEKIT_PLUGIN_HOST_PID=<host pid>` for serve mode only.
4. Dup control/status/shared fds onto **10/11/12**; pass those numbers via
   `--control-fd/--status-fd/--shared-fd` (or `--shared-name` fallback).
5. Spawn in its own process group, stdin `/dev/null`, stdout/stderr piped
   or nulled and capped/drained.
6. Read one status byte: on `0xA1` the mailbox is live — read
   `plugin_latency_samples`/`midi_instrument` now; on any `0xB*` byte or
   early exit, kill the group, reap, and report the stage.
7. Drive blocks via `request_sequence`/`completed_sequence` with a
   heartbeat watchdog timeout; watch `process_errors`.
8. Teardown: `0xA2` on the control fd (or close it), wait briefly, then
   `SIGTERM`/`SIGKILL` the process group and reap; unlink the shared object
   only after the worker is gone.
9. For discovery, use the catalog crate's bounded probes (§Probing) instead
   of spawning `--params` by hand.
