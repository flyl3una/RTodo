//! 统计服务。

use crate::db::repositories::StatsRepository;
use crate::db::Database;
use crate::error::CoreResult;
use crate::models::{StatsByDate, TodoStats, TodoStatsWithDetails};
use crate::pojo::{GetStatsByDateRequest, GetStatsRequest, GetStatsWithDetailsRequest};

/// 获取总体统计。
pub fn get(db: &Database, request: &GetStatsRequest) -> CoreResult<TodoStats> {
    db.with_conn(|conn| StatsRepository::get_stats(conn, request.start_date, request.end_date))
}

/// 按日期统计，日期分桶使用本地时区。
pub fn by_date(db: &Database, request: &GetStatsByDateRequest) -> CoreResult<Vec<StatsByDate>> {
    db.with_conn(|conn| {
        StatsRepository::get_stats_by_date(
            conn,
            &request.range,
            request.start_date,
            request.end_date,
        )
    })
}

/// 获取带任务详情的统计，明细包含任务组、标签、步骤与附件。
pub fn with_details(
    db: &Database,
    request: &GetStatsWithDetailsRequest,
) -> CoreResult<TodoStatsWithDetails> {
    db.with_conn(|conn| {
        StatsRepository::get_stats_with_details(
            conn,
            request.start_date,
            request.end_date,
            request.group_ids.as_deref(),
            request.tag_ids.as_deref(),
            request.status_ids.as_deref(),
        )
    })
}
