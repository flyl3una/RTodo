//! 平台层统一错误类型。

use thiserror::Error;

/// 平台能力错误。
///
/// 面向 UI 的错误消息使用中文，便于直接展示给用户；底层错误保留在消息中，
/// 方便排查注册表、快捷键冲突或窗口句柄问题。
#[derive(Debug, Error)]
pub enum PlatformError {
    /// 托盘创建或菜单操作失败。
    #[error("托盘初始化失败: {0}")]
    Tray(String),

    /// 全局快捷键解析、注册或注销失败。
    #[error("全局快捷键错误: {0}")]
    Hotkey(String),

    /// 窗口显隐、聚焦或最小化失败。
    #[error("窗口操作失败: {0}")]
    Window(String),

    /// 开机启动设置失败，消息已包含中文上下文。
    #[error(transparent)]
    Autolaunch(#[from] anyhow::Error),

    /// 当前平台未实现该能力。
    #[error("当前平台不支持该能力: {0}")]
    Unsupported(&'static str),
}

/// 平台层结果类型别名。
pub type PlatformResult<T> = Result<T, PlatformError>;
