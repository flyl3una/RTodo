//! 数据库打开与 schema 测试。

mod common;

use common::TestEnv;
use rtodo_core::db::Database;

#[test]
fn open_creates_all_tables_and_enables_foreign_keys() {
    let env = TestEnv::new();
    let conn = env.db.connection();

    let tables: Vec<String> = {
        let mut stmt = conn
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
            .expect("准备表查询失败");
        stmt.query_map([], |row| row.get(0))
            .expect("查询表失败")
            .collect::<Result<Vec<String>, _>>()
            .expect("解析表失败")
    };

    for expected in [
        "attachments",
        "export_history",
        "tags",
        "task_groups",
        "todo_steps",
        "todo_tags",
        "todos",
    ] {
        assert!(
            tables.iter().any(|name| name == expected),
            "缺少表 {expected}"
        );
    }

    let foreign_keys: i64 = conn
        .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
        .expect("读取 foreign_keys 失败");
    assert_eq!(foreign_keys, 1, "外键约束应开启");
}

#[test]
fn reopen_same_directory_keeps_database_usable() {
    let env = TestEnv::new();
    let dir = env.db.data_dir().to_path_buf();
    drop(env);

    let db = Database::open_at(&dir).expect("重新打开数据库失败");
    let table_count: i64 = db
        .connection()
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'todos'",
            [],
            |row| row.get(0),
        )
        .expect("查询 todos 表失败");
    assert_eq!(table_count, 1);
}
