//! 视图层共用的轻量展示组件。
//!
//! 这些函数只负责排版与配色，不持有状态；复杂交互仍放在各自的视图模块中。

use crate::theme;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::empty::{
    Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant, EmptyTitle,
};
use gpui_kit::component::{label::Label, ActiveTheme as _, Icon, Sizable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{div, px, AnyElement, App, Div, ElementId, SharedString};

/// 全应用统一的按钮：30px 高、统一圆角、统一字号与行高。
///
/// 颜色变体由调用方追加（`.primary()` / `.ghost()` / `.danger()`），
/// 这样所有按钮的尺寸、圆角与文字垂直居中保持一致。
pub fn app_button(cx: &App, id: impl Into<ElementId>) -> Button {
    Button::new(id)
        .small()
        .h(px(30.0))
        .px_3()
        .rounded(cx.theme().radius)
        .line_height(px(30.0))
}

/// 统一尺寸的图标按钮（30×30）。
pub fn app_icon_button(cx: &App, id: impl Into<ElementId>) -> Button {
    Button::new(id)
        .small()
        .size(px(30.0))
        .rounded(cx.theme().radius)
        .line_height(px(30.0))
}

/// 统一的可选中选项按钮（胶囊 / 常规圆角）。
///
/// 文字、行高与高度均来自 gpui-kit `Button`，确保垂直居中。
pub fn chip_button(
    cx: &App,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    active: bool,
) -> Button {
    app_button(cx, id)
        .label(label)
        .when(active, |this| this.primary())
        .when(!active, |this| this.ghost())
}

/// 小号说明文字。
pub fn caption(text: impl Into<SharedString>) -> Div {
    div().text_xs().child(
        // 颜色必须设在 Label 上：Label::render 内部会写死
        // `.text_color(cx.theme().foreground)`，放在外层 div 会被它覆盖。
        Label::new(text).text_color(theme::color(theme::TEXT_SECONDARY)),
    )
}

/// 元信息小字：比 `caption` 更浅，用于卡片底部的时间、分组、标签等。
pub fn meta_caption(cx: &App, text: impl Into<SharedString>) -> Div {
    div().text_xs().child(
        Label::new(text).text_color(theme::color(theme::meta_text_color(theme::is_dark(cx)))),
    )
}

/// 表单字段标题。
pub fn field_label(text: impl Into<SharedString>) -> Div {
    div().mb_1().text_sm().font_bold().child(Label::new(text))
}

/// 分组标题。
pub fn section_label(text: impl Into<SharedString>) -> Div {
    div()
        .text_xs()
        .font_bold()
        .child(Label::new(text).text_color(theme::color(theme::TEXT_SECONDARY)))
}

/// 一条水平分隔线。
pub fn h_line(cx: &App) -> Div {
    div().h(px(1.0)).w_full().bg(cx.theme().border)
}

/// 彩色圆点。
pub fn dot(value: u32, size: f32) -> Div {
    div()
        .flex_shrink_0()
        .w(px(size))
        .h(px(size))
        .rounded_full()
        .bg(theme::color(value))
}

/// 静态标签胶囊。
pub fn chip(text: impl Into<SharedString>, foreground: u32, background: u32) -> Div {
    div()
        .px_2()
        .py(px(2.0))
        .rounded_full()
        .bg(theme::color(background))
        .text_xs()
        .child(Label::new(text).text_color(theme::color(foreground)))
}

/// 空状态占位（基于 gpui-kit `Empty`）。
pub fn empty_state(title: impl Into<SharedString>, hint: impl Into<SharedString>) -> AnyElement {
    let hint: SharedString = hint.into();
    Empty::new()
        .header(
            EmptyHeader::new()
                .media(
                    EmptyMedia::new()
                        .with_variant(EmptyMediaVariant::Icon)
                        .child(Icon::new(IconName::CircleCheck).size(px(20.0))),
                )
                .title(EmptyTitle::new().child(title.into()))
                .description(EmptyDescription::new().child(hint)),
        )
        .into_any_element()
}

/// KPI 统计卡片。
pub fn stat_card(
    cx: &App,
    label: impl Into<SharedString>,
    value: impl Into<SharedString>,
    accent: u32,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .p_4()
        .min_w(px(118.0))
        .flex_1()
        .rounded(px(10.0))
        .border_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().background)
        .child(
            div()
                .text_2xl()
                .font_bold()
                .child(Label::new(value).text_color(theme::color(accent))),
        )
        .child(caption(label))
}

/// 面板容器（白底、细边框、圆角）。
pub fn panel(cx: &App) -> Div {
    div()
        .p_4()
        .rounded(cx.theme().radius_lg)
        .border_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().popover)
}
