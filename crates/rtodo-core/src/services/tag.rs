//! 标签服务。

use crate::db::repositories::TagRepository;
use crate::db::Database;
use crate::error::{CoreError, CoreResult};
use crate::models::Tag;
use crate::pojo::{CreateTagRequest, UpdateTagRequest};

/// 获取全部标签。
pub fn list(db: &Database) -> CoreResult<Vec<Tag>> {
    db.with_conn(TagRepository::list)
}

/// 获取单个标签。
pub fn get(db: &Database, id: i64) -> CoreResult<Tag> {
    db.with_conn(|conn| {
        TagRepository::get(conn, id)?.ok_or_else(|| CoreError::not_found("标签", id.to_string()))
    })
}

/// 创建标签。
pub fn create(db: &Database, request: &CreateTagRequest) -> CoreResult<Tag> {
    db.with_conn(|conn| TagRepository::create(conn, &request.name, request.color.as_deref()))
}

/// 更新标签。
pub fn update(db: &Database, request: &UpdateTagRequest) -> CoreResult<Tag> {
    db.with_conn(|conn| {
        TagRepository::update(
            conn,
            request.id,
            request.name.as_deref(),
            request.color.as_deref(),
        )
    })
}

/// 删除标签。
pub fn delete(db: &Database, id: i64) -> CoreResult<()> {
    db.with_conn(|conn| TagRepository::delete(conn, id))
}
