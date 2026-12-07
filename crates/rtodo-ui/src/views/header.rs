//! 主内容区顶部：搜索、筛选、视图切换与新建任务。

use crate::i18n::t;
use crate::state::{now, Page, ViewMode};
use crate::theme;
use crate::views::widgets::app_button;
use crate::views::Workspace;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{ButtonGroup, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::select::Select;
use gpui_kit::component::Selectable as _;
use gpui_kit::component::{
    h_flex, label::Label, v_flex, ActiveTheme as _, Sizable as _, StyledExt as _,
};
use gpui_kit::prelude::*;
use gpui_kit::{div, px, AnyElement, Context, SharedString};

impl Workspace {
    /// 渲染头部。
    pub(crate) fn render_header(&self, cx: &mut Context<Self>) -> AnyElement {
        let page_title = self.page_title();
        let visible = self.visible_todos();
        let total = visible.len();
        let done = visible.iter().filter(|todo| todo.status.is_done()).count();
        let filter_count = self.state.filter.active_count();

        let list_active = self.state.view_mode == ViewMode::List;
        let view_group = ButtonGroup::new("view-toggle")
            .child(
                app_button(cx, "view-list")
                    .small()
                    .icon(IconName::LayoutList)
                    .label(t("view.list"))
                    .selected(list_active),
            )
            .child(
                app_button(cx, "view-card")
                    .small()
                    .icon(IconName::LayoutGrid)
                    .label(t("view.card"))
                    .selected(!list_active),
            )
            .on_click(cx.listener(|this, clicks: &Vec<usize>, _, cx| {
                let mode = if clicks.contains(&0) {
                    ViewMode::List
                } else {
                    ViewMode::Card
                };
                this.set_view_mode(mode, cx);
            }));

        let header = h_flex()
            .h(px(60.0))
            .flex_shrink_0()
            .w_full()
            .px(px(24.0))
            .gap_3()
            .items_center()
            .border_b_1()
            .border_color(cx.theme().border)
            .child(
                v_flex()
                    .gap(px(1.0))
                    .child(
                        div()
                            .text_lg()
                            .font_bold()
                            .child(Label::new(SharedString::from(page_title))),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(Label::new(SharedString::from(format!("{done}/{total}")))),
                    ),
            )
            .child(div().flex_1())
            .child(
                div()
                    .flex_1()
                    .min_w(px(120.0))
                    .max_w(px(280.0))
                    .h(px(30.0))
                    .child(Input::new(&self.search_input).cleanable(true).w_full()),
            )
            .child(
                app_button(cx, "filter-btn")
                    .small()
                    .icon(IconName::Funnel)
                    .label(if filter_count > 0 {
                        format!("{} ({filter_count})", t("filter.title"))
                    } else {
                        t("filter.title").to_string()
                    })
                    .when(filter_count > 0, |this| this.primary())
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.filter_open = !this.filter_open;
                        cx.notify();
                    })),
            )
            .child(view_group)
            .child(
                app_button(cx, "new-todo")
                    .small()
                    .primary()
                    .icon(IconName::Plus)
                    .label(t("todo.createTodo"))
                    .on_click(cx.listener(|this, _, window, cx| this.open_create(window, cx))),
            );

        let mut root = v_flex().w_full().flex_shrink_0().child(header);
        if self.filter_open {
            root = root.child(self.render_filter_bar(cx));
        }
        root.into_any_element()
    }

    /// 当前页面标题（任务组 / 标签会替换为实际名称）。
    fn page_title(&self) -> String {
        match self.state.page {
            Page::Group(id) => self
                .store
                .group(id)
                .map(|group| group.name.clone())
                .unwrap_or_else(|| t("group.title").to_string()),
            Page::Tag(id) => self
                .store
                .tag(id)
                .map(|tag| tag.name.clone())
                .unwrap_or_else(|| t("tag.title").to_string()),
            page => t(page.title_key()).to_string(),
        }
    }

    /// 筛选栏：全部使用下拉框。
    fn render_filter_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let muted_fg = cx.theme().muted_foreground;

        let field = |label: String, control: AnyElement| {
            v_flex()
                .gap_1()
                .w(px(156.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(muted_fg)
                        .child(Label::new(SharedString::from(label))),
                )
                .child(control)
        };

        let mut controls = h_flex().gap_3().flex_wrap().items_end();
        controls = controls
            .child(field(
                t("common.status"),
                Select::new(&self.filter_status_select)
                    .w_full()
                    .into_any_element(),
            ))
            .child(field(
                t("common.priority"),
                Select::new(&self.filter_priority_select)
                    .w_full()
                    .into_any_element(),
            ))
            .child(field(
                t("common.group"),
                Select::new(&self.filter_group_select)
                    .w_full()
                    .into_any_element(),
            ))
            .child(field(
                t("common.tags"),
                Select::new(&self.filter_tag_select)
                    .w_full()
                    .into_any_element(),
            ))
            .child(
                app_button(cx, "filter-reset")
                    .small()
                    .outline()
                    .label(t("filter.reset"))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.state.filter.reset();
                        this.reset_filter_selects(window, cx);
                        cx.notify();
                    })),
            )
            .child(div().flex_1())
            .child(
                div()
                    .text_xs()
                    .text_color(muted_fg)
                    .child(Label::new(SharedString::from(format!(
                        "{} {}",
                        t("stats.total"),
                        self.visible_todos().len()
                    )))),
            );

        let today = now();
        let overdue = self.store.overdue_count(today);

        v_flex()
            .w_full()
            .flex_shrink_0()
            .gap_2()
            .px(px(24.0))
            .py_3()
            .bg(cx.theme().muted)
            .border_b_1()
            .border_color(cx.theme().border)
            .child(controls)
            .when(overdue > 0, |this| {
                this.child(
                    div()
                        .text_xs()
                        .text_color(theme::color(theme::DANGER))
                        .child(Label::new(SharedString::from(format!(
                            "{} {overdue}",
                            t("stats.overdue")
                        )))),
                )
            })
            .into_any_element()
    }
}
