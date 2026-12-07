//! 数据路径迁移测试，覆盖 D-02 与 D-03。

use std::fs;

use rtodo_core::config::AppConfig;
use rtodo_core::pojo::{
    CreateTodoRequest, MigrateDataRequest, TodoFilter, UploadAttachmentRequest,
};
use rtodo_core::services::{attachment, data_path, todo};
use tempfile::TempDir;

#[test]
fn migrate_data_validates_target_and_keeps_source() {
    let temp = TempDir::new().expect("创建临时目录失败");
    let source_dir = temp.path().join("source-data");
    fs::create_dir_all(&source_dir).expect("创建源目录失败");
    let source = rtodo_core::db::Database::open_at(&source_dir).expect("打开源库失败");

    let created = todo::create(
        &source,
        &CreateTodoRequest {
            title: "迁移任务".to_string(),
            ..CreateTodoRequest::default()
        },
    )
    .expect("创建任务失败");
    let file = source_dir.join("attach.txt");
    fs::write(&file, b"migrate attachment").expect("写入附件失败");
    attachment::upload(
        &source,
        &UploadAttachmentRequest {
            todo_id: created.id,
            source_path: file.to_string_lossy().to_string(),
            name: Some("迁移附件.txt".to_string()),
        },
    )
    .expect("上传附件失败");

    let target_dir = temp.path().join("custom.data");
    fs::create_dir_all(&target_dir).expect("创建目标目录失败");
    fs::write(target_dir.join("keep.txt"), b"keep").expect("写入目标旧文件失败");

    let config_path = temp
        .path()
        .join("config")
        .join("com.rtodo.app")
        .join("config.json");
    let mut config = AppConfig::default();
    let outcome = data_path::migrate_data(
        &source,
        &mut config,
        &config_path,
        &MigrateDataRequest {
            new_path: target_dir.to_string_lossy().to_string(),
            keep_original: true,
        },
    )
    .expect("迁移数据失败");

    assert_eq!(outcome.target_dir, target_dir);
    assert!(outcome.source_preserved);
    assert!(!outcome.source_cleanup_required);
    assert!(source_dir.join("rtodo.db").is_file(), "源数据库应保留");

    let backup = outcome.backup_dir.expect("应创建目标备份");
    assert!(
        backup
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with("custom.data.bak-")),
        "备份目录名应基于 with_file_name: {}",
        backup.display()
    );
    assert!(backup.join("keep.txt").is_file());

    let migrated = rtodo_core::db::Database::open_at(&target_dir).expect("打开迁移后数据库失败");
    let todos = todo::list(&migrated, &TodoFilter::default()).expect("读取迁移后任务失败");
    assert_eq!(todos.len(), 1);
    assert!(target_dir.join("attachments").is_dir(), "附件目录应复制");

    let loaded = AppConfig::load(&config_path).expect("读取配置失败");
    assert_eq!(
        loaded.data_path.as_deref(),
        Some(target_dir.to_string_lossy().as_ref())
    );
}
