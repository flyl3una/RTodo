//! 统计服务测试，重点覆盖本地时区分桶与明细关联加载。

mod common;

use chrono::{Duration, Local, NaiveDate, TimeZone};
use common::TestEnv;
use rtodo_core::pojo::{
    CreateGroupRequest, CreateStepRequest, CreateTagRequest, CreateTodoRequest,
    GetStatsByDateRequest, GetStatsRequest, GetStatsWithDetailsRequest,
};
use rtodo_core::services::{group, stats, step, tag, todo};

fn create_todo(env: &TestEnv, title: &str) -> rtodo_core::models::Todo {
    todo::create(
        &env.db,
        &CreateTodoRequest {
            title: title.to_string(),
            ..CreateTodoRequest::default()
        },
    )
    .expect("创建任务失败")
}

fn local_midnight(date: NaiveDate) -> i64 {
    let naive = date.and_hms_opt(0, 0, 0).expect("构造本地零点失败");
    Local
        .from_local_datetime(&naive)
        .earliest()
        .expect("解析本地零点失败")
        .timestamp_millis()
}

#[test]
fn stats_by_date_uses_local_timezone() {
    let env = TestEnv::new();
    let today = Local::now().date_naive();
    let yesterday = today - Duration::days(1);
    let first = create_todo(&env, "今天完成");
    let second = create_todo(&env, "昨天完成");

    let today_early = local_midnight(today) + 30 * 60 * 1000;
    let yesterday_late = local_midnight(yesterday) + 23 * 60 * 60 * 1000;
    {
        let conn = env.db.connection();
        conn.execute(
            "UPDATE todos SET completed_at = ?1 WHERE id = ?2",
            rusqlite::params![today_early, first.id],
        )
        .expect("更新完成时间失败");
        conn.execute(
            "UPDATE todos SET completed_at = ?1 WHERE id = ?2",
            rusqlite::params![yesterday_late, second.id],
        )
        .expect("更新完成时间失败");
    }

    let result = stats::by_date(
        &env.db,
        &GetStatsByDateRequest {
            range: "day".to_string(),
            start_date: None,
            end_date: None,
        },
    )
    .expect("按日统计失败");
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].date, today.format("%Y-%m-%d").to_string());
    assert_eq!(result[0].completed, 1, "今天凌晨完成的任务应计入今天");

    let week = stats::by_date(
        &env.db,
        &GetStatsByDateRequest {
            range: "week".to_string(),
            start_date: None,
            end_date: None,
        },
    )
    .expect("按周统计失败");
    assert_eq!(week.len(), 7);
    assert_eq!(
        week.last().expect("周统计为空").date,
        today.format("%Y-%m-%d").to_string()
    );
    assert_eq!(
        week.iter().map(|item| item.completed).sum::<i32>(),
        2,
        "昨天与今天各应命中一条"
    );
}

#[test]
fn stats_details_load_group_tags_and_steps() {
    let env = TestEnv::new();
    let group = group::create(
        &env.db,
        &CreateGroupRequest {
            name: "统计组".to_string(),
            parent_id: None,
            icon: None,
            color: None,
        },
    )
    .expect("创建任务组失败");
    let tag = tag::create(
        &env.db,
        &CreateTagRequest {
            name: "统计标签".to_string(),
            color: None,
        },
    )
    .expect("创建标签失败");
    let created = todo::create(
        &env.db,
        &CreateTodoRequest {
            title: "统计任务".to_string(),
            group_id: Some(group.id),
            tag_ids: Some(vec![tag.id]),
            ..CreateTodoRequest::default()
        },
    )
    .expect("创建任务失败");
    step::create(
        &env.db,
        &CreateStepRequest {
            todo_id: created.id,
            title: "统计步骤".to_string(),
            sort_order: None,
        },
    )
    .expect("创建步骤失败");

    let details =
        stats::with_details(&env.db, &GetStatsWithDetailsRequest::default()).expect("统计明细失败");
    let loaded = details
        .todos
        .iter()
        .find(|item| item.id == created.id)
        .expect("明细缺少任务");
    assert_eq!(
        loaded.group_info.as_ref().expect("缺少任务组信息").name,
        "统计组"
    );
    assert_eq!(loaded.tags.as_ref().map(Vec::len), Some(1));
    assert_eq!(loaded.steps.as_ref().map(Vec::len), Some(1));
}

#[test]
fn stats_count_marked_and_overdue() {
    let env = TestEnv::new();
    let now = chrono::Utc::now().timestamp_millis();
    todo::create(
        &env.db,
        &CreateTodoRequest {
            title: "逾期重要任务".to_string(),
            due_date: Some(now - 60_000),
            priority: Some(3),
            ..CreateTodoRequest::default()
        },
    )
    .expect("创建任务失败");

    let stats = stats::get(&env.db, &GetStatsRequest::default()).expect("总体统计失败");
    assert_eq!(stats.total, 1);
    assert_eq!(stats.todo, 1);
    assert_eq!(stats.marked, 1);
    assert_eq!(stats.overdue, 1);
}
