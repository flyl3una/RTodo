//! ZIP 导入导出测试。

mod common;

use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

use common::TestEnv;
use rtodo_core::pojo::{
    CreateGroupRequest, CreateStepRequest, CreateTagRequest, CreateTodoRequest, TodoFilter,
    UploadAttachmentRequest,
};
use rtodo_core::services::{attachment, export, group, step, tag, todo};

#[test]
fn export_zip_then_import_zip_roundtrip() {
    let source = TestEnv::new();
    let group = group::create(
        &source.db,
        &CreateGroupRequest {
            name: "导入导出组".to_string(),
            parent_id: None,
            icon: Some("📁".to_string()),
            color: Some("#123456".to_string()),
        },
    )
    .expect("创建任务组失败");
    let tag = tag::create(
        &source.db,
        &CreateTagRequest {
            name: "导入导出标签".to_string(),
            color: Some("#abcdef".to_string()),
        },
    )
    .expect("创建标签失败");
    let created = todo::create(
        &source.db,
        &CreateTodoRequest {
            title: "导入导出任务".to_string(),
            description: Some("描述".to_string()),
            group_id: Some(group.id),
            start_date: Some(1_000),
            due_date: Some(2_000),
            priority: Some(1),
            tag_ids: Some(vec![tag.id]),
        },
    )
    .expect("创建任务失败");
    step::create(
        &source.db,
        &CreateStepRequest {
            todo_id: created.id,
            title: "导出步骤".to_string(),
            sort_order: None,
        },
    )
    .expect("创建步骤失败");

    let attachment_source = source.dir().join("attachment.txt");
    fs::write(&attachment_source, b"attachment body").expect("写入附件源失败");
    attachment::upload(
        &source.db,
        &UploadAttachmentRequest {
            todo_id: created.id,
            source_path: attachment_source.to_string_lossy().to_string(),
            name: Some("附件.txt".to_string()),
        },
    )
    .expect("上传附件失败");

    let zip_path = source.dir().join("rtodo-export.zip");
    export::export_csv_zip(&source.db, &zip_path).expect("导出 ZIP 失败");
    assert!(zip_path.is_file());

    let target = TestEnv::new();
    export::import_csv_zip(&target.db, &zip_path).expect("导入 ZIP 失败");

    assert_eq!(group::list(&target.db).expect("读取任务组失败").len(), 1);
    assert_eq!(tag::list(&target.db).expect("读取标签失败").len(), 1);
    let todos = todo::list(&target.db, &TodoFilter::default()).expect("读取任务失败");
    assert_eq!(todos.len(), 1);
    let imported = &todos[0];
    assert_eq!(imported.title, "导入导出任务");
    assert_eq!(
        imported.group_info.as_ref().map(|g| g.name.as_str()),
        Some("导入导出组")
    );
    assert_eq!(imported.tags.as_ref().map(Vec::len), Some(1));
    assert_eq!(imported.steps.as_ref().map(Vec::len), Some(1));

    let attachments = attachment::list(&target.db, imported.id).expect("读取附件失败");
    assert_eq!(attachments.len(), 1);
    let stored = attachment::stored_path(&target.db, &attachments[0]);
    assert!(
        stored.is_file(),
        "导入后附件文件不存在: {}",
        stored.display()
    );
    assert_eq!(
        fs::read(&stored).expect("读取导入附件失败"),
        b"attachment body"
    );
}

#[test]
fn import_missing_required_table_does_not_wipe_existing_data() {
    let target = TestEnv::new();
    let existing = todo::create(
        &target.db,
        &CreateTodoRequest {
            title: "保留任务".to_string(),
            ..CreateTodoRequest::default()
        },
    )
    .expect("创建任务失败");

    let zip_path = target.dir().join("broken.zip");
    write_zip(
        &zip_path,
        &[(
            "tables/tags.csv",
            "id,name,color,created_at\n1,标签,#409EFF,1\n",
        )],
    );

    let error =
        export::import_csv_zip(&target.db, &zip_path).expect_err("缺少必需表的 ZIP 应导入失败");
    assert!(error.to_string().contains("缺少必需表"));

    let still_there = todo::get(&target.db, existing.id).expect("原有任务被清空");
    assert_eq!(still_there.title, "保留任务");
}

#[test]
fn import_invalid_header_does_not_wipe_existing_data() {
    let target = TestEnv::new();
    let existing = todo::create(
        &target.db,
        &CreateTodoRequest {
            title: "保留任务".to_string(),
            ..CreateTodoRequest::default()
        },
    )
    .expect("创建任务失败");

    let zip_path = target.dir().join("bad-header.zip");
    write_zip(
        &zip_path,
        &[
            (
                "tables/task_groups.csv",
                "id,name,parent_id,icon,color,sort_order,created_at,updated_at\n",
            ),
            ("tables/tags.csv", "id,name,color,created_at\n"),
            ("tables/todos.csv", "id,title,status\n1,错误表头,0\n"),
            ("tables/todo_tags.csv", "todo_id,tag_id\n"),
        ],
    );

    let error = export::import_csv_zip(&target.db, &zip_path).expect_err("表头不匹配应导入失败");
    assert!(error.to_string().contains("列数不足") || error.to_string().contains("应为"));
    assert!(todo::get(&target.db, existing.id).is_ok());
}

fn write_zip(path: &Path, entries: &[(&str, &str)]) {
    let file = File::create(path).expect("创建测试 ZIP 失败");
    let mut writer = zip::ZipWriter::new(file);
    let options: zip::write::FileOptions<()> =
        zip::write::FileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (name, content) in entries {
        writer
            .start_file(*name, options)
            .expect("创建 ZIP 条目失败");
        writer
            .write_all(content.as_bytes())
            .expect("写入 ZIP 条目失败");
    }
    writer.finish().expect("完成 ZIP 失败");
}
