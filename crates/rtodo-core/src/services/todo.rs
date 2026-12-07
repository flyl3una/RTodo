//! 任务服务。

use crate::db::repositories::TodoRepository;
use crate::db::Database;
use crate::error::{CoreError, CoreResult};
use crate::models::{Todo, TodoStatus};
use crate::pojo::{CreateTodoRequest, TodoFilter, TodoUpdate};

/// 查询任务列表。
pub fn list(db: &Database, filter: &TodoFilter) -> CoreResult<Vec<Todo>> {
    db.with_conn(|conn| TodoRepository::list(conn, filter))
}

/// 获取单个任务；不存在时返回 [`CoreError::NotFound`]。
pub fn get(db: &Database, id: i64) -> CoreResult<Todo> {
    db.with_conn(|conn| {
        TodoRepository::get(conn, id)?.ok_or_else(|| CoreError::not_found("任务", id.to_string()))
    })
}

/// 创建任务。
pub fn create(db: &Database, request: &CreateTodoRequest) -> CoreResult<Todo> {
    db.with_conn(|conn| {
        TodoRepository::create(
            conn,
            &request.title,
            request.description.as_deref(),
            request.group_id,
            request.start_date,
            request.due_date,
            request.priority.unwrap_or(crate::models::priority::NORMAL),
            request.tag_ids.as_deref(),
        )
    })
}

/// 更新任务，支持清空可空字段。
pub fn update(db: &Database, request: &TodoUpdate) -> CoreResult<Todo> {
    db.with_conn(|conn| TodoRepository::update(conn, request))
}

/// 删除任务。
pub fn delete(db: &Database, id: i64) -> CoreResult<()> {
    db.with_conn(|conn| TodoRepository::delete(conn, id))
}

/// 更新任务状态。
pub fn update_status(db: &Database, id: i64, status: TodoStatus) -> CoreResult<Todo> {
    db.with_conn(|conn| TodoRepository::update_status(conn, id, status))
}
