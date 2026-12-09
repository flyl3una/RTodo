//! RTodo GPUI 界面层。
//!
//! 该 crate 只依赖 gpui-kit 与纯数据类型，不直接访问数据库；
//! 数据通过 [`backend::TodoBackend`] 注入，便于 headless 测试。

#![deny(clippy::unwrap_used)]

pub mod assets;
pub mod backend;
pub mod constants;
pub mod db;
pub mod host;
pub mod i18n;
pub(crate) mod prelude;
pub mod state;
pub mod store;
pub mod theme;
pub mod views;

rust_i18n::i18n!("locales", fallback = "en");

pub use state::{Page, UiState};
pub use store::TodoStore;
pub use views::Workspace;
