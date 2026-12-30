//! Security & privacy toggles for Nami.
//! Every risky or high-surface feature can be explicitly turned on/off by the user.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityPolicy {
    /// Exposes the browser UI tree to OS accessibility / automation services.
    /// Off-able for hardened environments; default true so screen readers work.
    pub expose_a11y_tree: bool,
    /// Prevents OS screenshots / app-switcher thumbnails (`FLAG_SECURE` on Android, #871).
    pub block_screen_capture: bool,
    /// Blocks forced external-app redirects (`intent://`, `market://`, etc.).
    pub block_app_redirects: bool,
    /// Forces HTTPS-only navigation (with explicit user override).
    pub https_only: bool,
    /// Allows installing/running WebExtensions (e.g. Bitwarden, uBlock Origin).
    pub allow_extensions: bool,
    /// Allows loading `userChrome.nami` custom theme overrides.
    pub allow_user_chrome: bool,
    /// Allows third-party cookies.
    pub allow_third_party_cookies: bool,
    /// Blocks autoplay media.
    pub block_autoplay: bool,
    /// DNS-over-HTTPS (DoH) resolver mode (`system`, `cloudflare`, `quad9`, `adguard`, or custom URL).
    pub doh_provider: String,
    /// Uses custom AmeUI address bar vs native OS EditText (for compatibility with IME / password managers).
    pub use_native_address_bar: bool,
}

impl Default for SecurityPolicy {
    fn default() -> Self {
        Self {
            expose_a11y_tree: true,
            block_screen_capture: false,
            block_app_redirects: true,
            https_only: false,
            allow_extensions: true,
            allow_user_chrome: true,
            allow_third_party_cookies: false,
            block_autoplay: true,
            doh_provider: "system".to_string(),
            use_native_address_bar: false,
        }
    }
}

impl SecurityPolicy {
    /// Hardened preset (disables extensions, userChrome, screen capture, external redirects).
    pub fn hardened() -> Self {
        Self {
            expose_a11y_tree: false,
            block_screen_capture: true,
            block_app_redirects: true,
            https_only: true,
            allow_extensions: false,
            allow_user_chrome: false,
            allow_third_party_cookies: false,
            block_autoplay: true,
            doh_provider: "quad9".to_string(),
            use_native_address_bar: false,
        }
    }
}
