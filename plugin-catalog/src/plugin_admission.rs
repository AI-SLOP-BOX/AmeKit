//! Filesystem admission helpers shared by plugin discovery and launch
//! paths.
//!
//! Moved here from Hirari's bridge `plugin_admission` module in the
//! catalog extraction: the two pure helpers below are the only part
//! of that module the catalog needs. The bridge keeps its C ABI
//! exports (`hirari_plugin_admission_error`,
//! `hirari_plugin_scan_rejection`) and delegates to these helpers so
//! the extension mapping and the symlink/file-type check have exactly
//! one definition.

use std::path::Path;

/// The plug-in format a path's extension denotes, spelled the way the
/// sandbox host spells it (`"CLAP"` / `"VST3"` / `"AU"`), or `None`
/// for any other extension.
pub fn classify_format(path: &Path) -> Option<&'static str> {
    match path.extension().and_then(|value| value.to_str()) {
        Some(extension) if extension.eq_ignore_ascii_case("vst3") => Some("VST3"),
        Some(extension) if extension.eq_ignore_ascii_case("component") => Some("AU"),
        Some(extension) if extension.eq_ignore_ascii_case("clap") => Some("CLAP"),
        _ => None,
    }
}

/// Whether `path` may be considered a plug-in candidate: it must
/// inspect successfully and be a regular file or a directory (never a
/// symlink or special file). An empty `expected_format` accepts any
/// format; otherwise the path's format must match it.
pub fn safe_candidate(path: &Path, expected_format: &str) -> bool {
    let Ok(metadata) = std::fs::symlink_metadata(path) else {
        return false;
    };
    let file_type = metadata.file_type();
    if !file_type.is_file() && !file_type.is_dir() {
        return false;
    }
    expected_format.is_empty()
        || classify_format(path).is_some_and(|actual| actual.eq_ignore_ascii_case(expected_format))
}
