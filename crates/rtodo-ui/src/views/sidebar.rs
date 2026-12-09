//! 左侧导航栏：快速视图、任务组、标签与底部入口。

use crate::constants::{
    MAX_OPACITY, MIN_APP_OPACITY, SIDEBAR_WIDTH_COLLAPSED, SIDEBAR_WIDTH_COMFORTABLE,
    SIDEBAR_WIDTH_COMPACT, SIDEBAR_WIDTH_LOOSE,
};
use crate::i18n::t;
use crate::state::{Page, ThemePreference};
use crate::theme;
use crate::views::widgets::{app_icon_button, caption, dot, section_label};
use crate::views::Workspace;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{h_flex, label::Label, v_flex, ActiveTheme as _, Icon, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{div, img, px, AnyElement, Context, MouseButton, ObjectFit, SharedString};

impl Workspace {
    /// 渲染侧边栏。
    pub(crate) fn render_sidebar(&self, cx: &mut Context<Self>) -> AnyElement {
        let collapsed = self.state.sidebar_collapsed;
        let density_width = match self.state.density {
            crate::state::Density::Loose => SIDEBAR_WIDTH_LOOSE,
            crate::state::Density::Comfortable => SIDEBAR_WIDTH_COMFORTABLE,
            crate::state::Density::Compact => SIDEBAR_WIDTH_COMPACT,
        };
        // 用户拖动过就用自己的宽度，否则跟随密度预设。
        let expanded_width = self
            .state
            .sidebar_width
            .map(f32::from)
            .unwrap_or(density_width);
        let width = if collapsed {
            SIDEBAR_WIDTH_COLLAPSED
        } else {
            expanded_width
        };
        let mut sidebar_alpha = self.state.background_material.sidebar_alpha();
        if self.state.background_image.is_some() {
            sidebar_alpha *= 0.72;
        }
        sidebar_alpha *= (f32::from(self.state.app_opacity) / f32::from(MAX_OPACITY))
            .clamp(f32::from(MIN_APP_OPACITY) / f32::from(MAX_OPACITY), 1.0);
        sidebar_alpha *= self.state.background_material.root_alpha();
        let scroll_bg = cx.theme().sidebar.opacity(sidebar_alpha);
        let accent = cx.theme().sidebar_accent;
        let sidebar_border = cx.theme().sidebar_border;
        let radius = cx.theme().radius;
        let sidebar_fg = cx.theme().sidebar_foreground;

        let mut nav = v_flex().gap(px(2.0)).px_2();
        nav = nav
            .child(self.nav_row(
                "nav-todo",
                IconName::ListTodo,
                t("nav.todo"),
                Page::Todo,
                cx,
            ))
            .child(self.nav_row(
                "nav-all",
                IconName::Inbox,
                t("nav.allTodos"),
                Page::AllTodos,
                cx,
            ))
            .child(self.nav_row(
                "nav-today",
                IconName::CalendarDays,
                t("nav.today"),
                Page::Today,
                cx,
            ))
            .child(self.nav_row(
                "nav-upcoming",
                IconName::CalendarClock,
                t("nav.upcoming"),
                Page::Upcoming,
                cx,
            ))
            .child(self.nav_row(
                "nav-completed",
                IconName::CircleCheck,
                t("nav.completed"),
                Page::Completed,
                cx,
            ))
            .child(self.nav_row(
                "nav-overdue",
                IconName::Clock,
                t("nav.overdue"),
                Page::Overdue,
                cx,
            ));

        if !collapsed {
            nav = nav.child(
                div()
                    .mt_3()
                    .mb_1()
                    .px_2()
                    .child(section_label(t("nav.quickAccess"))),
            );
        }
        nav = nav
            .child(self.nav_row(
                "nav-important",
                IconName::Star,
                t("nav.important"),
                Page::Important,
                cx,
            ))
            .child(self.nav_row(
                "nav-urgent",
                IconName::Flag,
                t("nav.urgent"),
                Page::Urgent,
                cx,
            ));

        let mut groups = v_flex().gap(px(2.0)).px_2();
        if !collapsed {
            groups = groups.child(
                h_flex()
                    .mt_3()
                    .mb_1()
                    .px_2()
                    .items_center()
                    .justify_between()
                    .child(section_label(t("group.title")))
                    .child(
                        app_icon_button(cx, "group-add")
                            .ghost()
                            .icon(IconName::Plus)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_group_create(window, cx)
                            })),
                    ),
            );
        }
        for group in self.store.groups() {
            let active = self.state.page == Page::Group(group.id);
            let count = self
                .store
                .todos()
                .iter()
                .filter(|todo| todo.group_id == Some(group.id))
                .count();
            let color = group.color;
            let icon = group.icon.clone();
            let page = Page::Group(group.id);
            let group_id = group.id;
            let group_for_edit = (*group).clone();
            let actions = if collapsed {
                None
            } else {
                Some(
                    h_flex()
                        .id(("group-actions", group_id as u64))
                        .gap_1()
                        .items_center()
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .child(
                            app_icon_button(cx, ("group-edit", group_id as u64))
                                .ghost()
                                .icon(IconName::Pencil)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.open_group_edit(group_for_edit.clone(), window, cx)
                                })),
                        )
                        .child(
                            app_icon_button(cx, ("group-delete", group_id as u64))
                                .ghost()
                                .icon(IconName::Trash)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.delete_group(group_id, cx)
                                })),
                        ),
                )
            };
            groups = groups.child(
                div()
                    .id(SharedString::from(format!("group-{}", group.id)))
                    .h(px(34.0))
                    .w_full()
                    .px_3()
                    .rounded(radius)
                    .flex()
                    .items_center()
                    .gap_2()
                    .cursor_pointer()
                    .text_color(sidebar_fg)
                    .when(active, |this| {
                        this.bg(theme::accent().opacity(0.14)).font_bold()
                    })
                    .hover(move |this| this.bg(accent))
                    .on_click(cx.listener(move |this, _, window, cx| this.go_to(page, window, cx)))
                    .tooltip({
                        let name = SharedString::from(group.name.clone());
                        move |window, cx| Tooltip::new(name.clone()).build(window, cx)
                    })
                    .child(if icon.is_empty() || icon.is_ascii() {
                        dot(color, 8.0).into_any_element()
                    } else {
                        div()
                            .w(px(18.0))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_sm()
                            .child(Label::new(SharedString::from(icon)))
                            .into_any_element()
                    })
                    .when(!collapsed, |this| {
                        this.child(
                            div().flex_1().min_w(px(0.0)).text_sm().child(
                                Label::new(group.name.clone())
                                    .truncate()
                                    .line_height(px(34.0))
                                    .text_color(if active { theme::accent() } else { sidebar_fg }),
                            ),
                        )
                        .child(caption(SharedString::from(count.to_string())))
                    })
                    .when_some(actions, |this, actions| this.child(actions)),
            );
        }

        let mut tags = v_flex().gap(px(2.0)).px_2();
        if !collapsed {
            tags = tags.child(
                h_flex()
                    .mt_3()
                    .mb_1()
                    .px_2()
                    .items_center()
                    .justify_between()
                    .child(section_label(t("tag.title")))
                    .child(
                        app_icon_button(cx, "tag-add")
                            .ghost()
                            .icon(IconName::Plus)
                            .on_click(
                                cx.listener(|this, _, window, cx| this.open_tag_create(window, cx)),
                            ),
                    ),
            );
        }
        for tag in self.store.tags() {
            let active = self.state.page == Page::Tag(tag.id);
            let color = tag.color;
            let page = Page::Tag(tag.id);
            let tag_id = tag.id;
            let tag_for_edit = (*tag).clone();
            let actions = if collapsed {
                None
            } else {
                Some(
                    h_flex()
                        .id(("tag-actions", tag_id as u64))
                        .gap_1()
                        .items_center()
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .child(
                            app_icon_button(cx, ("tag-edit", tag_id as u64))
                                .ghost()
                                .icon(IconName::Pencil)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.open_tag_edit(tag_for_edit.clone(), window, cx)
                                })),
                        )
                        .child(
                            app_icon_button(cx, ("tag-delete", tag_id as u64))
                                .ghost()
                                .icon(IconName::Trash)
                                .on_click(
                                    cx.listener(move |this, _, _, cx| this.delete_tag(tag_id, cx)),
                                ),
                        ),
                )
            };
            tags = tags.child(
                div()
                    .id(SharedString::from(format!("tag-{}", tag.id)))
                    .h(px(32.0))
                    .w_full()
                    .px_3()
                    .rounded(radius)
                    .flex()
                    .items_center()
                    .gap_2()
                    .cursor_pointer()
                    .text_color(sidebar_fg)
                    .when(active, |this| {
                        this.bg(theme::accent().opacity(0.14)).font_bold()
                    })
                    .hover(move |this| this.bg(accent))
                    .on_click(cx.listener(move |this, _, window, cx| this.go_to(page, window, cx)))
                    .tooltip({
                        let name = SharedString::from(tag.name.clone());
                        move |window, cx| Tooltip::new(name.clone()).build(window, cx)
                    })
                    .child(dot(color, 7.0))
                    .when(!collapsed, |this| {
                        this.child(
                            div().flex_1().min_w(px(0.0)).text_sm().child(
                                Label::new(tag.name.clone())
                                    .truncate()
                                    .line_height(px(32.0))
                                    .text_color(if active { theme::accent() } else { sidebar_fg }),
                            ),
                        )
                    })
                    .when_some(actions, |this, actions| this.child(actions)),
            );
        }

        let footer = v_flex()
            .px_2()
            .pb_3()
            .gap(px(2.0))
            .child(self.nav_row(
                "nav-stats",
                IconName::ChartColumn,
                t("stats.title"),
                Page::Stats,
                cx,
            ))
            .child(self.nav_row(
                "nav-settings",
                IconName::Settings,
                t("settings.title"),
                Page::Settings,
                cx,
            ))
            .child(
                div()
                    .id("theme-toggle")
                    .h(px(34.0))
                    .px_3()
                    .rounded(radius)
                    .flex()
                    .items_center()
                    .gap_2()
                    .cursor_pointer()
                    .text_color(sidebar_fg)
                    .hover(move |this| this.bg(accent))
                    .on_click(cx.listener(|this, _, window, cx| this.cycle_theme(window, cx)))
                    .child(
                        Icon::new(match self.state.theme {
                            ThemePreference::Light => IconName::Sun,
                            ThemePreference::Dark => IconName::Moon,
                            ThemePreference::System => IconName::SunMoon,
                        })
                        .size(px(16.0))
                        .text_color(cx.theme().muted_foreground),
                    )
                    .when(collapsed, |this| {
                        this.tooltip(move |window, cx| {
                            Tooltip::new(SharedString::from(crate::constants::TOOLTIP_THEME))
                                .build(window, cx)
                        })
                    })
                    .when(!collapsed, |this| {
                        this.child(
                            div().flex_1().text_sm().child(
                                Label::new(match self.state.theme {
                                    ThemePreference::Light => t("settings.themeLight"),
                                    ThemePreference::Dark => t("settings.themeDark"),
                                    ThemePreference::System => t("settings.themeAuto"),
                                })
                                .line_height(px(34.0)),
                            ),
                        )
                    }),
            );

        v_flex()
            .relative()
            .w(px(width))
            .flex_shrink_0()
            .h_full()
            .border_r_1()
            .border_color(sidebar_border)
            .bg(scroll_bg)
            .child(
                h_flex()
                    .h(px(60.0))
                    .px_3()
                    .items_center()
                    .justify_between()
                    .child(if collapsed {
                        div()
                            .id("sidebar-expand")
                            .w_full()
                            .h_full()
                            .rounded(radius)
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |this| this.bg(accent))
                            .tooltip(move |window, cx| {
                                Tooltip::new(SharedString::from(
                                    crate::constants::TOOLTIP_EXPAND_SIDEBAR,
                                ))
                                .build(window, cx)
                            })
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_sidebar(cx)))
                            .child(
                                Icon::new(IconName::PanelLeftOpen)
                                    .size(px(16.0))
                                    .text_color(sidebar_fg),
                            )
                            .into_any_element()
                    } else {
                        h_flex()
                            .w_full()
                            .h_full()
                            .items_center()
                            .justify_between()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        // 使用应用 logo，而不是纯色字母占位。
                                        // 万一资源加载失败，退回原来的字母方块，避免出现空白。
                                        img(crate::assets::APP_ICON_PATH)
                                            .flex_shrink_0()
                                            .w(px(24.0))
                                            .h(px(24.0))
                                            .object_fit(ObjectFit::Contain)
                                            .with_fallback(move || {
                                                div()
                                                    .w(px(24.0))
                                                    .h(px(24.0))
                                                    .rounded(px(7.0))
                                                    .bg(theme::accent())
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .text_xs()
                                                    .font_bold()
                                                    .text_color(theme::color(0xFFFFFF))
                                                    .child("R")
                                                    .into_any_element()
                                            }),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_bold()
                                            .child(SharedString::from(crate::constants::APP_NAME)),
                                    ),
                            )
                            .child(
                                div()
                                    .id("sidebar-collapse")
                                    .w(px(24.0))
                                    .h(px(24.0))
                                    .rounded(px(4.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .hover(move |this| this.bg(accent))
                                    .tooltip(move |window, cx| {
                                        Tooltip::new(SharedString::from(
                                            crate::constants::TOOLTIP_COLLAPSE_SIDEBAR,
                                        ))
                                        .build(window, cx)
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| this.toggle_sidebar(cx)))
                                    .child(
                                        Icon::new(IconName::PanelLeftClose)
                                            .size(px(16.0))
                                            .text_color(cx.theme().muted_foreground),
                                    ),
                            )
                            .into_any_element()
                    }),
            )
            .child(
                div()
                    .id("sidebar-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(nav)
                    .child(groups)
                    .child(tags),
            )
            .child(div().h(px(1.0)).w_full().bg(sidebar_border))
            .child(footer)
            // 放在最后，保证拖动手柄在其它子元素之上（绝对定位不会占布局）。
            .when(!collapsed, |this| {
                this.child(self.render_sidebar_resize_handle(width, cx))
            })
            .into_any_element()
    }

    /// 单个导航行。
    fn nav_row(
        &self,
        id: &'static str,
        icon: IconName,
        label: String,
        page: Page,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let label = SharedString::from(label);
        let collapsed = self.state.sidebar_collapsed;
        let active = self.state.page == page;
        let count = if page.is_list() {
            self.count_for(page)
        } else {
            0
        };
        let accent = cx.theme().sidebar_accent;
        let muted = cx.theme().muted_foreground;
        let radius = cx.theme().radius;
        let sidebar_fg = cx.theme().sidebar_foreground;

        div()
            .id(id)
            .h(px(34.0))
            .w_full()
            .px_3()
            .rounded(radius)
            .flex()
            .items_center()
            .gap_2()
            .text_color(sidebar_fg)
            .cursor_pointer()
            .when(active, |this| {
                this.bg(theme::accent().opacity(0.14)).font_bold()
            })
            .hover(move |this| this.bg(accent))
            .on_click(cx.listener(move |this, _, window, cx| this.go_to(page, window, cx)))
            .tooltip({
                let text = label.clone();
                move |window, cx| Tooltip::new(text.clone()).build(window, cx)
            })
            .child(Icon::new(icon).size(px(16.0)).text_color(if active {
                theme::accent()
            } else {
                muted
            }))
            .when(!collapsed, |this| {
                this.child(
                    div().flex_1().min_w(px(0.0)).text_sm().child(
                        Label::new(label.clone())
                            .truncate()
                            .line_height(px(34.0))
                            .text_color(if active { theme::accent() } else { sidebar_fg }),
                    ),
                )
                .when(count > 0, |this| {
                    this.child(
                        div()
                            .px(px(6.0))
                            .rounded_full()
                            .bg(cx.theme().background)
                            .text_xs()
                            .text_color(muted)
                            .child(SharedString::from(count.to_string())),
                    )
                })
            })
            .into_any_element()
    }

    /// 侧边栏右边缘的拖动条：按住拖动可调整菜单宽度。
    ///
    /// 这里只记录拖动起点；宽度更新放在 `Workspace::render` 的根节点上，
    /// 因为 GPUI 的鼠标移动监听按命中区域分发——指针一旦离开这条 6px
    /// 的手柄，手柄上的监听就收不到后续移动事件了。
    fn render_sidebar_resize_handle(&self, width: f32, cx: &mut Context<Self>) -> AnyElement {
        div()
            .id("sidebar-resize-handle")
            .absolute()
            .top_0()
            .bottom_0()
            .right(px(-3.0))
            .w(px(6.0))
            .cursor_col_resize()
            .hover(move |this| this.bg(theme::accent().opacity(0.35)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &gpui_kit::MouseDownEvent, _, _| {
                    this.sidebar_drag_origin = Some((f32::from(event.position.x), width));
                }),
            )
            .into_any_element()
    }
}
