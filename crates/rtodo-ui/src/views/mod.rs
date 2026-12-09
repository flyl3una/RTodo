//! 视图模块。

pub mod collections;
pub mod create_dialog;
pub mod detail;
pub mod filters;
pub mod fonts;
pub mod group_select;
pub mod header;
pub mod settings;
pub mod sidebar;
pub mod stats;
#[cfg(any(target_os = "windows", target_os = "macos"))]
pub mod title_bar;
pub mod todo_list;
pub mod widgets;
pub mod workspace;

pub use workspace::Workspace;
