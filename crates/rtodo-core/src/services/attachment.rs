//! 附件服务：文件复制、删除与查询。

use std::path::{Path, PathBuf};

use uuid::Uuid;

use crate::config::ATTACHMENTS_DIR_NAME;
use crate::db::repositories::AttachmentRepository;
use crate::db::Database;
use crate::error::{CoreError, CoreResult, IoContext};
use crate::models::defaults::MAX_ATTACHMENT_BYTES;
use crate::models::Attachment;
use crate::pojo::UploadAttachmentRequest;

/// 获取指定任务的全部附件。
pub fn list(db: &Database, todo_id: i64) -> CoreResult<Vec<Attachment>> {
    db.with_conn(|conn| AttachmentRepository::list_by_todo(conn, todo_id))
}

/// 获取全部附件。
pub fn list_all(db: &Database) -> CoreResult<Vec<Attachment>> {
    db.with_conn(AttachmentRepository::list_all)
}

/// 获取单个附件。
pub fn get(db: &Database, id: i64) -> CoreResult<Attachment> {
    db.with_conn(|conn| {
        AttachmentRepository::get(conn, id)?
            .ok_or_else(|| CoreError::not_found("附件", id.to_string()))
    })
}

/// 上传附件：复制文件到数据目录并写入数据库记录。
pub fn upload(db: &Database, request: &UploadAttachmentRequest) -> CoreResult<Attachment> {
    let source = PathBuf::from(&request.source_path);
    if !source.is_file() {
        return Err(CoreError::not_found("源文件", request.source_path.clone()));
    }
    let metadata = std::fs::metadata(&source).io_ctx("读取附件元数据", &source)?;
    let size = i64::try_from(metadata.len())
        .map_err(|_| CoreError::validation("attachment.file_size", "文件大小超出可表示范围"))?;
    if size > MAX_ATTACHMENT_BYTES {
        return Err(CoreError::validation(
            "attachment.file_size",
            format!(
                "文件大小 {} 字节超过上限 {} 字节",
                size, MAX_ATTACHMENT_BYTES
            ),
        ));
    }

    let display_name = request
        .name
        .as_deref()
        .filter(|name| !name.trim().is_empty())
        .map(str::to_string)
        .or_else(|| {
            source
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
        })
        .ok_or_else(|| CoreError::validation("attachment.name", "无法确定附件名称"))?;

    let attachments_dir = db.attachments_dir();
    std::fs::create_dir_all(&attachments_dir).io_ctx("创建附件目录", &attachments_dir)?;
    let extension = source
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("");
    let stored_name = if extension.is_empty() {
        Uuid::new_v4().to_string()
    } else {
        format!("{}.{}", Uuid::new_v4(), extension)
    };
    let target = attachments_dir.join(&stored_name);
    std::fs::copy(&source, &target).io_ctx("复制附件文件", &target)?;

    let relative_path = format!("{ATTACHMENTS_DIR_NAME}/{stored_name}");
    let mime_type = mime_guess::from_path(&display_name)
        .first()
        .map(|mime| mime.to_string());

    let result = db.with_conn(|conn| {
        AttachmentRepository::create(
            conn,
            request.todo_id,
            &display_name,
            &relative_path,
            size,
            mime_type.as_deref(),
        )
    });
    if result.is_err() {
        let _ = std::fs::remove_file(&target);
    }
    result
}

/// 删除附件记录与物理文件。
pub fn delete(db: &Database, id: i64) -> CoreResult<()> {
    let attachment = get(db, id)?;
    db.with_conn(|conn| AttachmentRepository::delete(conn, id))?;
    let path = stored_path(db, &attachment);
    if path.exists() {
        if let Err(error) = std::fs::remove_file(&path) {
            tracing::warn!(
                "删除附件文件失败（数据库记录已删除）: {} - {error}",
                path.display()
            );
        }
    }
    Ok(())
}

/// 下载附件到目标路径。
pub fn download(db: &Database, id: i64, target_path: &Path) -> CoreResult<()> {
    let attachment = get(db, id)?;
    let source = stored_path(db, &attachment);
    if !source.is_file() {
        return Err(CoreError::not_found(
            "附件文件",
            source.to_string_lossy().to_string(),
        ));
    }
    if let Some(parent) = target_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).io_ctx("创建附件下载目录", parent)?;
        }
    }
    std::fs::copy(&source, target_path).io_ctx("复制附件到目标路径", target_path)?;
    Ok(())
}

/// 解析附件在磁盘上的绝对路径。
///
/// 数据库通常保存 `attachments/<uuid>.<ext>` 相对路径；若历史数据是绝对路径，
/// 直接使用原路径。
pub fn stored_path(db: &Database, attachment: &Attachment) -> PathBuf {
    let path = Path::new(&attachment.file_path);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        db.data_dir().join(path)
    }
}
