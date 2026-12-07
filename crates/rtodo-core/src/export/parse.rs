//! CSV 记录解析。
//!
//! 列顺序与旧版导出包完全一致，保证历史 ZIP 可继续导入。

use crate::error::{CoreError, CoreResult};

/// 解析任务组记录，返回 `(id, name, parent_id, icon, color, sort_order, created_at, updated_at)`。
#[expect(
    clippy::type_complexity,
    reason = "返回元组与 CSV 列顺序一一对应，拆类型会降低与导出代码的可比性"
)]
pub fn parse_task_group_csv(
    record: &csv::StringRecord,
) -> CoreResult<(
    i64,
    String,
    Option<i64>,
    Option<String>,
    Option<String>,
    i32,
    i64,
    i64,
)> {
    let id = parse_required_i64(record, 0, "task_group.id")?;
    let name = required_string(record, 1, "task_group.name")?;
    let parent_id = optional_i64(record, 2);
    let icon = optional_string(record, 3);
    let color = optional_string(record, 4);
    let sort_order = optional_i32(record, 5).unwrap_or(0);
    let created_at = parse_required_i64(record, 6, "task_group.created_at")?;
    let updated_at = parse_required_i64(record, 7, "task_group.updated_at")?;
    Ok((
        id, name, parent_id, icon, color, sort_order, created_at, updated_at,
    ))
}

/// 解析标签记录，返回 `(id, name, color, created_at)`。
pub fn parse_tag_csv(record: &csv::StringRecord) -> CoreResult<(i64, String, String, i64)> {
    let id = parse_required_i64(record, 0, "tag.id")?;
    let name = required_string(record, 1, "tag.name")?;
    let color = required_string(record, 2, "tag.color")?;
    let created_at = parse_required_i64(record, 3, "tag.created_at")?;
    Ok((id, name, color, created_at))
}

/// 解析任务记录。
///
/// 返回 `(id, title, description, status, priority, group_id, assignee,
/// start_date, due_date, completed_at, created_at, updated_at)`。
#[allow(clippy::type_complexity)]
pub fn parse_todo_csv(
    record: &csv::StringRecord,
) -> CoreResult<(
    i64,
    String,
    Option<String>,
    i32,
    i32,
    Option<i64>,
    Option<String>,
    Option<i64>,
    Option<i64>,
    Option<i64>,
    i64,
    i64,
)> {
    let id = parse_required_i64(record, 0, "todo.id")?;
    let title = required_string(record, 1, "todo.title")?;
    let description = optional_string(record, 2);
    let status = parse_required_i32(record, 3, "todo.status")?;
    let priority = parse_required_i32(record, 4, "todo.priority")?;
    let group_id = optional_i64(record, 5);
    let assignee = optional_string(record, 6);
    let start_date = optional_i64(record, 7);
    let due_date = optional_i64(record, 8);
    let completed_at = optional_i64(record, 9);
    let created_at = parse_required_i64(record, 10, "todo.created_at")?;
    let updated_at = parse_required_i64(record, 11, "todo.updated_at")?;
    Ok((
        id,
        title,
        description,
        status,
        priority,
        group_id,
        assignee,
        start_date,
        due_date,
        completed_at,
        created_at,
        updated_at,
    ))
}

/// 解析任务标签关联记录，返回 `(todo_id, tag_id)`。
pub fn parse_todo_tag_csv(record: &csv::StringRecord) -> CoreResult<(i64, i64)> {
    let todo_id = parse_required_i64(record, 0, "todo_tag.todo_id")?;
    let tag_id = parse_required_i64(record, 1, "todo_tag.tag_id")?;
    Ok((todo_id, tag_id))
}

/// 解析步骤记录，返回 `(id, todo_id, title, is_completed, sort_order, created_at)`。
pub fn parse_step_csv(
    record: &csv::StringRecord,
) -> CoreResult<(i64, i64, String, bool, i32, i64)> {
    let id = parse_required_i64(record, 0, "step.id")?;
    let todo_id = parse_required_i64(record, 1, "step.todo_id")?;
    let title = required_string(record, 2, "step.title")?;
    let is_completed = parse_bool(record, 3, "step.is_completed")?;
    let sort_order = parse_required_i32(record, 4, "step.sort_order")?;
    let created_at = parse_required_i64(record, 5, "step.created_at")?;
    Ok((id, todo_id, title, is_completed, sort_order, created_at))
}

/// 解析附件记录，返回
/// `(id, todo_id, name, file_path, file_size, mime_type, created_at)`。
#[expect(
    clippy::type_complexity,
    reason = "返回元组与 CSV 列顺序一一对应，拆类型会降低与导出代码的可比性"
)]
pub fn parse_attachment_csv(
    record: &csv::StringRecord,
) -> CoreResult<(i64, i64, String, String, i64, Option<String>, i64)> {
    let id = parse_required_i64(record, 0, "attachment.id")?;
    let todo_id = parse_required_i64(record, 1, "attachment.todo_id")?;
    let name = required_string(record, 2, "attachment.name")?;
    let file_path = required_string(record, 3, "attachment.file_path")?;
    let file_size = parse_required_i64(record, 4, "attachment.file_size")?;
    let mime_type = optional_string(record, 5);
    let created_at = parse_required_i64(record, 6, "attachment.created_at")?;
    Ok((
        id, todo_id, name, file_path, file_size, mime_type, created_at,
    ))
}

fn value_at(record: &csv::StringRecord, index: usize) -> Option<&str> {
    record.get(index)
}

fn required_string(
    record: &csv::StringRecord,
    index: usize,
    field: &'static str,
) -> CoreResult<String> {
    value_at(record, index)
        .map(str::to_string)
        .ok_or_else(|| CoreError::validation(field, "CSV 缺少必需列"))
}

fn optional_string(record: &csv::StringRecord, index: usize) -> Option<String> {
    value_at(record, index)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn parse_required_i64(
    record: &csv::StringRecord,
    index: usize,
    field: &'static str,
) -> CoreResult<i64> {
    let value =
        value_at(record, index).ok_or_else(|| CoreError::validation(field, "CSV 缺少必需列"))?;
    value
        .parse::<i64>()
        .map_err(|_| CoreError::validation(field, format!("无法解析整数: {value}")))
}

fn parse_required_i32(
    record: &csv::StringRecord,
    index: usize,
    field: &'static str,
) -> CoreResult<i32> {
    let value =
        value_at(record, index).ok_or_else(|| CoreError::validation(field, "CSV 缺少必需列"))?;
    value
        .parse::<i32>()
        .map_err(|_| CoreError::validation(field, format!("无法解析整数: {value}")))
}

fn optional_i64(record: &csv::StringRecord, index: usize) -> Option<i64> {
    value_at(record, index)
        .filter(|value| !value.is_empty())
        .and_then(|value| value.parse::<i64>().ok())
}

fn optional_i32(record: &csv::StringRecord, index: usize) -> Option<i32> {
    value_at(record, index)
        .filter(|value| !value.is_empty())
        .and_then(|value| value.parse::<i32>().ok())
}

fn parse_bool(record: &csv::StringRecord, index: usize, field: &'static str) -> CoreResult<bool> {
    match value_at(record, index) {
        Some("1") => Ok(true),
        Some("0") | Some("") | None => Ok(false),
        Some(other) => Err(CoreError::validation(
            field,
            format!("布尔值只接受 0/1，实际为 {other}"),
        )),
    }
}
