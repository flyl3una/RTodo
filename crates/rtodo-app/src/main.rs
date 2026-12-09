//! RTodo 原生应用入口。
//!
//! 启动顺序：加载配置/日志 → 打开 SQLite → 创建 GPUI 窗口 → 注入 UI 后端。

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![deny(clippy::unwrap_used)]

mod core_backend;
mod host;
mod runtime;

use gpui_kit::*;
use rtodo_platform::{PlatformConfig, PlatformEvent, PlatformRuntime};
use rtodo_ui::constants::{
    APP_NAME, WINDOW_HEIGHT, WINDOW_MIN_HEIGHT, WINDOW_MIN_WIDTH, WINDOW_WIDTH,
};
use rtodo_ui::Workspace;
use std::rc::Rc;

use crate::core_backend::CoreBackend;
use crate::host::RtodoHost;

/// 启动失败提示。
const MSG_INIT_FAILED: &str = "RTodo 启动初始化失败";
/// 主窗口创建失败提示。
const MSG_WINDOW_CREATE_FAILED: &str = "无法创建 RTodo 主窗口";
/// 启动日志。
const LOG_STARTUP: &str = "RTodo 启动";

fn main() {
    let runtime = match runtime::AppRuntime::init() {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("{MSG_INIT_FAILED}: {error}");
            return;
        }
    };
    tracing::info!(
        config_dir = %runtime.base_dirs.config_dir.display(),
        data_dir = %runtime.paths.data_dir.display(),
        config_path = %runtime.paths.config_path.display(),
        global_shortcut = ?runtime.config.global_shortcut,
        log_level = ?runtime.log_reload.get_level(),
        message = LOG_STARTUP
    );

    // 运行期资源（日志守卫、DB、配置）需要与进程同生命周期；
    // `Application::run` 的回调返回后不会保留局部变量，因此显式泄漏到进程结束。
    let runtime: &'static runtime::AppRuntime = Box::leak(Box::new(runtime));
    let backend = CoreBackend::new(runtime.db.clone());

    let (platform, events) = start_platform(runtime);
    let host = RtodoHost::new(
        runtime.config.clone(),
        runtime.paths.config_path.clone(),
        platform,
        events,
        Some(runtime.log_reload.clone()),
    );
    gpui_kit::application()
        .with_assets(rtodo_ui::assets::RtodoAssets)
        .run(move |cx| {
            gpui_kit::init(cx);

            let icon = image::load_from_memory(include_bytes!("../assets/icon.png"))
                .ok()
                .map(|image| std::sync::Arc::new(image.to_rgba8()));
            // 以 TitleBar::window_options() 为基底：隐藏原生标题栏
            // （appears_transparent）并把拖拽交给应用自绘的标题栏。
            let options = WindowOptions {
                icon,
                window_background: gpui_kit::WindowBackgroundAppearance::Transparent,
                window_bounds: Some(gpui_kit::WindowBounds::Windowed(
                    gpui_kit::Bounds::centered(
                        None,
                        gpui_kit::size(gpui_kit::px(WINDOW_WIDTH), gpui_kit::px(WINDOW_HEIGHT)),
                        cx,
                    ),
                )),
                window_min_size: Some(gpui_kit::size(
                    gpui_kit::px(WINDOW_MIN_WIDTH),
                    gpui_kit::px(WINDOW_MIN_HEIGHT),
                )),
                ..gpui_kit::component::TitleBar::window_options()
            };
            let result = gpui_kit::open_window(options, cx, move |window, cx| {
                window.set_window_title(APP_NAME);
                let backend = Box::new(backend);
                cx.new(move |cx| {
                    Workspace::with_backend(backend, window, cx).with_host(
                        Rc::new(host),
                        window,
                        cx,
                    )
                })
            });
            if let Err(error) = result {
                tracing::error!(%error, message = MSG_WINDOW_CREATE_FAILED);
            }
        });
}

/// 启动托盘、全局快捷键与开机启动服务。
///
/// 托盘/快捷键创建失败不应阻止应用启动；事件接收端暂时丢弃，
/// Phase 7 会接入窗口显隐与退出处理。
fn start_platform(
    runtime: &'static runtime::AppRuntime,
) -> (
    Option<PlatformRuntime>,
    Option<crossbeam_channel::Receiver<PlatformEvent>>,
) {
    let config = PlatformConfig {
        hotkey: runtime.config.global_shortcut.clone(),
        enable_tray: true,
        autolaunch_checked: Some(rtodo_platform::autolaunch::is_enabled()),
    };
    match PlatformRuntime::start(config) {
        Ok((platform, events)) => (Some(platform), Some(events)),
        Err(error) => {
            tracing::warn!(%error, "平台服务启动失败，继续以纯窗口模式运行");
            (None, None)
        }
    }
}
