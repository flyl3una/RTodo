//! 标签仓库。

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};

use crate::error::{CoreError, CoreResult, SqlContext};
use crate::models::{defaults, Tag};

/// 标签仓库。
pub struct TagRepository;

impl TagRepository {
    /// 获取全部标签，按名称升序。
    pub fn list(conn: &Connection) -> CoreResult<Vec<Tag>> {
        let mut stmt = conn
            .prepare("SELECT id, name, color, created_at FROM tags ORDER BY name ASC")
            .ctx("准备标签列表查询")?;
        let rows = stmt.query_map([], row_to_tag).ctx("执行标签列表查询")?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .ctx("解析标签列表")
    }

    /// 按 ID 获取标签。
    pub fn get(conn: &Connection, id: i64) -> CoreResult<Option<Tag>> {
        conn.query_row(
            "SELECT id, name, color, created_at FROM tags WHERE id = ?1",
            params![id],
            row_to_tag,
        )
        .optional()
        .ctx("查询标签")
    }

    /// 创建标签。
    pub fn create(conn: &Connection, name: &str, color: Option<&str>) -> CoreResult<Tag> {
        let now = Utc::now().timestamp_millis();
        let color = color.unwrap_or(defaults::TAG_COLOR);
        conn.execute(
            "INSERT INTO tags (name, color, created_at) VALUES (?1, ?2, ?3)",
            params![name, color, now],
        )
        .ctx("插入标签")?;
        let id = conn.last_insert_rowid();
        Ok(Tag {
            id,
            name: name.to_string(),
            color: color.to_string(),
            created_at: now,
        })
    }

    /// 更新标签。
    pub fn update(
        conn: &Connection,
        id: i64,
        name: Option<&str>,
        color: Option<&str>,
    ) -> CoreResult<Tag> {
        let existing =
            Self::get(conn, id)?.ok_or_else(|| CoreError::not_found("标签", id.to_string()))?;
        let new_name = name.unwrap_or(existing.name.as_str());
        let new_color = color.unwrap_or(existing.color.as_str());
        let affected = conn
            .execute(
                "UPDATE tags SET name = ?1, color = ?2 WHERE id = ?3",
                params![new_name, new_color, id],
            )
            .ctx("更新标签")?;
        if affected == 0 {
            return Err(CoreError::not_found("标签", id.to_string()));
        }
        Ok(Tag {
            id,
            name: new_name.to_string(),
            color: new_color.to_string(),
            created_at: existing.created_at,
        })
    }

    /// 删除标签，并先删除任务标签关联。
    pub fn delete(conn: &Connection, id: i64) -> CoreResult<()> {
        let tx = conn.unchecked_transaction().ctx("开始删除标签事务")?;
        tx.execute("DELETE FROM todo_tags WHERE tag_id = ?1", params![id])
            .ctx("删除任务标签关联")?;
        let affected = tx
            .execute("DELETE FROM tags WHERE id = ?1", params![id])
            .ctx("删除标签")?;
        if affected == 0 {
            return Err(CoreError::not_found("标签", id.to_string()));
        }
        tx.commit().ctx("提交删除标签事务")?;
        Ok(())
    }
}

fn row_to_tag(row: &rusqlite::Row<'_>) -> rusqlite::Result<Tag> {
    Ok(Tag {
        id: row.get(0)?,
        name: row.get(1)?,
        color: row.get(2)?,
        created_at: row.get(3)?,
    })
}
