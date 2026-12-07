//! RTodo 核心层：数据库、模型、导入导出与业务服务。
//!
//! 该 crate 不依赖任何 GUI 或平台框架，可独立测试。

#![deny(clippy::unwrap_used)]

pub mod config;
pub mod db;
pub mod error;
pub mod export;
pub mod logging;
pub mod models;
pub mod pojo;
pub mod services;

pub use config::{AppConfig, AppPaths, BaseDirs};
pub use db::Database;
pub use error::{CoreError, CoreResult};
