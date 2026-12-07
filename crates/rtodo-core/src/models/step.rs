//! 任务步骤实体。

use serde::{Deserialize, Serialize};

/// 任务执行步骤。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TodoStep {
    /// 主键。
    pub id: i64,
    /// 所属任务 ID。
    pub todo_id: i64,
    /// 步骤标题。
    pub title: String,
    /// 是否已完成。
    pub is_completed: bool,
    /// 排序值。
    pub sort_order: i32,
    /// 创建时间（毫秒时间戳）。
    pub created_at: i64,
}
