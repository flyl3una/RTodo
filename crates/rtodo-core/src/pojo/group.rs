//! 任务组相关请求对象。

use serde::Deserialize;

use crate::models::Patch;

/// 创建任务组请求。
#[derive(Debug, Clone, Deserialize)]
pub struct CreateGroupRequest {
    /// 名称。
    pub name: String,
    /// 父任务组。
    #[serde(default)]
    pub parent_id: Option<i64>,
    /// 图标。
    #[serde(default)]
    pub icon: Option<String>,
    /// 颜色。
    #[serde(default)]
    pub color: Option<String>,
}

/// 更新任务组请求。
///
/// `parent_id`、`icon`、`color` 支持 [`Patch::Clear`]。
#[derive(Debug, Clone, Deserialize)]
pub struct UpdateGroupRequest {
    /// 任务组 ID。
    pub id: i64,
    /// 名称；`None` 表示不修改。
    #[serde(default)]
    pub name: Option<String>,
    /// 父任务组补丁。
    #[serde(default)]
    pub parent_id: Patch<i64>,
    /// 图标补丁。
    #[serde(default)]
    pub icon: Patch<String>,
    /// 颜色补丁。
    #[serde(default)]
    pub color: Patch<String>,
}
