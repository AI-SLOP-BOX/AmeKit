const MAX_PROBE_OUTPUT_BYTES: usize = 64 * 1024 * 1024;
const DEFAULT_PROBE_TIMEOUT_MS: u64 = 30_000;

/// Generic-first probe-timeout resolution: an unset, empty, or
/// unparseable `AMEKIT_PLUGIN_PROBE_TIMEOUT_MS` falls through to the
/// legacy `HIRARI_PLUGIN_PROBE_TIMEOUT_MS`, and only when neither
/// spelling yields a parseable value does the default budget apply.
fn probe_timeout_ms_from(generic: Option<&str>, legacy: Option<&str>) -> u64 {
    generic
        .filter(|value| !value.is_empty())
        .and_then(|value| value.parse::<u64>().ok())
        .or_else(|| {
            legacy
                .filter(|value| !value.is_empty())
                .and_then(|value| value.parse::<u64>().ok())
        })
        .unwrap_or(DEFAULT_PROBE_TIMEOUT_MS)
        .clamp(100, 120_000)
}

fn probe_timeout() -> std::time::Duration {
    // Generic name first (AmeKit hosts such as Kagari), legacy Hirari
    // name as fallback so existing deployments keep working.
    let milliseconds = probe_timeout_ms_from(
        std::env::var("AMEKIT_PLUGIN_PROBE_TIMEOUT_MS")
            .ok()
            .as_deref(),
        std::env::var("HIRARI_PLUGIN_PROBE_TIMEOUT_MS")
            .ok()
            .as_deref(),
    );
    std::time::Duration::from_millis(milliseconds)
}

/// Environment allowlist for one-shot worker probes.
///
/// The probe spawns an untrusted plug-in host binary, so it must not
/// inherit the host's full environment (API keys, loader-injection
/// variables, ...). This intentionally mirrors the allowlist the
/// Hirari sandbox host applies to long-lived workers
/// (`plugin_worker_environment_key_allowed` in Hirari's
/// `plugin_sandbox_host`): the catalog crate cannot depend on a host
/// crate, so the policy is duplicated here for probe spawns. The
/// `AMEKIT_PLUGIN_*` spellings are the generic equivalents accepted
/// alongside the legacy `HIRARI_*` names the current worker reads;
/// host-identity variables (`*_PLUGIN_HOST_BIN`, `*_PLUGIN_HOST_PID`,
/// quarantine files) are deliberately NOT forwarded.
#[cfg(unix)]
fn plugin_worker_environment_key_allowed(key: &std::ffi::OsStr) -> bool {
    let Some(key) = key.to_str() else {
        return false;
    };
    matches!(
        key,
        "HOME"
            | "USER"
            | "LOGNAME"
            | "PATH"
            | "TMPDIR"
            | "TMP"
            | "TEMP"
            | "LANG"
            | "LC_ALL"
            | "LC_CTYPE"
            | "TZ"
            | "XDG_CONFIG_HOME"
            | "XDG_CACHE_HOME"
            | "XDG_DATA_HOME"
            | "XDG_RUNTIME_DIR"
            | "DISPLAY"
            | "WAYLAND_DISPLAY"
            | "HIRARI_PLUGIN_KIND"
            | "HIRARI_PLUGIN_DEBUG"
            | "HIRARI_PLUGIN_TEST_FAULTS"
            | "HIRARI_PLUGIN_WORKER_CRASH_AFTER_BLOCKS"
            | "HIRARI_PLUGIN_WORKER_DELAY_MS"
            | "HIRARI_CLAP_FIXTURE_CRASH"
            | "HIRARI_CLAP_FIXTURE_DELAY_MS"
            | "HIRARI_CLAP_FIXTURE_STATE_DELAY_MS"
            | "AMEKIT_PLUGIN_KIND"
            | "AMEKIT_PLUGIN_DEBUG"
            | "AMEKIT_PLUGIN_TEST_FAULTS"
            | "AMEKIT_PLUGIN_WORKER_CRASH_AFTER_BLOCKS"
            | "AMEKIT_PLUGIN_WORKER_DELAY_MS"
    )
}

#[cfg(unix)]
fn configure_worker_command(command: &mut std::process::Command) {
    command.env_clear();
    for (key, value) in std::env::vars_os() {
        if plugin_worker_environment_key_allowed(&key) {
            command.env(key, value);
        }
    }
}

#[cfg(unix)]
fn drain_probe_stdout<R: std::io::Read>(
    stdout: &mut R,
    output: &mut Vec<u8>,
    maximum_bytes: usize,
    deadline: std::time::Instant,
) -> bool {
    loop {
        if std::time::Instant::now() >= deadline {
            return false;
        }
        let mut chunk = [0_u8; 16 * 1024];
        match stdout.read(&mut chunk) {
            Ok(0) => return true,
            Ok(count) => {
                if output.len().saturating_add(count) > maximum_bytes {
                    return false;
                }
                output.extend_from_slice(&chunk[..count]);
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => return true,
            Err(_) => return false,
        }
    }
}

#[cfg(unix)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ProbeChildState {
    Unobserved,
    Running,
    Exited { succeeded: bool },
    Absent,
    Failed,
}

/// Observe exit without reaping the worker. Keeping its PID reserved until the
/// process-group cleanup runs prevents a stale PID/PGID from targeting an
/// unrelated process after `Child::try_wait` has already reaped the leader.
#[cfg(unix)]
fn observe_probe_child(child: u32) -> ProbeChildState {
    let mut information = std::mem::MaybeUninit::<libc::siginfo_t>::uninit();
    loop {
        let result = unsafe {
            libc::waitid(
                libc::P_PID,
                child as libc::id_t,
                information.as_mut_ptr(),
                libc::WEXITED | libc::WNOHANG | libc::WNOWAIT,
            )
        };
        if result == 0 {
            let information = unsafe { information.assume_init() };
            #[cfg(target_os = "linux")]
            let (pid, status) = unsafe {
                // waitid initialized the SIGCHLD payload on success.
                (information.si_pid(), information.si_status())
            };
            #[cfg(not(target_os = "linux"))]
            let (pid, status) = (information.si_pid, information.si_status);
            return if pid == 0 {
                ProbeChildState::Running
            } else {
                ProbeChildState::Exited {
                    succeeded: information.si_code == libc::CLD_EXITED && status == 0,
                }
            };
        }
        let error = std::io::Error::last_os_error();
        if error.kind() == std::io::ErrorKind::Interrupted {
            continue;
        }
        return match error.raw_os_error() {
            Some(libc::ECHILD) => ProbeChildState::Absent,
            _ => ProbeChildState::Failed,
        };
    }
}

#[cfg(unix)]
fn finish_probe_child(child: &mut std::process::Child, state: ProbeChildState) {
    if state != ProbeChildState::Absent {
        // The worker is the group leader. Signal the group before reaping it so
        // descendants cannot outlive a successful or rejected probe. An
        // observed zombie still reserves its PID/PGID, making this signal safe.
        let process_group = -(child.id() as libc::pid_t);
        unsafe {
            libc::kill(process_group, libc::SIGKILL);
        }
        let _ = child.kill();
    }
    let _ = child.wait();
}

/// Bounded one-shot worker probe shared by the `--params` discovery
/// probe and the `--capabilities` probe (round-17 P3-7): spawn the
/// candidate in its own process group, drain stdout against a
/// deadline, observe exit without reaping (see `observe_probe_child`),
/// then kill the whole group via `finish_probe_child` so neither a
/// hanging worker nor a detached descendant can outlive the call.
/// `is_valid` decides whether the parsed JSON document counts as a
/// successful probe answer for the caller's argument shape.
#[cfg(unix)]
fn run_bounded_probe(
    candidate: &std::path::Path,
    arguments: &[&str],
    timeout: std::time::Duration,
    maximum_bytes: usize,
    is_valid: &dyn Fn(&serde_json::Value) -> bool,
) -> Option<String> {
    use std::os::fd::AsRawFd;
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};

    let mut command = Command::new(candidate);
    command
        .args(arguments)
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    configure_worker_command(&mut command);
    let mut child = command.spawn().ok()?;
    let Some(mut stdout) = child.stdout.take() else {
        finish_probe_child(&mut child, ProbeChildState::Unobserved);
        return None;
    };
    let flags = unsafe { libc::fcntl(stdout.as_raw_fd(), libc::F_GETFL) };
    if flags < 0
        || unsafe { libc::fcntl(stdout.as_raw_fd(), libc::F_SETFL, flags | libc::O_NONBLOCK) } != 0
    {
        finish_probe_child(&mut child, ProbeChildState::Unobserved);
        return None;
    }
    let deadline = std::time::Instant::now() + timeout;
    let mut output = Vec::new();
    let state = loop {
        if !drain_probe_stdout(&mut stdout, &mut output, maximum_bytes, deadline) {
            finish_probe_child(&mut child, ProbeChildState::Unobserved);
            return None;
        }
        let state = observe_probe_child(child.id());
        if state == ProbeChildState::Running {
            if std::time::Instant::now() >= deadline {
                finish_probe_child(&mut child, state);
                return None;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
            continue;
        }
        break state;
    };
    // Clean up the whole group even after a clean worker exit. A plugin may
    // have redirected a descendant's stdout and left it running independently.
    finish_probe_child(&mut child, state);
    // A descendant can inherit the pipe even after the worker exits. Keep the
    // final drain bounded instead of waiting indefinitely for EOF.
    let final_drain_deadline = std::time::Instant::now() + std::time::Duration::from_secs(1);
    if !drain_probe_stdout(
        &mut stdout,
        &mut output,
        maximum_bytes,
        final_drain_deadline,
    ) {
        return None;
    }
    if state != (ProbeChildState::Exited { succeeded: true }) {
        return None;
    }
    let value = serde_json::from_slice::<serde_json::Value>(&output).ok()?;
    if is_valid(&value) {
        Some(value.to_string())
    } else {
        None
    }
}

#[cfg(unix)]
fn run_parameter_probe(
    candidate: &std::path::Path,
    path: &str,
    timeout: std::time::Duration,
    maximum_bytes: usize,
) -> Option<String> {
    run_bounded_probe(
        candidate,
        &["--params", path],
        timeout,
        maximum_bytes,
        &|value| {
            value
                .get("parameters")
                .is_some_and(serde_json::Value::is_array)
        },
    )
}

/// Bounded `--capabilities` probe for one worker candidate (round-17
/// P3-7). Mirrors [`run_parameter_probe`]'s group-kill/deadline
/// machinery through [`run_bounded_probe`]; the answer counts only
/// when it is a JSON object carrying at least one boolean capability
/// flag, which is exactly what the catalog consumer reads.
#[cfg(unix)]
fn run_capabilities_probe(
    candidate: &std::path::Path,
    timeout: std::time::Duration,
    maximum_bytes: usize,
) -> Option<String> {
    run_bounded_probe(
        candidate,
        &["--capabilities"],
        timeout,
        maximum_bytes,
        &|value| {
            value.as_object().is_some_and(|object| {
                ["clap", "au", "vst3"]
                    .iter()
                    .any(|key| object.get(*key).is_some_and(|value| value.as_bool().is_some()))
            })
        },
    )
}

/// Worker binary candidates in probe order, deduplicated: the
/// `AMEKIT_PLUGIN_HOST_BIN` override first (generic name for AmeKit
/// hosts), then the legacy `HIRARI_PLUGIN_HOST_BIN`, then the
/// build-tree and packaged locations, then beside the running
/// executable (including the macOS app-bundle `Contents/MacOS`
/// layouts).
fn worker_probe_candidates() -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(configured) = std::env::var_os("AMEKIT_PLUGIN_HOST_BIN") {
        candidates.push(PathBuf::from(configured));
    }
    if let Some(configured) = std::env::var_os("HIRARI_PLUGIN_HOST_BIN") {
        candidates.push(PathBuf::from(configured));
    }
    candidates.extend([
        PathBuf::from("build-tools/hirari-plugin-host-worker"),
        PathBuf::from("/usr/local/bin/hirari-plugin-host-worker"),
    ]);
    if let Ok(executable) = std::env::current_exe() {
        if let Some(parent) = executable.parent() {
            candidates.push(parent.join("hirari-plugin-host-worker"));
            candidates.push(parent.join("Contents/MacOS/hirari-plugin-host-worker"));
            if let Some(contents) = parent.parent() {
                candidates.push(contents.join("MacOS/hirari-plugin-host-worker"));
            }
        }
    }
    let mut seen = std::collections::HashSet::new();
    candidates.retain(|candidate| seen.insert(candidate.clone()));
    candidates
}

/// One-shot parameter discovery through the packaged worker's `--params`
/// probe. Returns the worker's JSON line when it exits cleanly with a
/// parseable document; `None` covers missing workers, load failures,
/// timeouts, oversized output and malformed output alike.
///
/// Public host API: hosts (Hirari, Kagari, ...) call this to learn a
/// plug-in's parameter descriptors for their UI without owning probe
/// process management. Bounded by [`probe_timeout`] and
/// `MAX_PROBE_OUTPUT_BYTES` per candidate, with the environment
/// scrubbed to [`plugin_worker_environment_key_allowed`] on unix.
pub fn probe_worker_parameters(path: &str) -> Option<String> {
    if path.trim().is_empty() {
        return None;
    }
    for candidate in worker_probe_candidates() {
        #[cfg(unix)]
        let output = run_parameter_probe(&candidate, path, probe_timeout(), MAX_PROBE_OUTPUT_BYTES);
        #[cfg(not(unix))]
        let output: Option<String> = None;
        if let Some(output) = output {
            return Some(output);
        }
    }
    None
}

/// One-shot worker capability discovery through the packaged worker's
/// `--capabilities` probe (round-17 P3-7). Bounded exactly like the
/// parameter probe: each candidate runs under
/// [`probe_timeout`] (the shared `HIRARI_PLUGIN_PROBE_TIMEOUT_MS`
/// budget, default 30s clamped to 120s) with the process-group reap
/// machinery, so a hanging worker on the catalog scan/rescan path
/// costs one bounded timeout instead of freezing the caller forever.
/// Returns the worker's JSON document when a candidate answers with
/// a valid capability object; `None` covers missing workers, load
/// failures, timeouts, oversized output and malformed output alike.
///
/// Public host API for the same reason as [`probe_worker_parameters`].
pub fn probe_worker_capabilities() -> Option<String> {
    for candidate in worker_probe_candidates() {
        #[cfg(unix)]
        let output = run_capabilities_probe(&candidate, probe_timeout(), MAX_PROBE_OUTPUT_BYTES);
        #[cfg(not(unix))]
        let output = probe_worker_capabilities_unbounded(&candidate);
        if let Some(output) = output {
            return Some(output);
        }
    }
    None
}

/// Non-unix fallback for [`probe_worker_capabilities`]: no bounded
/// reap machinery exists off unix (`waitid`/`WNOWAIT`), matching the
/// parameter probe's non-unix `None`. A plain `output()` call is
/// kept here so capability reporting still works on those targets.
#[cfg(not(unix))]
fn probe_worker_capabilities_unbounded(candidate: &std::path::Path) -> Option<String> {
    let output = std::process::Command::new(candidate)
        .arg("--capabilities")
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let value = serde_json::from_slice::<serde_json::Value>(&output.stdout).ok()?;
    value.as_object().is_some_and(|object| {
        ["clap", "au", "vst3"]
            .iter()
            .any(|key| object.get(*key).is_some_and(|value| value.as_bool().is_some()))
    })
    .then(|| value.to_string())
}

fn quarantine_file() -> PathBuf {
    if let Some(path) = std::env::var_os("HIRARI_PLUGIN_QUARANTINE_FILE") {
        return PathBuf::from(path);
    }
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Library/Application Support/Hirari/quarantined-plugins.txt")
}

fn quarantine_set() -> &'static Mutex<HashSet<String>> {
    static SET: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    SET.get_or_init(|| {
        let entries = std::fs::read_to_string(quarantine_file())
            .unwrap_or_default()
            .lines()
            .map(str::trim)
            .filter(|line| line.len() == 64 && line.bytes().all(|byte| byte.is_ascii_hexdigit()))
            .map(str::to_owned)
            .collect();
        Mutex::new(entries)
    })
}

fn persist_quarantine(set: &HashSet<String>) -> std::io::Result<()> {
    persist_sorted_plugin_ids(&quarantine_file(), set)
}

fn favorites_file() -> PathBuf {
    if let Some(path) = std::env::var_os("HIRARI_PLUGIN_FAVORITES_FILE") {
        return PathBuf::from(path);
    }
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Library/Application Support/Hirari/favorite-plugins.txt")
}

fn favorite_set() -> &'static Mutex<HashSet<String>> {
    static SET: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    SET.get_or_init(|| {
        let entries = std::fs::read_to_string(favorites_file())
            .unwrap_or_default()
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && line.len() <= 256 && !line.contains('\0'))
            .map(str::to_owned)
            .collect();
        Mutex::new(entries)
    })
}

fn persist_favorites(set: &HashSet<String>) -> std::io::Result<()> {
    persist_sorted_plugin_ids(&favorites_file(), set)
}

/// Persist plugin IDs through a collision-resistant, fsync-backed rename.
/// The create-new step prevents concurrent writers from ever sharing a temp
/// path, while cleanup keeps failed writes from accumulating beside the
/// canonical file.
fn persist_sorted_plugin_ids(path: &std::path::Path, set: &HashSet<String>) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let temporary = path.with_extension(format!("tmp-{}-{nonce}", std::process::id()));
    let mut values: Vec<&String> = set.iter().collect();
    values.sort();
    let contents = values
        .into_iter()
        .map(|value| format!("{value}\n"))
        .collect::<String>();
    let result = (|| {
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        file.write_all(contents.as_bytes())?;
        file.sync_all()?;
        std::fs::rename(&temporary, path)?;
        #[cfg(unix)]
        if let Some(parent) = path.parent() {
            std::fs::File::open(parent)?.sync_all()?;
        }
        Ok::<(), std::io::Error>(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    result
}

/// Persist a stable catalog ID as a user favorite. Binary identity remains
/// separate: replacing a plugin invalidates its cached state/quarantine
/// identity without unexpectedly removing the user's browser favorite.
pub fn set_favorite(id: &str, favorite: bool) -> std::io::Result<bool> {
    if id.trim().is_empty() || id.len() > 256 || id.contains('\0') {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "invalid plugin id",
        ));
    }
    let mut set = favorite_set()
        .lock()
        .map_err(|_| std::io::Error::other("favorite state unavailable"))?;
    let changed = if favorite {
        set.insert(id.to_owned())
    } else {
        set.remove(id)
    };
    if changed {
        if let Err(error) = persist_favorites(&set) {
            // Do not leave the process with a state that was never committed
            // to disk; callers may immediately issue another catalog query.
            if favorite {
                set.remove(id);
            } else {
                set.insert(id.to_owned());
            }
            return Err(error);
        }
    }
    Ok(changed)
}

pub fn is_quarantined_hash(binary_hash: &str) -> bool {
    quarantine_set()
        .lock()
        .map(|set| set.contains(binary_hash))
        .unwrap_or(false)
}

/// Check quarantine by concrete plugin path without trusting the display
/// name or extension.  This is deliberately separate from `is_admitted_path`:
/// project hydration may encounter a plugin that is not in the current scan
/// roots, but a known-bad binary must still never be re-launched.
pub fn is_quarantined_path(path: &str) -> bool {
    let Ok(canonical) = std::fs::canonicalize(path) else {
        return false;
    };
    let (hash, bytes, _) = binary_identity(&canonical);
    bytes != 0 && !hash.is_empty() && is_quarantined_hash(&hash)
}

pub fn quarantine_plugin(plugin: &InstalledPlugin) -> Result<(), String> {
    if plugin.binary_hash.len() != 64 {
        return Err("plugin has no valid binary identity".into());
    }
    let mut set = quarantine_set()
        .lock()
        .map_err(|_| "quarantine lock poisoned")?;
    set.insert(plugin.binary_hash.clone());
    persist_quarantine(&set).map_err(|error| error.to_string())
}

pub fn clear_plugin_quarantine(plugin: &InstalledPlugin) -> Result<bool, String> {
    let mut set = quarantine_set()
        .lock()
        .map_err(|_| "quarantine lock poisoned")?;
    let removed = set.remove(&plugin.binary_hash);
    if removed {
        persist_quarantine(&set).map_err(|error| error.to_string())?;
    }
    Ok(removed)
}

pub fn quarantine_path(path: &str) -> Result<InstalledPlugin, String> {
    let requested = std::fs::canonicalize(path).map_err(|error| error.to_string())?;
    let plugin = scan()
        .into_iter()
        .find(|plugin| std::fs::canonicalize(&plugin.path).ok().as_ref() == Some(&requested))
        .ok_or_else(|| "plugin path is not in the installed catalog".to_owned())?;
    quarantine_plugin(&plugin)?;
    Ok(plugin)
}

pub fn clear_quarantine_path(path: &str) -> Result<InstalledPlugin, String> {
    let requested = std::fs::canonicalize(path).map_err(|error| error.to_string())?;
    let plugin = scan()
        .into_iter()
        .find(|plugin| std::fs::canonicalize(&plugin.path).ok().as_ref() == Some(&requested))
        .ok_or_else(|| "plugin path is not in the installed catalog".to_owned())?;
    clear_plugin_quarantine(&plugin)?;
    Ok(plugin)
}

include!("plugin_catalog_discovery.rs");
