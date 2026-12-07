//! 导入导出服务。

use std::path::Path;

use crate::db::repositories::{
    AttachmentRepository, DataRepository, GroupRepository, StepRepository, TodoRepository,
};
use crate::db::Database;
use crate::error::{CoreResult, IoContext};
use crate::export::{build_export_zip, extract_attachments_from_zip, extract_csv_from_zip};
use crate::models::ExportData;
use crate::pojo::TodoFilter;

/// 导出全部数据为 CSV ZIP 包。
///
/// 包内包含 `tables/*.csv` 与 `data/attachments/**`，格式与旧版兼容。
pub fn export_csv_zip(db: &Database, path: &Path) -> CoreResult<()> {
    let (groups, tags, todos, steps, attachments, attachments_dir) = db.with_conn(|conn| {
        let groups = GroupRepository::list(conn)?;
        let tags = crate::db::repositories::TagRepository::list(conn)?;
        let todos = TodoRepository::list(conn, &TodoFilter::default())?;
        let steps = StepRepository::list_all(conn)?;
        let attachments = AttachmentRepository::list_all(conn)?;
        Ok((
            groups,
            tags,
            todos,
            steps,
            attachments,
            db.attachments_dir(),
        ))
    })?;

    let attachments_path = attachments_dir
        .exists()
        .then_some(attachments_dir.as_path());
    let zip = build_export_zip(
        &groups,
        &tags,
        &todos,
        &steps,
        &attachments,
        attachments_path,
    )?;

    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).io_ctx("创建导出目录", parent)?;
        }
    }
    std::fs::write(path, zip).io_ctx("写入导出 ZIP", path)?;
    Ok(())
}

/// 从 CSV ZIP 包导入数据。
///
/// 导入前校验必需表与表头；数据库写入在单个事务中完成，失败会回滚。
/// 附件解压失败只记录警告，不回滚已提交的数据库事务。
pub fn import_csv_zip(db: &Database, path: &Path) -> CoreResult<()> {
    let bytes = std::fs::read(path).io_ctx("读取导入 ZIP", path)?;
    let csv = extract_csv_from_zip(&bytes)?;
    db.with_conn(|conn| DataRepository::import_from_csv(conn, &csv))?;

    if !csv.attachments_csv.is_empty() {
        let attachments_dir = db.attachments_dir();
        if let Err(error) = extract_attachments_from_zip(&bytes, &attachments_dir) {
            tracing::warn!("附件解压失败（数据库已导入）: {error}");
        }
    }
    Ok(())
}

/// 导出全部数据为 JSON 结构。
pub fn export_all_json(db: &Database) -> CoreResult<ExportData> {
    db.with_conn(DataRepository::export_all)
}

/// 导入 JSON 结构数据。
pub fn import_json(db: &Database, data: &ExportData) -> CoreResult<()> {
    db.with_conn(|conn| DataRepository::import_data(conn, data))
}

/// 清空全部数据并删除附件文件。
///
/// 修复 D-12：附件目录会被整体删除并重新创建，确保磁盘不残留旧文件。
pub fn clear_all_data(db: &Database) -> CoreResult<()> {
    let attachments_dir = db.attachments_dir();
    db.with_conn(DataRepository::clear_all)?;

    if attachments_dir.exists() {
        std::fs::remove_dir_all(&attachments_dir).io_ctx("删除附件目录", &attachments_dir)?;
    }
    std::fs::create_dir_all(&attachments_dir).io_ctx("重建附件目录", &attachments_dir)?;
    Ok(())
}
