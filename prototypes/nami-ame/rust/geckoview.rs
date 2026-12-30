//! GeckoView engine bridge contract for Nami.
//! Connects Nami's Rust core (`tabs`, `pip`, `navigation_guard`, `user_chrome`)
//! to an Android `GeckoSession` host (or a mock host in headless tests).

use crate::navigation_guard::{check_navigation, NavigationDecision};
use crate::pip::PipAspectRatio;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeckoSessionConfig {
    pub private: bool,
    pub desktop_site: bool,
    pub block_trackers: bool,
    pub block_cookies: bool,
    pub block_autoplay: bool,
    pub block_app_redirects: bool,
}

impl Default for GeckoSessionConfig {
    fn default() -> Self {
        Self {
            private: false,
            desktop_site: false,
            block_trackers: true,
            block_cookies: true,
            block_autoplay: true,
            block_app_redirects: true,
        }
    }
}

/// Commands dispatched from Nami (Rust / AmeUI) to the GeckoView host.
#[derive(Debug, Clone, PartialEq)]
pub enum EngineCommand {
    LoadUrl { tab_id: u64, url: String },
    GoBack { tab_id: u64 },
    GoForward { tab_id: u64 },
    Reload { tab_id: u64 },
    Stop { tab_id: u64 },
    SetDesktopMode { tab_id: u64, enabled: bool },
    SetZoom { tab_id: u64, percent: u16 },
    SetMuted { tab_id: u64, muted: bool },
    FindInPage { tab_id: u64, query: String },
    ClearFind { tab_id: u64 },
    EnterPip { tab_id: u64, aspect: PipAspectRatio },
    ExitPip,
    OpenExtensionPopup { extension_id: String },
    ApplyUserChromeCss { css: String },
    ClearData { cookies: bool, cache: bool, history: bool },
}

/// Events reported from GeckoView (`NavigationDelegate` / `ContentDelegate` / `ProgressDelegate`)
/// back to Nami's Rust core.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineEvent {
    LocationChanged { tab_id: u64, url: String },
    TitleChanged { tab_id: u64, title: String },
    ProgressChanged { tab_id: u64, percent: u8 },
    CanGoBackChanged { tab_id: u64, can_go_back: bool },
    CanGoForwardChanged { tab_id: u64, can_go_forward: bool },
    BlockedTrackerCount { tab_id: u64, count: u32 },
    ExternalRedirectBlocked { tab_id: u64, blocked_url: String },
    MediaPlayingChanged { tab_id: u64, playing: bool },
    PermissionRequested { tab_id: u64, origin: String, permission: String },
    DownloadStarted { url: String, filename: String },
    SessionCrashed { tab_id: u64 },
}

/// Trait implemented by the Android GeckoView host (JNI/Kotlin bridge) or a test mock.
pub trait EngineBridge {
    fn create_session(&mut self, tab_id: u64, config: GeckoSessionConfig);
    fn close_session(&mut self, tab_id: u64);
    fn dispatch(&mut self, command: EngineCommand);
    fn poll_event(&mut self) -> Option<EngineEvent>;
}

/// Validates a navigation URL through `navigation_guard` before issuing `EngineCommand::LoadUrl`.
pub fn load_url_guarded(
    bridge: &mut impl EngineBridge,
    tab_id: u64,
    url: &str,
    block_app_redirects: bool,
) -> NavigationDecision {
    let decision = check_navigation(url, block_app_redirects);
    if decision == NavigationDecision::Allow {
        bridge.dispatch(EngineCommand::LoadUrl {
            tab_id,
            url: url.trim().to_string(),
        });
    }
    decision
}
