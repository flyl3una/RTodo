//! 任务组仓库。

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};

use crate::error::{CoreError, CoreResult, SqlContext};
use crate::models::{defaults, Patch, TaskGroup};

/// 任务组仓库。
pub struct GroupRepository;

impl GroupRepository {
    /// 获取全部任务组，按排序值、名称升序。
    pub fn list(conn: &Connection) -> CoreResult<Vec<TaskGroup>> {
        let mut stmt = conn
            .prepare(
                "SELECT id, name, parent_id, icon, color, sort_order, created_at, updated_at
                 FROM task_groups
                 ORDER BY sort_order ASC, name ASC",
            )
            .ctx("准备任务组列表查询")?;
        let rows = stmt.query_map([], row_to_group).ctx("执行任务组列表查询")?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .ctx("解析任务组列表")
    }

    /// 按 ID 获取任务组。
    pub fn get(conn: &Connection, id: i64) -> CoreResult<Option<TaskGroup>> {
        conn.query_row(
            "SELECT id, name, parent_id, icon, color, sort_order, created_at, updated_at
             FROM task_groups WHERE id = ?1",
            params![id],
            row_to_group,
        )
        .optional()
        .ctx("查询任务组")
    }

    /// 创建任务组。
    pub fn create(
        conn: &Connection,
        name: &str,
        parent_id: Option<i64>,
        icon: Option<&str>,
        color: Option<&str>,
    ) -> CoreResult<TaskGroup> {
        let sort_order: i32 = conn
            .query_row(
                "SELECT COALESCE(MAX(sort_order), 0) + 10 FROM task_groups",
                [],
                |row| row.get(0),
            )
            .ctx("计算任务组排序值")?;
        let now = Utc::now().timestamp_millis();
        let icon = icon.unwrap_or(defaults::GROUP_ICON);
        let color = color.unwrap_or(defaults::GROUP_COLOR);
        conn.execute(
            "INSERT INTO task_groups
                (name, parent_id, icon, color, sort_order, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![name, parent_id, icon, color, sort_order, now, now],
        )
        .ctx("插入任务组")?;
        let id = conn.last_insert_rowid();
        Ok(TaskGroup {
            id,
            name: name.to_string(),
            parent_id,
            icon: Some(icon.to_string()),
            color: Some(color.to_string()),
            sort_order,
            created_at: now,
            updated_at: now,
        })
    }

    /// 更新任务组，支持清空父组、图标与颜色。
    pub fn update(
        conn: &Connection,
        id: i64,
        name: Option<&str>,
        parent_id: &Patch<i64>,
        icon: &Patch<String>,
        color: &Patch<String>,
    ) -> CoreResult<TaskGroup> {
        let existing =
            Self::get(conn, id)?.ok_or_else(|| CoreError::not_found("任务组", id.to_string()))?;
        let new_name = name.unwrap_or(existing.name.as_str());
        let new_parent_id = apply_patch(parent_id, existing.parent_id);
        let new_icon = apply_patch(icon, existing.icon.clone());
        let new_color = apply_patch(color, existing.color.clone());
        let now = Utc::now().timestamp_millis();
        let affected = conn
            .execute(
                "UPDATE task_groups
                 SET name = ?1, parent_id = ?2, icon = ?3, color = ?4, updated_at = ?5
                 WHERE id = ?6",
                params![new_name, new_parent_id, new_icon, new_color, now, id],
            )
            .ctx("更新任务组")?;
        if affected == 0 {
            return Err(CoreError::not_found("任务组", id.to_string()));
        }
        Ok(TaskGroup {
            id,
            name: new_name.to_string(),
            parent_id: new_parent_id,
            icon: new_icon,
            color: new_color,
            sort_order: existing.sort_order,
            created_at: existing.created_at,
            updated_at: now,
        })
    }

    /// 删除任务组，并先把关联任务的 `group_id` 置空。
    pub fn delete(conn: &Connection, id: i64) -> CoreResult<()> {
        let tx = conn.unchecked_transaction().ctx("开始删除任务组事务")?;
        tx.execute(
            "UPDATE todos SET group_id = NULL WHERE group_id = ?1",
            params![id],
        )
        .ctx("解除任务组关联")?;
        let affected = tx
            .execute("DELETE FROM task_groups WHERE id = ?1", params![id])
            .ctx("删除任务组")?;
        if affected == 0 {
            return Err(CoreError::not_found("任务组", id.to_string()));
        }
        tx.commit().ctx("提交删除任务组事务")?;
        Ok(())
    }
}

/// 将补丁应用到可选字段。
fn apply_patch<T: Clone>(patch: &Patch<T>, existing: Option<T>) -> Option<T> {
    match patch {
        Patch::Unchanged => existing,
        Patch::Clear => None,
        Patch::Set(value) => Some(value.clone()),
    }
}

fn row_to_group(row: &rusqlite::Row<'_>) -> rusqlite::Result<TaskGroup> {
    Ok(TaskGroup {
        id: row.get(0)?,
        name: row.get(1)?,
        parent_id: row.get(2)?,
        icon: row.get(3)?,
        color: row.get(4)?,
        sort_order: row.get(5)?,
        created_at: row.get(6)?,
        updated_at: row.get(7)?,
    })
}
