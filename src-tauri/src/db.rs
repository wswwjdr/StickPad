use rusqlite::{params, Connection, OptionalExtension};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Mutex;

pub struct AppState {
    pub db: Mutex<Connection>,
    pub move_generation: Mutex<u64>,
    pub ime_composing: Mutex<bool>,
}

impl AppState {
    /// 打开本地 SQLite 并初始化 notes / groups / window_state / settings 表。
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
                remark TEXT NOT NULL DEFAULT '',
                group_id INTEGER NULL
            );
            CREATE TABLE IF NOT EXISTS groups (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL UNIQUE,
                sort_order INTEGER NOT NULL DEFAULT 0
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
                theme TEXT NOT NULL DEFAULT 'paper'
            );
            INSERT OR IGNORE INTO settings (id, window_width, window_height, window_opacity, dock_opacity, theme)
                VALUES (1, 360, 480, 0.92, 0.55, 'paper');
            ",
        )?;
        remove_legacy_max_items_column(&conn)?;
        Ok(Self {
            db: Mutex::new(conn),
            move_generation: Mutex::new(0),
            ime_composing: Mutex::new(false),
        })
    }
}

/// 删除旧版本 settings 表遗留的条目上限列。
///
/// 仅在检测到旧字段时执行迁移，确保已有数据库与新建数据库都能正常启动。
fn remove_legacy_max_items_column(conn: &Connection) -> rusqlite::Result<()> {
    let mut statement = conn.prepare("PRAGMA table_info(settings)")?;
    let has_max_items = statement
        .query_map([], |row| row.get::<_, String>(1))?
        .collect::<Result<Vec<_>, _>>()?
        .iter()
        .any(|name| name == "max_items");

    if has_max_items {
        conn.execute_batch("ALTER TABLE settings DROP COLUMN max_items;")?;
    }

    Ok(())
}

#[derive(Clone, serde::Serialize)]
pub struct Note {
    pub id: i64,
    pub content: String,
    pub created_at: i64,
    pub is_sensitive: bool,
    pub remark: String,
    pub group_id: Option<i64>,
}

#[derive(Clone, serde::Serialize)]
pub struct Group {
    pub id: i64,
    pub name: String,
}

fn note_from_row(
    id: i64,
    content: String,
    created_at: i64,
    is_sensitive: i32,
    remark: String,
    group_id: Option<i64>,
) -> Note {
    Note {
        id,
        content,
        created_at,
        is_sensitive: is_sensitive != 0,
        remark,
        group_id,
    }
}

fn map_note_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Note> {
    Ok(note_from_row(
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
        row.get(5)?,
    ))
}

pub fn list_notes(state: &AppState) -> rusqlite::Result<Vec<Note>> {
    let conn = state.db.lock().unwrap();
    list_notes_from_conn(&conn)
}

fn list_notes_from_conn(conn: &Connection) -> rusqlite::Result<Vec<Note>> {
    let mut stmt = conn.prepare(
        "SELECT id, content, created_at, is_sensitive, remark, group_id FROM notes ORDER BY sort_order ASC, id ASC",
    )?;
    let notes = stmt
        .query_map([], map_note_row)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(notes)
}

fn get_note_by_id(conn: &Connection, id: i64) -> rusqlite::Result<Note> {
    conn.query_row(
        "SELECT id, content, created_at, is_sensitive, remark, group_id FROM notes WHERE id = ?1",
        params![id],
        map_note_row,
    )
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

/// 按全局顺序取属于指定分组的笔记 id。
fn ordered_note_ids_in_group(conn: &Connection, group_id: i64) -> rusqlite::Result<Vec<i64>> {
    let mut stmt = conn.prepare(
        "SELECT id FROM notes WHERE group_id = ?1 ORDER BY sort_order ASC, id ASC",
    )?;
    let ids = stmt
        .query_map(params![group_id], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(ids)
}

/// 按全局顺序取无分组（group_id IS NULL）的笔记 id。
fn ordered_note_ids_ungrouped(conn: &Connection) -> rusqlite::Result<Vec<i64>> {
    let mut stmt = conn.prepare(
        "SELECT id FROM notes WHERE group_id IS NULL ORDER BY sort_order ASC, id ASC",
    )?;
    let ids = stmt
        .query_map([], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(ids)
}

/// 列表排序作用域：全部 / 未分组 / 指定分组。
#[derive(Clone, Copy, Debug)]
pub enum NoteGroupScope {
    All,
    Ungrouped,
    Group(i64),
}

fn ordered_note_ids_for_scope(
    conn: &Connection,
    scope: NoteGroupScope,
) -> rusqlite::Result<Vec<i64>> {
    match scope {
        NoteGroupScope::All => ordered_note_ids(conn),
        NoteGroupScope::Ungrouped => ordered_note_ids_ungrouped(conn),
        NoteGroupScope::Group(gid) => ordered_note_ids_in_group(conn, gid),
    }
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

/// 将过滤子集的新顺序写回全局 id 列表：非过滤项位置不变。
fn merge_filtered_order(all_ids: &[i64], filtered_new: &[i64]) -> Vec<i64> {
    let filtered_set: HashSet<i64> = filtered_new.iter().copied().collect();
    let mut iter = filtered_new.iter();
    all_ids
        .iter()
        .map(|id| {
            if filtered_set.contains(id) {
                *iter.next().expect("filtered order length matches")
            } else {
                *id
            }
        })
        .collect()
}

fn move_note_to_position_inner(
    conn: &Connection,
    id: i64,
    position: i64,
    scope: NoteGroupScope,
) -> rusqlite::Result<Vec<Note>> {
    let all_ids = ordered_note_ids(conn)?;
    if all_ids.is_empty() {
        return Ok(vec![]);
    }

    let mut scope_ids = ordered_note_ids_for_scope(conn, scope)?;
    let count = scope_ids.len() as i64;
    if count == 0 {
        return list_notes_from_conn(conn);
    }

    let position = position.clamp(1, count) as usize;
    let current_index = scope_ids
        .iter()
        .position(|&note_id| note_id == id)
        .ok_or(rusqlite::Error::QueryReturnedNoRows)?;

    if current_index + 1 == position {
        return list_notes_from_conn(conn);
    }

    scope_ids.remove(current_index);
    scope_ids.insert(position - 1, id);

    let next_all = match scope {
        NoteGroupScope::All => scope_ids,
        NoteGroupScope::Ungrouped | NoteGroupScope::Group(_) => {
            merge_filtered_order(&all_ids, &scope_ids)
        }
    };
    save_note_order(conn, &next_all)?;
    list_notes_from_conn(conn)
}

pub fn move_note_up(
    state: &AppState,
    id: i64,
    scope: NoteGroupScope,
) -> rusqlite::Result<Vec<Note>> {
    let conn = state.db.lock().unwrap();
    let scope_ids = ordered_note_ids_for_scope(&conn, scope)?;
    let current_index = scope_ids
        .iter()
        .position(|&note_id| note_id == id)
        .ok_or(rusqlite::Error::QueryReturnedNoRows)?;
    if current_index == 0 {
        return list_notes_from_conn(&conn);
    }
    move_note_to_position_inner(&conn, id, current_index as i64, scope)
}

pub fn move_note_down(
    state: &AppState,
    id: i64,
    scope: NoteGroupScope,
) -> rusqlite::Result<Vec<Note>> {
    let conn = state.db.lock().unwrap();
    let scope_ids = ordered_note_ids_for_scope(&conn, scope)?;
    let current_index = scope_ids
        .iter()
        .position(|&note_id| note_id == id)
        .ok_or(rusqlite::Error::QueryReturnedNoRows)?;
    if current_index + 1 >= scope_ids.len() {
        return list_notes_from_conn(&conn);
    }
    move_note_to_position_inner(&conn, id, (current_index + 2) as i64, scope)
}

pub fn move_note_to_position(
    state: &AppState,
    id: i64,
    position: i64,
    scope: NoteGroupScope,
) -> rusqlite::Result<Vec<Note>> {
    let conn = state.db.lock().unwrap();
    move_note_to_position_inner(&conn, id, position, scope)
}

fn insert_note_at_top(conn: &Connection, id: i64) -> rusqlite::Result<()> {
    let mut ids = ordered_note_ids(conn)?;
    ids.retain(|&note_id| note_id != id);
    ids.insert(0, id);
    save_note_order(conn, &ids)
}

/// 校验分组存在；`None` 表示无分组。
fn assert_group_exists(conn: &Connection, group_id: Option<i64>) -> rusqlite::Result<()> {
    let Some(gid) = group_id else {
        return Ok(());
    };
    let exists: Option<i64> = conn
        .query_row(
            "SELECT id FROM groups WHERE id = ?1",
            params![gid],
            |row| row.get(0),
        )
        .optional()?;
    if exists.is_none() {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }
    Ok(())
}

/// 新建便贴或将相同内容的既有便贴置顶。
///
/// 相同内容仅更新时间与非空备注，不改变既有分组；条目数量不设上限。
pub fn add_note(
    state: &AppState,
    content: &str,
    remark: &str,
    group_id: Option<i64>,
) -> rusqlite::Result<Note> {
    let conn = state.db.lock().unwrap();
    let now = now_ms();

    if let Ok((id, is_sensitive, existing_remark, existing_group_id)) = conn.query_row(
        "SELECT id, is_sensitive, remark, group_id FROM notes WHERE content = ?1",
        params![content],
        |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i32>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, Option<i64>>(3)?,
            ))
        },
    ) {
        // 同内容置顶：备注非空则覆盖，为空则保留原备注；不改 group_id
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
        return Ok(note_from_row(
            id,
            content.to_string(),
            now,
            is_sensitive,
            next_remark,
            existing_group_id,
        ));
    }

    assert_group_exists(&conn, group_id)?;
    conn.execute(
        "INSERT INTO notes (content, created_at, sort_order, remark, group_id) VALUES (?1, ?2, 0, ?3, ?4)",
        params![content, now, remark, group_id],
    )?;

    let id = conn.last_insert_rowid();
    insert_note_at_top(&conn, id)?;

    Ok(note_from_row(
        id,
        content.to_string(),
        now,
        0,
        remark.to_string(),
        group_id,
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

/// 原子地将多个既有便贴设置为同一分组；`None` 表示未分组。
///
/// 所有 ID 与目标分组均在同一个事务内校验。任何一项无效时，整个操作失败，
/// 因而不会留下部分便贴已变更分组的中间状态。
pub fn set_notes_group(
    state: &AppState,
    ids: &[i64],
    group_id: Option<i64>,
) -> rusqlite::Result<Vec<Note>> {
    if ids.is_empty() {
        return Err(rusqlite::Error::InvalidQuery);
    }

    let mut conn = state.db.lock().unwrap();
    let tx = conn.transaction()?;
    assert_group_exists(&tx, group_id)?;

    let unique_ids: HashSet<i64> = ids.iter().copied().collect();
    if unique_ids.len() != ids.len() {
        return Err(rusqlite::Error::InvalidQuery);
    }

    let placeholders = std::iter::repeat("?")
        .take(ids.len())
        .collect::<Vec<_>>()
        .join(", ");
    let count_sql = format!("SELECT COUNT(*) FROM notes WHERE id IN ({placeholders})");
    let found_count: i64 = tx.query_row(
        &count_sql,
        rusqlite::params_from_iter(ids.iter()),
        |row| row.get(0),
    )?;
    if found_count != ids.len() as i64 {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }

    let update_sql = format!("UPDATE notes SET group_id = ?1 WHERE id IN ({placeholders})");
    let mut values = Vec::with_capacity(ids.len() + 1);
    values.push(match group_id {
        Some(id) => rusqlite::types::Value::Integer(id),
        None => rusqlite::types::Value::Null,
    });
    values.extend(ids.iter().copied().map(rusqlite::types::Value::Integer));
    tx.execute(&update_sql, rusqlite::params_from_iter(values))?;

    let notes = list_notes_from_conn(&tx)?;
    tx.commit()?;
    Ok(notes)
}

pub fn update_note(
    state: &AppState,
    id: i64,
    content: &str,
    remark: &str,
    is_sensitive: bool,
    group_id: Option<i64>,
) -> rusqlite::Result<Note> {
    let conn = state.db.lock().unwrap();
    assert_group_exists(&conn, group_id)?;
    let now = now_ms();
    let updated = conn.execute(
        "UPDATE notes SET content = ?1, created_at = ?2, is_sensitive = ?3, remark = ?4, group_id = ?5 WHERE id = ?6",
        params![content, now, is_sensitive as i32, remark, group_id, id],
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
        group_id,
    ))
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64
}

pub fn delete_note(state: &AppState, id: i64) -> rusqlite::Result<()> {
    let conn = state.db.lock().unwrap();
    conn.execute("DELETE FROM notes WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn list_groups(state: &AppState) -> rusqlite::Result<Vec<Group>> {
    let conn = state.db.lock().unwrap();
    list_groups_from_conn(&conn)
}

fn list_groups_from_conn(conn: &Connection) -> rusqlite::Result<Vec<Group>> {
    let mut stmt =
        conn.prepare("SELECT id, name FROM groups ORDER BY sort_order ASC, id ASC")?;
    let groups = stmt
        .query_map([], |row| {
            Ok(Group {
                id: row.get(0)?,
                name: row.get(1)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(groups)
}

/// 新建分组，名称 trim 后写入；追加到排序末尾。
pub fn add_group(state: &AppState, name: &str) -> rusqlite::Result<Group> {
    let conn = state.db.lock().unwrap();
    let next_order: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(sort_order), 0) + 1 FROM groups",
            [],
            |row| row.get(0),
        )
        .unwrap_or(1);
    conn.execute(
        "INSERT INTO groups (name, sort_order) VALUES (?1, ?2)",
        params![name, next_order],
    )?;
    let id = conn.last_insert_rowid();
    Ok(Group {
        id,
        name: name.to_string(),
    })
}

/// 重命名分组；名称需唯一。
pub fn rename_group(state: &AppState, id: i64, name: &str) -> rusqlite::Result<Group> {
    let conn = state.db.lock().unwrap();
    let updated = conn.execute(
        "UPDATE groups SET name = ?1 WHERE id = ?2",
        params![name, id],
    )?;
    if updated == 0 {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }
    Ok(Group {
        id,
        name: name.to_string(),
    })
}

/// 删除分组：先将所属笔记置为无分组，再删组。
pub fn delete_group(state: &AppState, id: i64) -> rusqlite::Result<()> {
    let conn = state.db.lock().unwrap();
    conn.execute(
        "UPDATE notes SET group_id = NULL WHERE group_id = ?1",
        params![id],
    )?;
    let deleted = conn.execute("DELETE FROM groups WHERE id = ?1", params![id])?;
    if deleted == 0 {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }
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
        "SELECT window_width, window_height, window_opacity, dock_opacity, theme FROM settings WHERE id = 1",
        [],
        |row| {
            Ok(crate::config::AppConfig {
                window_width: row.get(0)?,
                window_height: row.get(1)?,
                window_opacity: row.get(2)?,
                dock_opacity: row.get(3)?,
                theme: theme_from_db(row.get(4)?)?,
            })
        },
    )
}

pub fn save_settings(state: &AppState, cfg: &crate::config::AppConfig) -> rusqlite::Result<()> {
    let conn = state.db.lock().unwrap();
    conn.execute(
        "UPDATE settings SET window_width = ?1, window_height = ?2, window_opacity = ?3, dock_opacity = ?4, theme = ?5 WHERE id = 1",
        params![
            cfg.window_width,
            cfg.window_height,
            cfg.window_opacity,
            cfg.dock_opacity,
            theme_as_db(&cfg.theme),
        ],
    )?;
    Ok(())
}


#[derive(Clone)]
pub struct BackupNoteRow {
    pub id: i64,
    pub content: String,
    pub created_at: i64,
    pub sort_order: i64,
    pub is_sensitive: bool,
    pub remark: String,
    pub group_id: Option<i64>,
}

#[derive(Clone)]
pub struct BackupGroupRow {
    pub id: i64,
    pub name: String,
    pub sort_order: i64,
}

/// 按当前排序读取全部分组，供导出备份使用。
pub fn list_groups_for_backup(state: &AppState) -> rusqlite::Result<Vec<BackupGroupRow>> {
    let conn = state.db.lock().unwrap();
    let mut stmt =
        conn.prepare("SELECT id, name, sort_order FROM groups ORDER BY sort_order ASC, id ASC")?;
    let rows = stmt
        .query_map([], |row| {
            Ok(BackupGroupRow {
                id: row.get(0)?,
                name: row.get(1)?,
                sort_order: row.get(2)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

/// 按当前排序读取全部便贴，供导出备份使用（含稳定主键 `id`）。
pub fn list_notes_for_backup(state: &AppState) -> rusqlite::Result<Vec<BackupNoteRow>> {
    let conn = state.db.lock().unwrap();
    let mut stmt = conn.prepare(
        "SELECT id, content, created_at, sort_order, is_sensitive, remark, group_id FROM notes ORDER BY sort_order ASC, id ASC",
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
                group_id: row.get(6)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

/// 备份合并后同步 groups 的 AUTOINCREMENT 序列。
pub fn sync_groups_sequence(tx: &rusqlite::Transaction<'_>, max_id: i64) -> rusqlite::Result<()> {
    tx.execute("DELETE FROM sqlite_sequence WHERE name = 'groups'", [])?;
    if max_id > 0 {
        tx.execute(
            "INSERT INTO sqlite_sequence (name, seq) VALUES ('groups', ?1)",
            params![max_id],
        )?;
    }
    Ok(())
}

/// 读取笔记（测试/内部用）；不存在则报错。
#[allow(dead_code)]
pub fn get_note(state: &AppState, id: i64) -> rusqlite::Result<Note> {
    let conn = state.db.lock().unwrap();
    get_note_by_id(&conn, id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    /// 创建彼此隔离的临时数据库，避免测试间共享状态。
    fn create_state() -> (AppState, PathBuf) {
        let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("stickpad-group-test-{id}.db"));
        let _ = fs::remove_file(&path);
        (AppState::new(path.clone()).unwrap(), path)
    }

    #[test]
    fn app_state_removes_legacy_item_limit_column() {
        let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("stickpad-legacy-settings-test-{id}.db"));
        let _ = fs::remove_file(&path);

        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(
            "
            CREATE TABLE settings (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                window_width REAL NOT NULL DEFAULT 360,
                window_height REAL NOT NULL DEFAULT 480,
                window_opacity REAL NOT NULL DEFAULT 0.92,
                dock_opacity REAL NOT NULL DEFAULT 0.55,
                max_items INTEGER NOT NULL DEFAULT 20,
                theme TEXT NOT NULL DEFAULT 'paper'
            );
            INSERT INTO settings VALUES (1, 360, 480, 0.92, 0.55, 20, 'paper');
            ",
        )
        .unwrap();
        drop(conn);

        let state = AppState::new(path.clone()).unwrap();
        let config = get_settings(&state).unwrap();
        assert_eq!(config.window_width, 360.0);
        drop(state);

        let conn = Connection::open(&path).unwrap();
        let columns = conn
            .prepare("PRAGMA table_info(settings)")
            .unwrap()
            .query_map([], |row| row.get::<_, String>(1))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert!(!columns.iter().any(|name| name == "max_items"));
        drop(conn);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn set_notes_group_updates_all_selected_notes_without_mutating_other_fields() {
        let (state, path) = create_state();
        let group = add_group(&state, "工作").unwrap();
        let first = add_note(&state, "first", "备注", None).unwrap();
        let second = add_note(&state, "second", "", None).unwrap();

        let notes = set_notes_group(&state, &[first.id, second.id], Some(group.id)).unwrap();
        let first_after = notes.iter().find(|note| note.id == first.id).unwrap();
        let second_after = notes.iter().find(|note| note.id == second.id).unwrap();

        assert_eq!(first_after.group_id, Some(group.id));
        assert_eq!(second_after.group_id, Some(group.id));
        assert_eq!(first_after.content, first.content);
        assert_eq!(first_after.remark, first.remark);
        assert_eq!(first_after.created_at, first.created_at);
        assert_eq!(
            notes.iter().map(|note| note.id).collect::<Vec<_>>(),
            vec![second.id, first.id]
        );
        drop(state);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn set_notes_group_can_move_notes_to_ungrouped() {
        let (state, path) = create_state();
        let group = add_group(&state, "工作").unwrap();
        let note = add_note(&state, "first", "", Some(group.id)).unwrap();

        set_notes_group(&state, &[note.id], None).unwrap();

        assert_eq!(get_note(&state, note.id).unwrap().group_id, None);
        drop(state);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn set_notes_group_rejects_invalid_input_without_partial_update() {
        let (state, path) = create_state();
        let group = add_group(&state, "工作").unwrap();
        let first = add_note(&state, "first", "", None).unwrap();
        let second = add_note(&state, "second", "", None).unwrap();

        assert!(set_notes_group(&state, &[], Some(group.id)).is_err());
        assert!(set_notes_group(&state, &[first.id, 999_999], Some(group.id)).is_err());
        assert_eq!(get_note(&state, first.id).unwrap().group_id, None);
        assert_eq!(get_note(&state, second.id).unwrap().group_id, None);

        assert!(set_notes_group(&state, &[first.id, second.id], Some(999_999)).is_err());
        assert_eq!(get_note(&state, first.id).unwrap().group_id, None);
        assert_eq!(get_note(&state, second.id).unwrap().group_id, None);
        drop(state);
        let _ = fs::remove_file(path);
    }
}