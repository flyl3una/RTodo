//! 任务列表与卡片视图。

use crate::constants::{CARD_MAX_WIDTH, CARD_MIN_HEIGHT, CARD_MIN_WIDTH, DESCRIPTION_MAX_LINES};
use crate::i18n::t;
use crate::state::{format_due, now, Priority, Todo, TodoStatus, ViewMode};
use crate::theme;
use crate::views::widgets::{app_icon_button, caption, dot, empty_state, h_line, meta_caption};
use crate::views::Workspace;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::progress::Progress;
use gpui_kit::component::{
    h_flex, label::Label, v_flex, ActiveTheme as _, Icon, Sizable as _, StyledExt as _,
};
use gpui_kit::prelude::*;
use gpui_kit::{div, px, relative, AnyElement, App, Context, SharedString};

impl Workspace {
    /// 任务列表 / 卡片的入口。
    pub(crate) fn render_todo_content(&self, cx: &mut Context<Self>) -> AnyElement {
        let todos = self.visible_todos();
        if todos.is_empty() {
            return v_flex()
                .flex_1()
                .min_h_0()
                .w_full()
                .child(empty_state(t("todo.noTodosHint"), t("common.add")))
                .into_any_element();
        }
        match self.state.view_mode {
            ViewMode::List => self.render_list(&todos, cx),
            ViewMode::Card => self.render_cards(&todos, cx),
        }
    }

    fn metrics(&self) -> theme::Metrics {
        theme::Metrics::for_density(self.state.density)
    }

    fn render_list(&self, todos: &[&Todo], cx: &mut Context<Self>) -> AnyElement {
        let metrics = self.metrics();
        let list_gap = match self.state.density {
            crate::state::Density::Compact => px(4.0),
            _ => px(8.0),
        };
        let mut list = v_flex()
            .id("todo-list-scroll")
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scroll()
            .p(metrics.content_padding)
            .gap(list_gap);
        for todo in todos {
            list = list.child(self.render_row(todo, cx));
        }
        list.into_any_element()
    }

    fn render_row(&self, todo: &Todo, cx: &mut Context<Self>) -> AnyElement {
        let metrics = self.metrics();
        let id = todo.id;
        let done = todo.status.is_done();
        let selected = self.selected_id == Some(id);
        let (due_text, due_color) = due_label(todo, now(), theme::is_dark(cx));
        let group = todo
            .group_id
            .and_then(|group_id| self.store.group(group_id));
        let tags: Vec<_> = todo
            .tag_ids
            .iter()
            .filter_map(|tag_id| self.store.tag(*tag_id))
            .collect();
        let steps_total = todo.steps.len();
        let steps_done = todo.done_steps();
        let expanded = self.expanded_steps.contains(&id);
        let pending_delete = self.pending_delete == Some(id);
        let muted = cx.theme().muted_foreground;

        let title_color = if done { muted } else { cx.theme().foreground };
        let hover_bg = cx.theme().list_hover;

        // 左侧内容：上标题、中描述、下元信息。
        let mut content =
            v_flex().flex_1().min_w(px(0.0)).gap_1().child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .id(("todo-title", id as u64))
                            .flex_1()
                            .min_w(px(0.0))
                            .truncate()
                            .text_sm()
                            .font_bold()
                            .text_color(title_color)
                            .when(done, |this| this.line_through())
                            .cursor_pointer()
                            .hover(move |this| this.text_color(theme::accent()))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.todo_clicked(id, window, cx)
                            }))
                            .child(
                                Label::new(todo.title.clone())
                                    .truncate()
                                    .text_color(title_color),
                            ),
                    )
                    .when(steps_total > 0, |this| {
                        this.child(
                            div()
                                .id(("steps-toggle", id as u64))
                                .h(px(22.0))
                                .px_2()
                                .rounded_full()
                                .flex()
                                .items_center()
                                .gap_1()
                                .bg(cx.theme().muted)
                                .text_xs()
                                .line_height(relative(1.0))
                                .text_color(muted)
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    if this.expanded_steps.contains(&id) {
                                        this.expanded_steps.remove(&id);
                                    } else {
                                        this.expanded_steps.insert(id);
                                    }
                                    cx.notify();
                                }))
                                .child(
                                    Icon::new(if expanded {
                                        IconName::ChevronDown
                                    } else {
                                        IconName::ChevronRight
                                    })
                                    .size(px(12.0)),
                                )
                                .child(SharedString::from(format!("{steps_done}/{steps_total}"))),
                        )
                    }),
            );

        if !todo.notes.is_empty() {
            content = content.child(
                div().w_full().min_w(px(0.0)).text_xs().truncate().child(
                    Label::new(todo.notes.clone())
                        .truncate()
                        .text_color(theme::color(theme::TEXT_SECONDARY)),
                ),
            );
        }

        content = content.child(self.render_meta(todo, group, &tags, &due_text, due_color, cx));

        let main = h_flex()
            .w_full()
            .min_h(metrics.row_height)
            .px_3()
            .py(metrics.row_padding_y)
            .gap_3()
            .items_start()
            .child(
                div()
                    .id(("row-check", id as u64))
                    .mt(px(2.0))
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        Checkbox::new(("todo-check", id as u64))
                            .checked(done)
                            .on_change(cx.listener(move |this, _, _, cx| {
                                this.toggle_done(id, cx);
                            })),
                    ),
            )
            .child(content)
            .child(
                h_flex()
                    .id(("row-actions", id as u64))
                    .gap_1()
                    .items_center()
                    .flex_shrink_0()
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        app_icon_button(cx, ("todo-star", id as u64))
                            .ghost()
                            .icon(IconName::Star)
                            .when(todo.starred, |this| {
                                this.text_color(theme::color(theme::WARNING))
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.toggle_star(id, cx);
                            })),
                    )
                    .child(
                        app_icon_button(cx, ("todo-edit", id as u64))
                            .ghost()
                            .icon(IconName::Pencil)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.todo_clicked(id, window, cx)
                            })),
                    )
                    .child(
                        app_icon_button(cx, ("todo-delete", id as u64))
                            .ghost()
                            .when(pending_delete, |this| this.danger())
                            .icon(IconName::Trash)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.request_delete(id, cx);
                            })),
                    ),
            );

        v_flex()
            .id(("todo-row", id as u64))
            .w_full()
            .rounded(cx.theme().radius_lg)
            .border_1()
            .border_color(if selected {
                theme::accent()
            } else {
                cx.theme().border
            })
            .bg(cx.theme().popover)
            .hover(move |this| this.bg(hover_bg))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.todo_clicked(id, window, cx);
            }))
            .child(main)
            .when(expanded, |this| {
                this.child(h_line(cx)).child(
                    v_flex()
                        .id(("row-steps", id as u64))
                        .px(px(52.0))
                        .py_2()
                        .gap_1()
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .child(self.render_steps_inline(todo, cx)),
                )
            })
            .into_any_element()
    }

    /// 卡片/列表行底部的元信息：截止时间、任务组、标签、重要与紧急标记。
    fn render_meta(
        &self,
        todo: &Todo,
        group: Option<&crate::state::Group>,
        tags: &[&crate::state::Tag],
        due_text: &str,
        due_color: u32,
        cx: &App,
    ) -> AnyElement {
        let dark = theme::is_dark(cx);
        let mut meta = h_flex()
            .w_full()
            .min_w(px(0.0))
            .gap_2()
            .items_center()
            .flex_wrap()
            .child(
                div().flex_shrink_0().text_xs().child(
                    Label::new(SharedString::from(due_text.to_string()))
                        .text_color(theme::color(due_color)),
                ),
            );

        if let Some(group) = group {
            meta = meta.child(
                h_flex()
                    .flex_shrink_0()
                    .gap_1()
                    .items_center()
                    .child(dot(group.color, 6.0))
                    .child(meta_caption(cx, group.name.clone())),
            );
        }

        for tag in tags {
            meta = meta.child(
                h_flex()
                    .flex_shrink_0()
                    .gap_1()
                    .items_center()
                    .px(px(6.0))
                    .rounded_full()
                    .bg(theme::color(theme::meta_chip_bg(dark)))
                    .child(dot(tag.color, 5.0))
                    .child(meta_caption(cx, tag.name.clone())),
            );
        }

        if todo.starred {
            meta = meta.child(
                h_flex()
                    .flex_shrink_0()
                    .gap_1()
                    .items_center()
                    .child(
                        Icon::new(IconName::Star)
                            .size(px(12.0))
                            .text_color(theme::color(theme::meta_warning_color(dark))),
                    )
                    .child(meta_caption(cx, t("nav.important"))),
            );
        }

        // 星标即“重要”，此处仅补充“紧急/重要优先级”中的紧急标记，避免重复显示。
        if todo.priority == Priority::Urgent {
            meta = meta.child(meta_badge(
                dark,
                theme::meta_danger_color(dark),
                t("priority.urgent"),
            ));
        } else if todo.priority == Priority::Important && !todo.starred {
            meta = meta.child(meta_badge(
                dark,
                theme::meta_warning_color(dark),
                t("priority.important"),
            ));
        }

        meta.into_any_element()
    }

    fn render_steps_inline(&self, todo: &Todo, cx: &mut Context<Self>) -> AnyElement {
        let todo_id = todo.id;
        let muted = cx.theme().muted_foreground;
        let mut list = v_flex().gap_1().pt_1();
        for step in &todo.steps {
            let step_id = step.id;
            let done = step.done;
            list = list.child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        Checkbox::new(("step-check", step_id as u64))
                            .small()
                            .checked(done)
                            .on_change(cx.listener(move |this, _, _, cx| {
                                this.toggle_step(todo_id, step_id, cx);
                            })),
                    )
                    .child(div().flex_1().text_xs().child(
                        Label::new(step.title.clone()).text_color(if done {
                            muted
                        } else {
                            cx.theme().foreground
                        }),
                    ))
                    .child(
                        div()
                            .id(("step-delete", step_id as u64))
                            .text_xs()
                            .text_color(muted)
                            .cursor_pointer()
                            .hover(move |this| this.text_color(theme::color(theme::DANGER)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.delete_step(todo_id, step_id, cx);
                            }))
                            .child(Icon::new(IconName::X).size(px(12.0))),
                    ),
            );
        }
        list.into_any_element()
    }

    fn render_cards(&self, todos: &[&Todo], cx: &mut Context<Self>) -> AnyElement {
        let metrics = self.metrics();
        v_flex()
            .id("todo-card-scroll")
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scroll()
            .p(metrics.content_padding)
            .child(
                h_flex()
                    .flex_wrap()
                    .items_stretch()
                    .gap(metrics.card_gap)
                    .children(todos.iter().map(|todo| self.render_card(todo, cx))),
            )
            .into_any_element()
    }

    fn render_card(&self, todo: &Todo, cx: &mut Context<Self>) -> AnyElement {
        let metrics = self.metrics();
        let id = todo.id;
        let done = todo.status.is_done();
        let selected = self.selected_id == Some(id);
        let muted = cx.theme().muted_foreground;
        let (due_text, due_color) = due_label(todo, now(), theme::is_dark(cx));
        let group = todo
            .group_id
            .and_then(|group_id| self.store.group(group_id));
        let tags: Vec<_> = todo
            .tag_ids
            .iter()
            .filter_map(|tag_id| self.store.tag(*tag_id))
            .collect();
        let pending_delete = self.pending_delete == Some(id);

        // 左侧内容：标题、描述、进度、元信息。
        let mut content = v_flex().flex_1().min_w(px(0.0)).gap_2().child(
            div()
                .id(("card-title", id as u64))
                .w_full()
                .min_w(px(0.0))
                .truncate()
                .text_sm()
                .font_bold()
                .when(done, |this| this.line_through())
                .child(
                    Label::new(todo.title.clone())
                        .truncate()
                        .text_color(if done { muted } else { cx.theme().foreground }),
                ),
        );

        if !todo.notes.is_empty() {
            content = content.child(
                div()
                    .w_full()
                    .min_w(px(0.0))
                    .text_xs()
                    .line_height(relative(1.4))
                    .overflow_hidden()
                    .text_ellipsis()
                    .line_clamp(DESCRIPTION_MAX_LINES)
                    .child(
                        Label::new(todo.notes.clone())
                            .text_color(theme::color(theme::TEXT_SECONDARY)),
                    ),
            );
        }

        if !todo.steps.is_empty() {
            content = content.child(
                v_flex()
                    .gap_1()
                    .child(
                        Progress::new(("card-progress", id as u64))
                            .value(todo.step_progress() * crate::constants::PERCENT_SCALE)
                            .w_full(),
                    )
                    .child(caption(SharedString::from(format!(
                        "{} {}/{}",
                        t("step.steps"),
                        todo.done_steps(),
                        todo.steps.len()
                    )))),
            );
        }

        content = content.child(self.render_meta(todo, group, &tags, &due_text, due_color, cx));

        h_flex()
            .id(("todo-card", id as u64))
            .flex_1()
            .min_w(px(CARD_MIN_WIDTH))
            .max_w(px(CARD_MAX_WIDTH))
            .min_h(px(CARD_MIN_HEIGHT))
            .p_4()
            .gap_3()
            .items_start()
            .rounded(cx.theme().radius_lg)
            .border_1()
            .border_color(if selected {
                theme::accent()
            } else {
                cx.theme().border
            })
            .bg(cx.theme().popover)
            .cursor_pointer()
            .when(
                self.state.density == crate::state::Density::Compact,
                |this| this.min_h(metrics.stat_card_height),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.todo_clicked(id, window, cx);
            }))
            .child(content)
            .child(
                v_flex()
                    .id(("card-actions", id as u64))
                    .gap_1()
                    .items_center()
                    .flex_shrink_0()
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        app_icon_button(cx, ("card-star", id as u64))
                            .ghost()
                            .icon(IconName::Star)
                            .when(todo.starred, |this| {
                                this.text_color(theme::color(theme::WARNING))
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.toggle_star(id, cx);
                            })),
                    )
                    .child(
                        app_icon_button(cx, ("card-edit", id as u64))
                            .ghost()
                            .icon(IconName::Pencil)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.todo_clicked(id, window, cx)
                            })),
                    )
                    .child(
                        app_icon_button(cx, ("card-check", id as u64))
                            .when(!done, |this| this.primary())
                            .when(pending_delete, |this| this.danger())
                            .icon(if done {
                                IconName::RotateCcw
                            } else {
                                IconName::CircleCheck
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.toggle_done(id, cx);
                            })),
                    ),
            )
            .into_any_element()
    }
}

/// 浅色优先级标记胶囊。
fn meta_badge(dark: bool, foreground: u32, text: impl Into<SharedString>) -> AnyElement {
    div()
        .flex_shrink_0()
        .px_2()
        .py(px(1.0))
        .rounded_full()
        .bg(theme::color(theme::meta_chip_bg(dark)))
        .text_xs()
        .child(Label::new(text).text_color(theme::color(foreground)))
        .into_any_element()
}

/// 计算截止时间文案与颜色。
fn due_label(todo: &Todo, timestamp: chrono::NaiveDateTime, dark: bool) -> (String, u32) {
    let normal = theme::meta_text_color(dark);
    let overdue = theme::meta_danger_color(dark);
    match todo.due_at {
        None => (t("todo.noDueDate").to_string(), normal),
        Some(due) => {
            if todo.status == TodoStatus::Done {
                (format_due(due), normal)
            } else if due < timestamp {
                (
                    format!("{} {}", t("todo.overdue"), format_due(due)),
                    overdue,
                )
            } else {
                (format_due(due), normal)
            }
        }
    }
}
