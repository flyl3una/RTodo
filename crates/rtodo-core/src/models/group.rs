//! 任务组实体。

use serde::{Deserialize, Serialize};

/// 任务组。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskGroup {
    /// 主键。
    pub id: i64,
    /// 名称。
    pub name: String,
    /// 父任务组 ID。
    pub parent_id: Option<i64>,
    /// 图标（emoji 或字符串）。
    pub icon: Option<String>,
    /// 颜色（十六进制）。
    pub color: Option<String>,
    /// 排序值。
    pub sort_order: i32,
    /// 创建时间（毫秒时间戳）。
    pub created_at: i64,
    /// 更新时间（毫秒时间戳）。
    pub updated_at: i64,
}
