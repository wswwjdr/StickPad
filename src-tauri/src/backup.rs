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
    pub id: i64,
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

/// 从当前数据库组装备份结构（notes 含 id，settings 完整写入）。
pub fn build_backup(state: &AppState) -> Result<BackupFile, String> {
    let rows = db::list_notes_for_backup(state).map_err(|e| e.to_string())?;
    let settings = db::get_settings(state).map_err(|e| e.to_string())?;
    let notes = rows
        .into_iter()
        .map(|row| BackupNote {
            id: row.id,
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

/// 将备份写入指定 JSON 路径。
pub fn write_backup_file(path: &Path, backup: &BackupFile) -> Result<(), String> {
    let file = File::create(path).map_err(|e| e.to_string())?;
    let writer = BufWriter::new(file);
    serde_json::to_writer_pretty(writer, backup).map_err(|e| e.to_string())
}

/// 读取并反序列化备份文件；格式无效时 fail-fast。
pub fn read_backup_file(path: &Path) -> Result<BackupFile, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let reader = BufReader::new(file);
    serde_json::from_reader(reader).map_err(|_| "备份文件格式无效".to_string())
}

/// 按 (id, created_at) 合并便贴并覆盖 settings。
///
/// - 本地无此 id：按备份 id 插入
/// - 本地同 id 且同 created_at：用备份字段覆盖
/// - 本地同 id 但 created_at 不同：保留本地，备份条分配新 id 插入（不做内容去重）
/// - 本地有、备份无的条目：保留
/// - 合并后同步 AUTOINCREMENT 序列，避免后续自增 id 冲突
fn merge_notes_and_replace_settings(
    state: &AppState,
    notes: &[BackupNote],
    cfg: &AppConfig,
) -> Result<(), String> {
    {
        let conn = state.db.lock().unwrap();
        let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;

        let mut max_id: i64 = tx
            .query_row("SELECT COALESCE(MAX(id), 0) FROM notes", [], |row| row.get(0))
            .map_err(|e| e.to_string())?;

        for note in notes {
            let local_created_at: Option<i64> = tx
                .query_row(
                    "SELECT created_at FROM notes WHERE id = ?1",
                    params![note.id],
                    |row| row.get(0),
                )
                .ok();

            let insert_id = match local_created_at {
                None => {
                    if note.id > max_id {
                        max_id = note.id;
                    }
                    note.id
                }
                Some(created_at) if created_at == note.created_at => {
                    tx.execute(
                        "
                        UPDATE notes SET
                            content = ?1,
                            sort_order = ?2,
                            is_sensitive = ?3,
                            remark = ?4
                        WHERE id = ?5
                        ",
                        params![
                            note.content,
                            note.sort_order,
                            note.is_sensitive as i32,
                            note.remark,
                            note.id,
                        ],
                    )
                    .map_err(|e| e.to_string())?;
                    continue;
                }
                Some(_) => {
                    max_id += 1;
                    max_id
                }
            };

            tx.execute(
                "
                INSERT INTO notes (id, content, created_at, sort_order, is_sensitive, remark)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                ",
                params![
                    insert_id,
                    note.content,
                    note.created_at,
                    note.sort_order,
                    note.is_sensitive as i32,
                    note.remark,
                ],
            )
            .map_err(|e| e.to_string())?;
        }

        tx.execute("DELETE FROM sqlite_sequence WHERE name = 'notes'", [])
            .map_err(|e| e.to_string())?;
        if max_id > 0 {
            tx.execute(
                "INSERT INTO sqlite_sequence (name, seq) VALUES ('notes', ?1)",
                params![max_id],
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

/// 应用备份：合并 notes、覆盖 settings，返回 clamp 后的配置。
pub fn apply_backup(state: &AppState, backup: BackupFile) -> Result<AppConfig, String> {
    let cfg = clamp_settings(backup.settings);
    merge_notes_and_replace_settings(state, &backup.notes, &cfg)?;
    Ok(cfg)
}

/// 导入备份并同步主窗口吸附尺寸/透明度。
pub fn import_backup(app: &AppHandle, state: &AppState, backup: BackupFile) -> Result<(), String> {
    let cfg = apply_backup(state, backup)?;

    if let Some(window) = app.get_webview_window("main") {
        crate::dock::apply_config_to_docked_window(&window, state, &cfg);
    }

    Ok(())
}

/// 导出当前数据到指定路径。
pub fn export_to_path(state: &AppState, path: &str) -> Result<(), String> {
    let backup = build_backup(state)?;
    write_backup_file(Path::new(path), &backup)
}

/// 从指定路径读取备份并导入。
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
    fn export_import_roundtrip_merges_notes_and_replaces_settings() {
        let (db_path, json_path) = temp_paths();
        let state = AppState::new(db_path.clone()).unwrap();

        let alpha = db::add_note(&state, "alpha", "", 20).unwrap();
        let beta = db::add_note(&state, "beta", "", 20).unwrap();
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

        let exported = read_backup_file(&json_path).unwrap();
        assert_eq!(exported.notes.len(), 2);
        assert!(exported.notes.iter().any(|n| n.id == alpha.id));
        assert!(exported.notes.iter().any(|n| n.id == beta.id));

        db::add_note(&state, "gamma", "", 20).unwrap();
        // 同 id 同 created_at 才覆盖：只改内容/备注，不动 created_at
        {
            let conn = state.db.lock().unwrap();
            conn.execute(
                "UPDATE notes SET content = ?1, remark = ?2 WHERE id = ?3",
                rusqlite::params!["beta-local", "local-remark", beta.id],
            )
            .unwrap();
        }
        db::save_settings(&state, &AppConfig::default()).unwrap();

        let backup = read_backup_file(&json_path).unwrap();
        apply_backup(&state, backup).unwrap();

        let notes = db::list_notes(&state).unwrap();
        assert_eq!(notes.len(), 3);

        let beta_after = notes.iter().find(|n| n.id == beta.id).unwrap();
        assert_eq!(beta_after.content, "beta");
        assert_eq!(beta_after.remark, "");

        let alpha_after = notes.iter().find(|n| n.id == alpha.id).unwrap();
        assert_eq!(alpha_after.content, "alpha");

        assert!(notes.iter().any(|n| n.content == "gamma"));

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
    fn import_same_id_different_created_at_keeps_local_and_inserts_new() {
        let (db_path, _json_path) = temp_paths();
        let state = AppState::new(db_path.clone()).unwrap();

        let local = db::add_note(&state, "local-version", "local-remark", 20).unwrap();
        let backup = BackupFile {
            exported_at: 1,
            notes: vec![BackupNote {
                id: local.id,
                content: "backup-version".into(),
                created_at: local.created_at + 999,
                sort_order: 1,
                is_sensitive: true,
                remark: "backup-remark".into(),
            }],
            settings: AppConfig::default(),
        };
        apply_backup(&state, backup).unwrap();

        let notes = db::list_notes(&state).unwrap();
        assert_eq!(notes.len(), 2);

        let local_after = notes.iter().find(|n| n.id == local.id).unwrap();
        assert_eq!(local_after.content, "local-version");
        assert_eq!(local_after.remark, "local-remark");
        assert_eq!(local_after.created_at, local.created_at);

        let imported = notes.iter().find(|n| n.id != local.id).unwrap();
        assert_eq!(imported.content, "backup-version");
        assert_eq!(imported.remark, "backup-remark");
        assert_eq!(imported.created_at, local.created_at + 999);
        assert!(imported.is_sensitive);
        assert!(imported.id > local.id);

        let added = db::add_note(&state, "after-import", "", 20).unwrap();
        assert!(added.id > imported.id);

        let _ = fs::remove_file(db_path);
    }

    #[test]
    fn import_inserts_new_id_and_keeps_autoincrement_safe() {
        let (db_path, json_path) = temp_paths();
        let state = AppState::new(db_path.clone()).unwrap();

        let local = db::add_note(&state, "local-only", "", 20).unwrap();
        export_to_path(&state, json_path.to_str().unwrap()).unwrap();

        let mut backup = read_backup_file(&json_path).unwrap();
        backup.notes.push(BackupNote {
            id: local.id + 100,
            content: "from-backup".into(),
            created_at: 1,
            sort_order: 99,
            is_sensitive: false,
            remark: "r".into(),
        });
        apply_backup(&state, backup).unwrap();

        let notes = db::list_notes(&state).unwrap();
        assert_eq!(notes.len(), 2);
        assert!(notes.iter().any(|n| n.id == local.id && n.content == "local-only"));
        assert!(notes
            .iter()
            .any(|n| n.id == local.id + 100 && n.content == "from-backup"));

        let added = db::add_note(&state, "after-import", "", 20).unwrap();
        assert!(added.id > local.id + 100);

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
