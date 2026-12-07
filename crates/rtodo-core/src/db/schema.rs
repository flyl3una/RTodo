//! SQLite 表结构与索引定义。
//!
//! 修复 D-18：`export_history` 表仅为旧库兼容而保留建表语句，
//! 新代码不再查询或写入该表。

use rusqlite::Connection;

use crate::error::{CoreResult, SqlContext};

/// 初始化数据库表结构与索引。
///
/// 使用 `CREATE TABLE IF NOT EXISTS`，可安全重复执行。
pub fn init_database(conn: &Connection) -> CoreResult<()> {
    conn.execute_batch(SCHEMA_SQL).ctx("初始化数据库表结构")?;
    tracing::info!("数据库表结构初始化完成");
    Ok(())
}

/// 完整建表语句，保持与旧版 schema 一致。
const SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS task_groups (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    parent_id INTEGER,
    icon TEXT,
    color TEXT,
    sort_order INTEGER DEFAULT 0,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    FOREIGN KEY (parent_id) REFERENCES task_groups(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_task_groups_parent ON task_groups(parent_id);

CREATE TABLE IF NOT EXISTS tags (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE,
    color TEXT NOT NULL DEFAULT '#409EFF',
    created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS todos (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    description TEXT,
    status INTEGER NOT NULL DEFAULT 0,
    priority INTEGER DEFAULT 0,
    starred INTEGER NOT NULL DEFAULT 0,
    group_id INTEGER,
    assignee TEXT,
    start_date INTEGER,
    due_date INTEGER,
    completed_at INTEGER,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    FOREIGN KEY (group_id) REFERENCES task_groups(id) ON DELETE SET NULL
);

CREATE INDEX IF NOT EXISTS idx_todos_group ON todos(group_id);
CREATE INDEX IF NOT EXISTS idx_todos_status ON todos(status);
CREATE INDEX IF NOT EXISTS idx_todos_due_date ON todos(due_date);

CREATE TABLE IF NOT EXISTS todo_tags (
    todo_id INTEGER NOT NULL,
    tag_id INTEGER NOT NULL,
    PRIMARY KEY (todo_id, tag_id),
    FOREIGN KEY (todo_id) REFERENCES todos(id) ON DELETE CASCADE,
    FOREIGN KEY (tag_id) REFERENCES tags(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_todo_tags_todo ON todo_tags(todo_id);
CREATE INDEX IF NOT EXISTS idx_todo_tags_tag ON todo_tags(tag_id);

CREATE TABLE IF NOT EXISTS todo_steps (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    todo_id INTEGER NOT NULL,
    title TEXT NOT NULL,
    is_completed INTEGER DEFAULT 0,
    sort_order INTEGER DEFAULT 0,
    created_at INTEGER NOT NULL,
    FOREIGN KEY (todo_id) REFERENCES todos(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_todo_steps_todo ON todo_steps(todo_id);

CREATE TABLE IF NOT EXISTS attachments (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    todo_id INTEGER NOT NULL,
    name TEXT NOT NULL,
    file_path TEXT NOT NULL,
    file_size INTEGER,
    mime_type TEXT,
    created_at INTEGER NOT NULL,
    FOREIGN KEY (todo_id) REFERENCES todos(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_attachments_todo ON attachments(todo_id);

-- 旧版遗留表：仅为兼容旧库保留，业务代码不再使用。
CREATE TABLE IF NOT EXISTS export_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    version TEXT NOT NULL,
    exported_at INTEGER NOT NULL,
    file_path TEXT NOT NULL
);
"#;
