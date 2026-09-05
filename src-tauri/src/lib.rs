mod backup;
mod config;
mod db;
mod dock;

use db::{AppState, Group, Note, NoteGroupScope};
use dock::DockViewState;
use serde::Deserialize;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Emitter, Manager, PhysicalPosition, WindowEvent,
};

const DOCK_SNAP_DEBOUNCE_MS: u64 = 200;

/// 在停止移动后再结算吸附。IME 组字期间的伪 Moved 不结算，避免拼音候选框把窗口吸成图标。
///
/// `app`: 当前应用句柄，用于取主窗口与共享状态。
///
/// 无返回值；找不到状态或窗口时直接返回。
fn schedule_dock_snap_check(app: &tauri::AppHandle) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let mut gen = state.move_generation.lock().unwrap();
    *gen += 1;
    let token = *gen;
    drop(gen);

    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(DOCK_SNAP_DEBOUNCE_MS));
        let Some(state) = app.try_state::<AppState>() else {
            return;
        };
        if *state.move_generation.lock().unwrap() != token {
            return;
        }
        if *state.ime_composing.lock().unwrap() {
            return;
        }
        let Some(window) = app.get_webview_window("main") else {
            return;
        };
        if let Ok(view) = dock::finish_window_drag(&window, &state) {
            let _ = window.emit("dock-state-changed", view);
        }
    });
}

/// 记录前端 IME 组字状态，供吸附防抖路径判断是否忽略伪移动。
///
/// `state`: 应用共享状态。
/// `composing`: 是否正在拼音 / 组字。
///
/// 无返回值。
#[tauri::command]
fn set_ime_composing(state: tauri::State<AppState>, composing: bool) {
    *state.ime_composing.lock().unwrap() = composing;
}

/// 重新声明置顶。候选框抢走激活后，Windows 可能清掉 TOPMOST，窗口会沉到其它应用下面。
///
/// `app`: 当前应用句柄。
///
/// 无返回值。在独立线程调用，避免在窗口事件回调里同步改窗口属性导致死锁。
fn restore_always_on_top(app: &tauri::AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let Some(window) = app.get_webview_window("main") else {
            return;
        };
        let _ = window.set_always_on_top(true);
    });
}

#[tauri::command]
fn list_notes(state: tauri::State<AppState>) -> Result<Vec<Note>, String> {
    db::list_notes(&state).map_err(|e| e.to_string())
}

#[tauri::command]
fn add_note(
    state: tauri::State<AppState>,
    content: String,
    remark: String,
    group_id: Option<i64>,
) -> Result<Note, String> {
    let content = content.trim();
    if content.is_empty() {
        return Err("内容不能为空".into());
    }
    let remark = remark.trim();
    let max_items = db::get_settings(&state)
        .map(|cfg| cfg.max_items)
        .unwrap_or(config::DEFAULT_MAX_ITEMS);
    db::add_note(&state, content, remark, max_items, group_id).map_err(|e| {
        if matches!(e, rusqlite::Error::QueryReturnedNoRows) {
            "分组不存在".into()
        } else {
            e.to_string()
        }
    })
}

#[tauri::command]
fn update_note(
    state: tauri::State<AppState>,
    id: i64,
    content: String,
    remark: String,
    is_sensitive: bool,
    group_id: Option<i64>,
) -> Result<Note, String> {
    let content = content.trim();
    if content.is_empty() {
        return Err("内容不能为空".into());
    }
    let remark = remark.trim();
    if db::note_with_content_exists(&state, content, Some(id)).map_err(|e| e.to_string())? {
        return Err("内容已存在".into());
    }
    db::update_note(&state, id, content, remark, is_sensitive, group_id).map_err(|e| {
        if matches!(e, rusqlite::Error::QueryReturnedNoRows) {
            "笔记或分组不存在".into()
        } else {
            e.to_string()
        }
    })
}

/// 将指定便贴原子地设置至同一分组；`None` 代表未分组。
#[tauri::command]
fn set_notes_group(
    state: tauri::State<AppState>,
    ids: Vec<i64>,
    group_id: Option<i64>,
) -> Result<Vec<Note>, String> {
    if ids.is_empty() {
        return Err("请先选择便贴".into());
    }
    db::set_notes_group(&state, &ids, group_id).map_err(|e| {
        if matches!(e, rusqlite::Error::QueryReturnedNoRows) {
            "笔记或分组不存在".into()
        } else {
            e.to_string()
        }
    })
}

#[tauri::command]
fn delete_note(state: tauri::State<AppState>, id: i64) -> Result<(), String> {
    db::delete_note(&state, id).map_err(|e| e.to_string())
}

#[tauri::command]
async fn copy_note(app: tauri::AppHandle, content: String) -> Result<(), String> {
    use tauri_plugin_clipboard_manager::ClipboardExt;
    app.clipboard()
        .write_text(content)
        .map_err(|e| e.to_string())
}

/// 前端传入的排序过滤：省略/`"all"` = 全部；`"ungrouped"` = 未分组；数字 = 分组 id。
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum GroupFilterArg {
    Name(String),
    GroupId(i64),
}

fn parse_group_scope(group_filter: Option<GroupFilterArg>) -> NoteGroupScope {
    match group_filter {
        None => NoteGroupScope::All,
        Some(GroupFilterArg::GroupId(id)) => NoteGroupScope::Group(id),
        Some(GroupFilterArg::Name(name)) if name == "ungrouped" => NoteGroupScope::Ungrouped,
        Some(GroupFilterArg::Name(_)) => NoteGroupScope::All,
    }
}

#[tauri::command]
fn move_note_up(
    state: tauri::State<AppState>,
    id: i64,
    group_filter: Option<GroupFilterArg>,
) -> Result<Vec<Note>, String> {
    db::move_note_up(&state, id, parse_group_scope(group_filter)).map_err(|e| e.to_string())
}

#[tauri::command]
fn move_note_down(
    state: tauri::State<AppState>,
    id: i64,
    group_filter: Option<GroupFilterArg>,
) -> Result<Vec<Note>, String> {
    db::move_note_down(&state, id, parse_group_scope(group_filter)).map_err(|e| e.to_string())
}

#[tauri::command]
fn move_note_to_position(
    state: tauri::State<AppState>,
    id: i64,
    position: i64,
    group_filter: Option<GroupFilterArg>,
) -> Result<Vec<Note>, String> {
    db::move_note_to_position(&state, id, position, parse_group_scope(group_filter))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn list_groups(state: tauri::State<AppState>) -> Result<Vec<Group>, String> {
    db::list_groups(&state).map_err(|e| e.to_string())
}

/// 将 rusqlite 错误映射为用户可读文案；唯一约束冲突单独提示。
fn map_group_write_error(e: rusqlite::Error, missing: &str) -> String {
    match &e {
        rusqlite::Error::QueryReturnedNoRows => missing.into(),
        rusqlite::Error::SqliteFailure(err, _)
            if err.code == rusqlite::ErrorCode::ConstraintViolation =>
        {
            "分组名称已存在".into()
        }
        _ => e.to_string(),
    }
}

/// 新建分组；名称 trim 后非空且唯一。
#[tauri::command]
fn add_group(state: tauri::State<AppState>, name: String) -> Result<Group, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("分组名称不能为空".into());
    }
    db::add_group(&state, name).map_err(|e| map_group_write_error(e, "分组不存在"))
}

/// 重命名分组；名称 trim 后非空且唯一。
#[tauri::command]
fn rename_group(
    state: tauri::State<AppState>,
    id: i64,
    name: String,
) -> Result<Group, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("分组名称不能为空".into());
    }
    db::rename_group(&state, id, name).map_err(|e| map_group_write_error(e, "分组不存在"))
}

/// 删除分组；所属笔记回退为无分组。
#[tauri::command]
fn delete_group(state: tauri::State<AppState>, id: i64) -> Result<(), String> {
    db::delete_group(&state, id).map_err(|e| {
        if matches!(e, rusqlite::Error::QueryReturnedNoRows) {
            "分组不存在".into()
        } else {
            e.to_string()
        }
    })
}

#[tauri::command]
fn get_config(state: tauri::State<AppState>) -> Result<config::AppConfig, String> {
    db::get_settings(&state).map_err(|e| e.to_string())
}

#[tauri::command]
fn save_settings(
    app: tauri::AppHandle,
    state: tauri::State<AppState>,
    window_width: f64,
    window_height: f64,
    window_opacity: f64,
    dock_opacity: f64,
    max_items: usize,
    theme: config::Theme,
) -> Result<config::AppConfig, String> {
    let cfg = config::AppConfig {
        max_items: config::clamp_max_items(max_items),
        window_width: config::clamp_window_width(window_width),
        window_height: config::clamp_window_height(window_height),
        window_opacity: config::clamp_window_opacity(window_opacity),
        dock_opacity: config::clamp_window_opacity(dock_opacity),
        theme,
    };

    db::save_settings(&state, &cfg).map_err(|e| e.to_string())?;
    db::trim_notes_to_limit(&state, cfg.max_items).map_err(|e| e.to_string())?;
    if let Some(window) = app.get_webview_window("main") {
        dock::apply_config_to_docked_window(&window, &state, &cfg);
    }

    Ok(cfg)
}

#[tauri::command]
fn reset_settings(
    app: tauri::AppHandle,
    state: tauri::State<AppState>,
) -> Result<config::AppConfig, String> {
    let cfg = config::AppConfig::default();
    db::save_settings(&state, &cfg).map_err(|e| e.to_string())?;
    db::trim_notes_to_limit(&state, cfg.max_items).map_err(|e| e.to_string())?;
    if let Some(window) = app.get_webview_window("main") {
        dock::apply_config_to_docked_window(&window, &state, &cfg);
    }
    Ok(cfg)
}

#[tauri::command]
fn get_dock_state(state: tauri::State<AppState>) -> Result<DockViewState, String> {
    let (_, _, _, edge_str, _, expanded) =
        db::get_window_state(&state).map_err(|e| e.to_string())?;
    let edge = dock::SnapEdge::from_db(&edge_str);
    Ok(dock::view_state(edge, expanded))
}

#[tauri::command]
fn finish_window_drag(
    app: tauri::AppHandle,
    state: tauri::State<AppState>,
) -> Result<DockViewState, String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "找不到主窗口".to_string())?;
    dock::finish_window_drag(&window, &state)
}

#[tauri::command]
fn dock_set_expanded(
    app: tauri::AppHandle,
    state: tauri::State<AppState>,
    expanded: bool,
) -> Result<DockViewState, String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "找不到主窗口".to_string())?;
    dock::set_expanded(&window, &state, expanded)
}

fn apply_window_size(window: &tauri::WebviewWindow, state: &AppState) {
    if let Ok(cfg) = db::get_settings(state) {
        dock::apply_config_to_docked_window(window, state, &cfg);
    }
}

fn hide_main_window(app: &tauri::AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };

    let _ = window.hide();
    if let Some(state) = app.try_state::<AppState>() {
        if let Ok(pos) = window.outer_position() {
            let _ = db::save_window_state(&state, pos.x as f64, pos.y as f64, false);
        }
    }
}

fn show_main_window(app: &tauri::AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };

    if window.is_minimized().unwrap_or(false) {
        let _ = window.unminimize();
    }
    let _ = window.show();
    let _ = window.set_focus();

    if let Some(state) = app.try_state::<AppState>() {
        if let Ok(pos) = window.outer_position() {
            let _ = db::save_window_state(&state, pos.x as f64, pos.y as f64, true);
        }
    }
}

fn is_window_shown(window: &tauri::WebviewWindow) -> bool {
    window.is_visible().unwrap_or(false) && !window.is_minimized().unwrap_or(false)
}

fn toggle_window(app: &tauri::AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };

    if is_window_shown(&window) {
        hide_main_window(app);
    } else {
        show_main_window(app);
    }
}

#[tauri::command]
fn hide_to_tray(app: tauri::AppHandle) {
    hide_main_window(&app);
}

#[tauri::command]
fn export_to_path(state: tauri::State<AppState>, path: String) -> Result<(), String> {
    backup::export_to_path(&state, &path)
}

#[tauri::command]
fn import_from_path(
    app: tauri::AppHandle,
    state: tauri::State<AppState>,
    path: String,
) -> Result<(), String> {
    backup::import_from_path(&app, &state, &path)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_dir = config::data_dir()?;
            std::fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;
            let db_path = data_dir.join("stickpad.db");
            let app_state = AppState::new(db_path).map_err(|e| e.to_string())?;

            if let Some(window) = app.get_webview_window("main") {
                apply_window_size(&window, &app_state);

                if let Ok((x, y, visible, edge_str, _, _)) = db::get_window_state(&app_state) {
                    let edge = dock::SnapEdge::from_db(&edge_str);
                    if edge == dock::SnapEdge::None {
                        let _ = window.set_position(PhysicalPosition::new(x as i32, y as i32));
                    } else {
                        let _ = dock::restore_on_startup(&window, &app_state);
                    }
                    if visible {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
            }

            app.manage(app_state);

            let show_item = MenuItem::with_id(app, "show", "显示 / 隐藏", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &quit_item])?;

            let icon = app
                .default_window_icon()
                .cloned()
                .ok_or_else(|| "缺少应用图标".to_string())?;

            TrayIconBuilder::new()
                .icon(icon)
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => toggle_window(app),
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        toggle_window(tray.app_handle());
                    }
                })
                .build(app)?;

            Ok(())
        })
        .on_window_event(|window, event| {
            let label = window.label().to_string();
            if label != "main" {
                return;
            }

            match event {
                WindowEvent::Moved(position) => {
                    if let Some(state) = window.app_handle().try_state::<AppState>() {
                        let visible = window.is_visible().unwrap_or(false);
                        let Ok((_, _, _, edge_str, _, _)) = db::get_window_state(&state) else {
                            return;
                        };
                        if dock::SnapEdge::from_db(&edge_str) == dock::SnapEdge::None {
                            let _ = db::save_window_state(
                                &state,
                                position.x as f64,
                                position.y as f64,
                                visible,
                            );
                        }
                        schedule_dock_snap_check(window.app_handle());
                    }
                }
                WindowEvent::Focused(focused) => {
                    if !*focused {
                        restore_always_on_top(window.app_handle());
                    }
                }
                WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    hide_main_window(window.app_handle());
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            list_notes,
            add_note,
            set_notes_group,
            delete_note,
            update_note,
            copy_note,
            move_note_up,
            move_note_down,
            move_note_to_position,
            list_groups,
            add_group,
            rename_group,
            delete_group,
            get_config,
            save_settings,
            reset_settings,
            hide_to_tray,
            get_dock_state,
            finish_window_drag,
            dock_set_expanded,
            set_ime_composing,
            export_to_path,
            import_from_path,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
