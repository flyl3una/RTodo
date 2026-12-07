//! RTodo 平台能力层：托盘、全局快捷键、开机启动与窗口显隐。
//!
//! 本 crate 不依赖 GPUI，也不依赖 Tauri，只通过 `crossbeam-channel` 向 UI 层
//! 发送 [`PlatformEvent`]。UI 层在自己的事件循环中调用
//! [`PlatformRuntime::try_recv`] 或 [`PlatformRuntime::recv_timeout`] 消费事件，
//! 再决定显示/隐藏窗口、退出应用或切换开机启动。
//!
//! 平台支持：
//! - Windows：托盘、全局快捷键、注册表开机启动、原生窗口控制全部可用。
//! - macOS：托盘与全局快捷键可用，但必须在主线程且事件循环启动后创建；
//!   窗口控制为占位实现。
//! - Linux：托盘与全局快捷键为空实现；开机启动通过 `auto-launch` 可用；
//!   窗口控制为占位实现。

#![deny(clippy::unwrap_used)]

pub mod autolaunch;
mod error;
pub mod hotkey;
pub mod tray;
pub mod window;

pub use error::{PlatformError, PlatformResult};
pub use hotkey::GlobalHotkeyService;
pub use tray::TrayService;
pub use window::WindowController;

use crossbeam_channel::{unbounded, Receiver, Sender};
use std::time::Duration;

/// 平台层向 UI 发送的事件。
///
/// 事件不携带窗口对象，窗口操作由 UI 层根据事件自行完成，从而保持平台层与
/// GPUI 解耦。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatformEvent {
    /// 托盘左键单击、双击或菜单“显示”：请求显示并聚焦窗口。
    TrayShow,
    /// 托盘菜单“退出”：请求退出应用。
    TrayQuit,
    /// 托盘菜单“开机启动”被点击，参数为期望的新状态。
    ///
    /// UI 调用 [`PlatformRuntime::set_autolaunch`] 应用该状态；若设置失败，
    /// 应调用 [`TrayService::set_autolaunch_checked`] 恢复菜单勾选。
    TrayToggleAutolaunch(bool),
    /// 全局快捷键被按下：请求切换窗口显隐。
    HotkeyToggle,
    /// 开机启动状态已被成功修改。
    AutolaunchChanged(bool),
}

/// 平台运行时配置。
#[derive(Debug, Clone)]
pub struct PlatformConfig {
    /// 全局快捷键，例如 `CmdOrCtrl+Shift+T`；`None` 表示不注册。
    pub hotkey: Option<String>,
    /// 是否创建系统托盘图标。
    pub enable_tray: bool,
    /// 托盘“开机启动”菜单的初始勾选状态。
    ///
    /// `None` 表示启动时查询系统实际状态（与旧版行为一致）。
    pub autolaunch_checked: Option<bool>,
}

impl Default for PlatformConfig {
    fn default() -> Self {
        Self {
            hotkey: None,
            enable_tray: true,
            autolaunch_checked: None,
        }
    }
}

/// 平台运行时。
///
/// 拥有托盘、快捷键、窗口控制器与事件接收端；通过 [`PlatformRuntime::start`]
/// 创建。`start` 同时返回接收端克隆，便于 UI 层直接交给自己的事件循环。
pub struct PlatformRuntime {
    tx: Sender<PlatformEvent>,
    rx: Receiver<PlatformEvent>,
    tray: Option<TrayService>,
    hotkey: Option<GlobalHotkeyService>,
    window: Option<WindowController>,
}

impl PlatformRuntime {
    /// 按配置启动平台服务，并返回运行时与事件接收端。
    ///
    /// 必须在拥有系统事件循环的线程调用：Windows 使用 UI 主线程的 Win32
    /// 消息循环泵出托盘与快捷键消息，macOS 要求在主线程创建。
    ///
    /// 快捷键注册失败不会阻止启动：错误会写入日志，UI 仍可通过
    /// [`PlatformRuntime::set_hotkey`] 重新设置。托盘创建失败则返回错误，
    /// 因为托盘是常驻应用的主要入口。
    ///
    /// # Errors
    ///
    /// 托盘初始化失败或事件线程无法启动时返回错误。
    pub fn start(config: PlatformConfig) -> PlatformResult<(Self, Receiver<PlatformEvent>)> {
        let (tx, rx) = unbounded();

        let tray = if config.enable_tray {
            Some(TrayService::new(&config, tx.clone())?)
        } else {
            None
        };

        let hotkey = match config.hotkey.as_deref() {
            Some(shortcut) if !shortcut.trim().is_empty() => {
                match GlobalHotkeyService::new(shortcut, tx.clone()) {
                    Ok(service) => Some(service),
                    Err(error) => {
                        // 与旧版一致：快捷键冲突不阻塞应用启动。
                        tracing::warn!(%error, "全局快捷键初始化失败，应用继续启动");
                        None
                    }
                }
            }
            _ => None,
        };

        let runtime = Self {
            tx,
            rx: rx.clone(),
            tray,
            hotkey,
            window: None,
        };

        Ok((runtime, rx))
    }

    /// 非阻塞读取一个事件。
    pub fn try_recv(&self) -> Option<PlatformEvent> {
        self.rx.try_recv().ok()
    }

    /// 阻塞读取一个事件；通道关闭时返回 `None`。
    pub fn recv(&self) -> Option<PlatformEvent> {
        self.rx.recv().ok()
    }

    /// 带超时读取一个事件；超时或通道关闭时返回 `None`。
    pub fn recv_timeout(&self, timeout: Duration) -> Option<PlatformEvent> {
        self.rx.recv_timeout(timeout).ok()
    }

    /// 绑定原生窗口句柄，供快捷键与托盘事件触发窗口操作。
    pub fn attach_window(&mut self, hwnd: isize) {
        self.window = Some(WindowController::new(hwnd));
    }

    /// 返回当前窗口控制器。
    pub fn window(&self) -> Option<&WindowController> {
        self.window.as_ref()
    }

    /// 返回托盘服务。
    pub fn tray(&self) -> Option<&TrayService> {
        self.tray.as_ref()
    }

    /// 返回快捷键服务。
    pub fn hotkey(&self) -> Option<&GlobalHotkeyService> {
        self.hotkey.as_ref()
    }

    /// 切换窗口显隐；需要先调用 [`PlatformRuntime::attach_window`]。
    ///
    /// # Errors
    ///
    /// 未绑定窗口或原生窗口操作失败时返回错误。
    pub fn toggle_window(&self) -> PlatformResult<()> {
        let window = self
            .window
            .as_ref()
            .ok_or_else(|| PlatformError::Window("尚未绑定原生窗口句柄".to_owned()))?;
        window.toggle().map(|_| ())
    }

    /// 设置或清除全局快捷键。
    ///
    /// `None` 表示注销当前快捷键；`Some` 表示注册或替换。
    ///
    /// # Errors
    ///
    /// 快捷键解析失败或系统拒绝注册时返回错误，原有绑定保持不变。
    pub fn set_hotkey(&mut self, shortcut: Option<&str>) -> PlatformResult<()> {
        match shortcut {
            Some(shortcut) => {
                if let Some(service) = self.hotkey.as_mut() {
                    service.replace(shortcut)
                } else {
                    let service = GlobalHotkeyService::new(shortcut, self.tx.clone())?;
                    self.hotkey = Some(service);
                    Ok(())
                }
            }
            None => {
                if let Some(mut service) = self.hotkey.take() {
                    service.unregister()?;
                }
                Ok(())
            }
        }
    }

    /// 应用开机启动设置，并同步托盘菜单与 UI。
    ///
    /// 设置成功后发送 [`PlatformEvent::AutolaunchChanged`]；失败时返回中文错误，
    /// 菜单勾选保持不变，由调用方决定是否回滚。
    ///
    /// # Errors
    ///
    /// 注册表/LaunchAgent 写入失败时返回错误。
    pub fn set_autolaunch(&self, enabled: bool) -> PlatformResult<()> {
        autolaunch::set_enabled(enabled)?;

        if let Some(tray) = &self.tray {
            tray.set_autolaunch_checked(enabled);
        }

        let _ = self.tx.send(PlatformEvent::AutolaunchChanged(enabled));
        Ok(())
    }

    /// 查询系统当前的开机启动状态。
    pub fn autolaunch_enabled(&self) -> bool {
        autolaunch::is_enabled()
    }
}
