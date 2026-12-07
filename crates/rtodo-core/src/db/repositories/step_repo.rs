//! 任务步骤仓库。

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};

use crate::error::{CoreError, CoreResult, SqlContext};
use crate::models::TodoStep;

/// 步骤仓库。
pub struct StepRepository;

impl StepRepository {
    /// 获取全部步骤。
    pub fn list_all(conn: &Connection) -> CoreResult<Vec<TodoStep>> {
        let mut stmt = conn
            .prepare(
                "SELECT id, todo_id, title, is_completed, sort_order, created_at
                 FROM todo_steps ORDER BY todo_id ASC, sort_order ASC",
            )
            .ctx("准备全部步骤查询")?;
        let rows = stmt.query_map([], row_to_step).ctx("执行全部步骤查询")?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .ctx("解析全部步骤")
    }

    /// 获取指定任务的步骤。
    pub fn list_by_todo(conn: &Connection, todo_id: i64) -> CoreResult<Vec<TodoStep>> {
        let mut stmt = conn
            .prepare(
                "SELECT id, todo_id, title, is_completed, sort_order, created_at
                 FROM todo_steps WHERE todo_id = ?1 ORDER BY sort_order ASC",
            )
            .ctx("准备任务步骤查询")?;
        let rows = stmt
            .query_map(params![todo_id], row_to_step)
            .ctx("执行任务步骤查询")?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .ctx("解析任务步骤")
    }

    /// 按 ID 获取步骤。
    pub fn get(conn: &Connection, id: i64) -> CoreResult<Option<TodoStep>> {
        conn.query_row(
            "SELECT id, todo_id, title, is_completed, sort_order, created_at
             FROM todo_steps WHERE id = ?1",
            params![id],
            row_to_step,
        )
        .optional()
        .ctx("查询步骤")
    }

    /// 创建步骤；未指定排序值时追加到末尾。
    pub fn create(
        conn: &Connection,
        todo_id: i64,
        title: &str,
        sort_order: Option<i32>,
    ) -> CoreResult<TodoStep> {
        let sort_order = match sort_order {
            Some(value) => value,
            None => conn
                .query_row(
                    "SELECT COALESCE(MAX(sort_order), 0) + 10 FROM todo_steps WHERE todo_id = ?1",
                    params![todo_id],
                    |row| row.get(0),
                )
                .ctx("计算步骤排序值")?,
        };
        let now = Utc::now().timestamp_millis();
        conn.execute(
            "INSERT INTO todo_steps (todo_id, title, is_completed, sort_order, created_at)
             VALUES (?1, ?2, 0, ?3, ?4)",
            params![todo_id, title, sort_order, now],
        )
        .ctx("插入步骤")?;
        Ok(TodoStep {
            id: conn.last_insert_rowid(),
            todo_id,
            title: title.to_string(),
            is_completed: false,
            sort_order,
            created_at: now,
        })
    }

    /// 切换步骤完成状态。
    pub fn toggle(conn: &Connection, id: i64) -> CoreResult<TodoStep> {
        let current: i64 = conn
            .query_row(
                "SELECT is_completed FROM todo_steps WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )
            .optional()
            .ctx("查询步骤状态")?
            .ok_or_else(|| CoreError::not_found("步骤", id.to_string()))?;
        let next = if current == 0 { 1 } else { 0 };
        conn.execute(
            "UPDATE todo_steps SET is_completed = ?1 WHERE id = ?2",
            params![next, id],
        )
        .ctx("切换步骤状态")?;
        Self::get(conn, id)?.ok_or_else(|| CoreError::not_found("步骤", id.to_string()))
    }

    /// 更新步骤字段。
    pub fn update(
        conn: &Connection,
        id: i64,
        title: Option<&str>,
        is_completed: Option<bool>,
        sort_order: Option<i32>,
    ) -> CoreResult<TodoStep> {
        let existing =
            Self::get(conn, id)?.ok_or_else(|| CoreError::not_found("步骤", id.to_string()))?;
        let new_title = title.unwrap_or(existing.title.as_str());
        let new_completed = is_completed.unwrap_or(existing.is_completed);
        let new_sort_order = sort_order.unwrap_or(existing.sort_order);
        let affected = conn
            .execute(
                "UPDATE todo_steps SET title = ?1, is_completed = ?2, sort_order = ?3 WHERE id = ?4",
                params![new_title, i64::from(new_completed), new_sort_order, id],
            )
            .ctx("更新步骤")?;
        if affected == 0 {
            return Err(CoreError::not_found("步骤", id.to_string()));
        }
        Ok(TodoStep {
            id,
            todo_id: existing.todo_id,
            title: new_title.to_string(),
            is_completed: new_completed,
            sort_order: new_sort_order,
            created_at: existing.created_at,
        })
    }

    /// 删除步骤。
    pub fn delete(conn: &Connection, id: i64) -> CoreResult<()> {
        let affected = conn
            .execute("DELETE FROM todo_steps WHERE id = ?1", params![id])
            .ctx("删除步骤")?;
        if affected == 0 {
            return Err(CoreError::not_found("步骤", id.to_string()));
        }
        Ok(())
    }
}

fn row_to_step(row: &rusqlite::Row<'_>) -> rusqlite::Result<TodoStep> {
    Ok(TodoStep {
        id: row.get(0)?,
        todo_id: row.get(1)?,
        title: row.get(2)?,
        is_completed: row.get::<_, i64>(3)? != 0,
        sort_order: row.get(4)?,
        created_at: row.get(5)?,
    })
}
