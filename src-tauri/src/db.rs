use rusqlite::{params, Connection};
use std::path::PathBuf;
use std::sync::Mutex;

pub struct AppState {
    pub db: Mutex<Connection>,
    pub move_generation: Mutex<u64>,
    pub ime_composing: Mutex<bool>,
}

impl AppState {
    /// 打开本地 SQLite 并初始化 notes / window_state / settings 表。
    ///
    /// `db_path`: 数据库文件路径。
    ///
    /// 返回可共享的应用状态；打开或建表失败时返回 rusqlite 错误。
    pub fn new(db_path: PathBuf) -> rusqlite::Result<Self> {
        let conn = Connection::open(db_path)?;
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS notes (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                content TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                sort_order INTEGER NOT NULL DEFAULT 0,
                is_sensitive INTEGER NOT NULL DEFAULT 0,
                remark TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS window_state (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                x REAL NOT NULL DEFAULT 100,
                y REAL NOT NULL DEFAULT 100,
                visible INTEGER NOT NULL DEFAULT 0,
                snap_edge TEXT NOT NULL DEFAULT 'none',
                dock_anchor REAL NOT NULL DEFAULT 100,
                dock_expanded INTEGER NOT NULL DEFAULT 0
            );
            INSERT OR IGNORE INTO window_state (id, x, y, visible, snap_edge, dock_anchor, dock_expanded)
                VALUES (1, 100, 100, 0, 'none', 100, 0);
            CREATE TABLE IF NOT EXISTS settings (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                window_width REAL NOT NULL DEFAULT 360,
                window_height REAL NOT NULL DEFAULT 480,
                window_opacity REAL NOT NULL DEFAULT 0.92,
                dock_opacity REAL NOT NULL DEFAULT 0.55,
                max_items INTEGER NOT NULL DEFAULT 20,
                theme TEXT NOT NULL DEFAULT 'paper'
            );
            INSERT OR IGNORE INTO settings (id, window_width, window_height, window_opacity, dock_opacity, max_items, theme)
                VALUES (1, 360, 480, 0.92, 0.55, 20, 'paper');
            ",
        )?;
        Ok(Self {
            db: Mutex::new(conn),
            move_generation: Mutex::new(0),
            ime_composing: Mutex::new(false),
        })
    }
}

#[derive(Clone, serde::Serialize)]
pub struct Note {
    pub id: i64,
    pub content: String,
    pub created_at: i64,
    pub is_sensitive: bool,
    pub remark: String,
}

fn note_from_row(
    id: i64,
    content: String,
    created_at: i64,
    is_sensitive: i32,
    remark: String,
) -> Note {
    Note {
        id,
        content,
        created_at,
        is_sensitive: is_sensitive != 0,
        remark,
    }
}

pub fn list_notes(state: &AppState) -> rusqlite::Result<Vec<Note>> {
    let conn = state.db.lock().unwrap();
    list_notes_from_conn(&conn)
}

fn list_notes_from_conn(conn: &Connection) -> rusqlite::Result<Vec<Note>> {
    let mut stmt = conn.prepare(
        "SELECT id, content, created_at, is_sensitive, remark FROM notes ORDER BY sort_order ASC, id ASC",
    )?;
    let notes = stmt
        .query_map([], |row| {
            Ok(note_from_row(
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(notes)
}

fn theme_from_db(value: String) -> rusqlite::Result<crate::config::Theme> {
    match value.as_str() {
        "paper" => Ok(crate::config::Theme::Paper),
        "raycast" => Ok(crate::config::Theme::Raycast),
        _ => Err(rusqlite::Error::InvalidColumnType(
            5,
            "theme".to_string(),
            rusqlite::types::Type::Text,
        )),
    }
}

fn theme_as_db(theme: &crate::config::Theme) -> &'static str {
    match theme {
        crate::config::Theme::Paper => "paper",
        crate::config::Theme::Raycast => "raycast",
    }
}

fn ordered_note_ids(conn: &Connection) -> rusqlite::Result<Vec<i64>> {
    let mut stmt = conn.prepare("SELECT id FROM notes ORDER BY sort_order ASC, id ASC")?;
    let ids = stmt
        .query_map([], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(ids)
}

fn save_note_order(conn: &Connection, ids: &[i64]) -> rusqlite::Result<()> {
    for (index, id) in ids.iter().enumerate() {
        conn.execute(
            "UPDATE notes SET sort_order = ?1 WHERE id = ?2",
            params![(index + 1) as i64, id],
        )?;
    }
    Ok(())
}

fn move_note_to_position_inner(
    conn: &Connection,
    id: i64,
    position: i64,
) -> rusqlite::Result<Vec<Note>> {
    let mut ids = ordered_note_ids(conn)?;
    let count = ids.len() as i64;
    if count == 0 {
        return Ok(vec![]);
    }

    let position = position.clamp(1, count) as usize;
    let current_index = ids
        .iter()
        .position(|&note_id| note_id == id)
        .ok_or(rusqlite::Error::QueryReturnedNoRows)?;

    if current_index + 1 == position {
        return list_notes_from_conn(conn);
    }

    ids.remove(current_index);
    ids.insert(position - 1, id);
    save_note_order(conn, &ids)?;
    list_notes_from_conn(conn)
}

pub fn move_note_up(state: &AppState, id: i64) -> rusqlite::Result<Vec<Note>> {
    let conn = state.db.lock().unwrap();
    let ids = ordered_note_ids(&conn)?;
    let current_index = ids
        .iter()
        .position(|&note_id| note_id == id)
        .ok_or(rusqlite::Error::QueryReturnedNoRows)?;
    if current_index == 0 {
        return list_notes_from_conn(&conn);
    }
    move_note_to_position_inner(&conn, id, current_index as i64)
}

pub fn move_note_down(state: &AppState, id: i64) -> rusqlite::Result<Vec<Note>> {
    let conn = state.db.lock().unwrap();
    let ids = ordered_note_ids(&conn)?;
    let current_index = ids
        .iter()
        .position(|&note_id| note_id == id)
        .ok_or(rusqlite::Error::QueryReturnedNoRows)?;
    if current_index + 1 >= ids.len() {
        return list_notes_from_conn(&conn);
    }
    move_note_to_position_inner(&conn, id, (current_index + 2) as i64)
}

pub fn move_note_to_position(
    state: &AppState,
    id: i64,
    position: i64,
) -> rusqlite::Result<Vec<Note>> {
    let conn = state.db.lock().unwrap();
    move_note_to_position_inner(&conn, id, position)
}

fn insert_note_at_top(conn: &Connection, id: i64) -> rusqlite::Result<()> {
    let mut ids = ordered_note_ids(conn)?;
    ids.retain(|&note_id| note_id != id);
    ids.insert(0, id);
    save_note_order(conn, &ids)
}

pub fn add_note(
    state: &AppState,
    content: &str,
    remark: &str,
    max_items: usize,
) -> rusqlite::Result<Note> {
    let conn = state.db.lock().unwrap();
    let now = now_ms();

    if let Ok((id, is_sensitive, existing_remark)) = conn.query_row(
        "SELECT id, is_sensitive, remark FROM notes WHERE content = ?1",
        params![content],
        |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i32>(1)?,
                row.get::<_, String>(2)?,
            ))
        },
    ) {
        // 同内容置顶：备注非空则覆盖，为空则保留原备注
        let next_remark = if remark.is_empty() {
            existing_remark
        } else {
            remark.to_string()
        };
        conn.execute(
            "UPDATE notes SET created_at = ?1, remark = ?2 WHERE id = ?3",
            params![now, &next_remark, id],
        )?;
        insert_note_at_top(&conn, id)?;
        trim_old_notes(&conn, max_items)?;
        return Ok(note_from_row(
            id,
            content.to_string(),
            now,
            is_sensitive,
            next_remark,
        ));
    }

    conn.execute(
        "INSERT INTO notes (content, created_at, sort_order, remark) VALUES (?1, ?2, 0, ?3)",
        params![content, now, remark],
    )?;

    let id = conn.last_insert_rowid();
    insert_note_at_top(&conn, id)?;
    trim_old_notes(&conn, max_items)?;

    Ok(note_from_row(
        id,
        content.to_string(),
        now,
        0,
        remark.to_string(),
    ))
}

pub fn note_with_content_exists(
    state: &AppState,
    content: &str,
    exclude_id: Option<i64>,
) -> rusqlite::Result<bool> {
    let conn = state.db.lock().unwrap();
    let exists = match exclude_id {
        Some(id) => conn.query_row(
            "SELECT 1 FROM notes WHERE content = ?1 AND id != ?2 LIMIT 1",
            params![content, id],
            |_| Ok(()),
        ),
        None => conn.query_row(
            "SELECT 1 FROM notes WHERE content = ?1 LIMIT 1",
            params![content],
            |_| Ok(()),
        ),
    };
    Ok(exists.is_ok())
}

pub fn update_note(
    state: &AppState,
    id: i64,
    content: &str,
    remark: &str,
    is_sensitive: bool,
) -> rusqlite::Result<Note> {
    let conn = state.db.lock().unwrap();
    let now = now_ms();
    let updated = conn.execute(
        "UPDATE notes SET content = ?1, created_at = ?2, is_sensitive = ?3, remark = ?4 WHERE id = ?5",
        params![content, now, is_sensitive as i32, remark, id],
    )?;
    if updated == 0 {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }

    Ok(note_from_row(
        id,
        content.to_string(),
        now,
        is_sensitive as i32,
        remark.to_string(),
    ))
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64
}

fn trim_old_notes(conn: &Connection, max_items: usize) -> rusqlite::Result<()> {
    conn.execute(
        "DELETE FROM notes WHERE id NOT IN (
            SELECT id FROM notes ORDER BY sort_order ASC, id ASC LIMIT ?1
        )",
        params![max_items as i64],
    )?;
    Ok(())
}

pub fn delete_note(state: &AppState, id: i64) -> rusqlite::Result<()> {
    let conn = state.db.lock().unwrap();
    conn.execute("DELETE FROM notes WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn save_window_state(state: &AppState, x: f64, y: f64, visible: bool) -> rusqlite::Result<()> {
    let conn = state.db.lock().unwrap();
    conn.execute(
        "UPDATE window_state SET x = ?1, y = ?2, visible = ?3 WHERE id = 1",
        params![x, y, visible as i32],
    )?;
    Ok(())
}

pub fn save_dock_state(
    state: &AppState,
    edge: crate::dock::SnapEdge,
    anchor: f64,
    expanded: bool,
) -> rusqlite::Result<()> {
    let conn = state.db.lock().unwrap();
    conn.execute(
        "UPDATE window_state SET snap_edge = ?1, dock_anchor = ?2, dock_expanded = ?3 WHERE id = 1",
        params![edge.as_db(), anchor, expanded as i32],
    )?;
    Ok(())
}

pub fn get_window_state(state: &AppState) -> rusqlite::Result<(f64, f64, bool, String, f64, bool)> {
    let conn = state.db.lock().unwrap();
    conn.query_row(
        "SELECT x, y, visible, snap_edge, dock_anchor, dock_expanded FROM window_state WHERE id = 1",
        [],
        |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get::<_, i32>(2)? != 0,
                row.get(3)?,
                row.get(4)?,
                row.get::<_, i32>(5)? != 0,
            ))
        },
    )
}

pub fn get_settings(state: &AppState) -> rusqlite::Result<crate::config::AppConfig> {
    let conn = state.db.lock().unwrap();
    conn.query_row(
        "SELECT window_width, window_height, window_opacity, dock_opacity, max_items, theme FROM settings WHERE id = 1",
        [],
        |row| {
            Ok(crate::config::AppConfig {
                window_width: row.get(0)?,
                window_height: row.get(1)?,
                window_opacity: row.get(2)?,
                dock_opacity: row.get(3)?,
                max_items: row.get(4)?,
                theme: theme_from_db(row.get(5)?)?,
            })
        },
    )
}

pub fn save_settings(state: &AppState, cfg: &crate::config::AppConfig) -> rusqlite::Result<()> {
    let conn = state.db.lock().unwrap();
    conn.execute(
        "UPDATE settings SET window_width = ?1, window_height = ?2, window_opacity = ?3, dock_opacity = ?4, max_items = ?5, theme = ?6 WHERE id = 1",
        params![
            cfg.window_width,
            cfg.window_height,
            cfg.window_opacity,
            cfg.dock_opacity,
            cfg.max_items as i64,
            theme_as_db(&cfg.theme),
        ],
    )?;
    Ok(())
}

pub fn trim_notes_to_limit(state: &AppState, max_items: usize) -> rusqlite::Result<()> {
    let conn = state.db.lock().unwrap();
    trim_old_notes(&conn, max_items)
}

#[derive(Clone)]
pub struct BackupNoteRow {
    pub id: i64,
    pub content: String,
    pub created_at: i64,
    pub sort_order: i64,
    pub is_sensitive: bool,
    pub remark: String,
}

/// 按当前排序读取全部便贴，供导出备份使用（含稳定主键 `id`）。
pub fn list_notes_for_backup(state: &AppState) -> rusqlite::Result<Vec<BackupNoteRow>> {
    let conn = state.db.lock().unwrap();
    let mut stmt = conn.prepare(
        "SELECT id, content, created_at, sort_order, is_sensitive, remark FROM notes ORDER BY sort_order ASC, id ASC",
    )?;
    let rows = stmt
        .query_map([], |row| {
            Ok(BackupNoteRow {
                id: row.get(0)?,
                content: row.get(1)?,
                created_at: row.get(2)?,
                sort_order: row.get(3)?,
                is_sensitive: row.get::<_, i32>(4)? != 0,
                remark: row.get(5)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}
