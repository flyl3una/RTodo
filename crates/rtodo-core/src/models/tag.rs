//! 标签实体。

use serde::{Deserialize, Serialize};

/// 标签。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tag {
    /// 主键。
    pub id: i64,
    /// 名称（唯一）。
    pub name: String,
    /// 颜色（十六进制）。
    pub color: String,
    /// 创建时间（毫秒时间戳）。
    pub created_at: i64,
}
