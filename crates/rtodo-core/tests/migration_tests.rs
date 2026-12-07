//! 旧库迁移测试，覆盖 TEXT 主键、真实标签映射与 TEXT 状态列。

mod common;

use rtodo_core::db::Database;
use rtodo_core::models::TodoStatus;
use rtodo_core::pojo::TodoFilter;
use rtodo_core::services::{attachment, group, step, todo};
use tempfile::TempDir;

const LEGACY_SCHEMA: &str = r#"
CREATE TABLE task_groups (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    parent_id TEXT,
    icon TEXT,
    color TEXT,
    sort_order INTEGER DEFAULT 0,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE TABLE tags (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    color TEXT NOT NULL DEFAULT '#409EFF',
    created_at INTEGER NOT NULL
);
CREATE TABLE todos (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    description TEXT,
    status INTEGER NOT NULL DEFAULT 0,
    priority INTEGER DEFAULT 0,
    is_marked INTEGER DEFAULT 0,
    group_id TEXT,
    assignee TEXT,
    start_date INTEGER,
    due_date INTEGER,
    completed_at INTEGER,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE TABLE todo_tags (
    todo_id TEXT NOT NULL,
    tag_id TEXT NOT NULL,
    PRIMARY KEY (todo_id, tag_id)
);
CREATE TABLE todo_steps (
    id TEXT PRIMARY KEY,
    todo_id TEXT NOT NULL,
    title TEXT NOT NULL,
    is_completed INTEGER DEFAULT 0,
    sort_order INTEGER DEFAULT 0,
    created_at INTEGER NOT NULL
);
CREATE TABLE attachments (
    id TEXT PRIMARY KEY,
    todo_id TEXT NOT NULL,
    name TEXT NOT NULL,
    file_path TEXT NOT NULL,
    file_size INTEGER,
    mime_type TEXT,
    created_at INTEGER NOT NULL
);
"#;

#[test]
fn legacy_text_ids_migrate_with_real_tag_mapping() {
    let temp = TempDir::new().expect("创建临时目录失败");
    let db_path = temp.path().join("rtodo.db");
    {
        let conn = rusqlite::Connection::open(&db_path).expect("创建旧库失败");
        conn.execute_batch(LEGACY_SCHEMA).expect("创建旧表失败");
        conn.execute_batch(
            r#"
            INSERT INTO task_groups VALUES
                ('g-parent', '父组', NULL, '📁', '#111111', 0, 1, 1),
                ('g-child', '子组', 'g-parent', '📂', '#222222', 10, 2, 2);
            INSERT INTO tags VALUES
                ('t-first', '第一个标签', '#aaaaaa', 1),
                ('t-second', '第二个标签', '#bbbbbb', 2);
            INSERT INTO todos VALUES
                ('todo-a', '任务A', '描述A', 1, 3, 0, 'g-child', '张三', 100, 200, NULL, 10, 10),
                ('todo-b', '任务B', NULL, 0, 0, 0, 'g-parent', NULL, NULL, NULL, NULL, 20, 20);
            INSERT INTO todo_tags VALUES ('todo-a', 't-second'), ('todo-b', 't-first');
            INSERT INTO todo_steps VALUES ('s1', 'todo-a', '步骤A', 1, 0, 30);
            INSERT INTO attachments VALUES
                ('att1', 'todo-b', '附件B', 'attachments/file-b.txt', 12, 'text/plain', 40);
            "#,
        )
        .expect("写入旧数据失败");
    }

    let db = Database::open_at(temp.path()).expect("打开并迁移旧库失败");
    let groups = group::list(&db).expect("读取迁移后任务组失败");
    assert_eq!(groups.len(), 2);
    let parent = groups
        .iter()
        .find(|item| item.name == "父组")
        .expect("缺少父组");
    let child = groups
        .iter()
        .find(|item| item.name == "子组")
        .expect("缺少子组");
    assert_eq!(child.parent_id, Some(parent.id), "父子关系应保留");

    let todos = todo::list(&db, &TodoFilter::default()).expect("读取迁移后任务失败");
    assert_eq!(todos.len(), 2);
    let todo_a = todos
        .iter()
        .find(|item| item.title == "任务A")
        .expect("缺少任务A");
    let todo_b = todos
        .iter()
        .find(|item| item.title == "任务B")
        .expect("缺少任务B");
    assert_eq!(todo_a.status, TodoStatus::InProgress);
    assert_eq!(todo_a.group_id, Some(child.id));
    let tag_names = todo_a
        .tags
        .as_ref()
        .expect("任务A缺少标签")
        .iter()
        .map(|tag| tag.name.as_str())
        .collect::<Vec<_>>();
    assert_eq!(tag_names, vec!["第二个标签"], "应使用真实旧标签 ID 映射");
    let tag_names_b = todo_b
        .tags
        .as_ref()
        .expect("任务B缺少标签")
        .iter()
        .map(|tag| tag.name.as_str())
        .collect::<Vec<_>>();
    assert_eq!(tag_names_b, vec!["第一个标签"]);

    let steps = step::list(&db, todo_a.id).expect("读取迁移步骤失败");
    assert_eq!(steps.len(), 1);
    assert_eq!(steps[0].title, "步骤A");
    assert!(steps[0].is_completed);

    let attachments = attachment::list(&db, todo_b.id).expect("读取迁移附件失败");
    assert_eq!(attachments.len(), 1);
    assert_eq!(attachments[0].name, "附件B");

    let foreign_keys: i64 = db
        .connection()
        .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
        .expect("读取外键状态失败");
    assert_eq!(foreign_keys, 1, "迁移后应恢复外键约束");
}

#[test]
fn legacy_text_status_migrates_to_integer() {
    let temp = TempDir::new().expect("创建临时目录失败");
    let db_path = temp.path().join("rtodo.db");
    {
        let conn = rusqlite::Connection::open(&db_path).expect("创建旧库失败");
        conn.execute_batch(
            r#"
            CREATE TABLE todos (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                description TEXT,
                status TEXT NOT NULL DEFAULT 'todo',
                priority INTEGER DEFAULT 0,
                group_id INTEGER,
                assignee TEXT,
                start_date INTEGER,
                due_date INTEGER,
                completed_at INTEGER,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );
            INSERT INTO todos
                (title, description, status, priority, created_at, updated_at)
            VALUES ('旧任务', NULL, 'done', 0, 100, 100);
            "#,
        )
        .expect("写入旧状态数据失败");
    }

    let db = Database::open_at(temp.path()).expect("迁移 TEXT 状态失败");
    let todos = todo::list(&db, &TodoFilter::default()).expect("读取迁移任务失败");
    assert_eq!(todos.len(), 1);
    assert_eq!(todos[0].status, TodoStatus::Done);
    let status_type: String = db
        .connection()
        .query_row(
            "SELECT type FROM pragma_table_info('todos') WHERE name = 'status'",
            [],
            |row| row.get(0),
        )
        .expect("读取 status 列类型失败");
    assert_eq!(status_type.to_ascii_uppercase(), "INTEGER");
}
