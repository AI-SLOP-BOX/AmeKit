//! Navigation guard for Nami: blocks forced external-app redirects
//! (e.g. `intent://`, `market://`, app-specific URI schemes) by default.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavigationDecision {
    Allow,
    BlockExternalRedirect,
}

/// Checks whether a navigation URL should be allowed inside GeckoView.
/// When `block_app_redirects` is true, non-web schemes (`intent://`, `market://`, etc.)
/// are blocked so sites cannot forcibly kick the user out into native apps.
pub fn check_navigation(url: &str, block_app_redirects: bool) -> NavigationDecision {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return NavigationDecision::Allow;
    }

    let lower = trimmed.to_ascii_lowercase();
    let is_web = lower.starts_with("https://")
        || lower.starts_with("http://")
        || lower.starts_with("about:")
        || lower.starts_with("moz-extension://")
        || lower.starts_with("blob:")
        || lower.starts_with("data:");

    if is_web {
        NavigationDecision::Allow
    } else if block_app_redirects {
        NavigationDecision::BlockExternalRedirect
    } else {
        NavigationDecision::Allow
    }
}
