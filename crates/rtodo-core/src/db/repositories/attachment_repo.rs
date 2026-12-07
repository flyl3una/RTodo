//! 附件仓库。

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};

use crate::error::{CoreError, CoreResult, SqlContext};
use crate::models::Attachment;

/// 附件仓库。
pub struct AttachmentRepository;

impl AttachmentRepository {
    /// 获取全部附件。
    pub fn list_all(conn: &Connection) -> CoreResult<Vec<Attachment>> {
        let mut stmt = conn
            .prepare(
                "SELECT id, todo_id, name, file_path, file_size, mime_type, created_at
                 FROM attachments ORDER BY todo_id ASC, created_at DESC",
            )
            .ctx("准备全部附件查询")?;
        let rows = stmt
            .query_map([], row_to_attachment)
            .ctx("执行全部附件查询")?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .ctx("解析全部附件")
    }

    /// 获取指定任务的附件。
    pub fn list_by_todo(conn: &Connection, todo_id: i64) -> CoreResult<Vec<Attachment>> {
        let mut stmt = conn
            .prepare(
                "SELECT id, todo_id, name, file_path, file_size, mime_type, created_at
                 FROM attachments WHERE todo_id = ?1 ORDER BY created_at DESC",
            )
            .ctx("准备任务附件查询")?;
        let rows = stmt
            .query_map(params![todo_id], row_to_attachment)
            .ctx("执行任务附件查询")?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .ctx("解析任务附件")
    }

    /// 按 ID 获取附件。
    pub fn get(conn: &Connection, id: i64) -> CoreResult<Option<Attachment>> {
        conn.query_row(
            "SELECT id, todo_id, name, file_path, file_size, mime_type, created_at
             FROM attachments WHERE id = ?1",
            params![id],
            row_to_attachment,
        )
        .optional()
        .ctx("查询附件")
    }

    /// 创建附件记录。
    pub fn create(
        conn: &Connection,
        todo_id: i64,
        name: &str,
        file_path: &str,
        file_size: i64,
        mime_type: Option<&str>,
    ) -> CoreResult<Attachment> {
        let now = Utc::now().timestamp_millis();
        conn.execute(
            "INSERT INTO attachments
                (todo_id, name, file_path, file_size, mime_type, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![todo_id, name, file_path, file_size, mime_type, now],
        )
        .ctx("插入附件")?;
        Ok(Attachment {
            id: conn.last_insert_rowid(),
            todo_id,
            name: name.to_string(),
            file_path: file_path.to_string(),
            file_size,
            mime_type: mime_type.map(str::to_string),
            created_at: now,
        })
    }

    /// 删除附件记录。
    pub fn delete(conn: &Connection, id: i64) -> CoreResult<()> {
        let affected = conn
            .execute("DELETE FROM attachments WHERE id = ?1", params![id])
            .ctx("删除附件记录")?;
        if affected == 0 {
            return Err(CoreError::not_found("附件", id.to_string()));
        }
        Ok(())
    }
}

fn row_to_attachment(row: &rusqlite::Row<'_>) -> rusqlite::Result<Attachment> {
    Ok(Attachment {
        id: row.get(0)?,
        todo_id: row.get(1)?,
        name: row.get(2)?,
        file_path: row.get(3)?,
        file_size: row.get::<_, Option<i64>>(4)?.unwrap_or(0),
        mime_type: row.get(5)?,
        created_at: row.get(6)?,
    })
}
