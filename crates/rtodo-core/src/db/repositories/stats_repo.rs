//! 统计仓库。
//!
//! 修复 D-06：按日期分桶使用 [`chrono::Local`] 本地时区，而不是 UTC。
//! 修复 D-17：明细查询复用任务仓库的批量关联加载，包含 `group_info`。

use chrono::{Duration, Local, LocalResult, NaiveDate, TimeZone};
use rusqlite::{params_from_iter, Connection};

use crate::db::repositories::TodoRepository;
use crate::error::{CoreError, CoreResult, SqlContext};
use crate::models::constants::{priority, status};
use crate::models::{StatsByDate, Todo, TodoStats, TodoStatsWithDetails, TodoStatus};

/// 预定义统计范围：今天。
pub const RANGE_DAY: &str = "day";
/// 预定义统计范围：最近 7 天。
pub const RANGE_WEEK: &str = "week";
/// 预定义统计范围：最近 30 天。
pub const RANGE_MONTH: &str = "month";
/// 一周包含的天数。
const DAYS_PER_WEEK: i64 = 7;
/// 一个月统计包含的天数。
const DAYS_PER_MONTH: i64 = 30;
/// 自定义范围允许的最大天数，避免异常输入耗尽资源。
const MAX_CUSTOM_DAYS: i64 = 3660;
/// 统计日期输出格式。
pub const DATE_FORMAT: &str = "%Y-%m-%d";

/// 统计仓库。
pub struct StatsRepository;

impl StatsRepository {
    /// 获取总体统计。
    ///
    /// 时间字段与旧版保持一致：待办按 `created_at`、进行中按 `updated_at`、
    /// 已完成按 `completed_at`。
    pub fn get_stats(
        conn: &Connection,
        start_date: Option<i64>,
        end_date: Option<i64>,
    ) -> CoreResult<TodoStats> {
        let created = range_clause("created_at", start_date, end_date);
        let updated = range_clause("updated_at", start_date, end_date);
        let completed = range_clause("completed_at", start_date, end_date);

        let total = count(
            conn,
            &format!("SELECT COUNT(*) FROM todos WHERE 1 = 1{}", created.0),
            &created.1,
        )?;
        let todo = count(
            conn,
            &format!("SELECT COUNT(*) FROM todos WHERE status = ?1{}", created.0),
            &prepend(status::TODO, &created.1),
        )?;
        let in_progress = count(
            conn,
            &format!("SELECT COUNT(*) FROM todos WHERE status = ?1{}", updated.0),
            &prepend(status::IN_PROGRESS, &updated.1),
        )?;
        let done = count(
            conn,
            &format!(
                "SELECT COUNT(*) FROM todos WHERE status = ?1{}",
                completed.0
            ),
            &prepend(status::DONE, &completed.1),
        )?;
        let marked = count(
            conn,
            &format!(
                "SELECT COUNT(*) FROM todos WHERE priority >= ?1{}",
                created.0
            ),
            &prepend(priority::MARKED_THRESHOLD, &created.1),
        )?;

        let now = Local::now().timestamp_millis();
        let overdue = count(
            conn,
            &format!(
                "SELECT COUNT(*) FROM todos WHERE due_date < ?1 AND status != ?2{}",
                created.0
            ),
            &prepend_pair(now, status::DONE, &created.1),
        )?;

        Ok(TodoStats {
            total,
            todo,
            in_progress,
            done,
            overdue,
            marked,
        })
    }

    /// 按日期统计创建与完成数量。
    ///
    /// 修复 D-06：日期边界按本地时区计算，跨夏令时也不会使用固定 24 小时偏移。
    pub fn get_stats_by_date(
        conn: &Connection,
        range: &str,
        start_date: Option<i64>,
        end_date: Option<i64>,
    ) -> CoreResult<Vec<StatsByDate>> {
        let dates = resolve_dates(range, start_date, end_date)?;
        let mut result = Vec::with_capacity(dates.len());
        for date in dates {
            let (day_start, day_end) = local_day_bounds(date)?;
            let completed = count(
                conn,
                "SELECT COUNT(*) FROM todos WHERE completed_at >= ?1 AND completed_at < ?2",
                &[day_start, day_end],
            )?;
            let created = count(
                conn,
                "SELECT COUNT(*) FROM todos WHERE created_at >= ?1 AND created_at < ?2",
                &[day_start, day_end],
            )?;
            result.push(StatsByDate {
                date: date.format(DATE_FORMAT).to_string(),
                completed,
                created,
            });
        }
        Ok(result)
    }

    /// 获取带任务详情的统计，并加载完整关联数据。
    pub fn get_stats_with_details(
        conn: &Connection,
        start_date: Option<i64>,
        end_date: Option<i64>,
        group_ids: Option<&[i64]>,
        tag_ids: Option<&[i64]>,
        status_ids: Option<&[i32]>,
    ) -> CoreResult<TodoStatsWithDetails> {
        let created = range_clause("t.created_at", start_date, end_date);
        let updated = range_clause("t.updated_at", start_date, end_date);
        let completed_range = range_clause("t.completed_at", start_date, end_date);

        let group_clause = group_ids
            .filter(|ids| !ids.is_empty())
            .map(|ids| {
                (
                    format!(" AND t.group_id IN ({})", placeholders(ids.len())),
                    ids.to_vec(),
                )
            })
            .unwrap_or_default();
        let tag_clause = tag_ids
            .filter(|ids| !ids.is_empty())
            .map(|ids| {
                let conditions = ids
                    .iter()
                    .map(|_| {
                        "EXISTS (SELECT 1 FROM todo_tags tt \
                         WHERE tt.todo_id = t.id AND tt.tag_id = ?)"
                    })
                    .collect::<Vec<_>>()
                    .join(" OR ");
                (format!(" AND ({conditions})"), ids.to_vec())
            })
            .unwrap_or_default();
        let status_clause = status_ids
            .filter(|ids| !ids.is_empty())
            .map(|ids| {
                (
                    format!(" AND t.status IN ({})", placeholders(ids.len())),
                    ids.iter().map(|id| i64::from(*id)).collect::<Vec<_>>(),
                )
            })
            .unwrap_or_default();

        let todos = query_tasks(
            conn,
            status::TODO,
            &created,
            &group_clause,
            &tag_clause,
            &status_clause,
        )?;
        let in_progress_tasks = query_tasks(
            conn,
            status::IN_PROGRESS,
            &updated,
            &group_clause,
            &tag_clause,
            &status_clause,
        )?;
        let done_tasks = query_tasks(
            conn,
            status::DONE,
            &completed_range,
            &group_clause,
            &tag_clause,
            &status_clause,
        )?;

        let total = todos.len() + in_progress_tasks.len() + done_tasks.len();
        Ok(TodoStatsWithDetails {
            total: total as i32,
            todo: todos.len() as i32,
            in_progress: in_progress_tasks.len() as i32,
            done: done_tasks.len() as i32,
            todos,
            in_progress_tasks,
            done_tasks,
        })
    }
}

/// 时间条件与参数。
type Clause = (String, Vec<i64>);

/// 构建可空时间范围条件。
fn range_clause(column: &str, start: Option<i64>, end: Option<i64>) -> Clause {
    let mut sql = String::new();
    let mut values = Vec::new();
    if let Some(start) = start {
        sql.push_str(&format!(" AND {column} >= ?"));
        values.push(start);
    }
    if let Some(end) = end {
        sql.push_str(&format!(" AND {column} <= ?"));
        values.push(end);
    }
    (sql, values)
}

/// 在参数列表前插入单个值。
fn prepend(value: i32, rest: &[i64]) -> Vec<i64> {
    let mut values = Vec::with_capacity(rest.len() + 1);
    values.push(i64::from(value));
    values.extend_from_slice(rest);
    values
}

/// 在参数列表前插入两个值。
fn prepend_pair(first: i64, second: i32, rest: &[i64]) -> Vec<i64> {
    let mut values = Vec::with_capacity(rest.len() + 2);
    values.push(first);
    values.push(i64::from(second));
    values.extend_from_slice(rest);
    values
}

/// 执行计数查询。
fn count(conn: &Connection, sql: &str, values: &[i64]) -> CoreResult<i32> {
    let rows = params_from_iter(values.iter().copied());
    conn.query_row(sql, rows, |row| row.get(0))
        .ctx("执行统计计数")
}

/// 按状态查询任务明细。
fn query_tasks(
    conn: &Connection,
    status_value: i32,
    time: &Clause,
    group: &Clause,
    tag: &Clause,
    status_filter: &Clause,
) -> CoreResult<Vec<Todo>> {
    let sql = format!(
        "SELECT t.* FROM todos t WHERE t.status = ?1{}{}{}{} ORDER BY
            CASE WHEN t.status = {done} THEN 1 ELSE 0 END,
            CASE WHEN t.status != {done} THEN t.priority END DESC,
            CASE WHEN t.status != {done} THEN t.due_date END ASC,
            CASE WHEN t.status != {done} THEN t.created_at END DESC,
            t.completed_at DESC",
        time.0,
        group.0,
        tag.0,
        status_filter.0,
        done = status::DONE
    );

    let mut values: Vec<i64> = Vec::new();
    values.push(i64::from(status_value));
    values.extend_from_slice(&time.1);
    values.extend_from_slice(&group.1);
    values.extend_from_slice(&tag.1);
    values.extend_from_slice(&status_filter.1);

    let mut stmt = conn.prepare(&sql).ctx("准备统计明细查询")?;
    let rows = params_from_iter(values.iter().copied());
    let mapped = stmt.query_map(rows, row_to_todo).ctx("执行统计明细查询")?;
    let mut todos = mapped
        .collect::<rusqlite::Result<Vec<_>>>()
        .ctx("解析统计明细")?;
    TodoRepository::load_relations_batch(conn, &mut todos)?;
    Ok(todos)
}

/// 将查询行映射为任务实体。
fn row_to_todo(row: &rusqlite::Row<'_>) -> rusqlite::Result<Todo> {
    let status_value: i32 = row.get("status")?;
    Ok(Todo::from_row_values(
        row.get("id")?,
        row.get("title")?,
        row.get("description")?,
        TodoStatus::from_i32(status_value),
        row.get("priority")?,
        row.get::<_, Option<i64>>("starred")?.unwrap_or(0) != 0,
        row.get("group_id")?,
        row.get("assignee")?,
        row.get("start_date")?,
        row.get("due_date")?,
        row.get("completed_at")?,
        row.get("created_at")?,
        row.get("updated_at")?,
    ))
}

/// 计算统计使用的本地日期列表。
fn resolve_dates(
    range: &str,
    start_date: Option<i64>,
    end_date: Option<i64>,
) -> CoreResult<Vec<NaiveDate>> {
    if let (Some(start), Some(end)) = (start_date, end_date) {
        if end <= start {
            return Err(CoreError::validation(
                "date_range",
                "结束时间必须晚于开始时间",
            ));
        }
        let start_day = local_date_of(start)
            .ok_or_else(|| CoreError::validation("start_date", "开始时间无法转换为本地日期"))?;
        let mut dates = Vec::new();
        let mut current = start_day;
        while dates.len() < MAX_CUSTOM_DAYS as usize {
            let (day_start, _) = local_day_bounds(current)?;
            if day_start >= end {
                break;
            }
            dates.push(current);
            current = match current.succ_opt() {
                Some(next) => next,
                None => break,
            };
        }
        if dates.is_empty() {
            return Err(CoreError::validation(
                "date_range",
                "时间范围内没有有效日期",
            ));
        }
        return Ok(dates);
    }

    let today = Local::now().date_naive();
    let days = match range {
        RANGE_DAY => 1,
        RANGE_WEEK => DAYS_PER_WEEK,
        RANGE_MONTH => DAYS_PER_MONTH,
        _ => return Ok(Vec::new()),
    };
    let start = today - Duration::days(days - 1);
    let mut dates = Vec::with_capacity(days as usize);
    let mut current = start;
    for _ in 0..days {
        dates.push(current);
        current = match current.succ_opt() {
            Some(next) => next,
            None => break,
        };
    }
    Ok(dates)
}

/// 计算本地日期的起止毫秒时间戳（左闭右开）。
fn local_day_bounds(date: NaiveDate) -> CoreResult<(i64, i64)> {
    let start = local_midnight(date)?;
    let next = date
        .succ_opt()
        .ok_or_else(|| CoreError::validation("date", "日期超出可表示范围"))?;
    let end = local_midnight(next)?;
    Ok((start, end))
}

/// 将本地日期转换为当天 0 点的毫秒时间戳。
fn local_midnight(date: NaiveDate) -> CoreResult<i64> {
    let naive = date
        .and_hms_opt(0, 0, 0)
        .ok_or_else(|| CoreError::validation("date", "无法构造本地零点时间"))?;
    match Local.from_local_datetime(&naive) {
        LocalResult::Single(value) => Ok(value.timestamp_millis()),
        LocalResult::Ambiguous(first, _) => Ok(first.timestamp_millis()),
        LocalResult::None => {
            // 极少数时区在零点发生夏令时跳变，退化为当天 1 点。
            let shifted = naive + Duration::hours(1);
            Local
                .from_local_datetime(&shifted)
                .earliest()
                .map(|value| value.timestamp_millis())
                .ok_or_else(|| CoreError::validation("date", "无法解析本地零点时间"))
        }
    }
}

/// 将毫秒时间戳转换为本地日期。
fn local_date_of(timestamp: i64) -> Option<NaiveDate> {
    Local
        .timestamp_millis_opt(timestamp)
        .earliest()
        .map(|value| value.date_naive())
}

/// 生成占位符。
fn placeholders(count: usize) -> String {
    std::iter::repeat_n("?", count)
        .collect::<Vec<_>>()
        .join(", ")
}
