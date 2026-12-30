//! Filesystem plugin catalog for AmeKit hosts.
//!
//! Extracted from Hirari's `hirari-core-bridge` (extraction phase 2,
//! mirroring the `hirari-plugin-protocol` extraction). This crate is
//! deliberately control-plane only: it discovers installed plug-in
//! bundles on disk, computes their content identities, and persists
//! the small stores around them (favorites, quarantine, scan-cache
//! blacklist, compatibility registry, collections). Actually loading
//! or running a plug-in binary stays with the host's sandbox/worker
//! layer (`hirari-plugin-protocol`); this crate never loads one.
//!
//! Dependencies are intentionally filesystem + serde + sha2 (+ libc
//! on unix for the parameter-probe process handling). There is no
//! dependency on `ame-ui`, `ame-kit`, or any host application crate:
//! host-specific values are passed in as parameters. The one place
//! this matters is the persisted scan-paths / identity-cache files,
//! which live in the host UI's config directory — see
//! [`plugin_catalog::effective_scan_roots_with_config_dir`] and
//! [`plugin_catalog::scan_with_failures_mode_with_config_dir`]. The
//! zero-argument entry points resolve that directory from the
//! environment (the same `$HIRARI_CONFIG_DIR` / `$XDG_CONFIG_HOME` /
//! `$APPDATA` / `$HOME/.config` chain, with `hirari-ui/` appended,
//! that Hirari's bridge historically mirrored); a host with a
//! different layout passes its own directory explicitly.
//!
//! Module layout mirrors the pre-extraction bridge layout:
//! `plugin_catalog` is the umbrella module (its scan, collections,
//! discovery, and test fragments are `include!`d into it, exactly as
//! they were in the bridge), and the blacklist / registry /
//! fingerprint / cache-path stores are sibling modules.

pub mod plugin_admission;
pub mod plugin_blacklist;
pub mod plugin_cache_path;
pub mod plugin_catalog;
pub mod plugin_fingerprint;
pub mod plugin_registry;
