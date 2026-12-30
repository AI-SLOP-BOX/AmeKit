//! Tests split out of worker_runtime.rs.

use super::*;

#[cfg(target_os = "linux")]
#[test]
fn named_shared_memory_fallback_sets_close_on_exec_after_open() {
    use std::ffi::CString;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_NAME: AtomicU64 = AtomicU64::new(0);
    let name = CString::new(format!(
        "/hirari_worker_fallback_{}_{}",
        std::process::id(),
        NEXT_NAME.fetch_add(1, Ordering::Relaxed)
    ))
    .unwrap();
    let created = unsafe {
        shm_open(
            name.as_ptr(),
            libc::O_CREAT | libc::O_EXCL | libc::O_RDWR,
            0o600,
        )
    };
    assert!(created >= 0, "failed to create test shared memory");
    assert_eq!(unsafe { libc::ftruncate(created, 4096) }, 0);

    let reopened = unsafe { open_named_shared_memory(name.as_ptr()) };
    assert!(
        reopened >= 0,
        "failed to reopen test shared memory: {}",
        std::io::Error::last_os_error()
    );
    let flags = unsafe { fcntl(reopened, libc::F_GETFD) };
    assert!(flags >= 0);
    assert_ne!(flags & libc::FD_CLOEXEC, 0);

    unsafe {
        close(reopened);
        close(created);
        libc::shm_unlink(name.as_ptr());
    }
}

#[test]
fn parse_error_kinds_report_their_diagnostic() {
    let text = |kind| unsafe {
        core::ffi::CStr::from_ptr(hirari_plugin_worker_parse_error_text(kind))
            .to_str()
            .unwrap()
    };
    assert_eq!(text(1), "missing command-line option value");
    assert_eq!(text(3), "required worker argument is invalid");
    assert_eq!(text(4), "requested plugin format is invalid");
    assert_eq!(text(5), "requested audio configuration is invalid");
    assert_eq!(text(2), "unknown or invalid command-line option");
    assert_eq!(text(0), "unknown or invalid command-line option");
    assert_eq!(text(200), "unknown or invalid command-line option");
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn worker_limits_accept_existing_stricter_limits() {
    let get = |resource: i32, limit: &mut WorkerRLimit| {
        *limit = match resource {
            RLIMIT_NOFILE => WorkerRLimit {
                current: 32,
                maximum: 1024,
            },
            RLIMIT_AS => WorkerRLimit {
                current: 1024,
                maximum: 4096,
            },
            _ => WorkerRLimit {
                current: 0,
                maximum: 0,
            },
        };
        0
    };
    let set = |resource: i32, limit: &WorkerRLimit| {
        match resource {
            RLIMIT_CORE => assert_eq!((limit.current, limit.maximum), (0, 0)),
            RLIMIT_NOFILE => assert_eq!((limit.current, limit.maximum), (32, 64)),
            RLIMIT_AS => assert_eq!((limit.current, limit.maximum), (1024, 4096)),
            _ => panic!("unexpected resource limit"),
        }
        0
    };
    assert!(apply_limits_with(get, set));
}

#[cfg(target_os = "macos")]
#[test]
fn worker_limits_do_not_require_unsupported_address_space_writes() {
    let get = |resource: i32, limit: &mut WorkerRLimit| {
        assert_ne!(resource, RLIMIT_AS, "Darwin rejects RLIMIT_AS writes");
        *limit = WorkerRLimit {
            current: 1024,
            maximum: 4096,
        };
        0
    };
    let set = |resource: i32, limit: &WorkerRLimit| {
        match resource {
            RLIMIT_CORE => assert_eq!((limit.current, limit.maximum), (0, 0)),
            RLIMIT_NOFILE => assert_eq!((limit.current, limit.maximum), (64, 64)),
            _ => panic!("unexpected resource limit"),
        }
        0
    };
    assert!(apply_limits_with(get, set));
}

#[cfg(target_os = "linux")]
#[test]
fn worker_limits_lower_soft_and_hard_limits_to_the_policy_cap() {
    let get = |resource: i32, limit: &mut WorkerRLimit| {
        *limit = match resource {
            RLIMIT_NOFILE => WorkerRLimit {
                current: 1024,
                maximum: 4096,
            },
            RLIMIT_AS => WorkerRLimit {
                current: 3 * 1024 * 1024 * 1024,
                maximum: 4 * 1024 * 1024 * 1024,
            },
            _ => WorkerRLimit {
                current: 0,
                maximum: 0,
            },
        };
        0
    };
    let set = |resource: i32, limit: &WorkerRLimit| {
        match resource {
            RLIMIT_CORE => assert_eq!((limit.current, limit.maximum), (0, 0)),
            RLIMIT_NOFILE => assert_eq!((limit.current, limit.maximum), (64, 64)),
            RLIMIT_AS => assert_eq!(
                (limit.current, limit.maximum),
                (2 * 1024 * 1024 * 1024, 2 * 1024 * 1024 * 1024)
            ),
            _ => panic!("unexpected resource limit"),
        }
        0
    };
    assert!(apply_limits_with(get, set));
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn worker_limits_fail_closed_when_core_limit_cannot_be_set() {
    assert!(!apply_limits_with(|_, _| 0, |_, _| -1));
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn worker_limits_fail_closed_when_a_limit_cannot_be_read() {
    let get = |resource: i32, limit: &mut WorkerRLimit| {
        if resource == RLIMIT_NOFILE {
            -1
        } else {
            *limit = WorkerRLimit {
                current: 1024,
                maximum: 4096,
            };
            0
        }
    };
    assert!(!apply_limits_with(get, |_, _| 0));
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn worker_limits_fail_closed_when_a_limit_cannot_be_lowered() {
    let get = |resource: i32, limit: &mut WorkerRLimit| {
        *limit = match resource {
            RLIMIT_NOFILE => WorkerRLimit {
                current: 128,
                maximum: 1024,
            },
            RLIMIT_AS => WorkerRLimit {
                current: 1024,
                maximum: 4096,
            },
            _ => WorkerRLimit {
                current: 0,
                maximum: 0,
            },
        };
        0
    };
    let set = |resource: i32, _: &WorkerRLimit| {
        if resource == RLIMIT_NOFILE {
            -1
        } else {
            0
        }
    };
    assert!(!apply_limits_with(get, set));
}

#[cfg(target_os = "linux")]
#[test]
fn worker_limits_fail_closed_when_address_space_limit_cannot_be_read() {
    let get = |resource: i32, limit: &mut WorkerRLimit| {
        if resource == RLIMIT_AS {
            return -1;
        }
        *limit = WorkerRLimit {
            current: 1024,
            maximum: 4096,
        };
        0
    };
    let set = |resource: i32, limit: &WorkerRLimit| {
        match resource {
            RLIMIT_CORE => assert_eq!((limit.current, limit.maximum), (0, 0)),
            RLIMIT_NOFILE => assert_eq!((limit.current, limit.maximum), (64, 64)),
            RLIMIT_AS => panic!("a failed read must not be followed by a write"),
            _ => panic!("unexpected resource limit"),
        }
        0
    };
    assert!(!apply_limits_with(get, set));
}

#[cfg(target_os = "linux")]
#[test]
fn worker_limits_fail_closed_when_address_space_limit_cannot_be_lowered() {
    let get = |resource: i32, limit: &mut WorkerRLimit| {
        *limit = match resource {
            RLIMIT_NOFILE => WorkerRLimit {
                current: 1024,
                maximum: 4096,
            },
            RLIMIT_AS => WorkerRLimit {
                current: 3 * 1024 * 1024 * 1024,
                maximum: 4 * 1024 * 1024 * 1024,
            },
            _ => WorkerRLimit {
                current: 0,
                maximum: 0,
            },
        };
        0
    };
    let set = |resource: i32, limit: &WorkerRLimit| {
        if resource == RLIMIT_AS {
            assert_eq!(
                (limit.current, limit.maximum),
                (2 * 1024 * 1024 * 1024, 2 * 1024 * 1024 * 1024),
                "both inherited sides must be lowered before the failing write"
            );
            -1
        } else {
            0
        }
    };
    assert!(!apply_limits_with(get, set));
}

#[cfg(unix)]
#[test]
fn parent_death_without_host_pid_is_noop_and_never_arms() {
    use std::cell::Cell;

    let armed = Cell::new(false);
    let result = arm_parent_death_with(
        None,
        || {
            armed.set(true);
            0
        },
        || panic!("getppid must not be consulted without an injected host pid"),
    );
    assert_eq!(result, Ok(()));
    assert!(!armed.get(), "arm_fn must not run when expected is None");
}

#[cfg(unix)]
#[test]
fn parent_death_arm_failure_reports_prctl_failed() {
    let result = arm_parent_death_with(
        Some(4242),
        || -1,
        || panic!("getppid must not be consulted after a failed arm"),
    );
    assert_eq!(result, Err(ArmError::PrctlFailed));
}

#[cfg(unix)]
#[test]
fn parent_death_getppid_mismatch_reports_already_orphaned() {
    assert_eq!(
        arm_parent_death_with(Some(4242), || 0, || 999),
        Err(ArmError::AlreadyOrphaned)
    );
}

#[cfg(unix)]
#[test]
fn parent_death_matching_getppid_arms_ok() {
    assert_eq!(arm_parent_death_with(Some(4242), || 0, || 4242), Ok(()));
}

#[cfg(unix)]
#[test]
fn expected_parent_pid_parsing_accepts_only_positive_pids() {
    assert_eq!(parse_expected_parent_pid(None), None);
    assert_eq!(parse_expected_parent_pid(Some("")), None);
    assert_eq!(parse_expected_parent_pid(Some("0")), None);
    assert_eq!(parse_expected_parent_pid(Some("-1")), None);
    assert_eq!(parse_expected_parent_pid(Some("garbage")), None);
    assert_eq!(parse_expected_parent_pid(Some("12x")), None);
    assert_eq!(parse_expected_parent_pid(Some("2147483648")), None);
    assert_eq!(
        parse_expected_parent_pid(Some("999999999999999999999999")),
        None
    );
    assert_eq!(parse_expected_parent_pid(Some("1")), Some(1));
    assert_eq!(parse_expected_parent_pid(Some("424242")), Some(424242));
}

#[cfg(unix)]
#[test]
fn expected_parent_pid_generic_wins_and_legacy_is_the_fallback() {
    // Generic spelling wins when both are set.
    assert_eq!(
        parse_expected_parent_pid_from(Some("111"), Some("222")),
        Some(111)
    );
    // Legacy-only deployments keep working unchanged.
    assert_eq!(
        parse_expected_parent_pid_from(None, Some("222")),
        Some(222)
    );
    // An unusable generic value falls through to the legacy spelling.
    assert_eq!(
        parse_expected_parent_pid_from(Some("garbage"), Some("222")),
        Some(222)
    );
    assert_eq!(parse_expected_parent_pid_from(None, None), None);
}

#[test]
fn fault_values_fall_through_empty_or_garbage_generic_to_legacy() {
    // Generic wins when it parses, legacy-only keeps working.
    assert_eq!(parse_fault_u64(Some("7"), Some("9")), 7);
    assert_eq!(parse_fault_u32(Some("30"), Some("90")), 30);
    assert_eq!(parse_fault_u64(None, Some("9")), 9);
    assert_eq!(parse_fault_u32(None, Some("90")), 90);
    // Empty generic must not shadow a valid legacy value.
    assert_eq!(parse_fault_u64(Some(""), Some("9")), 9);
    assert_eq!(parse_fault_u32(Some(""), Some("90")), 90);
    // Garbage generic must not shadow a valid legacy value either.
    assert_eq!(parse_fault_u64(Some("garbage"), Some("9")), 9);
    assert_eq!(parse_fault_u32(Some("12x"), Some("90")), 90);
    // An explicit generic 0 parses and wins (fault deliberately off).
    assert_eq!(parse_fault_u64(Some("0"), Some("9")), 0);
    assert_eq!(parse_fault_u32(Some("0"), Some("90")), 0);
    // Nothing usable anywhere -> 0 (fault off), never a panic.
    assert_eq!(parse_fault_u64(Some(""), Some("")), 0);
    assert_eq!(parse_fault_u64(None, None), 0);
    assert_eq!(parse_fault_u32(Some("garbage"), None), 0);
}
