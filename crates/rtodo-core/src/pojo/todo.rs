//! 任务相关请求对象。

use serde::Deserialize;

use crate::models::{Patch, TodoStatus};

/// 创建任务请求。
#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct CreateTodoRequest {
    /// 标题。
    pub title: String,
    /// 描述。
    pub description: Option<String>,
    /// 所属任务组。
    pub group_id: Option<i64>,
    /// 开始时间（毫秒时间戳）。
    pub start_date: Option<i64>,
    /// 截止时间（毫秒时间戳）。
    pub due_date: Option<i64>,
    /// 优先级，缺省为 0。
    pub priority: Option<i32>,
    /// 标签 ID 列表。
    pub tag_ids: Option<Vec<i64>>,
}

/// 任务列表筛选条件。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TodoFilter {
    /// 任务组 ID 列表；空列表表示不筛选。
    pub group_ids: Option<Vec<i64>>,
    /// 标签 ID 列表；任务命中任一标签即可；空列表表示不筛选。
    pub tag_ids: Option<Vec<i64>>,
    /// 状态筛选。
    pub status: Option<i32>,
    /// 优先级筛选。
    pub priority: Option<i32>,
    /// 标题或描述关键字。
    pub search: Option<String>,
    /// 时间范围起点（毫秒时间戳）。
    pub start_date: Option<i64>,
    /// 时间范围终点（毫秒时间戳，开区间）。
    pub end_date: Option<i64>,
}

/// 旧版列表请求，保留单组/单标签字段以兼容旧调用方。
#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct GetTodosRequest {
    /// 单任务组筛选（旧字段）。
    pub group_id: Option<i64>,
    /// 单标签筛选（旧字段）。
    pub tag_id: Option<i64>,
    /// 多任务组筛选。
    pub group_ids: Option<Vec<i64>>,
    /// 多标签筛选。
    pub tag_ids: Option<Vec<i64>>,
    /// 状态筛选。
    pub status: Option<i32>,
    /// 关键字搜索。
    pub search: Option<String>,
    /// 优先级筛选。
    pub priority: Option<i32>,
    /// 时间范围起点。
    pub start_date: Option<i64>,
    /// 时间范围终点。
    pub end_date: Option<i64>,
}

impl GetTodosRequest {
    /// 合并新旧字段并转换为 [`TodoFilter`]。
    pub fn into_filter(self) -> TodoFilter {
        let group_ids = match (self.group_ids, self.group_id) {
            (Some(ids), _) => Some(ids),
            (None, Some(id)) => Some(vec![id]),
            (None, None) => None,
        };
        let tag_ids = match (self.tag_ids, self.tag_id) {
            (Some(ids), _) => Some(ids),
            (None, Some(id)) => Some(vec![id]),
            (None, None) => None,
        };
        TodoFilter {
            group_ids,
            tag_ids,
            status: self.status,
            priority: self.priority,
            search: self.search,
            start_date: self.start_date,
            end_date: self.end_date,
        }
    }
}

/// 更新任务请求。
///
/// 每个字段使用 [`Patch`] 明确表达“不更新 / 清空 / 设置”：
///
/// - `description`、`assignee`、`group_id`、`start_date`、`due_date`
///   支持 `Patch::Clear`；
/// - `title`、`status`、`priority` 为非空列，使用 `Patch::Clear`
///   会返回校验错误；
/// - `tag_ids` 为 `None` 时保持标签不变，`Some(vec![])` 表示清空标签。
#[derive(Debug, Clone, Deserialize)]
pub struct TodoUpdate {
    /// 任务 ID。
    pub id: i64,
    /// 标题补丁。
    #[serde(default)]
    pub title: Patch<String>,
    /// 描述补丁。
    #[serde(default)]
    pub description: Patch<String>,
    /// 状态补丁。
    #[serde(default)]
    pub status: Patch<TodoStatus>,
    /// 优先级补丁。
    #[serde(default)]
    pub priority: Patch<i32>,
    /// 星标补丁。
    #[serde(default)]
    pub starred: Patch<bool>,
    /// 任务组补丁。
    #[serde(default)]
    pub group_id: Patch<i64>,
    /// 负责人补丁。
    #[serde(default)]
    pub assignee: Patch<String>,
    /// 开始时间补丁。
    #[serde(default)]
    pub start_date: Patch<i64>,
    /// 截止时间补丁。
    #[serde(default)]
    pub due_date: Patch<i64>,
    /// 标签 ID 列表；`None` 表示不修改。
    #[serde(default)]
    pub tag_ids: Option<Vec<i64>>,
}

impl TodoUpdate {
    /// 创建仅包含 ID 的空更新。
    pub fn new(id: i64) -> Self {
        Self {
            id,
            title: Patch::Unchanged,
            description: Patch::Unchanged,
            status: Patch::Unchanged,
            priority: Patch::Unchanged,
            starred: Patch::Unchanged,
            group_id: Patch::Unchanged,
            assignee: Patch::Unchanged,
            start_date: Patch::Unchanged,
            due_date: Patch::Unchanged,
            tag_ids: None,
        }
    }
}

/// 更新任务状态请求。
#[derive(Debug, Clone, Deserialize)]
pub struct UpdateTodoStatusRequest {
    /// 任务 ID。
    pub id: i64,
    /// 新状态。
    pub status: TodoStatus,
}
