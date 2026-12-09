use directories::BaseDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

pub use crate::shortcuts::ShortcutConfig;
use crate::shortcuts::ShortcutError;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default)]
    pub app: AppConfig,
    #[serde(default)]
    pub spotlight: SpotlightConfig,
    #[serde(default)]
    pub annotation: AnnotationConfig,
    #[serde(default)]
    pub zoom: ZoomConfig,
    #[serde(default)]
    pub shortcuts: ShortcutConfig,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppConfig {
    #[serde(default = "default_socket_name")]
    pub socket_name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AnnotationTool {
    Select,
    #[default]
    Pen,
    Line,
    Arrow,
    Rect,
    Ellipse,
    Eraser,
    Text,
}

/// Shape of the spotlight cutout, mirroring Projecteur's shape variants.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SpotShape {
    #[default]
    Circle,
    Square {
        #[serde(default = "default_corner_radius_pct")]
        corner_radius_pct: u32,
    },
    Star {
        #[serde(default = "default_star_points")]
        points: u32,
        #[serde(default = "default_star_inner_radius_pct")]
        inner_radius_pct: u32,
    },
    Ngon {
        #[serde(default = "default_ngon_sides")]
        sides: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpotlightConfig {
    #[serde(default = "default_spotlight_enabled")]
    pub enabled_on_start: bool,

    // Projecteur-style visual fields
    #[serde(default = "default_show_spot_shade")]
    pub show_spot_shade: bool,
    #[serde(default)]
    pub shape: SpotShape,
    #[serde(default = "default_show_center_dot")]
    pub show_center_dot: bool,
    #[serde(default = "default_dot_size_px")]
    pub dot_size_px: u32,
    #[serde(default = "default_dot_color")]
    pub dot_color: String,
    #[serde(default = "default_dot_opacity")]
    pub dot_opacity: f32,
    #[serde(default = "default_shade_color")]
    pub shade_color: String,
    #[serde(default = "default_shade_opacity")]
    pub shade_opacity: f32,
    #[serde(default = "default_show_border")]
    pub show_border: bool,
    #[serde(default = "default_border_color")]
    pub border_color: String,
    #[serde(default = "default_border_size_pct")]
    pub border_size_pct: u32,
    #[serde(default = "default_border_opacity")]
    pub border_opacity: f32,

    #[serde(default = "default_radius_px")]
    pub radius_px: u32,
    #[serde(default = "default_softness_px")]
    pub softness_px: u32,
    #[serde(default = "default_wheel_speed")]
    pub wheel_speed: f32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnnotationConfig {
    #[serde(default = "default_annotation_enabled")]
    pub enabled_on_start: bool,
    #[serde(default = "default_annotation_tool")]
    pub default_tool: AnnotationTool,
    #[serde(default = "default_annotation_colors")]
    pub colors: Vec<String>,
    #[serde(default = "default_annotation_color")]
    pub color: String,
    #[serde(default = "default_stroke_widths_px")]
    pub stroke_widths_px: Vec<u32>,
    #[serde(default = "default_stroke_width_px")]
    pub stroke_width_px: u32,
    #[serde(default = "default_text_sizes_px")]
    pub text_sizes_px: Vec<u32>,
    #[serde(default = "default_text_size_px")]
    pub text_size_px: u32,
    #[serde(default = "default_history_depth")]
    pub history_depth: usize,
    /// Clear the committed drawings when annotation editing is left.
    #[serde(default = "default_clear_on_exit")]
    pub clear_on_exit: bool,
}

impl AnnotationConfig {
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.colors.is_empty() {
            return Err(ConfigError::InvalidAnnotation {
                field: "colors",
                reason: "must not be empty",
            });
        }
        let mut parsed_colors = Vec::with_capacity(self.colors.len());
        for color in &self.colors {
            let parsed = parse_rgb(color).ok_or(ConfigError::InvalidAnnotation {
                field: "colors",
                reason: "must contain #RRGGBB colors",
            })?;
            parsed_colors.push(parsed);
        }
        let initial_color = parse_rgb(&self.color).ok_or(ConfigError::InvalidAnnotation {
            field: "color",
            reason: "must be a #RRGGBB color",
        })?;
        if !parsed_colors.contains(&initial_color) {
            return Err(ConfigError::InvalidAnnotation {
                field: "color",
                reason: "must be one of the configured colors",
            });
        }
        if self.stroke_widths_px.is_empty() {
            return Err(ConfigError::InvalidAnnotation {
                field: "stroke_widths_px",
                reason: "must not be empty",
            });
        }
        if self.stroke_widths_px.contains(&0) {
            return Err(ConfigError::InvalidAnnotation {
                field: "stroke_widths_px",
                reason: "must be positive",
            });
        }
        if !self.stroke_widths_px.contains(&self.stroke_width_px) {
            return Err(ConfigError::InvalidAnnotation {
                field: "stroke_width_px",
                reason: "must be one of the configured stroke widths",
            });
        }
        if self.text_sizes_px.is_empty() {
            return Err(ConfigError::InvalidAnnotation {
                field: "text_sizes_px",
                reason: "must not be empty",
            });
        }
        if self.text_sizes_px.contains(&0) {
            return Err(ConfigError::InvalidAnnotation {
                field: "text_sizes_px",
                reason: "must be positive",
            });
        }
        if !self.text_sizes_px.contains(&self.text_size_px) {
            return Err(ConfigError::InvalidAnnotation {
                field: "text_size_px",
                reason: "must be one of the configured text sizes",
            });
        }
        if self.history_depth == 0 {
            return Err(ConfigError::InvalidAnnotation {
                field: "history_depth",
                reason: "must be positive",
            });
        }
        Ok(())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("failed to read config file {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to parse config: {source}")]
    Parse {
        #[source]
        source: toml::de::Error,
    },
    #[error("could not resolve a user config directory")]
    NoConfigDirectory,
    #[error("invalid zoom setting {field}: {reason}")]
    InvalidZoom {
        field: &'static str,
        reason: &'static str,
    },
    #[error("invalid annotation setting {field}: {reason}")]
    InvalidAnnotation {
        field: &'static str,
        reason: &'static str,
    },
    #[error(transparent)]
    InvalidShortcuts(#[from] ShortcutError),
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            socket_name: default_socket_name(),
        }
    }
}

impl Default for SpotlightConfig {
    fn default() -> Self {
        Self {
            enabled_on_start: default_spotlight_enabled(),
            show_spot_shade: default_show_spot_shade(),
            shape: SpotShape::default(),
            show_center_dot: default_show_center_dot(),
            dot_size_px: default_dot_size_px(),
            dot_color: default_dot_color(),
            dot_opacity: default_dot_opacity(),
            shade_color: default_shade_color(),
            shade_opacity: default_shade_opacity(),
            show_border: default_show_border(),
            border_color: default_border_color(),
            border_size_pct: default_border_size_pct(),
            border_opacity: default_border_opacity(),
            radius_px: default_radius_px(),
            softness_px: default_softness_px(),
            wheel_speed: default_wheel_speed(),
        }
    }
}

impl Default for AnnotationConfig {
    fn default() -> Self {
        Self {
            enabled_on_start: default_annotation_enabled(),
            default_tool: default_annotation_tool(),
            colors: default_annotation_colors(),
            color: default_annotation_color(),
            stroke_widths_px: default_stroke_widths_px(),
            stroke_width_px: default_stroke_width_px(),
            text_sizes_px: default_text_sizes_px(),
            text_size_px: default_text_size_px(),
            history_depth: default_history_depth(),
            clear_on_exit: default_clear_on_exit(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ZoomConfig {
    #[serde(default = "default_zoom_enabled")]
    pub enabled_on_start: bool,
    #[serde(default = "default_initial_scale")]
    pub initial_scale: f32,
    #[serde(default = "default_min_scale")]
    pub min_scale: f32,
    #[serde(default = "default_max_scale")]
    pub max_scale: f32,
    #[serde(default = "default_scroll_speed")]
    pub scroll_speed: f32,
    #[serde(default = "default_drag_friction")]
    pub drag_friction: f32,
    #[serde(default = "default_scale_friction")]
    pub scale_friction: f32,
    #[serde(default = "default_show_zoom_border")]
    pub show_border: bool,
    #[serde(default = "default_zoom_border_color")]
    pub border_color: String,
    #[serde(default = "default_zoom_border_size_px")]
    pub border_size_px: u32,
    #[serde(default = "default_zoom_border_opacity")]
    pub border_opacity: f32,
}

impl Default for ZoomConfig {
    fn default() -> Self {
        Self {
            enabled_on_start: default_zoom_enabled(),
            initial_scale: default_initial_scale(),
            min_scale: default_min_scale(),
            max_scale: default_max_scale(),
            scroll_speed: default_scroll_speed(),
            drag_friction: default_drag_friction(),
            scale_friction: default_scale_friction(),
            show_border: default_show_zoom_border(),
            border_color: default_zoom_border_color(),
            border_size_px: default_zoom_border_size_px(),
            border_opacity: default_zoom_border_opacity(),
        }
    }
}

impl ZoomConfig {
    pub fn validate(&self) -> Result<(), ConfigError> {
        for (field, value) in [
            ("initial_scale", self.initial_scale),
            ("min_scale", self.min_scale),
            ("max_scale", self.max_scale),
            ("scroll_speed", self.scroll_speed),
            ("drag_friction", self.drag_friction),
            ("scale_friction", self.scale_friction),
            ("border_opacity", self.border_opacity),
        ] {
            if !value.is_finite() {
                return Err(ConfigError::InvalidZoom {
                    field,
                    reason: "must be finite",
                });
            }
        }
        if self.min_scale < 1.0 {
            return Err(ConfigError::InvalidZoom {
                field: "min_scale",
                reason: "must be at least 1.0",
            });
        }
        if !(self.min_scale <= self.initial_scale && self.initial_scale <= self.max_scale) {
            return Err(ConfigError::InvalidZoom {
                field: "initial_scale",
                reason: "must be between min_scale and max_scale",
            });
        }
        for (field, value) in [
            ("scroll_speed", self.scroll_speed),
            ("drag_friction", self.drag_friction),
            ("scale_friction", self.scale_friction),
        ] {
            if value <= 0.0 {
                return Err(ConfigError::InvalidZoom {
                    field,
                    reason: "must be positive",
                });
            }
        }
        // A typo in the colour would otherwise draw a white frame with no warning.
        if parse_rgb(&self.border_color).is_none() {
            return Err(ConfigError::InvalidZoom {
                field: "border_color",
                reason: "must be a #RRGGBB color",
            });
        }
        Ok(())
    }
}

pub fn load_from_str(text: &str) -> Result<Config, ConfigError> {
    let config: Config = toml::from_str(text).map_err(|source| ConfigError::Parse { source })?;
    config.zoom.validate()?;
    config.annotation.validate()?;
    config.shortcuts.validate()?;
    Ok(config)
}

pub fn load_from_path(path: impl AsRef<Path>) -> Result<Config, ConfigError> {
    let path = path.as_ref();
    let text = fs::read_to_string(path).map_err(|source| ConfigError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    load_from_str(&text)
}

pub fn load_or_default_from_path(path: impl AsRef<Path>) -> Result<Config, ConfigError> {
    let path = path.as_ref();
    match fs::read_to_string(path) {
        Ok(text) => load_from_str(&text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Config::default()),
        Err(source) => Err(ConfigError::Io {
            path: path.to_path_buf(),
            source,
        }),
    }
}

pub fn default_config_path() -> Result<PathBuf, ConfigError> {
    let base_dirs = BaseDirs::new().ok_or(ConfigError::NoConfigDirectory)?;
    Ok(base_dirs.config_dir().join("rpresent").join("config.toml"))
}

pub fn default_config_toml() -> String {
    toml::to_string_pretty(&Config::default()).expect("default config is serializable")
}

pub fn write_default_config(path: impl AsRef<Path>) -> Result<PathBuf, ConfigError> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| ConfigError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }

    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|source| ConfigError::Io {
            path: path.to_path_buf(),
            source,
        })?;

    file.write_all(default_config_toml().as_bytes())
        .map_err(|source| ConfigError::Io {
            path: path.to_path_buf(),
            source,
        })?;

    Ok(path.to_path_buf())
}

fn default_socket_name() -> String {
    "rpresent.sock".to_owned()
}

fn default_spotlight_enabled() -> bool {
    false
}

fn default_show_spot_shade() -> bool {
    true
}

fn default_show_center_dot() -> bool {
    true
}

fn default_dot_size_px() -> u32 {
    8
}

fn default_dot_color() -> String {
    "#ffffff".to_owned()
}

fn default_dot_opacity() -> f32 {
    0.8
}

fn default_shade_color() -> String {
    "#000000".to_owned()
}

fn default_shade_opacity() -> f32 {
    0.8
}

fn default_show_border() -> bool {
    true
}

fn default_border_color() -> String {
    "#111111".to_owned()
}

fn default_border_size_pct() -> u32 {
    2
}

fn default_border_opacity() -> f32 {
    1.0
}

fn default_corner_radius_pct() -> u32 {
    20
}

fn default_star_points() -> u32 {
    5
}

fn default_star_inner_radius_pct() -> u32 {
    50
}

fn default_ngon_sides() -> u32 {
    3
}

fn default_radius_px() -> u32 {
    120
}

fn default_softness_px() -> u32 {
    20
}

fn default_wheel_speed() -> f32 {
    24.0
}

fn default_annotation_enabled() -> bool {
    false
}

fn default_annotation_tool() -> AnnotationTool {
    AnnotationTool::Arrow
}

fn default_zoom_enabled() -> bool {
    false
}

fn default_initial_scale() -> f32 {
    2.0
}

fn default_min_scale() -> f32 {
    1.0
}

fn default_max_scale() -> f32 {
    6.0
}

fn default_scroll_speed() -> f32 {
    0.25
}

fn default_drag_friction() -> f32 {
    6.0
}

fn default_scale_friction() -> f32 {
    5.0
}

fn default_show_zoom_border() -> bool {
    true
}

fn default_zoom_border_color() -> String {
    "#00b3ff".to_owned()
}

fn default_zoom_border_size_px() -> u32 {
    4
}

fn default_zoom_border_opacity() -> f32 {
    1.0
}

fn default_stroke_width_px() -> u32 {
    6
}

fn default_annotation_colors() -> Vec<String> {
    [
        "#FF0000", "#FFFF00", "#00FF00", "#00FFFF", "#FFFFFF", "#000000",
    ]
    .map(str::to_owned)
    .to_vec()
}

fn default_annotation_color() -> String {
    "#FF0000".to_owned()
}

fn default_stroke_widths_px() -> Vec<u32> {
    vec![2, 4, 6, 10]
}

fn default_text_sizes_px() -> Vec<u32> {
    vec![16, 24, 32, 48]
}

fn default_text_size_px() -> u32 {
    24
}

fn default_history_depth() -> usize {
    64
}

fn default_clear_on_exit() -> bool {
    false
}

pub fn parse_rgb(text: &str) -> Option<[u8; 3]> {
    let digits = text.strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let channel = |start: usize| u8::from_str_radix(&digits[start..start + 2], 16).ok();
    Some([channel(0)?, channel(2)?, channel(4)?])
}
