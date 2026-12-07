//! 任务组 / 标签的新建与编辑对话框。
//!
//! 参考旧版 RTodo：任务组支持名称、图标选择、颜色选择；标签支持名称与颜色。
//! 编辑模式底部提供删除按钮（二次确认）。

/// 当前图标展示前缀。
const CURRENT_ICON_PREFIX: &str = "当前：";
/// 随机按钮文案。
const LABEL_RANDOM: &str = "随机";
/// 自定义颜色标题。
const LABEL_CUSTOM: &str = "自定义";

use crate::i18n::t;
use crate::theme;
use crate::views::widgets::{
    app_button, app_icon_button, caption, chip_button, field_label, h_line, section_label,
};
use crate::views::Workspace;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::color_picker::{ColorPickerEvent, ColorPickerState, ColorSelect};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{
    h_flex, label::Label, v_flex, ActiveTheme as _, Icon, Sizable as _, WindowExt,
};
use gpui_kit::prelude::*;
use gpui_kit::{div, px, Context, Entity, Render, SharedString, Subscription, WeakEntity, Window};

/// 集合类型：任务组或标签。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CollectionKind {
    /// 任务组。
    Group,
    /// 标签。
    Tag,
}

/// 新建 / 编辑任务组或标签的表单。
pub(crate) struct CollectionForm {
    workspace: WeakEntity<Workspace>,
    kind: CollectionKind,
    id: Option<i64>,
    name: Entity<InputState>,
    icon: String,
    color: u32,
    color_picker: Entity<ColorPickerState>,
    icon_category: usize,
    confirm_delete: bool,
    error: Option<SharedString>,
    _color_subscription: Subscription,
}

impl CollectionForm {
    /// 创建表单。
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        workspace: WeakEntity<Workspace>,
        kind: CollectionKind,
        id: Option<i64>,
        name: String,
        icon: String,
        color: u32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let name = cx.new(|cx| InputState::new(window, cx).default_value(name));
        let color_picker = cx.new(|cx| {
            let mut state = ColorPickerState::new(window, cx);
            state.set_value(theme::color(color), window, cx);
            state
        });
        let color_subscription =
            cx.subscribe(&color_picker, |this, _, event: &ColorPickerEvent, cx| {
                if let ColorPickerEvent::Change(Some(value)) = event {
                    this.color = theme::to_u32(*value);
                    cx.notify();
                }
            });
        Self {
            workspace,
            kind,
            id,
            name,
            icon,
            color,
            color_picker,
            icon_category: 0,
            confirm_delete: false,
            error: None,
            _color_subscription: color_subscription,
        }
    }

    fn random_icon(&mut self, cx: &mut Context<Self>) {
        let icons = ICON_CATEGORIES[self.icon_category].1;
        if icons.is_empty() {
            return;
        }
        let mut index = random_index(icons.len());
        if icons[index] == self.icon && icons.len() > 1 {
            index = (index + 1) % icons.len();
        }
        self.icon = icons[index].to_string();
        cx.notify();
    }

    fn random_color(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let category = random_index(COLOR_CATEGORIES.len());
        let colors = &COLOR_CATEGORIES[category].1;
        let value = colors[random_index(colors.len())];
        self.color = value;
        self.color_picker.update(cx, |state, cx| {
            state.set_value(theme::color(value), window, cx);
        });
        cx.notify();
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.name.read(cx).value().trim().to_string();
        if name.is_empty() {
            self.error = Some(SharedString::from(t("common.name")));
            cx.notify();
            return;
        }
        let Some(workspace) = self.workspace.upgrade() else {
            return;
        };
        let kind = self.kind;
        let id = self.id;
        let color = self.color;
        let icon = self.icon.clone();
        workspace.update(cx, move |this, cx| match (kind, id) {
            (CollectionKind::Group, Some(id)) => {
                this.update_group(id, &name, &icon, color, cx);
            }
            (CollectionKind::Group, None) => {
                this.create_group(&name, &icon, color, cx);
            }
            (CollectionKind::Tag, Some(id)) => this.update_tag(id, &name, color, cx),
            (CollectionKind::Tag, None) => this.create_tag(&name, color, cx),
        });
        window.close_dialog(cx);
    }

    fn delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.id else {
            return;
        };
        if !self.confirm_delete {
            self.confirm_delete = true;
            cx.notify();
            return;
        }
        let Some(workspace) = self.workspace.upgrade() else {
            return;
        };
        let kind = self.kind;
        workspace.update(cx, move |this, cx| match kind {
            CollectionKind::Group => this.delete_group(id, cx),
            CollectionKind::Tag => this.delete_tag(id, cx),
        });
        window.close_dialog(cx);
    }
}

impl Render for CollectionForm {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let form_delete = cx.entity();
        let form_save = cx.entity();

        let icon_picker = if self.kind == CollectionKind::Group {
            let mut tabs = h_flex().gap_2().flex_wrap();
            for (index, (label, _)) in ICON_CATEGORIES.iter().enumerate() {
                tabs = tabs.child(
                    chip_button(
                        cx,
                        ("icon-category", index as u64),
                        *label,
                        self.icon_category == index,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.icon_category = index;
                        cx.notify();
                    })),
                );
            }

            let icons = ICON_CATEGORIES[self.icon_category]
                .1
                .iter()
                .enumerate()
                .map(|(index, icon)| {
                    let value = icon.to_string();
                    let selected = self.icon == value;
                    app_icon_button(cx, ("icon-option", index as u64))
                        .label(*icon)
                        .size(px(34.0))
                        .p_0()
                        .line_height(px(34.0))
                        .when(selected, |this| this.primary())
                        .when(!selected, |this| this.ghost())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.icon = value.clone();
                            cx.notify();
                        }))
                        .into_any_element()
                })
                .collect::<Vec<_>>();

            Some(
                v_flex()
                    .gap_2()
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(section_label(t("common.icon")))
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        Icon::new(gpui_kit::assets::IconName::Image).size(px(14.0)),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(cx.theme().muted_foreground)
                                            .child(Label::new(SharedString::from(format!(
                                                "{}{}",
                                                CURRENT_ICON_PREFIX, self.icon
                                            )))),
                                    )
                                    .child(
                                        app_button(cx, "icon-random")
                                            .small()
                                            .icon(IconName::RefreshCw)
                                            .label(LABEL_RANDOM)
                                            .on_click(
                                                cx.listener(|this, _, _, cx| this.random_icon(cx)),
                                            ),
                                    ),
                            ),
                    )
                    .child(tabs)
                    .child(
                        div()
                            .id("collection-icon-grid")
                            .flex()
                            .flex_wrap()
                            .gap_1()
                            .max_h(px(220.0))
                            .overflow_y_scroll()
                            .children(icons),
                    ),
            )
        } else {
            None
        };

        let mut color_rows = v_flex().gap_2();
        for (label, colors) in COLOR_CATEGORIES {
            let mut swatches = h_flex().gap_2().flex_wrap();
            for color in colors {
                let active = self.color == *color;
                swatches = swatches.child(
                    div()
                        .id(("color-swatch", *color as u64))
                        .w(px(24.0))
                        .h(px(24.0))
                        .rounded(px(4.0))
                        .bg(theme::color(*color))
                        .border(px(if active { 3.0 } else { 1.0 }))
                        .border_color(if active {
                            cx.theme().foreground
                        } else {
                            cx.theme().border
                        })
                        .cursor_pointer()
                        .hover(move |this| this.border_color(theme::accent()))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.color = *color;
                            this.color_picker.update(cx, |state, cx| {
                                state.set_value(theme::color(*color), window, cx);
                            });
                            cx.notify();
                        })),
                );
            }
            color_rows = color_rows.child(
                h_flex()
                    .gap_3()
                    .items_center()
                    .child(
                        div()
                            .w(px(52.0))
                            .flex_shrink_0()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(Label::new(*label)),
                    )
                    .child(swatches),
            );
        }

        v_flex()
            .w_full()
            .gap_4()
            .pt_1()
            .child(
                v_flex()
                    .gap_1()
                    .child(field_label(t("common.name")))
                    .child(Input::new(&self.name).w_full()),
            )
            .when_some(icon_picker, |this, picker| this.child(picker))
            .child(
                v_flex()
                    .gap_2()
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(section_label(t("common.color")))
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        div()
                                            .w(px(20.0))
                                            .h(px(20.0))
                                            .rounded(px(4.0))
                                            .bg(theme::color(self.color))
                                            .border_1()
                                            .border_color(cx.theme().border),
                                    )
                                    .child(caption(SharedString::from(format!(
                                        "#{:06X}",
                                        self.color
                                    ))))
                                    .child(
                                        app_button(cx, "color-random")
                                            .small()
                                            .icon(IconName::RefreshCw)
                                            .label(LABEL_RANDOM)
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.random_color(window, cx)
                                            })),
                                    ),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                div()
                                    .w(px(72.0))
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(Label::new(LABEL_CUSTOM)),
                            )
                            .child(ColorSelect::new(&self.color_picker).w(px(220.0))),
                    )
                    .child(color_rows),
            )
            .when_some(self.error.clone(), |this, error| {
                this.child(
                    div()
                        .text_xs()
                        .text_color(theme::color(theme::DANGER))
                        .child(Label::new(error)),
                )
            })
            .child(h_line(cx))
            .child(
                h_flex()
                    .justify_end()
                    .gap_2()
                    .child(
                        app_button(cx, "collection-cancel")
                            .label(t("common.cancel"))
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .when(self.id.is_some(), |this| {
                        this.child(
                            app_button(cx, "collection-delete")
                                .danger()
                                .label(if self.confirm_delete {
                                    t("todo.confirmDelete")
                                } else {
                                    t("common.delete")
                                })
                                .on_click(move |_, window, cx| {
                                    form_delete.update(cx, |this, cx| this.delete(window, cx));
                                }),
                        )
                    })
                    .child(
                        app_button(cx, "collection-save")
                            .primary()
                            .label(if self.id.is_some() {
                                t("common.save")
                            } else {
                                t("common.create")
                            })
                            .on_click(move |_, window, cx| {
                                form_save.update(cx, |this, cx| this.submit(window, cx));
                            }),
                    ),
            )
    }
}

/// 基于纳秒的轻量随机索引，避免额外依赖。
fn random_index(len: usize) -> usize {
    if len <= 1 {
        return 0;
    }
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.subsec_nanos() as usize)
        .unwrap_or(0);
    nanos % len
}

const ICON_CATEGORIES: &[(&str, &[&str])] = &[
    (
        "全部",
        &[
            "📁", "📂", "📄", "📋", "📊", "📈", "💼", "🏢", "🏠", "🎯", "🏆", "🎨", "💡", "🔧",
            "💻", "📚", "📝", "📅", "🚗", "✈️", "📞", "💬", "👥", "☕",
        ],
    ),
    (
        "工作",
        &[
            "💼", "🏢", "🏦", "💹", "📊", "📈", "📉", "💱", "💰", "💳", "📋", "📌", "📎", "🗂️",
        ],
    ),
    (
        "生活",
        &[
            "🏠", "🏡", "🛒", "🍳", "☕", "🎵", "🎬", "🎮", "🌱", "🐾", "🛏️", "🧺", "🧹", "🎁",
        ],
    ),
    (
        "学习",
        &[
            "📚", "📖", "📓", "📒", "📕", "✏️", "📝", "🎓", "🏫", "📐", "🔬", "🧪", "🌐", "📰",
        ],
    ),
    (
        "运动",
        &[
            "🏃", "🏀", "🏈", "⚽", "🎾", "🏐", "🏉", "🥏", "🎱", "🏊", "🚴", "🧘", "💪", "🏅",
        ],
    ),
];

const COLOR_CATEGORIES: &[(&str, [u32; 8])] = &[
    (
        "红色",
        [
            0xFEE2E2, 0xFECACA, 0xFCA5A5, 0xF87171, 0xEF4444, 0xDC2626, 0xB91C1C, 0x991B1B,
        ],
    ),
    (
        "橙色",
        [
            0xFFEDD5, 0xFED7AA, 0xFDBA74, 0xFB923C, 0xF97316, 0xEA580C, 0xC2410C, 0x9A3412,
        ],
    ),
    (
        "绿色",
        [
            0xDCFCE7, 0xBBF7D0, 0x86EFAC, 0x4ADE80, 0x22C55E, 0x16A34A, 0x15803D, 0x166534,
        ],
    ),
    (
        "蓝色",
        [
            0xDBEAFE, 0xBFDBFE, 0x93C5FD, 0x60A5FA, 0x3B82F6, 0x2563EB, 0x1D4ED8, 0x1E40AF,
        ],
    ),
    (
        "紫色",
        [
            0xF3E8FF, 0xE9D5FF, 0xD8B4FE, 0xC084FC, 0xA855F7, 0x9333EA, 0x7E22CE, 0x6B21A8,
        ],
    ),
    (
        "灰色",
        [
            0xF4F4F5, 0xE4E4E7, 0xD4D4D8, 0xA1A1AA, 0x71717A, 0x52525B, 0x3F3F46, 0x27272A,
        ],
    ),
];
