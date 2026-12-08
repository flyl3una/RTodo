//! 新建任务对话框。
//!
//! 表单实体在打开对话框之前创建，对话框的 builder 只负责渲染，
//! 避免 builder 重跑时丢失输入内容。

use crate::constants::{CREATE_NOTES_DEFAULT_HEIGHT, NOTES_MAX_HEIGHT, NOTES_MIN_HEIGHT};
use crate::i18n::t;
use crate::state::{due_preset, to_civil, CreateDefaults, Group, Priority, Tag, TodoDraft};
use crate::theme;
use crate::views::widgets::{app_button, field_label, h_line};
use crate::views::Workspace;
use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::date_picker::{DatePicker, DatePickerState, DateTime};
use gpui_kit::component::input::{Input, InputState, Textarea, TextareaState};
use gpui_kit::component::radio::{Radio, RadioGroup};
use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::select::{Select, SelectState};
use gpui_kit::component::tag::Tag as TagChip;
use gpui_kit::component::time_field::TimePrecision;
use gpui_kit::component::{
    h_flex, label::Label, v_flex, ActiveTheme as _, Sizable as _, WindowExt,
};
use gpui_kit::prelude::*;
use gpui_kit::{
    div, px, App, Context, DragMoveEvent, Entity, MouseButton, Render, SharedString, WeakEntity,
    Window,
};

/// 新建任务表单。
pub struct CreateForm {
    workspace: WeakEntity<Workspace>,
    title: Entity<InputState>,
    notes: Entity<TextareaState>,
    due: Entity<DatePickerState>,
    notes_height: f32,
    notes_drag_origin: Option<(f32, f32)>,
    groups: Vec<Group>,
    tags: Vec<Tag>,
    group_select: Entity<SelectState<SearchableVec<String>>>,
    tag_ids: Vec<i64>,
    priority: Priority,
    /// 是否预置星标（从“重要”页新建时为 true）。
    starred: bool,
    error: Option<SharedString>,
}

/// 拖拽描述框下边缘时的拖拽数据。
#[derive(Clone)]
struct ResizeNotes;

impl Render for ResizeNotes {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

impl CreateForm {
    /// 创建表单并预填输入框。
    ///
    /// `defaults` 来自当前页面与筛选条件，用于预选任务组/标签/优先级，
    /// 避免用户在某个任务组或标签页里点“新建”后还要再选一遍。
    pub fn new(
        workspace: WeakEntity<Workspace>,
        groups: Vec<Group>,
        tags: Vec<Tag>,
        defaults: CreateDefaults,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let defaults = defaults.sanitize(&groups, &tags);
        let title =
            cx.new(|cx| InputState::new(window, cx).placeholder(t("todo.titlePlaceholder")));
        let notes = cx
            .new(|cx| TextareaState::new(window, cx).placeholder(t("todo.descriptionPlaceholder")));
        let due = cx.new(|cx| {
            DatePickerState::new(window, cx)
                .time_precision(TimePrecision::Minute)
                .date_format("%Y-%m-%d %H:%M")
        });
        let group_items = crate::views::group_select::items(&groups);
        let group_index = crate::views::group_select::selected_index(&groups, defaults.group_id);
        let group_select = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(group_items),
                Some(group_index),
                window,
                cx,
            )
        });
        Self {
            workspace,
            title,
            notes,
            due,
            notes_height: CREATE_NOTES_DEFAULT_HEIGHT,
            notes_drag_origin: None,
            groups,
            tags,
            group_select,
            tag_ids: defaults.tag_ids,
            priority: defaults.priority.unwrap_or(Priority::Normal),
            starred: defaults.starred,
            error: None,
        }
    }

    /// 读取表单内容，生成新建请求。
    pub fn to_draft(&self, cx: &App) -> TodoDraft {
        let due_at = match self.due.read(cx).date_time() {
            DateTime::Single(value) => value.and_then(crate::state::from_civil),
            DateTime::Range(_, _) => None,
        };
        TodoDraft {
            title: self.title.read(cx).value().to_string(),
            notes: self.notes.read(cx).value().to_string(),
            group_id: crate::views::group_select::selected_group_id(
                self.group_select.read(cx),
                &self.groups,
            ),
            tag_ids: self.tag_ids.clone(),
            priority: self.priority,
            starred: self.starred,
            due_at,
        }
    }

    fn set_due_preset(&mut self, days: i64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(value) = to_civil(due_preset(days)) else {
            return;
        };
        self.due.update(cx, |state, cx| {
            state.set_date_time(DateTime::Single(Some(value)), window, cx);
        });
        cx.notify();
    }

    fn clear_due(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.due.update(cx, |state, cx| {
            state.set_date_time(DateTime::Single(None), window, cx);
        });
        cx.notify();
    }
}

impl Render for CreateForm {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let workspace = self.workspace.clone();
        let cancel_workspace = workspace.clone();
        let form = cx.entity();
        let group_control = Select::new(&self.group_select).w_full();

        let mut tag_row = h_flex().gap_2().flex_wrap();
        for tag in self.tags.clone() {
            let id = tag.id;
            let selected = self.tag_ids.contains(&id);
            let name = tag.name.clone();
            let color = theme::color(tag.color);
            let tag_el = if selected {
                TagChip::primary()
                    .rounded_full()
                    .child(Label::new(SharedString::from(name)))
            } else {
                TagChip::custom(color.opacity(0.16), color, color.opacity(0.55))
                    .rounded_full()
                    .child(Label::new(SharedString::from(name)))
            };
            tag_row = tag_row.child(
                div()
                    .id(("create-tag", id as u64))
                    .rounded_full()
                    .border_1()
                    .border_color(if selected {
                        theme::accent()
                    } else {
                        cx.theme().border.opacity(0.0)
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.tag_ids = if selected { Vec::new() } else { vec![id] };
                        cx.notify();
                    }))
                    .child(tag_el),
            );
        }

        let priority_row = RadioGroup::horizontal("create-priority-group")
            .selected_index(Some(match self.priority {
                Priority::Normal => 0,
                Priority::Important => 1,
                Priority::Urgent => 2,
            }))
            .on_change(cx.listener(|this, index: &usize, _, cx| {
                this.priority = match index {
                    1 => Priority::Important,
                    2 => Priority::Urgent,
                    _ => Priority::Normal,
                };
                cx.notify();
            }))
            .children(
                [Priority::Normal, Priority::Important, Priority::Urgent]
                    .iter()
                    .enumerate()
                    .map(|(index, priority)| {
                        Radio::new(("create-priority", index as u64)).label(t(priority.label_key()))
                    })
                    .collect::<Vec<_>>(),
            );

        v_flex()
            .w_full()
            .gap_4()
            .pt_1()
            .child(
                v_flex()
                    .gap_1()
                    .child(field_label(t("todo.todoTitle")))
                    .child(Input::new(&self.title).w_full()),
            )
            .child(
                v_flex()
                    .gap_1()
                    .child(field_label(t("todo.todoDescription")))
                    .child(Textarea::new(&self.notes).h(px(self.notes_height)).w_full())
                    .child(
                        div()
                            .id("create-notes-resize")
                            .h(px(10.0))
                            .w_full()
                            .cursor_row_resize()
                            .rounded(cx.theme().radius)
                            .hover(move |this| this.bg(theme::color(0xE4E4E7)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, event: &gpui_kit::MouseDownEvent, _, _| {
                                    this.notes_drag_origin =
                                        Some((f32::from(event.position.y), this.notes_height));
                                }),
                            )
                            .on_mouse_up_out(
                                MouseButton::Left,
                                cx.listener(|this, _, _, _| this.notes_drag_origin = None),
                            )
                            .on_drag(ResizeNotes, |drag, _, _, cx| {
                                cx.stop_propagation();
                                cx.new(|_| drag.clone())
                            })
                            .on_drag_move(cx.listener(
                                |this, event: &DragMoveEvent<ResizeNotes>, _, cx| {
                                    if let Some((origin_y, origin_height)) = this.notes_drag_origin
                                    {
                                        let delta = f32::from(event.event.position.y) - origin_y;
                                        this.notes_height = (origin_height + delta)
                                            .clamp(NOTES_MIN_HEIGHT, NOTES_MAX_HEIGHT);
                                        cx.notify();
                                    }
                                },
                            )),
                    ),
            )
            .child(
                v_flex()
                    .gap_2()
                    .child(field_label(t("todo.dueDate")))
                    .child(
                        DatePicker::new(&self.due)
                            .placeholder(t("todo.selectDueDate"))
                            .cleanable(true)
                            .w_full(),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .child(
                                app_button(cx, "due-today")
                                    .small()
                                    .label(t("date.today"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.set_due_preset(0, window, cx)
                                    })),
                            )
                            .child(
                                app_button(cx, "due-tomorrow")
                                    .small()
                                    .label(t("date.tomorrow"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.set_due_preset(1, window, cx)
                                    })),
                            )
                            .child(
                                app_button(cx, "due-week")
                                    .small()
                                    .label(t("date.week"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.set_due_preset(7, window, cx)
                                    })),
                            )
                            .child(
                                app_button(cx, "due-clear")
                                    .small()
                                    .ghost()
                                    .label(t("common.clear"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.clear_due(window, cx)
                                    })),
                            ),
                    ),
            )
            .child(
                v_flex()
                    .gap_2()
                    .child(field_label(t("todo.selectGroup")))
                    .child(group_control),
            )
            .child(
                v_flex()
                    .gap_2()
                    .child(field_label(t("todo.selectTags")))
                    .child(tag_row),
            )
            .child(
                v_flex()
                    .gap_2()
                    .child(field_label(t("common.priority")))
                    .child(priority_row),
            )
            .when_some(self.error.clone(), |this, error| {
                this.child(
                    div()
                        .text_xs()
                        .child(Label::new(error).text_color(theme::color(theme::DANGER))),
                )
            })
            .child(h_line(cx))
            .child(
                h_flex()
                    .justify_end()
                    .gap_2()
                    .child(
                        app_button(cx, "create-cancel")
                            .label(t("common.cancel"))
                            .on_click(move |_, window, cx| {
                                if let Some(workspace) = cancel_workspace.upgrade() {
                                    workspace.update(cx, |workspace, cx| {
                                        workspace.finish_create(cx);
                                    });
                                }
                                window.close_dialog(cx);
                            }),
                    )
                    .child(
                        app_button(cx, "create-submit")
                            .primary()
                            .label(t("common.create"))
                            .on_click(move |_, window, cx| {
                                let draft = form.read(cx).to_draft(cx);
                                if draft.title.trim().is_empty() {
                                    form.update(cx, |this, cx| {
                                        this.error =
                                            Some(SharedString::from(t("todo.titleRequired")));
                                        cx.notify();
                                    });
                                    return;
                                }
                                if let Some(workspace) = workspace.upgrade() {
                                    workspace.update(cx, |workspace, cx| {
                                        workspace.create_todo(draft, cx);
                                    });
                                }
                                window.close_dialog(cx);
                                window.push_notification(
                                    gpui_kit::component::notification::Notification::success(t(
                                        "todo.createSuccess",
                                    )),
                                    cx,
                                );
                            }),
                    ),
            )
    }
}
