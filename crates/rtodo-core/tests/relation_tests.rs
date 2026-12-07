//! 任务组、标签、步骤与批量关联加载测试。

mod common;

use common::TestEnv;
use rtodo_core::models::{Patch, TodoStatus};
use rtodo_core::pojo::{
    CreateGroupRequest, CreateStepRequest, CreateTagRequest, CreateTodoRequest, TodoFilter,
    UpdateGroupRequest, UpdateStepRequest,
};
use rtodo_core::services::{group, step, tag, todo};

fn create_group(
    env: &TestEnv,
    name: &str,
    parent_id: Option<i64>,
) -> rtodo_core::models::TaskGroup {
    group::create(
        &env.db,
        &CreateGroupRequest {
            name: name.to_string(),
            parent_id,
            icon: None,
            color: None,
        },
    )
    .expect("创建任务组失败")
}

#[test]
fn group_update_clear_and_delete_unlinks_todos() {
    let env = TestEnv::new();
    let parent = create_group(&env, "父组", None);
    let child = create_group(&env, "子组", Some(parent.id));
    assert_eq!(child.parent_id, Some(parent.id));

    let update = UpdateGroupRequest {
        id: child.id,
        name: Some("子组改名".to_string()),
        parent_id: Patch::Clear,
        icon: Patch::Clear,
        color: Patch::Clear,
    };
    let updated = group::update(&env.db, &update).expect("更新任务组失败");
    assert_eq!(updated.name, "子组改名");
    assert!(updated.parent_id.is_none());
    assert!(updated.icon.is_none());
    assert!(updated.color.is_none());

    let created = todo::create(
        &env.db,
        &CreateTodoRequest {
            title: "组内任务".to_string(),
            description: None,
            group_id: Some(child.id),
            start_date: None,
            due_date: None,
            priority: None,
            tag_ids: None,
        },
    )
    .expect("创建任务失败");
    group::delete(&env.db, child.id).expect("删除任务组失败");
    let todo = todo::get(&env.db, created.id).expect("读取任务失败");
    assert!(todo.group_id.is_none());
    assert!(todo.group_info.is_none());
}

#[test]
fn tag_delete_removes_relations() {
    let env = TestEnv::new();
    let tag = tag::create(
        &env.db,
        &CreateTagRequest {
            name: "待删除".to_string(),
            color: Some("#ff0000".to_string()),
        },
    )
    .expect("创建标签失败");
    let created = todo::create(
        &env.db,
        &CreateTodoRequest {
            title: "带标签任务".to_string(),
            description: None,
            group_id: None,
            start_date: None,
            due_date: None,
            priority: None,
            tag_ids: Some(vec![tag.id]),
        },
    )
    .expect("创建任务失败");
    assert_eq!(created.tags.as_ref().map(Vec::len), Some(1));

    tag::delete(&env.db, tag.id).expect("删除标签失败");
    let todo = todo::get(&env.db, created.id).expect("读取任务失败");
    assert!(todo.tags.is_none());
}

#[test]
fn steps_crud_and_batch_loading_does_not_cross_contaminate() {
    let env = TestEnv::new();
    let first = todo::create(
        &env.db,
        &CreateTodoRequest {
            title: "任务一".to_string(),
            ..CreateTodoRequest::default()
        },
    )
    .expect("创建任务一失败");
    let second = todo::create(
        &env.db,
        &CreateTodoRequest {
            title: "任务二".to_string(),
            ..CreateTodoRequest::default()
        },
    )
    .expect("创建任务二失败");

    let first_step = step::create(
        &env.db,
        &CreateStepRequest {
            todo_id: first.id,
            title: "步骤一".to_string(),
            sort_order: None,
        },
    )
    .expect("创建步骤失败");
    step::create(
        &env.db,
        &CreateStepRequest {
            todo_id: second.id,
            title: "步骤二".to_string(),
            sort_order: None,
        },
    )
    .expect("创建步骤失败");

    let toggled = step::toggle(&env.db, first_step.id).expect("切换步骤失败");
    assert!(toggled.is_completed);
    let updated = step::update(
        &env.db,
        &UpdateStepRequest {
            id: first_step.id,
            title: Some("步骤一改名".to_string()),
            is_completed: Some(false),
            sort_order: Some(5),
        },
    )
    .expect("更新步骤失败");
    assert_eq!(updated.title, "步骤一改名");
    assert!(!updated.is_completed);
    assert_eq!(updated.sort_order, 5);

    let list = todo::list(&env.db, &TodoFilter::default()).expect("查询任务列表失败");
    let first_loaded = list
        .iter()
        .find(|item| item.id == first.id)
        .expect("缺少任务一");
    let second_loaded = list
        .iter()
        .find(|item| item.id == second.id)
        .expect("缺少任务二");
    assert_eq!(first_loaded.steps.as_ref().map(Vec::len), Some(1));
    assert_eq!(
        first_loaded.steps.as_ref().expect("任务一缺少步骤")[0].title,
        "步骤一改名"
    );
    assert_eq!(second_loaded.steps.as_ref().map(Vec::len), Some(1));
    assert_eq!(
        second_loaded.steps.as_ref().expect("任务二缺少步骤")[0].title,
        "步骤二"
    );

    step::delete(&env.db, first_step.id).expect("删除步骤失败");
    let remaining = step::list(&env.db, first.id).expect("读取步骤失败");
    assert!(remaining.is_empty());

    let done = todo::update_status(&env.db, first.id, TodoStatus::Done).expect("完成任务失败");
    assert!(done.completed_at.is_some());
}
