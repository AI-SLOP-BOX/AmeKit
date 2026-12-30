//! Reusable view composition for native AmeUI applications.

use ame_ui::view::{Easing, ImageFit, MaterialSpec, ShadowEffects, SoftShadowSpec, View};
use std::fmt::Write;

/// Center artwork inside the width the parent allocates to a native button.
pub fn button_glyph(glyph: View) -> View {
    View::Center(vec![glyph]).grow(1)
}

/// Size a toolbar button's content and center its artwork within that space.
pub fn fixed_button_glyph(glyph: View, width: u32, height: u32) -> View {
    View::Center(vec![glyph]).frame(Some(width), Some(height))
}

/// Style for a glass panel. The app supplies the palette and the material.
pub struct GlassPanelStyle<'a> {
    pub background: &'a str,
    pub border: &'a str,
    pub hover_colors: [&'a str; 2],
    pub padding: u32,
    pub spacing: u32,
    pub blur: u32,
    pub material: MaterialSpec,
}

pub fn glass_panel(children: Vec<View>, style: GlassPanelStyle<'_>) -> View {
    let [hover, hover_border] = style.hover_colors;
    let panel = View::CardStyled {
        children,
        padding: Some(style.padding),
        spacing: Some(style.spacing),
        hover_color: Some(hover.to_owned()),
        hover_border_color: Some(hover_border.to_owned()),
        hover_duration_ms: Some(220),
        hover_easing: Some(Easing::EaseOutCubic),
        hover_elevation: Some(4.0),
        hover_strength: Some(0.10),
        hover_scale: None,
        background_color: Some(style.background.to_owned()),
        border_color: Some(style.border.to_owned()),
        radius: Some(style.material.radius),
        border: Some(true),
        corner_smoothing: Some(0.35),
        shadows: Some(ShadowEffects {
            inner: None,
            soft: Some(SoftShadowSpec::new([0.0, 2.0], 4.0, 12, 10.0, 7)),
        }),
    };
    View::backdrop_blur(style.blur, panel).material(style.material)
}

/// The five SVG fill colors are authored CSS colors from the host's palette.
pub struct StereoMeterPalette<'a> {
    pub background: &'a str,
    pub unlit: &'a str,
    pub signal: &'a str,
    pub high: &'a str,
    pub peak: &'a str,
}

/// Draw two independent 24-segment channels from linear peak amplitudes.
pub fn segmented_stereo_meter(
    size: [u32; 2],
    levels: [f32; 2],
    palette: StereoMeterPalette<'_>,
) -> View {
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 144 24\"><rect width=\"144\" height=\"24\" rx=\"4\" fill=\"{}\"/>",
        palette.background,
    );
    for (row, level) in levels.into_iter().enumerate() {
        let lit = (level.abs().clamp(0.0, 1.0) * 24.0).ceil() as usize;
        for segment in 0..24 {
            let fill = if segment >= lit {
                palette.unlit
            } else if segment >= 22 {
                palette.peak
            } else if segment >= 17 {
                palette.high
            } else {
                palette.signal
            };
            let _ = write!(
                svg,
                "<rect x=\"{}\" y=\"{}\" width=\"4.8\" height=\"7\" rx=\".5\" fill=\"{fill}\"/>",
                3 + segment * 6,
                4 + row * 9
            );
        }
    }
    svg.push_str("</svg>");
    let [width, height] = size;
    View::Svg {
        source: svg,
        width,
        height,
        fit: ImageFit::Fill,
        primary: None,
        secondary: None,
    }
}
