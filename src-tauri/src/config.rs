pub const DEFAULT_MAX_ITEMS: usize = 20;
pub const MIN_MAX_ITEMS: usize = 5;
pub const MAX_MAX_ITEMS: usize = 100;

pub const DEFAULT_WINDOW_WIDTH: f64 = 360.0;
pub const DEFAULT_WINDOW_HEIGHT: f64 = 480.0;
pub const DEFAULT_WINDOW_OPACITY: f64 = 0.92;
pub const DEFAULT_DOCK_OPACITY: f64 = 0.55;

pub const MIN_WINDOW_WIDTH: f64 = 280.0;
pub const MAX_WINDOW_WIDTH: f64 = 600.0;
pub const MIN_WINDOW_HEIGHT: f64 = 360.0;
pub const MAX_WINDOW_HEIGHT: f64 = 800.0;
pub const MIN_WINDOW_OPACITY: f64 = 0.0;
pub const MAX_WINDOW_OPACITY: f64 = 1.0;

use std::path::PathBuf;

#[derive(Clone, serde::Serialize, serde::Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    Paper,
    Raycast,
}

impl Default for Theme {
    fn default() -> Self {
        Self::Paper
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct AppConfig {
    pub max_items: usize,
    pub window_width: f64,
    pub window_height: f64,
    pub window_opacity: f64,
    pub dock_opacity: f64,
    #[serde(default)]
    pub theme: Theme,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            max_items: DEFAULT_MAX_ITEMS,
            window_width: DEFAULT_WINDOW_WIDTH,
            window_height: DEFAULT_WINDOW_HEIGHT,
            window_opacity: DEFAULT_WINDOW_OPACITY,
            dock_opacity: DEFAULT_DOCK_OPACITY,
            theme: Theme::default(),
        }
    }
}

pub fn clamp_window_width(value: f64) -> f64 {
    value.clamp(MIN_WINDOW_WIDTH, MAX_WINDOW_WIDTH)
}

pub fn clamp_window_height(value: f64) -> f64 {
    value.clamp(MIN_WINDOW_HEIGHT, MAX_WINDOW_HEIGHT)
}

pub fn clamp_window_opacity(value: f64) -> f64 {
    value.clamp(MIN_WINDOW_OPACITY, MAX_WINDOW_OPACITY)
}

pub fn clamp_max_items(value: usize) -> usize {
    value.clamp(MIN_MAX_ITEMS, MAX_MAX_ITEMS)
}

pub fn data_dir() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = exe
        .parent()
        .ok_or_else(|| "无法定位 exe 目录".to_string())?
        .join("data");
    Ok(dir)
}
