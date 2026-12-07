//! 数据管理仓库：完整导出、CSV 导入与清空。
//!
//! 修复 D-11：CSV 导入在单个事务中执行；任一表失败都会回滚，
//! 不会清空现有数据。
//!
//! 修复 D-18：不再读写 `export_history`。

use chrono::Utc;
use rusqlite::{params, Connection, Transaction};

use crate::db::repositories::{GroupRepository, TagRepository, TodoRepository};
use crate::error::{CoreError, CoreResult, SqlContext};
use crate::export::{
    parse_attachment_csv, parse_step_csv, parse_tag_csv, parse_task_group_csv, parse_todo_csv,
    parse_todo_tag_csv, ZipCsvData,
};
use crate::models::{defaults, ExportData, TodoStatus};
use crate::pojo::TodoFilter;

/// 数据管理仓库。
pub struct DataRepository;

impl DataRepository {
    /// 导出全部数据（含任务关联数据）。
    pub fn export_all(conn: &Connection) -> CoreResult<ExportData> {
        let task_groups = GroupRepository::list(conn)?;
        let tags = TagRepository::list(conn)?;
        let todos = TodoRepository::list(conn, &TodoFilter::default())?;
        Ok(ExportData {
            version: defaults::EXPORT_VERSION.to_string(),
            exported_at: Utc::now().timestamp_millis(),
            task_groups,
            tags,
            todos,
        })
    }

    /// 从 ZIP 中的 CSV 导入全部数据。
    pub fn import_from_csv(conn: &Connection, csv: &ZipCsvData) -> CoreResult<()> {
        let tx = conn.unchecked_transaction().ctx("开始 CSV 导入事务")?;
        import_groups(&tx, &csv.groups_csv)?;
        import_tags(&tx, &csv.tags_csv)?;
        import_todos(&tx, &csv.todos_csv)?;
        import_todo_tags(&tx, &csv.todo_tags_csv)?;
        import_steps(&tx, &csv.steps_csv)?;
        import_attachments(&tx, &csv.attachments_csv)?;
        tx.commit().ctx("提交 CSV 导入事务")?;
        Ok(())
    }

    /// 导入 JSON 导出数据。
    ///
    /// 保持旧版语义：任务组/标签按名称或 ID 跳过已存在项，任务按 ID 新增或更新。
    pub fn import_data(conn: &Connection, data: &ExportData) -> CoreResult<()> {
        let tx = conn.unchecked_transaction().ctx("开始 JSON 导入事务")?;
        for group in &data.task_groups {
            let exists: i64 = tx
                .query_row(
                    "SELECT COUNT(*) FROM task_groups WHERE name = ?1",
                    params![group.name],
                    |row| row.get(0),
                )
                .ctx("检查任务组是否存在")?;
            if exists > 0 {
                continue;
            }
            tx.execute(
                "INSERT INTO task_groups
                    (id, name, parent_id, icon, color, sort_order, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    group.id,
                    group.name,
                    group.parent_id,
                    group.icon,
                    group.color,
                    group.sort_order,
                    group.created_at,
                    group.updated_at,
                ],
            )
            .ctx("导入任务组")?;
        }

        for tag in &data.tags {
            let exists: i64 = tx
                .query_row(
                    "SELECT COUNT(*) FROM tags WHERE name = ?1",
                    params![tag.name],
                    |row| row.get(0),
                )
                .ctx("检查标签是否存在")?;
            if exists > 0 {
                continue;
            }
            tx.execute(
                "INSERT INTO tags (id, name, color, created_at) VALUES (?1, ?2, ?3, ?4)",
                params![tag.id, tag.name, tag.color, tag.created_at],
            )
            .ctx("导入标签")?;
        }

        for todo in &data.todos {
            let exists: i64 = tx
                .query_row(
                    "SELECT COUNT(*) FROM todos WHERE id = ?1",
                    params![todo.id],
                    |row| row.get(0),
                )
                .ctx("检查任务是否存在")?;
            if exists > 0 {
                tx.execute(
                    "UPDATE todos SET
                        title = ?1, description = ?2, status = ?3, priority = ?4,
                        group_id = ?5, assignee = ?6, start_date = ?7, due_date = ?8,
                        completed_at = ?9, updated_at = ?10
                     WHERE id = ?11",
                    params![
                        todo.title,
                        todo.description,
                        todo.status.as_i32(),
                        todo.priority,
                        todo.group_id,
                        todo.assignee,
                        todo.start_date,
                        todo.due_date,
                        todo.completed_at,
                        todo.updated_at,
                        todo.id,
                    ],
                )
                .ctx("更新导入任务")?;
            } else {
                tx.execute(
                    "INSERT INTO todos
                        (id, title, description, status, priority, group_id, assignee,
                         start_date, due_date, completed_at, created_at, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                    params![
                        todo.id,
                        todo.title,
                        todo.description,
                        todo.status.as_i32(),
                        todo.priority,
                        todo.group_id,
                        todo.assignee,
                        todo.start_date,
                        todo.due_date,
                        todo.completed_at,
                        todo.created_at,
                        todo.updated_at,
                    ],
                )
                .ctx("插入导入任务")?;
            }

            if let Some(tags) = todo.tags.as_ref() {
                tx.execute("DELETE FROM todo_tags WHERE todo_id = ?1", params![todo.id])
                    .ctx("清除导入任务旧标签")?;
                for tag in tags {
                    tx.execute(
                        "INSERT INTO todo_tags (todo_id, tag_id) VALUES (?1, ?2)",
                        params![todo.id, tag.id],
                    )
                    .ctx("写入导入任务标签")?;
                }
            }
        }

        tx.commit().ctx("提交 JSON 导入事务")?;
        Ok(())
    }

    /// 清空全部业务表（附件文件由服务层删除）。
    pub fn clear_all(conn: &Connection) -> CoreResult<()> {
        let tx = conn.unchecked_transaction().ctx("开始清空数据事务")?;
        tx.execute("DELETE FROM todo_tags", [])
            .ctx("清空任务标签关联")?;
        tx.execute("DELETE FROM todo_steps", [])
            .ctx("清空任务步骤")?;
        tx.execute("DELETE FROM attachments", [])
            .ctx("清空附件记录")?;
        tx.execute("DELETE FROM todos", []).ctx("清空任务")?;
        tx.execute("DELETE FROM tags", []).ctx("清空标签")?;
        tx.execute("DELETE FROM task_groups", [])
            .ctx("清空任务组")?;
        tx.commit().ctx("提交清空数据事务")?;
        Ok(())
    }
}

/// 导入任务组：先以根组插入，再恢复父子关系。
fn import_groups(tx: &Transaction<'_>, csv_text: &str) -> CoreResult<()> {
    if csv_text.is_empty() {
        return Ok(());
    }
    let mut reader = csv::Reader::from_reader(csv_text.as_bytes());
    let mut rows = Vec::new();
    for record in reader.records() {
        let record = record.map_err(|source| CoreError::Csv {
            context: "读取任务组 CSV".to_string(),
            source,
        })?;
        rows.push(parse_task_group_csv(&record)?);
    }
    for (id, name, _parent_id, icon, color, sort_order, created_at, updated_at) in &rows {
        let exists: i64 = tx
            .query_row(
                "SELECT COUNT(*) FROM task_groups WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )
            .ctx("检查导入任务组是否存在")?;
        if exists > 0 {
            continue;
        }
        tx.execute(
            "INSERT INTO task_groups
                (id, name, parent_id, icon, color, sort_order, created_at, updated_at)
             VALUES (?1, ?2, NULL, ?3, ?4, ?5, ?6, ?7)",
            params![id, name, icon, color, sort_order, created_at, updated_at],
        )
        .ctx("插入导入任务组")?;
    }
    for (_id, _name, parent_id, _icon, _color, _sort, _created, _updated) in &rows {
        if let Some(parent_id) = parent_id {
            tx.execute(
                "UPDATE task_groups SET parent_id = ?1 WHERE id = ?2",
                params![parent_id, _id],
            )
            .ctx("恢复导入任务组父子关系")?;
        }
    }
    Ok(())
}

/// 导入标签。
fn import_tags(tx: &Transaction<'_>, csv_text: &str) -> CoreResult<()> {
    if csv_text.is_empty() {
        return Ok(());
    }
    let mut reader = csv::Reader::from_reader(csv_text.as_bytes());
    for record in reader.records() {
        let record = record.map_err(|source| CoreError::Csv {
            context: "读取标签 CSV".to_string(),
            source,
        })?;
        let (id, name, color, created_at) = parse_tag_csv(&record)?;
        let exists: i64 = tx
            .query_row(
                "SELECT COUNT(*) FROM tags WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )
            .ctx("检查导入标签是否存在")?;
        if exists > 0 {
            continue;
        }
        tx.execute(
            "INSERT INTO tags (id, name, color, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![id, name, color, created_at],
        )
        .ctx("插入导入标签")?;
    }
    Ok(())
}

/// 导入任务。
fn import_todos(tx: &Transaction<'_>, csv_text: &str) -> CoreResult<()> {
    if csv_text.is_empty() {
        return Ok(());
    }
    let mut reader = csv::Reader::from_reader(csv_text.as_bytes());
    for record in reader.records() {
        let record = record.map_err(|source| CoreError::Csv {
            context: "读取任务 CSV".to_string(),
            source,
        })?;
        let (
            id,
            title,
            description,
            status_value,
            priority_value,
            group_id,
            assignee,
            start_date,
            due_date,
            completed_at,
            created_at,
            updated_at,
        ) = parse_todo_csv(&record)?;
        let status_value = TodoStatus::from_i32(status_value).as_i32();
        let exists: i64 = tx
            .query_row(
                "SELECT COUNT(*) FROM todos WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )
            .ctx("检查导入任务是否存在")?;
        if exists > 0 {
            tx.execute(
                "UPDATE todos SET
                    title = ?1, description = ?2, status = ?3, priority = ?4,
                    group_id = ?5, assignee = ?6, start_date = ?7, due_date = ?8,
                    completed_at = ?9, updated_at = ?10
                 WHERE id = ?11",
                params![
                    title,
                    description,
                    status_value,
                    priority_value,
                    group_id,
                    assignee,
                    start_date,
                    due_date,
                    completed_at,
                    updated_at,
                    id,
                ],
            )
            .ctx("更新导入任务")?;
        } else {
            tx.execute(
                "INSERT INTO todos
                    (id, title, description, status, priority, group_id, assignee,
                     start_date, due_date, completed_at, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                params![
                    id,
                    title,
                    description,
                    status_value,
                    priority_value,
                    group_id,
                    assignee,
                    start_date,
                    due_date,
                    completed_at,
                    created_at,
                    updated_at,
                ],
            )
            .ctx("插入导入任务")?;
        }
    }
    Ok(())
}

/// 导入任务标签关联，成功后整体替换旧关联。
fn import_todo_tags(tx: &Transaction<'_>, csv_text: &str) -> CoreResult<()> {
    if csv_text.is_empty() {
        return Ok(());
    }
    let mut rows = Vec::new();
    let mut reader = csv::Reader::from_reader(csv_text.as_bytes());
    for record in reader.records() {
        let record = record.map_err(|source| CoreError::Csv {
            context: "读取任务标签关联 CSV".to_string(),
            source,
        })?;
        rows.push(parse_todo_tag_csv(&record)?);
    }
    tx.execute("DELETE FROM todo_tags", [])
        .ctx("清空旧任务标签关联")?;
    for (todo_id, tag_id) in rows {
        tx.execute(
            "INSERT INTO todo_tags (todo_id, tag_id) VALUES (?1, ?2)",
            params![todo_id, tag_id],
        )
        .ctx("插入导入任务标签关联")?;
    }
    Ok(())
}

/// 导入步骤；仅当包内包含步骤表时替换。
fn import_steps(tx: &Transaction<'_>, csv_text: &str) -> CoreResult<()> {
    if csv_text.is_empty() {
        return Ok(());
    }
    let mut rows = Vec::new();
    let mut reader = csv::Reader::from_reader(csv_text.as_bytes());
    for record in reader.records() {
        let record = record.map_err(|source| CoreError::Csv {
            context: "读取步骤 CSV".to_string(),
            source,
        })?;
        rows.push(parse_step_csv(&record)?);
    }
    tx.execute("DELETE FROM todo_steps", []).ctx("清空旧步骤")?;
    for (id, todo_id, title, is_completed, sort_order, created_at) in rows {
        tx.execute(
            "INSERT INTO todo_steps
                (id, todo_id, title, is_completed, sort_order, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                id,
                todo_id,
                title,
                i64::from(is_completed),
                sort_order,
                created_at
            ],
        )
        .ctx("插入导入步骤")?;
    }
    Ok(())
}

/// 导入附件记录；仅当包内包含附件表时替换。
fn import_attachments(tx: &Transaction<'_>, csv_text: &str) -> CoreResult<()> {
    if csv_text.is_empty() {
        return Ok(());
    }
    let mut rows = Vec::new();
    let mut reader = csv::Reader::from_reader(csv_text.as_bytes());
    for record in reader.records() {
        let record = record.map_err(|source| CoreError::Csv {
            context: "读取附件 CSV".to_string(),
            source,
        })?;
        rows.push(parse_attachment_csv(&record)?);
    }
    tx.execute("DELETE FROM attachments", [])
        .ctx("清空旧附件记录")?;
    for (id, todo_id, name, file_path, file_size, mime_type, created_at) in rows {
        tx.execute(
            "INSERT INTO attachments
                (id, todo_id, name, file_path, file_size, mime_type, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![id, todo_id, name, file_path, file_size, mime_type, created_at],
        )
        .ctx("插入导入附件记录")?;
    }
    Ok(())
}
