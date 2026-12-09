use rpresent_config::ZoomConfig;
use rpresent_zoom::border::{BorderStyle, border_style};

fn style_after(change: impl FnOnce(&mut ZoomConfig)) -> Option<BorderStyle> {
    let mut config = ZoomConfig::default();
    change(&mut config);
    border_style(&config)
}

#[test]
fn the_default_config_draws_a_thin_configured_frame() {
    assert_eq!(
        border_style(&ZoomConfig::default()),
        Some(BorderStyle {
            size_px: 4,
            color: [0.0, 179.0 / 255.0, 1.0, 1.0]
        })
    );
}

#[test]
fn turning_the_frame_off_leaves_nothing_to_draw() {
    assert_eq!(style_after(|config| config.show_border = false), None);
}

#[test]
fn zero_thickness_or_opacity_leaves_nothing_to_draw() {
    assert_eq!(style_after(|config| config.border_size_px = 0), None);
    assert_eq!(style_after(|config| config.border_opacity = 0.0), None);
}

#[test]
fn opacity_is_clamped_to_one_and_kept_below_it() {
    assert_eq!(
        style_after(|config| config.border_opacity = 3.0)
            .unwrap()
            .color[3],
        1.0
    );
    assert_eq!(
        style_after(|config| config.border_opacity = 0.25)
            .unwrap()
            .color[3],
        0.25
    );
}

#[test]
fn the_frame_uses_the_configured_colour() {
    let style = style_after(|config| config.border_color = "#ff8000".to_owned()).expect("style");
    assert_eq!(&style.color[..3], &[1.0, 128.0 / 255.0, 0.0]);
}

#[test]
fn a_malformed_colour_still_draws_a_frame() {
    // Loading the config rejects a bad colour, so this only reaches a config built in memory.
    let style = style_after(|config| config.border_color = "blue".to_owned()).expect("style");
    assert_eq!(&style.color[..3], &[1.0, 1.0, 1.0]);
}
