use crate::config::{self, AppConfig};
use crate::db::{self, AppState};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::Path;
use tauri::{AppHandle, Manager};

#[derive(Clone, Serialize, Deserialize)]
pub struct BackupNote {
    pub content: String,
    pub created_at: i64,
    pub sort_order: i64,
    #[serde(default)]
    pub is_sensitive: bool,
    #[serde(default)]
    pub remark: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct BackupFile {
    pub exported_at: i64,
    pub notes: Vec<BackupNote>,
    pub settings: AppConfig,
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64
}

fn clamp_settings(cfg: AppConfig) -> AppConfig {
    AppConfig {
        max_items: config::clamp_max_items(cfg.max_items),
        window_width: config::clamp_window_width(cfg.window_width),
        window_height: config::clamp_window_height(cfg.window_height),
        window_opacity: config::clamp_window_opacity(cfg.window_opacity),
        dock_opacity: config::clamp_window_opacity(cfg.dock_opacity),
        theme: cfg.theme,
    }
}

pub fn build_backup(state: &AppState) -> Result<BackupFile, String> {
    let rows = db::list_notes_for_backup(state).map_err(|e| e.to_string())?;
    let settings = db::get_settings(state).map_err(|e| e.to_string())?;
    let notes = rows
        .into_iter()
        .map(|row| BackupNote {
            content: row.content,
            created_at: row.created_at,
            sort_order: row.sort_order,
            is_sensitive: row.is_sensitive,
            remark: row.remark,
        })
        .collect();

    Ok(BackupFile {
        exported_at: now_ms(),
        notes,
        settings,
    })
}

pub fn write_backup_file(path: &Path, backup: &BackupFile) -> Result<(), String> {
    let file = File::create(path).map_err(|e| e.to_string())?;
    let writer = BufWriter::new(file);
    serde_json::to_writer_pretty(writer, backup).map_err(|e| e.to_string())
}

pub fn read_backup_file(path: &Path) -> Result<BackupFile, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let reader = BufReader::new(file);
    serde_json::from_reader(reader).map_err(|_| "备份文件格式无效".to_string())
}

fn replace_notes_and_settings(
    state: &AppState,
    notes: &[BackupNote],
    cfg: &AppConfig,
) -> Result<(), String> {
    {
        let conn = state.db.lock().unwrap();
        let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;

        tx.execute("DELETE FROM notes", [])
            .map_err(|e| e.to_string())?;

        for note in notes {
            tx.execute(
                "INSERT INTO notes (content, created_at, sort_order, is_sensitive, remark) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    note.content,
                    note.created_at,
                    note.sort_order,
                    note.is_sensitive as i32,
                    note.remark,
                ],
            )
            .map_err(|e| e.to_string())?;
        }

        tx.execute(
            "UPDATE settings SET window_width = ?1, window_height = ?2, window_opacity = ?3, dock_opacity = ?4, max_items = ?5, theme = ?6 WHERE id = 1",
            params![
                cfg.window_width,
                cfg.window_height,
                cfg.window_opacity,
                cfg.dock_opacity,
                cfg.max_items as i64,
                match &cfg.theme {
                    config::Theme::Paper => "paper",
                    config::Theme::Raycast => "raycast",
                },
            ],
        )
        .map_err(|e| e.to_string())?;

        tx.commit().map_err(|e| e.to_string())?;
    }

    db::trim_notes_to_limit(state, cfg.max_items).map_err(|e| e.to_string())
}

pub fn apply_backup(state: &AppState, backup: BackupFile) -> Result<AppConfig, String> {
    let cfg = clamp_settings(backup.settings);
    replace_notes_and_settings(state, &backup.notes, &cfg)?;
    Ok(cfg)
}

pub fn import_backup(app: &AppHandle, state: &AppState, backup: BackupFile) -> Result<(), String> {
    let cfg = apply_backup(state, backup)?;

    if let Some(window) = app.get_webview_window("main") {
        crate::dock::apply_config_to_docked_window(&window, state, &cfg);
    }

    Ok(())
}

pub fn export_to_path(state: &AppState, path: &str) -> Result<(), String> {
    let backup = build_backup(state)?;
    write_backup_file(Path::new(path), &backup)
}

pub fn import_from_path(app: &AppHandle, state: &AppState, path: &str) -> Result<(), String> {
    let backup = read_backup_file(Path::new(path))?;
    import_backup(app, state, backup)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::AppConfig;
    use crate::db::{self, AppState};
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_paths() -> (PathBuf, PathBuf) {
        let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        let db_path = std::env::temp_dir().join(format!("stickpad-backup-test-{id}.db"));
        let json_path =
            std::env::temp_dir().join(format!("stickpad-backup-test-{id}.stickpad.json"));
        let _ = fs::remove_file(&db_path);
        let _ = fs::remove_file(&json_path);
        (db_path, json_path)
    }

    #[test]
    fn export_import_roundtrip_replaces_notes_and_settings() {
        let (db_path, json_path) = temp_paths();
        let state = AppState::new(db_path.clone()).unwrap();

        db::add_note(&state, "alpha", "", 20).unwrap();
        db::add_note(&state, "beta", "", 20).unwrap();
        db::save_settings(
            &state,
            &AppConfig {
                max_items: 30,
                window_width: 400.0,
                window_height: 500.0,
                window_opacity: 0.8,
                dock_opacity: 0.6,
                theme: config::Theme::Raycast,
            },
        )
        .unwrap();

        export_to_path(&state, json_path.to_str().unwrap()).unwrap();

        db::add_note(&state, "gamma", "", 20).unwrap();
        db::save_settings(&state, &AppConfig::default()).unwrap();

        let backup = read_backup_file(&json_path).unwrap();
        apply_backup(&state, backup).unwrap();

        let notes = db::list_notes(&state).unwrap();
        assert_eq!(notes.len(), 2);
        assert_eq!(notes[0].content, "beta");
        assert_eq!(notes[1].content, "alpha");

        let settings = db::get_settings(&state).unwrap();
        assert_eq!(settings.max_items, 30);
        assert_eq!(settings.window_width, 400.0);
        assert!(matches!(settings.theme, config::Theme::Raycast));

        let window_state = db::get_window_state(&state).unwrap();
        assert_eq!(window_state.0, 100.0);

        let _ = fs::remove_file(db_path);
        let _ = fs::remove_file(json_path);
    }

    #[test]
    fn invalid_backup_json_fails_fast() {
        let json_path = std::env::temp_dir().join(format!(
            "stickpad-backup-invalid-{}.json",
            TEST_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::write(&json_path, "{ not json").unwrap();
        let result = read_backup_file(&json_path);
        assert!(matches!(result.as_ref(), Err(message) if message == "备份文件格式无效"));
        let _ = fs::remove_file(json_path);
    }
}
