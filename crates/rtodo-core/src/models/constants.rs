//! 领域常量。
//!
//! 魔法值统一集中在此处，避免 SQL 与业务代码散落数字或字符串。

/// 任务状态数值常量，必须与 [`crate::models::TodoStatus`] 的表示值一致。
pub mod status {
    /// 待办。
    pub const TODO: i32 = 0;
    /// 进行中。
    pub const IN_PROGRESS: i32 = 1;
    /// 已完成。
    pub const DONE: i32 = 2;
}

/// 优先级数值常量。
pub mod priority {
    /// 普通优先级。
    pub const NORMAL: i32 = 0;
    /// 重要优先级。
    pub const IMPORTANT: i32 = 1;
    /// 紧急优先级。
    pub const URGENT: i32 = 3;
    /// 判断“重要”任务的最低优先级阈值。
    pub const MARKED_THRESHOLD: i32 = IMPORTANT;
}

/// 实体默认值。
pub mod defaults {
    /// 新建任务组的默认图标。
    pub const GROUP_ICON: &str = "📁";
    /// 新建任务组的默认颜色。
    pub const GROUP_COLOR: &str = "#409EFF";
    /// 新建标签的默认颜色。
    pub const TAG_COLOR: &str = "#409EFF";
    /// 导出数据格式版本。
    pub const EXPORT_VERSION: &str = "1.0";
    /// 附件单个文件大小上限（50 MB）。
    pub const MAX_ATTACHMENT_BYTES: i64 = 50 * 1024 * 1024;
}
