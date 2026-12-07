//! 将实体导出为 CSV 字节流。
//!
//! 列顺序必须与旧版保持一致，避免破坏历史导入包兼容性。

use std::path::PathBuf;

use crate::error::{CoreError, CoreResult};
use crate::models::{Attachment, Tag, TaskGroup, Todo, TodoStep};

/// 导出任务组 CSV。
pub fn export_groups_to_csv(groups: &[TaskGroup]) -> CoreResult<Vec<u8>> {
    let mut writer = CsvBuffer::new();
    writer.header(&[
        "id",
        "name",
        "parent_id",
        "icon",
        "color",
        "sort_order",
        "created_at",
        "updated_at",
    ])?;
    for group in groups {
        writer.record(&[
            group.id.to_string(),
            group.name.clone(),
            optional_number(group.parent_id),
            group.icon.clone().unwrap_or_default(),
            group.color.clone().unwrap_or_default(),
            group.sort_order.to_string(),
            group.created_at.to_string(),
            group.updated_at.to_string(),
        ])?;
    }
    writer.finish()
}

/// 导出标签 CSV。
pub fn export_tags_to_csv(tags: &[Tag]) -> CoreResult<Vec<u8>> {
    let mut writer = CsvBuffer::new();
    writer.header(&["id", "name", "color", "created_at"])?;
    for tag in tags {
        writer.record(&[
            tag.id.to_string(),
            tag.name.clone(),
            tag.color.clone(),
            tag.created_at.to_string(),
        ])?;
    }
    writer.finish()
}

/// 导出任务 CSV。
pub fn export_todos_to_csv(todos: &[Todo]) -> CoreResult<Vec<u8>> {
    let mut writer = CsvBuffer::new();
    writer.header(&[
        "id",
        "title",
        "description",
        "status",
        "priority",
        "group_id",
        "assignee",
        "start_date",
        "due_date",
        "completed_at",
        "created_at",
        "updated_at",
    ])?;
    for todo in todos {
        writer.record(&[
            todo.id.to_string(),
            todo.title.clone(),
            todo.description.clone().unwrap_or_default(),
            todo.status.as_i32().to_string(),
            todo.priority.to_string(),
            optional_number(todo.group_id),
            todo.assignee.clone().unwrap_or_default(),
            optional_number(todo.start_date),
            optional_number(todo.due_date),
            optional_number(todo.completed_at),
            todo.created_at.to_string(),
            todo.updated_at.to_string(),
        ])?;
    }
    writer.finish()
}

/// 导出任务标签关联 CSV。
pub fn export_todo_tags_to_csv(todos: &[Todo]) -> CoreResult<Vec<u8>> {
    let mut writer = CsvBuffer::new();
    writer.header(&["todo_id", "tag_id"])?;
    for todo in todos {
        if let Some(tags) = todo.tags.as_ref() {
            for tag in tags {
                writer.record(&[todo.id.to_string(), tag.id.to_string()])?;
            }
        }
    }
    writer.finish()
}

/// 导出步骤 CSV。
pub fn export_steps_to_csv(steps: &[TodoStep]) -> CoreResult<Vec<u8>> {
    let mut writer = CsvBuffer::new();
    writer.header(&[
        "id",
        "todo_id",
        "title",
        "is_completed",
        "sort_order",
        "created_at",
    ])?;
    for step in steps {
        writer.record(&[
            step.id.to_string(),
            step.todo_id.to_string(),
            step.title.clone(),
            if step.is_completed { "1" } else { "0" }.to_string(),
            step.sort_order.to_string(),
            step.created_at.to_string(),
        ])?;
    }
    writer.finish()
}

/// 导出附件 CSV。
pub fn export_attachments_to_csv(attachments: &[Attachment]) -> CoreResult<Vec<u8>> {
    let mut writer = CsvBuffer::new();
    writer.header(&[
        "id",
        "todo_id",
        "name",
        "file_path",
        "file_size",
        "mime_type",
        "created_at",
    ])?;
    for attachment in attachments {
        writer.record(&[
            attachment.id.to_string(),
            attachment.todo_id.to_string(),
            attachment.name.clone(),
            attachment.file_path.clone(),
            attachment.file_size.to_string(),
            attachment.mime_type.clone().unwrap_or_default(),
            attachment.created_at.to_string(),
        ])?;
    }
    writer.finish()
}

/// 可选数字的空字符串表示。
fn optional_number(value: Option<i64>) -> String {
    value.map(|number| number.to_string()).unwrap_or_default()
}

/// 内存 CSV 写入器。
struct CsvBuffer {
    writer: csv::Writer<Vec<u8>>,
}

impl CsvBuffer {
    fn new() -> Self {
        Self {
            writer: csv::Writer::from_writer(Vec::new()),
        }
    }

    fn header(&mut self, fields: &[&str]) -> CoreResult<()> {
        self.writer
            .write_record(fields)
            .map_err(|source| CoreError::Csv {
                context: "写入 CSV 表头".to_string(),
                source,
            })
    }

    fn record(&mut self, fields: &[String]) -> CoreResult<()> {
        self.writer
            .write_record(fields)
            .map_err(|source| CoreError::Csv {
                context: "写入 CSV 数据行".to_string(),
                source,
            })
    }

    fn finish(mut self) -> CoreResult<Vec<u8>> {
        self.writer.flush().map_err(|source| {
            CoreError::io("刷新 CSV 缓冲区", PathBuf::from("<memory>"), source)
        })?;
        self.writer.into_inner().map_err(|error| {
            CoreError::io(
                "完成 CSV 缓冲区",
                PathBuf::from("<memory>"),
                std::io::Error::new(error.error().kind(), error.error().to_string()),
            )
        })
    }
}
