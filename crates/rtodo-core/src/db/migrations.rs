//! 旧库结构迁移。
//!
//! 负责两类一次性迁移：
//!
//! 1. 旧版 TEXT 主键（UUID）迁移为 INTEGER 自增主键；
//! 2. 旧版 TEXT 状态列迁移为 INTEGER。
//!
//! 修复 D-15：`todo_tags` 使用真实旧标签 ID 映射，不再按位置猜测；
//! 无法映射的关联会跳过并记录警告，不伪造数据。
//!
//! 修复 D-16：`PRAGMA foreign_keys` 在事务外关闭/恢复。
//!
//! 修复 D-02/D-03 的备份语义属于数据目录迁移，见
//! [`crate::services::data_path`]。

use std::collections::HashMap;

use rusqlite::types::Value;
use rusqlite::{params, Connection};

use crate::error::{CoreResult, SqlContext};

/// 旧库状态文本：进行中（下划线）。
const LEGACY_STATUS_IN_PROGRESS_1: &str = "in_progress";
/// 旧库状态文本：进行中（无分隔）。
const LEGACY_STATUS_IN_PROGRESS_2: &str = "inprogress";
/// 旧库状态文本：进行中（doing）。
const LEGACY_STATUS_IN_PROGRESS_3: &str = "doing";
/// 旧库状态文本：已完成（done）。
const LEGACY_STATUS_DONE_1: &str = "done";
/// 旧库状态文本：已完成（completed）。
const LEGACY_STATUS_DONE_2: &str = "completed";
/// 旧库布尔文本：1。
const LEGACY_TRUE_1: &str = "1";
/// 旧库布尔文本：true。
const LEGACY_TRUE_2: &str = "true";
/// 旧库布尔文本：TRUE。
const LEGACY_TRUE_3: &str = "TRUE";
/// 旧库布尔文本：True。
const LEGACY_TRUE_4: &str = "True";

/// 执行所有待运行迁移。
pub fn run_migrations(conn: &Connection) -> CoreResult<()> {
    if !table_exists(conn, "todos")? {
        return Ok(());
    }

    let id_type = column_decl_type(conn, "todos", "id")?;
    if id_type
        .as_deref()
        .is_some_and(|value| value.eq_ignore_ascii_case("TEXT"))
    {
        migrate_legacy_text_ids(conn)?;
    }

    let status_type = column_decl_type(conn, "todos", "status")?;
    if status_type
        .as_deref()
        .is_some_and(|value| value.eq_ignore_ascii_case("TEXT"))
    {
        migrate_status_text_to_int(conn)?;
    }

    // 星标从优先级中独立出来，旧库补列。
    if column_decl_type(conn, "todos", "starred")?.is_none() {
        conn.execute(
            "ALTER TABLE todos ADD COLUMN starred INTEGER NOT NULL DEFAULT 0",
            [],
        )
        .ctx("添加 starred 列")?;
        // 旧版把星标编码在优先级里，补列时把重要及以上任务标记为星标。
        conn.execute("UPDATE todos SET starred = 1 WHERE priority >= 1", [])
            .ctx("回填 starred 列")?;
        tracing::info!("已为 todos 表添加 starred 列");
    }

    Ok(())
}

/// 在事务外关闭外键，执行迁移后恢复。
fn with_foreign_keys_disabled<T>(
    conn: &Connection,
    operation: impl FnOnce() -> CoreResult<T>,
) -> CoreResult<T> {
    conn.pragma_update(None, "foreign_keys", false)
        .ctx("迁移前关闭外键约束")?;
    let result = operation();
    let restore = conn
        .pragma_update(None, "foreign_keys", true)
        .ctx("迁移后恢复外键约束");
    restore?;
    result
}

/// TEXT 主键迁移为 INTEGER 自增主键。
fn migrate_legacy_text_ids(conn: &Connection) -> CoreResult<()> {
    tracing::info!("检测到 TEXT 主键，开始迁移为 INTEGER 自增主键");
    with_foreign_keys_disabled(conn, || {
        let tx = conn.unchecked_transaction().ctx("开始主键迁移事务")?;

        let groups = read_legacy_groups(&tx)?;
        let tags = read_legacy_tags(&tx)?;
        let todos = read_legacy_todos(&tx)?;
        let steps = read_legacy_steps(&tx)?;
        let attachments = read_legacy_attachments(&tx)?;
        let todo_tags = read_legacy_todo_tags(&tx)?;

        tx.execute_batch(
            "DROP TABLE IF EXISTS todo_tags;
             DROP TABLE IF EXISTS todo_steps;
             DROP TABLE IF EXISTS attachments;
             DROP TABLE IF EXISTS todos;
             DROP TABLE IF EXISTS tags;
             DROP TABLE IF EXISTS task_groups;",
        )
        .ctx("删除旧表")?;

        crate::db::schema::init_database(&tx)?;

        let mut group_map: HashMap<String, i64> = HashMap::with_capacity(groups.len());
        for group in &groups {
            let old_id = value_to_required_string(&group.old_id, "task_groups.id")?;
            tx.execute(
                "INSERT INTO task_groups
                    (name, parent_id, icon, color, sort_order, created_at, updated_at)
                 VALUES (?1, NULL, ?2, ?3, ?4, ?5, ?6)",
                params![
                    group.name,
                    value_to_optional_string(&group.icon),
                    value_to_optional_string(&group.color),
                    group.sort_order,
                    group.created_at,
                    group.updated_at,
                ],
            )
            .ctx("迁移任务组")?;
            group_map.insert(old_id, tx.last_insert_rowid());
        }
        for group in &groups {
            let old_id = value_to_required_string(&group.old_id, "task_groups.id")?;
            let new_id = group_map[&old_id];
            if let Some(old_parent) = value_to_optional_string(&group.parent_id) {
                match group_map.get(&old_parent) {
                    Some(new_parent) => {
                        tx.execute(
                            "UPDATE task_groups SET parent_id = ?1 WHERE id = ?2",
                            params![new_parent, new_id],
                        )
                        .ctx("恢复任务组父子关系")?;
                    }
                    None => {
                        tracing::warn!("任务组 `{old_id}` 的父组 `{old_parent}` 不存在，已置为根组")
                    }
                }
            }
        }

        let mut tag_map: HashMap<String, i64> = HashMap::with_capacity(tags.len());
        for tag in &tags {
            let old_id = value_to_required_string(&tag.old_id, "tags.id")?;
            let color = value_to_optional_string(&tag.color)
                .unwrap_or_else(|| crate::models::defaults::TAG_COLOR.to_string());
            tx.execute(
                "INSERT INTO tags (name, color, created_at) VALUES (?1, ?2, ?3)",
                params![tag.name, color, tag.created_at],
            )
            .ctx("迁移标签")?;
            tag_map.insert(old_id, tx.last_insert_rowid());
        }

        let mut todo_map: HashMap<String, i64> = HashMap::with_capacity(todos.len());
        for todo in &todos {
            let old_id = value_to_required_string(&todo.old_id, "todos.id")?;
            let group_id = value_to_optional_string(&todo.group_id)
                .and_then(|old_group| group_map.get(&old_group).copied());
            tx.execute(
                "INSERT INTO todos
                    (title, description, status, priority, group_id, assignee,
                     start_date, due_date, completed_at, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    todo.title,
                    todo.description,
                    status_from_value(&todo.status),
                    int_from_value(&todo.priority),
                    group_id,
                    todo.assignee,
                    todo.start_date,
                    todo.due_date,
                    todo.completed_at,
                    todo.created_at,
                    todo.updated_at,
                ],
            )
            .ctx("迁移任务")?;
            todo_map.insert(old_id, tx.last_insert_rowid());
        }

        for step in &steps {
            let old_todo = value_to_required_string(&step.todo_id, "todo_steps.todo_id")?;
            match todo_map.get(&old_todo) {
                Some(new_todo) => {
                    tx.execute(
                        "INSERT INTO todo_steps
                            (todo_id, title, is_completed, sort_order, created_at)
                         VALUES (?1, ?2, ?3, ?4, ?5)",
                        params![
                            new_todo,
                            step.title,
                            bool_from_value(&step.is_completed),
                            step.sort_order,
                            step.created_at,
                        ],
                    )
                    .ctx("迁移步骤")?;
                }
                None => tracing::warn!("步骤所属任务 `{old_todo}` 不存在，已跳过"),
            }
        }

        for attachment in &attachments {
            let old_todo = value_to_required_string(&attachment.todo_id, "attachments.todo_id")?;
            match todo_map.get(&old_todo) {
                Some(new_todo) => {
                    tx.execute(
                        "INSERT INTO attachments
                            (todo_id, name, file_path, file_size, mime_type, created_at)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                        params![
                            new_todo,
                            attachment.name,
                            attachment.file_path,
                            attachment.file_size,
                            value_to_optional_string(&attachment.mime_type),
                            attachment.created_at,
                        ],
                    )
                    .ctx("迁移附件")?;
                }
                None => tracing::warn!("附件所属任务 `{old_todo}` 不存在，已跳过"),
            }
        }

        for relation in &todo_tags {
            let old_todo = value_to_required_string(&relation.todo_id, "todo_tags.todo_id")?;
            let old_tag = value_to_required_string(&relation.tag_id, "todo_tags.tag_id")?;
            match (todo_map.get(&old_todo), tag_map.get(&old_tag)) {
                (Some(new_todo), Some(new_tag)) => {
                    tx.execute(
                        "INSERT OR IGNORE INTO todo_tags (todo_id, tag_id) VALUES (?1, ?2)",
                        params![new_todo, new_tag],
                    )
                    .ctx("迁移任务标签关联")?;
                }
                _ => tracing::warn!(
                    "任务标签关联 `{old_todo}` -> `{old_tag}` 无法映射，已跳过（不伪造数据）"
                ),
            }
        }

        verify_count(&tx, "task_groups", groups.len())?;
        verify_count(&tx, "tags", tags.len())?;
        verify_count(&tx, "todos", todos.len())?;
        verify_foreign_keys(&tx)?;

        tx.commit().ctx("提交主键迁移")?;
        tracing::info!("TEXT 主键迁移完成");
        Ok(())
    })
}

/// TEXT 状态列迁移为 INTEGER。
fn migrate_status_text_to_int(conn: &Connection) -> CoreResult<()> {
    tracing::info!("检测到 TEXT 状态列，开始迁移为 INTEGER");
    with_foreign_keys_disabled(conn, || {
        let tx = conn.unchecked_transaction().ctx("开始状态迁移事务")?;
        tx.execute_batch(
            "CREATE TABLE todos_new (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                description TEXT,
                status INTEGER NOT NULL DEFAULT 0,
                priority INTEGER DEFAULT 0,
                group_id INTEGER,
                assignee TEXT,
                start_date INTEGER,
                due_date INTEGER,
                completed_at INTEGER,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,
                FOREIGN KEY (group_id) REFERENCES task_groups(id) ON DELETE SET NULL
            );

            INSERT INTO todos_new (
                id, title, description, status, priority, group_id, assignee,
                start_date, due_date, completed_at, created_at, updated_at
            )
            SELECT
                id, title, description,
                CASE LOWER(CAST(status AS TEXT))
                    WHEN 'todo' THEN 0
                    WHEN 'in_progress' THEN 1
                    WHEN 'inprogress' THEN 1
                    WHEN 'doing' THEN 1
                    WHEN 'done' THEN 2
                    WHEN 'completed' THEN 2
                    ELSE 0
                END,
                priority, group_id, assignee,
                start_date, due_date, completed_at, created_at, updated_at
            FROM todos;

            DROP TABLE todos;
            ALTER TABLE todos_new RENAME TO todos;",
        )
        .ctx("重建任务表以迁移状态列")?;
        crate::db::schema::init_database(&tx)?;
        verify_foreign_keys(&tx)?;
        tx.commit().ctx("提交状态迁移")?;
        tracing::info!("TEXT 状态列迁移完成");
        Ok(())
    })
}

#[derive(Debug)]
struct LegacyGroup {
    old_id: Value,
    name: String,
    parent_id: Value,
    icon: Value,
    color: Value,
    sort_order: i32,
    created_at: i64,
    updated_at: i64,
}

#[derive(Debug)]
struct LegacyTag {
    old_id: Value,
    name: String,
    color: Value,
    created_at: i64,
}

#[derive(Debug)]
struct LegacyTodo {
    old_id: Value,
    title: String,
    description: Option<String>,
    status: Value,
    priority: Value,
    group_id: Value,
    assignee: Option<String>,
    start_date: Option<i64>,
    due_date: Option<i64>,
    completed_at: Option<i64>,
    created_at: i64,
    updated_at: i64,
}

#[derive(Debug)]
struct LegacyStep {
    todo_id: Value,
    title: String,
    is_completed: Value,
    sort_order: i32,
    created_at: i64,
}

#[derive(Debug)]
struct LegacyAttachment {
    todo_id: Value,
    name: String,
    file_path: String,
    file_size: i64,
    mime_type: Value,
    created_at: i64,
}

#[derive(Debug)]
struct LegacyTodoTag {
    todo_id: Value,
    tag_id: Value,
}

fn read_legacy_groups(conn: &Connection) -> CoreResult<Vec<LegacyGroup>> {
    if !table_exists(conn, "task_groups")? {
        return Ok(Vec::new());
    }
    let mut stmt = conn
        .prepare(
            "SELECT id, name, parent_id, icon, color, sort_order, created_at, updated_at
             FROM task_groups",
        )
        .ctx("读取旧任务组")?;
    let rows = stmt
        .query_map([], |row| {
            Ok(LegacyGroup {
                old_id: row.get("id")?,
                name: row.get("name")?,
                parent_id: row.get("parent_id")?,
                icon: row.get("icon")?,
                color: row.get("color")?,
                sort_order: row.get::<_, i64>("sort_order").unwrap_or(0) as i32,
                created_at: row.get("created_at")?,
                updated_at: row.get("updated_at")?,
            })
        })
        .ctx("查询旧任务组")?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .ctx("解析旧任务组")
}

fn read_legacy_tags(conn: &Connection) -> CoreResult<Vec<LegacyTag>> {
    if !table_exists(conn, "tags")? {
        return Ok(Vec::new());
    }
    let mut stmt = conn
        .prepare("SELECT id, name, color, created_at FROM tags")
        .ctx("读取旧标签")?;
    let rows = stmt
        .query_map([], |row| {
            Ok(LegacyTag {
                old_id: row.get("id")?,
                name: row.get("name")?,
                color: row.get("color")?,
                created_at: row.get("created_at")?,
            })
        })
        .ctx("查询旧标签")?;
    rows.collect::<rusqlite::Result<Vec<_>>>().ctx("解析旧标签")
}

fn read_legacy_todos(conn: &Connection) -> CoreResult<Vec<LegacyTodo>> {
    let mut stmt = conn
        .prepare(
            "SELECT id, title, description, status, priority, group_id, assignee,
                    start_date, due_date, completed_at, created_at, updated_at
             FROM todos",
        )
        .ctx("读取旧任务")?;
    let rows = stmt
        .query_map([], |row| {
            Ok(LegacyTodo {
                old_id: row.get("id")?,
                title: row.get("title")?,
                description: row.get("description")?,
                status: row.get("status")?,
                priority: row.get("priority")?,
                group_id: row.get("group_id")?,
                assignee: row.get("assignee")?,
                start_date: row.get("start_date")?,
                due_date: row.get("due_date")?,
                completed_at: row.get("completed_at")?,
                created_at: row.get("created_at")?,
                updated_at: row.get("updated_at")?,
            })
        })
        .ctx("查询旧任务")?;
    rows.collect::<rusqlite::Result<Vec<_>>>().ctx("解析旧任务")
}

fn read_legacy_steps(conn: &Connection) -> CoreResult<Vec<LegacyStep>> {
    if !table_exists(conn, "todo_steps")? {
        return Ok(Vec::new());
    }
    let mut stmt = conn
        .prepare(
            "SELECT todo_id, title, is_completed, sort_order, created_at
             FROM todo_steps",
        )
        .ctx("读取旧步骤")?;
    let rows = stmt
        .query_map([], |row| {
            Ok(LegacyStep {
                todo_id: row.get("todo_id")?,
                title: row.get("title")?,
                is_completed: row.get("is_completed")?,
                sort_order: row.get::<_, i64>("sort_order").unwrap_or(0) as i32,
                created_at: row.get("created_at")?,
            })
        })
        .ctx("查询旧步骤")?;
    rows.collect::<rusqlite::Result<Vec<_>>>().ctx("解析旧步骤")
}

fn read_legacy_attachments(conn: &Connection) -> CoreResult<Vec<LegacyAttachment>> {
    if !table_exists(conn, "attachments")? {
        return Ok(Vec::new());
    }
    let mut stmt = conn
        .prepare(
            "SELECT todo_id, name, file_path, file_size, mime_type, created_at
             FROM attachments",
        )
        .ctx("读取旧附件")?;
    let rows = stmt
        .query_map([], |row| {
            Ok(LegacyAttachment {
                todo_id: row.get("todo_id")?,
                name: row.get("name")?,
                file_path: row.get("file_path")?,
                file_size: row.get::<_, Option<i64>>("file_size")?.unwrap_or(0),
                mime_type: row.get("mime_type")?,
                created_at: row.get("created_at")?,
            })
        })
        .ctx("查询旧附件")?;
    rows.collect::<rusqlite::Result<Vec<_>>>().ctx("解析旧附件")
}

fn read_legacy_todo_tags(conn: &Connection) -> CoreResult<Vec<LegacyTodoTag>> {
    if !table_exists(conn, "todo_tags")? {
        return Ok(Vec::new());
    }
    let mut stmt = conn
        .prepare("SELECT todo_id, tag_id FROM todo_tags")
        .ctx("读取旧任务标签关联")?;
    let rows = stmt
        .query_map([], |row| {
            Ok(LegacyTodoTag {
                todo_id: row.get("todo_id")?,
                tag_id: row.get("tag_id")?,
            })
        })
        .ctx("查询旧任务标签关联")?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .ctx("解析旧任务标签关联")
}

fn table_exists(conn: &Connection, table_name: &str) -> CoreResult<bool> {
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
            params![table_name],
            |row| row.get(0),
        )
        .ctx("查询表是否存在")?;
    Ok(count > 0)
}

fn column_decl_type(
    conn: &Connection,
    table_name: &str,
    column_name: &str,
) -> CoreResult<Option<String>> {
    let sql = format!("PRAGMA table_info({table_name})");
    let mut stmt = conn.prepare(&sql).ctx("查询表结构")?;
    let rows = stmt
        .query_map([], |row| {
            Ok((row.get::<_, String>(1)?, row.get::<_, String>(2)?))
        })
        .ctx("读取表结构")?;
    for row in rows {
        let (name, decl_type) = row.ctx("解析表结构")?;
        if name.eq_ignore_ascii_case(column_name) {
            return Ok(Some(decl_type));
        }
    }
    Ok(None)
}

fn verify_count(conn: &Connection, table_name: &str, expected: usize) -> CoreResult<()> {
    let sql = format!("SELECT COUNT(*) FROM {table_name}");
    let actual: i64 = conn
        .query_row(&sql, [], |row| row.get(0))
        .ctx("校验迁移行数")?;
    if actual as usize != expected {
        return Err(crate::error::CoreError::validation(
            "迁移数据",
            format!("表 {table_name} 行数不一致：期望 {expected}，实际 {actual}"),
        ));
    }
    Ok(())
}

fn verify_foreign_keys(conn: &Connection) -> CoreResult<()> {
    let violations: i64 = conn
        .query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |row| {
            row.get(0)
        })
        .ctx("检查外键完整性")?;
    if violations > 0 {
        return Err(crate::error::CoreError::validation(
            "迁移数据",
            format!("迁移后发现 {violations} 条外键冲突"),
        ));
    }
    Ok(())
}

fn value_to_required_string(value: &Value, field: &'static str) -> CoreResult<String> {
    value_to_optional_string(value)
        .ok_or_else(|| crate::error::CoreError::validation(field, "旧库缺少主键值"))
}

fn value_to_optional_string(value: &Value) -> Option<String> {
    match value {
        Value::Null => None,
        Value::Integer(number) => Some(number.to_string()),
        Value::Real(number) => Some(number.to_string()),
        Value::Text(text) if text.is_empty() => None,
        Value::Text(text) => Some(text.clone()),
        Value::Blob(_) => None,
    }
}

fn int_from_value(value: &Value) -> i32 {
    match value {
        Value::Integer(number) => *number as i32,
        Value::Real(number) => *number as i32,
        Value::Text(text) => text.parse::<i32>().unwrap_or(0),
        Value::Null | Value::Blob(_) => 0,
    }
}

fn status_from_value(value: &Value) -> i32 {
    match value {
        Value::Text(text) => match text.to_ascii_lowercase().as_str() {
            LEGACY_STATUS_IN_PROGRESS_1
            | LEGACY_STATUS_IN_PROGRESS_2
            | LEGACY_STATUS_IN_PROGRESS_3 => crate::models::status::IN_PROGRESS,
            LEGACY_STATUS_DONE_1 | LEGACY_STATUS_DONE_2 => crate::models::status::DONE,
            _ => crate::models::status::TODO,
        },
        _ => crate::models::TodoStatus::from_i32(int_from_value(value)).as_i32(),
    }
}

fn bool_from_value(value: &Value) -> bool {
    match value {
        Value::Integer(number) => *number != 0,
        Value::Real(number) => *number != 0.0,
        Value::Text(text) => {
            matches!(
                text.as_str(),
                LEGACY_TRUE_1 | LEGACY_TRUE_2 | LEGACY_TRUE_3 | LEGACY_TRUE_4
            )
        }
        Value::Null | Value::Blob(_) => false,
    }
}
