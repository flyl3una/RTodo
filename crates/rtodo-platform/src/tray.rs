//! 系统托盘服务。
//!
//! Windows/macOS 使用 `tray-icon` + `muda` 创建图标与菜单；菜单项包括
//! “显示”“开机启动（复选）”“退出”。左键单击与双击图标发送 `TrayShow`，
//! 菜单事件转换为对应的 `PlatformEvent`。
//!
//! 平台限制：
//! - Windows：必须在拥有 Win32 消息循环的线程（通常是 UI 主线程）创建，
//!   托盘消息由该消息循环泵出；事件转发线程只负责读取通道。
//! - macOS：托盘图标必须在主线程、应用事件循环启动之后创建。
//! - Linux：本 crate 未编译 `tray-icon`，服务为空实现，不会显示图标。

use crate::error::PlatformResult;
use crate::PlatformConfig;
use crate::PlatformEvent;
use crossbeam_channel::Sender;

#[cfg(not(target_os = "linux"))]
mod imp {
    use super::*;
    use crate::autolaunch;
    use crate::error::PlatformError;
    use crossbeam_channel::{select, unbounded, Receiver};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use std::thread::{self, JoinHandle};
    use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem};
    use tray_icon::{
        Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    };

    /// 托盘菜单“显示”项 ID。
    const SHOW_MENU_ID: &str = "show";
    /// 托盘菜单“开机启动”项 ID。
    const AUTOLAUNCH_MENU_ID: &str = "autolaunch";
    /// 托盘菜单“退出”项 ID。
    const QUIT_MENU_ID: &str = "quit";

    /// 托盘图标目标尺寸。
    const TRAY_ICON_SIZE: u32 = 32;

    /// 托盘图标 PNG 原始字节。
    ///
    /// 使用 `include_bytes!` 在编译期嵌入，运行时无需依赖资源目录。
    const TRAY_ICON_PNG: &[u8] = include_bytes!("../assets/tray-icon.png");

    /// 托盘服务。
    ///
    /// 持有托盘图标与复选菜单项，并在后台线程中把系统事件转发到
    /// `crossbeam-channel`，UI 层只需消费 [`PlatformEvent`]。
    pub struct TrayService {
        _tray: TrayIcon,
        autolaunch_item: CheckMenuItem,
        autolaunch_checked: Arc<AtomicBool>,
        stop_tx: Sender<()>,
        worker: Option<JoinHandle<()>>,
    }

    impl TrayService {
        /// 创建托盘图标与菜单，并启动事件转发线程。
        ///
        /// `config.autolaunch_checked` 为 `None` 时会查询系统实际状态。
        ///
        /// # Errors
        ///
        /// 菜单创建、图标构建或事件线程启动失败时返回 `PlatformError::Tray`。
        pub fn new(config: &PlatformConfig, tx: Sender<PlatformEvent>) -> PlatformResult<Self> {
            let autolaunch_checked = config
                .autolaunch_checked
                .unwrap_or_else(autolaunch::is_enabled);

            let show_item = MenuItem::with_id(SHOW_MENU_ID, "显示", true, None);
            let autolaunch_item = CheckMenuItem::with_id(
                AUTOLAUNCH_MENU_ID,
                "开机启动",
                true,
                autolaunch_checked,
                None,
            );
            let quit_item = MenuItem::with_id(QUIT_MENU_ID, "退出", true, None);

            let menu = Menu::new();
            menu.append(&show_item)
                .map_err(|error| PlatformError::Tray(format!("创建“显示”菜单项失败: {error}")))?;
            menu.append(&autolaunch_item).map_err(|error| {
                PlatformError::Tray(format!("创建“开机启动”菜单项失败: {error}"))
            })?;
            menu.append(&quit_item)
                .map_err(|error| PlatformError::Tray(format!("创建“退出”菜单项失败: {error}")))?;

            let icon = load_icon()?;
            let tray = TrayIconBuilder::new()
                .with_icon(icon)
                .with_tooltip("RTodo")
                .with_menu(Box::new(menu))
                .with_menu_on_left_click(false)
                .build()
                .map_err(|error| PlatformError::Tray(format!("创建托盘图标失败: {error}")))?;

            let (stop_tx, stop_rx) = unbounded();
            let checked = Arc::new(AtomicBool::new(autolaunch_checked));
            let worker = spawn_event_worker(tx, Arc::clone(&checked), stop_rx)
                .map_err(|error| PlatformError::Tray(format!("启动托盘事件线程失败: {error}")))?;

            tracing::info!("托盘图标创建成功");

            Ok(Self {
                _tray: tray,
                autolaunch_item,
                autolaunch_checked: checked,
                stop_tx,
                worker: Some(worker),
            })
        }

        /// 更新“开机启动”复选项的勾选状态。
        ///
        /// UI 在确认系统设置成功（或失败回滚）后调用，以保持菜单与实际状态一致。
        pub fn set_autolaunch_checked(&self, checked: bool) {
            self.autolaunch_checked.store(checked, Ordering::Relaxed);
            self.autolaunch_item.set_checked(checked);
        }

        /// 返回当前记录的“开机启动”勾选状态。
        pub fn is_autolaunch_checked(&self) -> bool {
            self.autolaunch_checked.load(Ordering::Relaxed)
        }
    }

    impl Drop for TrayService {
        fn drop(&mut self) {
            let _ = self.stop_tx.send(());
            if let Some(worker) = self.worker.take() {
                if worker.join().is_err() {
                    tracing::warn!("托盘事件线程异常退出");
                }
            }
        }
    }

    /// 启动托盘/菜单事件转发线程。
    fn spawn_event_worker(
        tx: Sender<PlatformEvent>,
        autolaunch_checked: Arc<AtomicBool>,
        stop_rx: Receiver<()>,
    ) -> std::io::Result<JoinHandle<()>> {
        let menu_rx = MenuEvent::receiver().clone();
        let tray_rx = TrayIconEvent::receiver().clone();

        thread::Builder::new()
            .name("rtodo-tray-events".to_owned())
            .spawn(move || loop {
                select! {
                    recv(stop_rx) -> _ => break,
                    recv(menu_rx) -> message => {
                        let Ok(event) = message else {
                            break;
                        };
                        if !forward_menu_event(&tx, &event, &autolaunch_checked) {
                            break;
                        }
                    }
                    recv(tray_rx) -> message => {
                        let Ok(event) = message else {
                            break;
                        };
                        if is_show_gesture(&event)
                            && tx.send(PlatformEvent::TrayShow).is_err()
                        {
                            break;
                        }
                    }
                }
            })
    }

    /// 把菜单事件转换为平台事件；返回 `false` 表示通道已关闭。
    fn forward_menu_event(
        tx: &Sender<PlatformEvent>,
        event: &MenuEvent,
        autolaunch_checked: &AtomicBool,
    ) -> bool {
        match event.id.0.as_str() {
            SHOW_MENU_ID => tx.send(PlatformEvent::TrayShow).is_ok(),
            QUIT_MENU_ID => tx.send(PlatformEvent::TrayQuit).is_ok(),
            AUTOLAUNCH_MENU_ID => {
                // 不依赖具体平台是否自动切换勾选状态，始终基于自身记录取反，
                // 保证事件语义稳定；菜单显示状态由 UI 调用
                // `set_autolaunch_checked` 同步。
                let previous = autolaunch_checked.fetch_xor(true, Ordering::Relaxed);
                let next = !previous;
                tx.send(PlatformEvent::TrayToggleAutolaunch(next)).is_ok()
            }
            _ => true,
        }
    }

    /// 判断托盘事件是否应触发“显示窗口”。
    fn is_show_gesture(event: &TrayIconEvent) -> bool {
        matches!(
            event,
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } | TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            }
        )
    }

    /// 加载内嵌托盘图标；解码失败时回退到纯色图标。
    fn load_icon() -> PlatformResult<Icon> {
        match decode_embedded_icon() {
            Ok(icon) => Ok(icon),
            Err(error) => {
                tracing::warn!(%error, "内嵌托盘图标不可用，使用纯色占位图标");
                solid_icon()
            }
        }
    }

    /// 解码并缩放内嵌 PNG。
    fn decode_embedded_icon() -> Result<Icon, String> {
        let image = image::load_from_memory_with_format(TRAY_ICON_PNG, image::ImageFormat::Png)
            .map_err(|error| format!("PNG 解码失败: {error}"))?;
        let rgba = image.to_rgba8();
        let (width, height) = rgba.dimensions();

        let (buffer, width, height) = if width == TRAY_ICON_SIZE && height == TRAY_ICON_SIZE {
            (rgba.into_raw(), width, height)
        } else {
            let resized = image::imageops::resize(
                &rgba,
                TRAY_ICON_SIZE,
                TRAY_ICON_SIZE,
                image::imageops::FilterType::Lanczos3,
            );
            (resized.into_raw(), TRAY_ICON_SIZE, TRAY_ICON_SIZE)
        };

        Icon::from_rgba(buffer, width, height)
            .map_err(|error| format!("RGBA 图标创建失败: {error}"))
    }

    /// 生成纯色 RGBA 图标作为解码失败时的兜底。
    fn solid_icon() -> PlatformResult<Icon> {
        const BLUE: [u8; 4] = [47, 111, 237, 255];

        let pixel_count = (TRAY_ICON_SIZE * TRAY_ICON_SIZE) as usize;
        let mut buffer = Vec::with_capacity(pixel_count * BLUE.len());
        for _ in 0..pixel_count {
            buffer.extend_from_slice(&BLUE);
        }

        Icon::from_rgba(buffer, TRAY_ICON_SIZE, TRAY_ICON_SIZE)
            .map_err(|error| PlatformError::Tray(format!("创建兜底托盘图标失败: {error}")))
    }
}

#[cfg(not(target_os = "linux"))]
pub use imp::TrayService;

#[cfg(target_os = "linux")]
mod stub {
    use super::*;

    /// Linux 构建中的托盘占位服务。
    ///
    /// 由于 Cargo.toml 只在非 Linux 平台引入 `tray-icon`，Linux 版本不创建
    /// 图标、不显示菜单，也不会发出托盘事件。保留该类型是为了让 UI 层无需
    /// 按平台条件编译。
    #[derive(Debug, Default)]
    pub struct TrayService {
        _private: (),
    }

    impl TrayService {
        /// 创建占位服务并记录一次警告。
        pub fn new(_config: &PlatformConfig, _tx: Sender<PlatformEvent>) -> PlatformResult<Self> {
            tracing::warn!("Linux 构建暂不支持系统托盘，服务为空实现");
            Ok(Self::default())
        }

        /// 占位实现：不更新任何菜单项。
        pub fn set_autolaunch_checked(&self, _checked: bool) {
            tracing::warn!("Linux 构建没有托盘菜单，忽略开机启动勾选状态更新");
        }

        /// 占位实现：始终返回 `false`。
        pub fn is_autolaunch_checked(&self) -> bool {
            false
        }
    }
}

#[cfg(target_os = "linux")]
pub use stub::TrayService;
