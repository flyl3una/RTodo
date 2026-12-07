//! 任务列表面板的下拉筛选选项。

use crate::state::{Group, Priority, Tag, TodoStatus};

/// 状态：全部。
pub(crate) const ALL_STATUS: &str = "全部状态";
/// 状态：待办。
const STATUS_TODO: &str = "待办";
/// 状态：进行中。
const STATUS_IN_PROGRESS: &str = "进行中";
/// 状态：已完成。
const STATUS_DONE: &str = "已完成";
/// 优先级：全部。
pub(crate) const ALL_PRIORITY: &str = "全部优先级";
/// 优先级：普通。
const PRIORITY_NORMAL: &str = "普通";
/// 优先级：重要。
const PRIORITY_IMPORTANT: &str = "重要";
/// 优先级：紧急。
const PRIORITY_URGENT: &str = "紧急";
/// 任务组：全部。
pub(crate) const ALL_GROUPS: &str = "全部任务组";
/// 标签：全部。
pub(crate) const ALL_TAGS: &str = "全部标签";

/// 状态下拉选项。
pub(crate) fn status_items() -> Vec<String> {
    vec![
        ALL_STATUS.to_string(),
        STATUS_TODO.to_string(),
        STATUS_IN_PROGRESS.to_string(),
        STATUS_DONE.to_string(),
    ]
}

/// 状态下拉值 → 筛选状态。
pub(crate) fn status_from(value: &str) -> Option<TodoStatus> {
    match value {
        STATUS_TODO => Some(TodoStatus::Todo),
        STATUS_IN_PROGRESS => Some(TodoStatus::InProgress),
        STATUS_DONE => Some(TodoStatus::Done),
        _ => None,
    }
}

/// 优先级下拉选项。
pub(crate) fn priority_items() -> Vec<String> {
    vec![
        ALL_PRIORITY.to_string(),
        PRIORITY_NORMAL.to_string(),
        PRIORITY_IMPORTANT.to_string(),
        PRIORITY_URGENT.to_string(),
    ]
}

/// 优先级下拉值 → 筛选优先级。
pub(crate) fn priority_from(value: &str) -> Option<Priority> {
    match value {
        PRIORITY_NORMAL => Some(Priority::Normal),
        PRIORITY_IMPORTANT => Some(Priority::Important),
        PRIORITY_URGENT => Some(Priority::Urgent),
        _ => None,
    }
}

/// 任务组下拉选项。
pub(crate) fn group_items(groups: &[Group]) -> Vec<String> {
    std::iter::once(ALL_GROUPS.to_string())
        .chain(groups.iter().map(|group| group.name.clone()))
        .collect()
}

/// 任务组下拉值 → 筛选 id。
pub(crate) fn group_from(value: &str, groups: &[Group]) -> Option<i64> {
    if value == ALL_GROUPS {
        return None;
    }
    groups
        .iter()
        .find(|group| group.name == value)
        .map(|group| group.id)
}

/// 标签下拉选项。
pub(crate) fn tag_items(tags: &[Tag]) -> Vec<String> {
    std::iter::once(ALL_TAGS.to_string())
        .chain(tags.iter().map(|tag| tag.name.clone()))
        .collect()
}

/// 标签下拉值 → 筛选 id 列表（单选）。
pub(crate) fn tag_from(value: &str, tags: &[Tag]) -> Vec<i64> {
    if value == ALL_TAGS {
        return Vec::new();
    }
    tags.iter()
        .find(|tag| tag.name == value)
        .map(|tag| vec![tag.id])
        .unwrap_or_default()
}
