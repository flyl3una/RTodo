//! 任务服务测试。

mod common;

use common::TestEnv;
use rtodo_core::models::{constants::status, Patch, TodoStatus};
use rtodo_core::pojo::{
    CreateGroupRequest, CreateTagRequest, CreateTodoRequest, TodoFilter, TodoUpdate,
};
use rtodo_core::services::{group, tag, todo};

#[test]
fn todo_crud_and_clear_fields() {
    let env = TestEnv::new();
    let group = group::create(
        &env.db,
        &CreateGroupRequest {
            name: "工作".to_string(),
            parent_id: None,
            icon: None,
            color: None,
        },
    )
    .expect("创建任务组失败");
    let tag = tag::create(
        &env.db,
        &CreateTagRequest {
            name: "紧急".to_string(),
            color: None,
        },
    )
    .expect("创建标签失败");

    let created = todo::create(
        &env.db,
        &CreateTodoRequest {
            title: "写周报".to_string(),
            description: Some("本周总结".to_string()),
            group_id: Some(group.id),
            start_date: Some(1_000),
            due_date: Some(2_000),
            priority: Some(1),
            tag_ids: Some(vec![tag.id]),
        },
    )
    .expect("创建任务失败");
    assert_eq!(created.title, "写周报");
    assert_eq!(created.status, TodoStatus::Todo);
    assert_eq!(created.tags.as_ref().map(Vec::len), Some(1));

    let mut update = TodoUpdate::new(created.id);
    update.title = Patch::Set("写月报".to_string());
    update.description = Patch::Set("新描述".to_string());
    update.assignee = Patch::Set("张三".to_string());
    update.priority = Patch::Set(3);
    update.status = Patch::Set(TodoStatus::InProgress);
    update.group_id = Patch::Set(group.id);
    update.start_date = Patch::Set(3_000);
    update.due_date = Patch::Set(4_000);
    update.tag_ids = Some(Vec::new());
    let updated = todo::update(&env.db, &update).expect("更新任务失败");
    assert_eq!(updated.title, "写月报");
    assert_eq!(updated.assignee.as_deref(), Some("张三"));
    assert_eq!(updated.priority, 3);
    assert_eq!(updated.status, TodoStatus::InProgress);
    assert_eq!(updated.start_date, Some(3_000));
    assert_eq!(updated.due_date, Some(4_000));
    assert!(updated.tags.is_none(), "空标签列表应清空关联");

    let mut clear = TodoUpdate::new(created.id);
    clear.description = Patch::Clear;
    clear.assignee = Patch::Clear;
    clear.group_id = Patch::Clear;
    clear.start_date = Patch::Clear;
    clear.due_date = Patch::Clear;
    let cleared = todo::update(&env.db, &clear).expect("清空字段失败");
    assert!(cleared.description.is_none());
    assert!(cleared.assignee.is_none());
    assert!(cleared.group_id.is_none());
    assert!(cleared.start_date.is_none());
    assert!(cleared.due_date.is_none());
    assert!(cleared.group_info.is_none());

    let done =
        todo::update_status(&env.db, created.id, TodoStatus::Done).expect("更新完成状态失败");
    assert!(done.completed_at.is_some());
    let reopened =
        todo::update_status(&env.db, created.id, TodoStatus::Todo).expect("恢复待办失败");
    assert!(reopened.completed_at.is_none());

    todo::delete(&env.db, created.id).expect("删除任务失败");
    let error = todo::get(&env.db, created.id).expect_err("删除后不应再找到任务");
    assert!(error.to_string().contains("未找到"));
}

#[test]
fn date_range_filter_is_parenthesized_with_status() {
    let env = TestEnv::new();
    let make = |title: &str, status_value: TodoStatus, start: Option<i64>, due: Option<i64>| {
        todo::create(
            &env.db,
            &CreateTodoRequest {
                title: title.to_string(),
                description: None,
                group_id: None,
                start_date: start,
                due_date: due,
                priority: None,
                tag_ids: None,
            },
        )
        .and_then(|created| todo::update_status(&env.db, created.id, status_value))
        .expect("创建测试任务失败")
    };

    let inside = make("范围内待办", TodoStatus::Todo, Some(1_500), None);
    make("范围内已完成", TodoStatus::Done, None, Some(1_500));
    make("范围外待办", TodoStatus::Todo, None, Some(3_000));
    make("无日期待办", TodoStatus::Todo, None, None);

    let filter = TodoFilter {
        status: Some(status::TODO),
        start_date: Some(1_000),
        end_date: Some(2_000),
        ..TodoFilter::default()
    };
    let result = todo::list(&env.db, &filter).expect("筛选任务失败");
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].id, inside.id);
}

#[test]
fn todo_update_patch_deserializes_missing_null_and_value() {
    let update: TodoUpdate =
        serde_json::from_str(r#"{"id":7,"title":"新标题","description":null,"due_date":123}"#)
            .expect("反序列化 TodoUpdate 失败");
    assert_eq!(update.id, 7);
    assert_eq!(update.title, Patch::Set("新标题".to_string()));
    assert_eq!(update.description, Patch::Clear);
    assert_eq!(update.due_date, Patch::Set(123));
    assert_eq!(update.start_date, Patch::Unchanged);
    assert_eq!(update.group_id, Patch::Unchanged);
    assert!(update.tag_ids.is_none());
}

#[test]
fn group_tag_and_priority_filters() {
    let env = TestEnv::new();
    let group = group::create(
        &env.db,
        &CreateGroupRequest {
            name: "项目".to_string(),
            parent_id: None,
            icon: None,
            color: None,
        },
    )
    .expect("创建任务组失败");
    let tag = tag::create(
        &env.db,
        &CreateTagRequest {
            name: "前端".to_string(),
            color: None,
        },
    )
    .expect("创建标签失败");

    let matched = todo::create(
        &env.db,
        &CreateTodoRequest {
            title: "实现筛选".to_string(),
            description: Some("包含关键字".to_string()),
            group_id: Some(group.id),
            start_date: None,
            due_date: None,
            priority: Some(3),
            tag_ids: Some(vec![tag.id]),
        },
    )
    .expect("创建任务失败");
    todo::create(
        &env.db,
        &CreateTodoRequest {
            title: "其他任务".to_string(),
            description: None,
            group_id: None,
            start_date: None,
            due_date: None,
            priority: Some(0),
            tag_ids: None,
        },
    )
    .expect("创建任务失败");

    let filter = TodoFilter {
        group_ids: Some(vec![group.id]),
        tag_ids: Some(vec![tag.id]),
        priority: Some(3),
        search: Some("关键字".to_string()),
        ..TodoFilter::default()
    };
    let result = todo::list(&env.db, &filter).expect("组合筛选失败");
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].id, matched.id);
}
