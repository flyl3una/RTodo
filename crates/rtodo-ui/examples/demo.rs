//! 运行 `cargo +stable run -p rtodo-ui --example demo` 查看原生界面。
//!
//! 该示例只构建窗口并注入内存示例数据，不访问数据库。

#![deny(clippy::unwrap_used)]

use gpui_kit::{px, size, AppContext as _, WindowOptions};
use rtodo_ui::{Page, Workspace};

/// 演示窗口宽度。
const DEMO_WINDOW_WIDTH: f32 = 1180.0;
/// 演示窗口高度。
const DEMO_WINDOW_HEIGHT: f32 = 800.0;
/// 演示窗口最小宽度。
const DEMO_MIN_WIDTH: f32 = 900.0;
/// 演示窗口最小高度。
const DEMO_MIN_HEIGHT: f32 = 600.0;
/// 演示窗口打开失败提示。
const MSG_WINDOW_OPEN_FAILED: &str = "failed to open RTodo window";
/// 起始页面环境变量。
const ENV_START_PAGE: &str = "RTODO_START_PAGE";
/// 起始页面：统计。
const PAGE_STATS: &str = "stats";
/// 起始页面：设置。
const PAGE_SETTINGS: &str = "settings";
/// 起始页面：待办。
const PAGE_TODO: &str = "todo";
/// 起始页面：今天。
const PAGE_TODAY: &str = "today";
/// 起始页面：已完成。
const PAGE_COMPLETED: &str = "completed";

fn start_page() -> Page {
    match std::env::var(ENV_START_PAGE).as_deref() {
        Ok(PAGE_STATS) => Page::Stats,
        Ok(PAGE_SETTINGS) => Page::Settings,
        Ok(PAGE_TODO) => Page::Todo,
        Ok(PAGE_TODAY) => Page::Today,
        Ok(PAGE_COMPLETED) => Page::Completed,
        _ => Page::AllTodos,
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(rtodo_ui::assets::RtodoAssets)
        .run(|cx| {
            gpui_kit::init(cx);

            let options = WindowOptions {
                window_background: gpui_kit::WindowBackgroundAppearance::Transparent,
                window_bounds: Some(gpui_kit::WindowBounds::Windowed(gpui_kit::Bounds {
                    origin: gpui_kit::point(px(80.0), px(60.0)),
                    size: size(px(DEMO_WINDOW_WIDTH), px(DEMO_WINDOW_HEIGHT)),
                })),
                window_min_size: Some(size(px(DEMO_MIN_WIDTH), px(DEMO_MIN_HEIGHT))),
                ..gpui_kit::component::TitleBar::window_options()
            };
            let page = start_page();

            let result = gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| Workspace::new(window, cx).with_start_page(page))
            });
            if let Err(error) = result {
                eprintln!("{MSG_WINDOW_OPEN_FAILED}: {error}");
            }
        });
}
