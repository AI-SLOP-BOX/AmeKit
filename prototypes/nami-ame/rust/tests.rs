use crate::geckoview::{load_url_guarded, EngineBridge, EngineCommand, EngineEvent, GeckoSessionConfig};
use crate::import::{parse_history_table, parse_history_urls};
use crate::navigation_guard::{check_navigation, NavigationDecision};
use crate::pip::{PipAspectRatio, PipState};
use crate::tabs::TabStore;
use crate::user_chrome::{ToolbarSide, UserChromeConfig};

struct MockBridge {
    commands: Vec<EngineCommand>,
}

impl MockBridge {
    fn new() -> Self {
        Self {
            commands: Vec::new(),
        }
    }
}

impl EngineBridge for MockBridge {
    fn create_session(&mut self, _tab_id: u64, _config: GeckoSessionConfig) {}
    fn close_session(&mut self, _tab_id: u64) {}
    fn dispatch(&mut self, command: EngineCommand) {
        self.commands.push(command);
    }
    fn poll_event(&mut self) -> Option<EngineEvent> {
        None
    }
}

#[test]
fn pip_state_transitions() {
    let mut pip = PipState::default();
    assert!(!pip.should_auto_enter());

    pip.enter("Video", "https://example.com/v", PipAspectRatio::Landscape16x9);
    assert!(pip.active && pip.playing);
    assert_eq!(pip.aspect.as_tuple(), (16, 9));

    pip.duration_secs = 100;
    pip.seek_by(25);
    assert_eq!(pip.position_secs, 25);
    pip.seek_by(500);
    assert_eq!(pip.position_secs, 100);
    pip.seek_by(-40);
    assert_eq!(pip.position_secs, 60);

    pip.cycle_playback_rate();
    assert_eq!(pip.playback_rate, 1.25);
    pip.exit();
    assert!(pip.should_auto_enter());
}

#[test]
fn history_import_dedups_and_parses() {
    let csv = "\
# comment
https://example.com,Example,1700000000
https://example.com,Duplicate,1700000001
https://mozilla.org\tMozilla\t1700000002
intent://blocked
";
    let items = parse_history_table(csv);
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].title, "Example");
    assert_eq!(items[0].visited_at_unix, Some(1700000000));
    assert_eq!(items[1].url, "https://mozilla.org");

    let urls = parse_history_urls("https://a.test\nhttps://a.test\nhttps://b.test\n");
    assert_eq!(urls.len(), 2);
}

#[test]
fn navigation_guard_blocks_external_redirects() {
    assert_eq!(check_navigation("https://example.com", true), NavigationDecision::Allow);
    assert_eq!(check_navigation("moz-extension://abc/popup.html", true), NavigationDecision::Allow);
    assert_eq!(check_navigation("intent://open#Intent;end", true), NavigationDecision::BlockExternalRedirect);
    assert_eq!(check_navigation("market://details?id=x", true), NavigationDecision::BlockExternalRedirect);
    assert_eq!(check_navigation("intent://open", false), NavigationDecision::Allow);

    let mut bridge = MockBridge::new();
    assert_eq!(
        load_url_guarded(&mut bridge, 1, "intent://open", true),
        NavigationDecision::BlockExternalRedirect
    );
    assert!(bridge.commands.is_empty());

    assert_eq!(
        load_url_guarded(&mut bridge, 1, "https://example.com", true),
        NavigationDecision::Allow
    );
    assert_eq!(bridge.commands.len(), 1);
}

#[test]
fn tab_store_private_not_saved_in_recently_closed() {
    let mut store = TabStore::default();
    let t1 = store.open("Home", "https://example.com", "個人", false);
    let t2 = store.open("Secret", "https://private.test", "個人", true);

    store.close(t2);
    assert!(store.recently_closed.is_empty());

    store.close(t1);
    assert_eq!(store.recently_closed.len(), 1);

    assert_eq!(store.restore_last_closed(), Some(t1));
    assert_eq!(store.active_in_workspace("個人").len(), 1);

    store.archive(t1);
    assert!(store.active_in_workspace("個人").is_empty());
    store.unarchive(t1);
    assert_eq!(store.active_in_workspace("個人").len(), 1);
}

#[test]
fn user_chrome_parses_and_clamps() {
    let cfg = UserChromeConfig::parse(
        "
        // custom theme
        --nami-accent: #123456;
        --nami-radius: 99px;
        --nami-font-scale: 0.2;
        --nami-toolbar-side: left;
        hide_labels: true;
        auto_hide_bar: false;
        ",
    );
    assert_eq!(cfg.accent_hex, "#123456");
    assert_eq!(cfg.corner_radius_px, 32.0);
    assert_eq!(cfg.font_scale, 0.75);
    assert_eq!(cfg.toolbar_side, ToolbarSide::Left);
    assert!(cfg.hide_button_labels);
    assert!(!cfg.auto_hide_bar);
}
