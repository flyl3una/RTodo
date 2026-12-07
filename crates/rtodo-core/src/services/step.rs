//! 任务步骤服务。

use crate::db::repositories::StepRepository;
use crate::db::Database;
use crate::error::{CoreError, CoreResult};
use crate::models::TodoStep;
use crate::pojo::{CreateStepRequest, UpdateStepRequest};

/// 获取指定任务的全部步骤。
pub fn list(db: &Database, todo_id: i64) -> CoreResult<Vec<TodoStep>> {
    db.with_conn(|conn| StepRepository::list_by_todo(conn, todo_id))
}

/// 获取全部步骤。
pub fn list_all(db: &Database) -> CoreResult<Vec<TodoStep>> {
    db.with_conn(StepRepository::list_all)
}

/// 获取单个步骤。
pub fn get(db: &Database, id: i64) -> CoreResult<TodoStep> {
    db.with_conn(|conn| {
        StepRepository::get(conn, id)?.ok_or_else(|| CoreError::not_found("步骤", id.to_string()))
    })
}

/// 创建步骤。
pub fn create(db: &Database, request: &CreateStepRequest) -> CoreResult<TodoStep> {
    db.with_conn(|conn| {
        StepRepository::create(conn, request.todo_id, &request.title, request.sort_order)
    })
}

/// 更新步骤。
pub fn update(db: &Database, request: &UpdateStepRequest) -> CoreResult<TodoStep> {
    db.with_conn(|conn| {
        StepRepository::update(
            conn,
            request.id,
            request.title.as_deref(),
            request.is_completed,
            request.sort_order,
        )
    })
}

/// 切换步骤完成状态。
pub fn toggle(db: &Database, id: i64) -> CoreResult<TodoStep> {
    db.with_conn(|conn| StepRepository::toggle(conn, id))
}

/// 删除步骤。
pub fn delete(db: &Database, id: i64) -> CoreResult<()> {
    db.with_conn(|conn| StepRepository::delete(conn, id))
}
