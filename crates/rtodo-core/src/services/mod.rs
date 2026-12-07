//! 业务服务层。
//!
//! 所有服务均为同步函数，接收 [`crate::db::Database`] 与请求对象，
//! 返回 [`crate::CoreResult`]。GUI 侧应在后台线程调用。

pub mod attachment;
pub mod data_path;
pub mod export;
pub mod group;
pub mod logging;
pub mod stats;
pub mod step;
pub mod tag;
pub mod todo;
