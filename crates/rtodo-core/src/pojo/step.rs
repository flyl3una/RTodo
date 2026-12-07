//! 步骤相关请求对象。

use serde::Deserialize;

/// 创建步骤请求。
#[derive(Debug, Clone, Deserialize)]
pub struct CreateStepRequest {
    /// 所属任务 ID。
    pub todo_id: i64,
    /// 步骤标题。
    pub title: String,
    /// 排序值；缺省时追加到末尾。
    #[serde(default)]
    pub sort_order: Option<i32>,
}

/// 更新步骤请求。
#[derive(Debug, Clone, Deserialize)]
pub struct UpdateStepRequest {
    /// 步骤 ID。
    pub id: i64,
    /// 标题；`None` 表示不修改。
    #[serde(default)]
    pub title: Option<String>,
    /// 完成状态；`None` 表示不修改。
    #[serde(default)]
    pub is_completed: Option<bool>,
    /// 排序值；`None` 表示不修改。
    #[serde(default)]
    pub sort_order: Option<i32>,
}
