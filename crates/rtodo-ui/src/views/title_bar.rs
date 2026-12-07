//! 自绘标题栏。
//!
//! 用 gpui-kit 的 [`TitleBar`] 渲染顶部条：它负责窗口拖拽、双击最大化、
//! Windows 上的最小化/最大化/关闭按钮命中区，以及 Linux 上的窗口控件。
//! 颜色来自主题 token（`title_bar` / `title_bar_border`），因此能跟随
//! 主题色、前景色与背景材质变化，而不是固定灰。
//!
//! 窗口创建时必须用 [`TitleBar::window_options`] 作为 [`WindowOptions`] 基底，
//! 否则原生标题栏不会被隐藏，会出现两套标题栏。
//!
//! 仅 Windows/macOS 使用：Linux 的标题栏归属由窗口装饰协议决定，见
//! `Workspace::render` 中的平台门控。

use crate::constants::APP_NAME;
use crate::theme;
use gpui_kit::component::TitleBar;
use gpui_kit::component::{h_flex, ActiveTheme as _, Icon, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{div, px, App, SharedString};

/// 标题栏高度，与主内容区头部（60px）区分开，保持紧凑。
pub const TITLE_BAR_HEIGHT: f32 = 38.0;
/// 图标尺寸。
const ICON_SIZE: f32 = 14.0;

/// 渲染应用自绘标题栏。
///
/// 左侧是应用图标与名称，右侧由 [`TitleBar`] 自动追加平台窗口控件。
pub fn render_title_bar(cx: &App) -> TitleBar {
    let accent = theme::accent();
    let border = cx.theme().title_bar_border;

    TitleBar::new()
        .h(px(TITLE_BAR_HEIGHT))
        .border_b_1()
        .border_color(border)
        .child(
            h_flex()
                .h_full()
                .gap_2()
                .items_center()
                .child(
                    Icon::new(gpui_kit::assets::IconName::CircleCheck)
                        .size(px(ICON_SIZE))
                        .text_color(accent),
                )
                .child(
                    div()
                        .text_sm()
                        .font_bold()
                        .child(SharedString::from(APP_NAME)),
                ),
        )
}
