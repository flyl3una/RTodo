//! 标签相关请求对象。

use serde::Deserialize;

/// 创建标签请求。
#[derive(Debug, Clone, Deserialize)]
pub struct CreateTagRequest {
    /// 名称。
    pub name: String,
    /// 颜色。
    #[serde(default)]
    pub color: Option<String>,
}

/// 更新标签请求。
#[derive(Debug, Clone, Deserialize)]
pub struct UpdateTagRequest {
    /// 标签 ID。
    pub id: i64,
    /// 名称；`None` 表示不修改。
    #[serde(default)]
    pub name: Option<String>,
    /// 颜色；`None` 表示不修改。
    #[serde(default)]
    pub color: Option<String>,
}
