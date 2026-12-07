//! 任务实体与状态。

use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};

use crate::models::{Attachment, Tag, TaskGroup, TodoStep};

/// 任务状态，数据库中以整数存储。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize_repr, Deserialize_repr, Default)]
#[repr(i32)]
pub enum TodoStatus {
    /// 待办。
    #[default]
    Todo = 0,
    /// 进行中。
    InProgress = 1,
    /// 已完成。
    Done = 2,
}

impl TodoStatus {
    /// 从整数创建状态，未知值回退为 [`TodoStatus::Todo`]。
    pub fn from_i32(value: i32) -> Self {
        match value {
            0 => Self::Todo,
            1 => Self::InProgress,
            2 => Self::Done,
            _ => Self::Todo,
        }
    }

    /// 转换为数据库整数。
    pub fn as_i32(self) -> i32 {
        self as i32
    }

    /// 判断是否已完成。
    pub fn is_done(self) -> bool {
        matches!(self, Self::Done)
    }
}

/// 任务实体。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Todo {
    /// 主键。
    pub id: i64,
    /// 标题。
    pub title: String,
    /// 描述，可为空。
    pub description: Option<String>,
    /// 状态。
    pub status: TodoStatus,
    /// 优先级。
    pub priority: i32,
    /// 是否星标。
    #[serde(default)]
    pub starred: bool,
    /// 所属任务组 ID。
    pub group_id: Option<i64>,
    /// 负责人。
    pub assignee: Option<String>,
    /// 开始时间（毫秒时间戳）。
    pub start_date: Option<i64>,
    /// 截止时间（毫秒时间戳）。
    pub due_date: Option<i64>,
    /// 完成时间（毫秒时间戳）。
    pub completed_at: Option<i64>,
    /// 创建时间（毫秒时间戳）。
    pub created_at: i64,
    /// 更新时间（毫秒时间戳）。
    pub updated_at: i64,
    /// 关联标签，查询时批量加载。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<Tag>>,
    /// 执行步骤，查询时批量加载。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<Vec<TodoStep>>,
    /// 附件，查询时批量加载。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<Attachment>>,
    /// 所属任务组详情，查询时批量加载。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_info: Option<TaskGroup>,
}

impl Todo {
    /// 创建仅含数据库列、尚未加载关联数据的任务实体。
    #[expect(
        clippy::too_many_arguments,
        reason = "参数与 todos 表列一一对应，避免为行映射额外定义临时结构体"
    )]
    pub fn from_row_values(
        id: i64,
        title: String,
        description: Option<String>,
        status: TodoStatus,
        priority: i32,
        starred: bool,
        group_id: Option<i64>,
        assignee: Option<String>,
        start_date: Option<i64>,
        due_date: Option<i64>,
        completed_at: Option<i64>,
        created_at: i64,
        updated_at: i64,
    ) -> Self {
        Self {
            id,
            title,
            description,
            status,
            priority,
            starred,
            group_id,
            assignee,
            start_date,
            due_date,
            completed_at,
            created_at,
            updated_at,
            tags: None,
            steps: None,
            attachments: None,
            group_info: None,
        }
    }
}
