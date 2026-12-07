//! 统计相关请求对象。

use serde::Deserialize;

/// 总体统计请求。
#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct GetStatsRequest {
    /// 时间范围起点。
    pub start_date: Option<i64>,
    /// 时间范围终点。
    pub end_date: Option<i64>,
}

/// 按日期统计请求。
#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct GetStatsByDateRequest {
    /// 范围：`day`、`week`、`month`；提供起止时间时忽略。
    pub range: String,
    /// 自定义起点。
    pub start_date: Option<i64>,
    /// 自定义终点。
    pub end_date: Option<i64>,
}

/// 带详情统计请求。
#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct GetStatsWithDetailsRequest {
    /// 时间范围起点。
    pub start_date: Option<i64>,
    /// 时间范围终点。
    pub end_date: Option<i64>,
    /// 任务组筛选。
    pub group_ids: Option<Vec<i64>>,
    /// 标签筛选。
    pub tag_ids: Option<Vec<i64>>,
    /// 状态筛选。
    pub status_ids: Option<Vec<i32>>,
}
