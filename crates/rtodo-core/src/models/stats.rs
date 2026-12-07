//! 统计与导出数据结构。

use serde::{Deserialize, Serialize};

use crate::models::{Tag, TaskGroup, Todo};

/// 总体任务统计。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TodoStats {
    /// 任务总数。
    pub total: i32,
    /// 待办数量。
    pub todo: i32,
    /// 进行中数量。
    pub in_progress: i32,
    /// 已完成数量。
    pub done: i32,
    /// 逾期数量。
    pub overdue: i32,
    /// 重要任务数量。
    pub marked: i32,
}

/// 按日期统计结果。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatsByDate {
    /// 本地日期字符串（`YYYY-MM-DD`）。
    pub date: String,
    /// 当天完成数量。
    pub completed: i32,
    /// 当天创建数量。
    pub created: i32,
}

/// 任务组统计。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupStats {
    /// 任务组 ID（字符串形式）。
    pub id: String,
    /// 任务组名称。
    pub name: String,
    /// 任务组颜色。
    pub color: String,
    /// 任务总数。
    pub total: i32,
    /// 已完成数量。
    pub done: i32,
}

/// 标签统计。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TagStats {
    /// 标签 ID（字符串形式）。
    pub id: String,
    /// 标签名称。
    pub name: String,
    /// 标签颜色。
    pub color: String,
    /// 使用次数。
    pub count: i32,
}

/// 完整导出数据结构（JSON 格式）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportData {
    /// 格式版本。
    pub version: String,
    /// 导出时间（毫秒时间戳）。
    pub exported_at: i64,
    /// 任务组列表。
    pub task_groups: Vec<TaskGroup>,
    /// 标签列表。
    pub tags: Vec<Tag>,
    /// 任务列表（含关联数据）。
    pub todos: Vec<Todo>,
}

/// 带任务详情的统计结果。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TodoStatsWithDetails {
    /// 任务总数。
    pub total: i32,
    /// 待办数量。
    pub todo: i32,
    /// 进行中数量。
    pub in_progress: i32,
    /// 已完成数量。
    pub done: i32,
    /// 待办任务明细。
    pub todos: Vec<Todo>,
    /// 进行中任务明细。
    pub in_progress_tasks: Vec<Todo>,
    /// 已完成任务明细。
    pub done_tasks: Vec<Todo>,
}
