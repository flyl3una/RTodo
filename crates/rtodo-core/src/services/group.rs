//! 任务组服务。

use crate::db::repositories::GroupRepository;
use crate::db::Database;
use crate::error::{CoreError, CoreResult};
use crate::models::TaskGroup;
use crate::pojo::{CreateGroupRequest, UpdateGroupRequest};

/// 获取全部任务组。
pub fn list(db: &Database) -> CoreResult<Vec<TaskGroup>> {
    db.with_conn(GroupRepository::list)
}

/// 获取单个任务组。
pub fn get(db: &Database, id: i64) -> CoreResult<TaskGroup> {
    db.with_conn(|conn| {
        GroupRepository::get(conn, id)?
            .ok_or_else(|| CoreError::not_found("任务组", id.to_string()))
    })
}

/// 创建任务组。
pub fn create(db: &Database, request: &CreateGroupRequest) -> CoreResult<TaskGroup> {
    db.with_conn(|conn| {
        GroupRepository::create(
            conn,
            &request.name,
            request.parent_id,
            request.icon.as_deref(),
            request.color.as_deref(),
        )
    })
}

/// 更新任务组。
pub fn update(db: &Database, request: &UpdateGroupRequest) -> CoreResult<TaskGroup> {
    db.with_conn(|conn| {
        GroupRepository::update(
            conn,
            request.id,
            request.name.as_deref(),
            &request.parent_id,
            &request.icon,
            &request.color,
        )
    })
}

/// 删除任务组。
pub fn delete(db: &Database, id: i64) -> CoreResult<()> {
    db.with_conn(|conn| GroupRepository::delete(conn, id))
}
