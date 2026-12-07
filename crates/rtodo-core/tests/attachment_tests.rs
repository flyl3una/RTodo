//! 附件与清空数据测试。

mod common;

use std::fs;

use common::TestEnv;
use rtodo_core::pojo::{CreateTodoRequest, UploadAttachmentRequest};
use rtodo_core::services::{attachment, export, todo};

fn create_todo(env: &TestEnv, title: &str) -> rtodo_core::models::Todo {
    todo::create(
        &env.db,
        &CreateTodoRequest {
            title: title.to_string(),
            ..CreateTodoRequest::default()
        },
    )
    .expect("创建任务失败")
}

#[test]
fn upload_download_and_delete_attachment() {
    let env = TestEnv::new();
    let created = create_todo(&env, "带附件任务");
    let source = env.dir().join("source.txt");
    fs::write(&source, b"hello attachment").expect("写入源文件失败");

    let uploaded = attachment::upload(
        &env.db,
        &UploadAttachmentRequest {
            todo_id: created.id,
            source_path: source.to_string_lossy().to_string(),
            name: Some("说明.txt".to_string()),
        },
    )
    .expect("上传附件失败");
    assert_eq!(uploaded.name, "说明.txt");
    assert_eq!(uploaded.file_size, 16);
    assert!(uploaded.file_path.starts_with("attachments/"));
    let stored = attachment::stored_path(&env.db, &uploaded);
    assert!(stored.is_file(), "附件文件未落盘: {}", stored.display());

    let target = env.dir().join("downloaded.txt");
    attachment::download(&env.db, uploaded.id, &target).expect("下载附件失败");
    assert_eq!(
        fs::read(&target).expect("读取下载文件失败"),
        b"hello attachment"
    );

    let list = attachment::list(&env.db, created.id).expect("查询附件失败");
    assert_eq!(list.len(), 1);

    attachment::delete(&env.db, uploaded.id).expect("删除附件失败");
    assert!(!stored.exists(), "删除附件后文件仍存在");
    assert!(attachment::list(&env.db, created.id)
        .expect("再次查询附件失败")
        .is_empty());
}

#[test]
fn upload_missing_source_returns_not_found() {
    let env = TestEnv::new();
    let created = create_todo(&env, "任务");
    let error = attachment::upload(
        &env.db,
        &UploadAttachmentRequest {
            todo_id: created.id,
            source_path: env.dir().join("missing.txt").to_string_lossy().to_string(),
            name: None,
        },
    )
    .expect_err("缺少源文件时应失败");
    assert!(error.to_string().contains("未找到"));
}

#[test]
fn clear_all_data_removes_attachment_files() {
    let env = TestEnv::new();
    let first = create_todo(&env, "任务一");
    let second = create_todo(&env, "任务二");
    for (todo_id, name) in [(first.id, "a.txt"), (second.id, "b.txt")] {
        let source = env.dir().join(name);
        fs::write(&source, b"data").expect("写入源文件失败");
        attachment::upload(
            &env.db,
            &UploadAttachmentRequest {
                todo_id,
                source_path: source.to_string_lossy().to_string(),
                name: Some(name.to_string()),
            },
        )
        .expect("上传附件失败");
    }
    let attachments_dir = env.db.attachments_dir();
    assert!(fs::read_dir(&attachments_dir)
        .expect("读取附件目录失败")
        .next()
        .is_some());

    export::clear_all_data(&env.db).expect("清空数据失败");

    let remaining = fs::read_dir(&attachments_dir)
        .expect("清空后读取附件目录失败")
        .count();
    assert_eq!(remaining, 0, "清空数据后附件文件应被删除");
    assert!(todo::list(&env.db, &Default::default())
        .expect("查询任务失败")
        .is_empty());
}
