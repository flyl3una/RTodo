//! 请求 DTO（Plain Old Data）。
//!
//! 请求对象与数据库实体分离，供 UI 或外部调用方构造。

pub mod attachment;
pub mod data_path;
pub mod group;
pub mod stats;
pub mod step;
pub mod tag;
pub mod todo;

pub use attachment::{CreateAttachmentRequest, DownloadAttachmentRequest, UploadAttachmentRequest};
pub use data_path::MigrateDataRequest;
pub use group::{CreateGroupRequest, UpdateGroupRequest};
pub use stats::{GetStatsByDateRequest, GetStatsRequest, GetStatsWithDetailsRequest};
pub use step::{CreateStepRequest, UpdateStepRequest};
pub use tag::{CreateTagRequest, UpdateTagRequest};
pub use todo::{
    CreateTodoRequest, GetTodosRequest, TodoFilter, TodoUpdate, UpdateTodoStatusRequest,
};
