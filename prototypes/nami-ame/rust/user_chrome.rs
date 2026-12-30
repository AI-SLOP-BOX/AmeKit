//! Safe `userChrome` theme/layout override parser for Nami.
//! Lets power users customize Nami chrome declaratively (Firefox/Zen `userChrome` spirit).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolbarSide {
    Right,
    Left,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UserChromeConfig {
    pub accent_hex: String,
    pub surface_hex: String,
    pub corner_radius_px: f32,
    pub font_scale: f32,
    pub toolbar_side: ToolbarSide,
    pub hide_button_labels: bool,
    pub auto_hide_bar: bool,
    pub raw_custom_css: String,
}

impl Default for UserChromeConfig {
    fn default() -> Self {
        Self {
            accent_hex: "#0095F6".to_string(),
            surface_hex: "#F6F5F0".to_string(),
            corner_radius_px: 14.0,
            font_scale: 1.0,
            toolbar_side: ToolbarSide::Right,
            hide_button_labels: false,
            auto_hide_bar: true,
            raw_custom_css: String::new(),
        }
    }
}

impl UserChromeConfig {
    /// Parses a simple `key: value;` config (e.g. from `userChrome.nami`).
    /// Unknown keys are safely ignored so older/newer configs stay compatible.
    pub fn parse(input: &str) -> Self {
        let mut cfg = Self::default();
        for raw_line in input.lines() {
            let line = raw_line.split("//").next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let Some((key, val)) = line.split_once(':') else {
                continue;
            };
            let key = key.trim();
            let val = val.trim().trim_end_matches(';').trim();
            match key {
                "accent" | "--nami-accent" if is_hex_color(val) => cfg.accent_hex = val.to_string(),
                "surface" | "--nami-surface" if is_hex_color(val) => {
                    cfg.surface_hex = val.to_string();
                }
                "radius" | "--nami-radius" => {
                    if let Ok(r) = val.trim_end_matches("px").trim().parse::<f32>() {
                        cfg.corner_radius_px = r.clamp(0.0, 32.0);
                    }
                }
                "font_scale" | "--nami-font-scale" => {
                    if let Ok(s) = val.parse::<f32>() {
                        cfg.font_scale = s.clamp(0.75, 2.0);
                    }
                }
                "toolbar_side" | "--nami-toolbar-side" => match val {
                    "left" => cfg.toolbar_side = ToolbarSide::Left,
                    "right" => cfg.toolbar_side = ToolbarSide::Right,
                    _ => {}
                },
                "hide_labels" => {
                    if let Ok(b) = val.parse::<bool>() {
                        cfg.hide_button_labels = b;
                    }
                }
                "auto_hide_bar" => {
                    if let Ok(b) = val.parse::<bool>() {
                        cfg.auto_hide_bar = b;
                    }
                }
                _ => {}
            }
        }
        cfg.raw_custom_css = input.to_string();
        cfg
    }
}

fn is_hex_color(s: &str) -> bool {
    let Some(hex) = s.strip_prefix('#') else {
        return false;
    };
    matches!(hex.len(), 6 | 8) && hex.bytes().all(|b| b.is_ascii_hexdigit())
}
