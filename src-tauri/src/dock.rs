use crate::config;

use crate::db::AppState;

use serde::Serialize;

use tauri::{PhysicalPosition, WebviewWindow};

pub const DOCK_ICON_ALONG: f64 = 56.0;

pub const DOCK_ICON_CROSS: f64 = 14.0;

pub const SNAP_THRESHOLD: f64 = 56.0;

const POSITION_TOLERANCE: f64 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]

pub enum SnapEdge {
    None,

    Top,

    Left,

    Right,
}

impl SnapEdge {
    pub fn from_db(value: &str) -> Self {
        match value {
            "top" => SnapEdge::Top,

            "left" => SnapEdge::Left,

            "right" => SnapEdge::Right,

            _ => SnapEdge::None,
        }
    }

    pub fn as_db(self) -> &'static str {
        match self {
            SnapEdge::None => "none",

            SnapEdge::Top => "top",

            SnapEdge::Left => "left",

            SnapEdge::Right => "right",
        }
    }
}

#[derive(Clone, Copy)]

struct WorkArea {
    x: f64,

    y: f64,

    width: f64,

    height: f64,
}

impl WorkArea {
    fn right(&self) -> f64 {
        self.x + self.width
    }

    fn bottom(&self) -> f64 {
        self.y + self.height
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]

pub struct DockViewState {
    pub mode: String,

    pub edge: Option<SnapEdge>,
}

fn scale_factor(window: &WebviewWindow) -> Result<f64, String> {
    window.scale_factor().map_err(|e| e.to_string())
}

fn dock_icon_logical(edge: SnapEdge) -> (f64, f64) {
    match edge {
        SnapEdge::Top => (DOCK_ICON_ALONG, DOCK_ICON_CROSS),

        SnapEdge::Left | SnapEdge::Right => (DOCK_ICON_CROSS, DOCK_ICON_ALONG),

        SnapEdge::None => (DOCK_ICON_ALONG, DOCK_ICON_CROSS),
    }
}

fn dock_icon_physical(window: &WebviewWindow, edge: SnapEdge) -> Result<(f64, f64), String> {
    let scale = scale_factor(window)?;

    let (w, h) = dock_icon_logical(edge);

    Ok((w * scale, h * scale))
}

fn dock_icon_along_physical(window: &WebviewWindow) -> Result<f64, String> {
    Ok(DOCK_ICON_ALONG * scale_factor(window)?)
}

fn work_area(window: &WebviewWindow) -> Result<WorkArea, String> {
    let monitor = window
        .current_monitor()
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "无法获取显示器".to_string())?;

    let area = monitor.work_area();

    Ok(WorkArea {
        x: area.position.x as f64,

        y: area.position.y as f64,

        width: area.size.width as f64,

        height: area.size.height as f64,
    })
}

fn window_outer(window: &WebviewWindow) -> Result<(f64, f64, f64, f64), String> {
    let pos = window.outer_position().map_err(|e| e.to_string())?;

    let size = window.outer_size().map_err(|e| e.to_string())?;

    Ok((
        pos.x as f64,
        pos.y as f64,
        size.width as f64,
        size.height as f64,
    ))
}

fn clamp_anchor(edge: SnapEdge, anchor: f64, area: &WorkArea, panel_size: f64) -> f64 {
    let half = panel_size / 2.0;

    match edge {
        SnapEdge::Top => anchor.clamp(half, area.width - half),

        SnapEdge::Left | SnapEdge::Right => anchor.clamp(half, area.height - half),

        SnapEdge::None => anchor,
    }
}

fn collapsed_position(
    edge: SnapEdge,

    anchor: f64,

    area: &WorkArea,

    icon_w: f64,

    icon_h: f64,
) -> (f64, f64) {
    let along = if edge == SnapEdge::Top {
        icon_w
    } else {
        icon_h
    };

    let anchor = clamp_anchor(edge, anchor, area, along);

    match edge {
        SnapEdge::Left => (area.x, area.y + anchor - icon_h / 2.0),

        SnapEdge::Right => (area.right() - icon_w, area.y + anchor - icon_h / 2.0),

        SnapEdge::Top => (area.x + anchor - icon_w / 2.0, area.y),

        SnapEdge::None => (area.x, area.y),
    }
}

fn expanded_position(
    edge: SnapEdge,

    anchor: f64,

    area: &WorkArea,

    width: f64,

    height: f64,
) -> (f64, f64) {
    let along_size = if edge == SnapEdge::Top { width } else { height };

    let anchor = clamp_anchor(edge, anchor, area, along_size);

    match edge {
        SnapEdge::Left => {
            let y = (area.y + anchor - height / 2.0).clamp(area.y, area.bottom() - height);

            (area.x, y)
        }

        SnapEdge::Right => {
            let y = (area.y + anchor - height / 2.0).clamp(area.y, area.bottom() - height);

            (area.right() - width, y)
        }

        SnapEdge::Top => {
            let x = (area.x + anchor - width / 2.0).clamp(area.x, area.right() - width);

            (x, area.y)
        }

        SnapEdge::None => (area.x, area.y),
    }
}

fn set_window_rect(window: &WebviewWindow, x: f64, y: f64, w: f64, h: f64) -> Result<(), String> {
    window
        .set_size(tauri::LogicalSize::new(w, h))
        .map_err(|e| e.to_string())?;

    window
        .set_position(PhysicalPosition::new(x.round() as i32, y.round() as i32))
        .map_err(|e| e.to_string())?;

    Ok(())
}

fn apply_collapsed(
    window: &WebviewWindow,

    edge: SnapEdge,

    anchor: f64,

    area: &WorkArea,
) -> Result<(), String> {
    let (logical_w, logical_h) = dock_icon_logical(edge);

    let (icon_w, icon_h) = dock_icon_physical(window, edge)?;

    let (x, y) = collapsed_position(edge, anchor, area, icon_w, icon_h);

    set_window_rect(window, x, y, logical_w, logical_h)
}

fn apply_expanded(
    window: &WebviewWindow,

    edge: SnapEdge,

    anchor: f64,

    area: &WorkArea,

    cfg: &config::AppConfig,
) -> Result<(), String> {
    let scale = scale_factor(window)?;

    let physical_w = cfg.window_width * scale;

    let physical_h = cfg.window_height * scale;

    let (x, y) = expanded_position(edge, anchor, area, physical_w, physical_h);

    set_window_rect(window, x, y, cfg.window_width, cfg.window_height)
}

fn detect_snap_edge(x: f64, y: f64, w: f64, h: f64, area: &WorkArea) -> Option<(SnapEdge, f64)> {
    let dist_top = y - area.y;

    let dist_left = x - area.x;

    let dist_right = area.right() - (x + w);

    let mut best: Option<(SnapEdge, f64, f64)> = None;

    let mut consider = |edge: SnapEdge, dist: f64, anchor: f64| {
        if dist <= SNAP_THRESHOLD {
            if best.is_none() || dist < best.unwrap().2 {
                best = Some((edge, anchor, dist));
            }
        }
    };

    consider(SnapEdge::Top, dist_top, x + w / 2.0 - area.x);

    consider(SnapEdge::Left, dist_left, y + h / 2.0 - area.y);

    consider(SnapEdge::Right, dist_right, y + h / 2.0 - area.y);

    best.map(|(edge, anchor, _)| (edge, anchor))
}

fn is_near_snap_edge(edge: SnapEdge, x: f64, y: f64, w: f64, _h: f64, area: &WorkArea) -> bool {
    match edge {
        SnapEdge::Top => (y - area.y).abs() <= SNAP_THRESHOLD,

        SnapEdge::Left => (x - area.x).abs() <= SNAP_THRESHOLD,

        SnapEdge::Right => (area.right() - (x + w)).abs() <= SNAP_THRESHOLD,

        SnapEdge::None => false,
    }
}

fn is_at_collapsed_position(
    edge: SnapEdge,

    anchor: f64,

    area: &WorkArea,

    icon_w: f64,

    icon_h: f64,

    x: f64,

    y: f64,
) -> bool {
    let (expected_x, expected_y) = collapsed_position(edge, anchor, area, icon_w, icon_h);

    (x - expected_x).abs() <= POSITION_TOLERANCE && (y - expected_y).abs() <= POSITION_TOLERANCE
}

fn is_at_expanded_position(
    edge: SnapEdge,

    anchor: f64,

    area: &WorkArea,

    physical_w: f64,

    physical_h: f64,

    x: f64,

    y: f64,
) -> bool {
    let (expected_x, expected_y) = expanded_position(edge, anchor, area, physical_w, physical_h);

    (x - expected_x).abs() <= POSITION_TOLERANCE && (y - expected_y).abs() <= POSITION_TOLERANCE
}

pub fn view_state(edge: SnapEdge, expanded: bool) -> DockViewState {
    let mode = match edge {
        SnapEdge::None => "normal".to_string(),

        _ if expanded => "expanded".to_string(),

        _ => "docked".to_string(),
    };

    DockViewState {
        mode,

        edge: if edge == SnapEdge::None {
            None
        } else {
            Some(edge)
        },
    }
}

pub fn restore_on_startup(
    window: &WebviewWindow,
    state: &AppState,
) -> Result<DockViewState, String> {
    let (_, _, _, edge_str, anchor, expanded) =
        crate::db::get_window_state(state).map_err(|e| e.to_string())?;

    let edge = SnapEdge::from_db(&edge_str);

    if edge == SnapEdge::None {
        return Ok(view_state(SnapEdge::None, false));
    }

    let cfg = crate::db::get_settings(state).map_err(|e| e.to_string())?;

    let area = work_area(window)?;

    if expanded {
        apply_expanded(window, edge, anchor, &area, &cfg)?;
    } else {
        apply_collapsed(window, edge, anchor, &area)?;
    }

    Ok(view_state(edge, expanded))
}

pub fn finish_window_drag(
    window: &WebviewWindow,
    state: &AppState,
) -> Result<DockViewState, String> {
    let cfg = crate::db::get_settings(state).map_err(|e| e.to_string())?;

    let area = work_area(window)?;

    let (_, _, visible, edge_str, anchor, expanded) =
        crate::db::get_window_state(state).map_err(|e| e.to_string())?;

    let current_edge = SnapEdge::from_db(&edge_str);

    let (wx, wy, ww, wh) = window_outer(window)?;

    let (collapsed_w, collapsed_h) = dock_icon_physical(window, current_edge)?;

    let along_collapsed = dock_icon_along_physical(window)?;

    let scale = scale_factor(window)?;

    let physical_w = cfg.window_width * scale;

    let physical_h = cfg.window_height * scale;

    if current_edge != SnapEdge::None {
        if is_near_snap_edge(current_edge, wx, wy, ww, wh, &area) {
            if expanded {
                if is_at_expanded_position(
                    current_edge,
                    anchor,
                    &area,
                    physical_w,
                    physical_h,
                    wx,
                    wy,
                ) {
                    return Ok(view_state(current_edge, true));
                }
            } else if is_at_collapsed_position(
                current_edge,
                anchor,
                &area,
                collapsed_w,
                collapsed_h,
                wx,
                wy,
            ) {
                return Ok(view_state(current_edge, false));
            }

            let new_anchor = match current_edge {
                SnapEdge::Left | SnapEdge::Right => wy + wh / 2.0 - area.y,

                SnapEdge::Top => wx + ww / 2.0 - area.x,

                SnapEdge::None => anchor,
            };

            let clamp_size = if expanded {
                if current_edge == SnapEdge::Top {
                    physical_w
                } else {
                    physical_h
                }
            } else {
                along_collapsed
            };

            let new_anchor = clamp_anchor(current_edge, new_anchor, &area, clamp_size);

            crate::db::save_dock_state(state, current_edge, new_anchor, expanded)
                .map_err(|e| e.to_string())?;

            if expanded {
                apply_expanded(window, current_edge, new_anchor, &area, &cfg)?;
            } else {
                apply_collapsed(window, current_edge, new_anchor, &area)?;
            }

            return Ok(view_state(current_edge, expanded));
        }

        crate::db::save_dock_state(state, SnapEdge::None, 0.0, false).map_err(|e| e.to_string())?;

        crate::db::save_window_state(state, wx, wy, visible).map_err(|e| e.to_string())?;

        set_window_rect(window, wx, wy, cfg.window_width, cfg.window_height)?;

        return Ok(view_state(SnapEdge::None, false));
    }

    if let Some((edge, anchor)) = detect_snap_edge(wx, wy, ww, wh, &area) {
        let anchor = clamp_anchor(edge, anchor, &area, along_collapsed);

        crate::db::save_dock_state(state, edge, anchor, false).map_err(|e| e.to_string())?;

        apply_collapsed(window, edge, anchor, &area)?;

        return Ok(view_state(edge, false));
    }

    crate::db::save_window_state(state, wx, wy, visible).map_err(|e| e.to_string())?;

    Ok(view_state(SnapEdge::None, false))
}

pub fn set_expanded(
    window: &WebviewWindow,

    state: &AppState,

    expanded: bool,
) -> Result<DockViewState, String> {
    let (_, _, _, edge_str, anchor, _) =
        crate::db::get_window_state(state).map_err(|e| e.to_string())?;

    let edge = SnapEdge::from_db(&edge_str);

    if edge == SnapEdge::None {
        return Ok(view_state(SnapEdge::None, false));
    }

    let cfg = crate::db::get_settings(state).map_err(|e| e.to_string())?;

    let area = work_area(window)?;

    crate::db::save_dock_state(state, edge, anchor, expanded).map_err(|e| e.to_string())?;

    if expanded {
        apply_expanded(window, edge, anchor, &area, &cfg)?;
    } else {
        apply_collapsed(window, edge, anchor, &area)?;
    }

    Ok(view_state(edge, expanded))
}

pub fn apply_config_to_docked_window(
    window: &WebviewWindow,

    state: &AppState,

    cfg: &config::AppConfig,
) {
    let Ok((_, _, _, edge_str, anchor, expanded)) = crate::db::get_window_state(state) else {
        let _ = window.set_size(tauri::LogicalSize::new(cfg.window_width, cfg.window_height));

        return;
    };

    let edge = SnapEdge::from_db(&edge_str);

    if edge == SnapEdge::None {
        let _ = window.set_size(tauri::LogicalSize::new(cfg.window_width, cfg.window_height));

        return;
    }

    let Ok(area) = work_area(window) else {
        return;
    };

    if expanded {
        let _ = apply_expanded(window, edge, anchor, &area, cfg);
    }
}
