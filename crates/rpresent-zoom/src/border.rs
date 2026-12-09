//! Screen-space frame that marks the zoom view as active.

use rpresent_config::{ZoomConfig, parse_rgb};

/// A frame around the zoom view: thickness in screen pixels, and an RGBA colour
/// in `0.0..=1.0`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BorderStyle {
    pub size_px: u32,
    pub color: [f32; 4],
}

/// Resolve the configured frame, or `None` when nothing would be drawn.
pub fn border_style(config: &ZoomConfig) -> Option<BorderStyle> {
    if !config.show_border || config.border_size_px == 0 || config.border_opacity <= 0.0 {
        return None;
    }
    // White is the fallback because loading rejects a malformed colour; a config
    // built in memory skips that check, and a visible frame beats a silent no-op.
    let [red, green, blue] = parse_rgb(&config.border_color).unwrap_or([255, 255, 255]);
    Some(BorderStyle {
        size_px: config.border_size_px,
        color: [
            f32::from(red) / 255.0,
            f32::from(green) / 255.0,
            f32::from(blue) / 255.0,
            config.border_opacity.clamp(0.0, 1.0),
        ],
    })
}
