//! 右侧任务详情 Sheet：查看与编辑任务、步骤和附件。

use crate::constants::{DETAIL_NOTES_DEFAULT_HEIGHT, NOTES_MAX_HEIGHT, NOTES_MIN_HEIGHT};
use crate::i18n::t;
use crate::state::{due_preset, format_datetime, to_civil, Group, Priority, Tag, Todo, TodoStatus};
use crate::theme;
use crate::views::widgets::{app_button, caption, chip_button, field_label, h_line};
use crate::views::Workspace;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::date_picker::{DatePicker, DatePickerState, DateTime};
use gpui_kit::component::input::{Input, InputState, Textarea, TextareaState};
use gpui_kit::component::radio::{Radio, RadioGroup};
use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::select::{Select, SelectState};
use gpui_kit::component::tag::Tag as TagChip;
use gpui_kit::component::time_field::TimePrecision;
use gpui_kit::component::{
    h_flex, label::Label, v_flex, ActiveTheme as _, Icon, Sizable as _, WindowExt,
};
use gpui_kit::prelude::*;
use gpui_kit::{
    div, px, App, Context, DragMoveEvent, Entity, MouseButton, PathPromptOptions, Render,
    SharedString, WeakEntity, Window,
};

/// 任务详情表单。
pub struct DetailForm {
    workspace: WeakEntity<Workspace>,
    todo: Todo,
    groups: Vec<Group>,
    tags: Vec<Tag>,
    group_select: Entity<SelectState<SearchableVec<String>>>,
    title: Entity<InputState>,
    notes: Entity<TextareaState>,
    due: Entity<DatePickerState>,
    new_step: Entity<InputState>,
    notes_height: f32,
    notes_drag_origin: Option<(f32, f32)>,
    error: Option<SharedString>,
    confirm_delete: bool,
}

/// 拖拽描述框下边缘时的拖拽数据。
#[derive(Clone)]
struct ResizeNotes;

impl Render for ResizeNotes {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

impl DetailForm {
    /// 根据任务快照创建表单。
    pub fn new(
        workspace: WeakEntity<Workspace>,
        todo: Todo,
        groups: Vec<Group>,
        tags: Vec<Tag>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let title_value = todo.title.clone();
        let notes_value = todo.notes.clone();
        let due_value = todo.due_at.and_then(to_civil);

        let title = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(title_value)
                .placeholder(t("todo.titlePlaceholder"))
        });
        let notes = cx.new(|cx| {
            TextareaState::new(window, cx)
                .default_value(notes_value)
                .placeholder(t("todo.descriptionPlaceholder"))
        });
        let due = cx.new(|cx| {
            let mut state = DatePickerState::new(window, cx)
                .time_precision(TimePrecision::Minute)
                .date_format("%Y-%m-%d %H:%M");
            if let Some(value) = due_value {
                state.set_date_time(DateTime::Single(Some(value)), window, cx);
            }
            state
        });
        let new_step =
            cx.new(|cx| InputState::new(window, cx).placeholder(t("step.stepPlaceholder")));
        let group_items = crate::views::group_select::items(&groups);
        let group_index = crate::views::group_select::selected_index(&groups, todo.group_id);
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
            todo,
            groups,
            tags,
            group_select,
            title,
            notes,
            due,
            new_step,
            notes_height: DETAIL_NOTES_DEFAULT_HEIGHT,
            notes_drag_origin: None,
            error: None,
            confirm_delete: false,
        }
    }

    fn build_todo(&self, cx: &App) -> Todo {
        let mut todo = self.todo.clone();
        todo.title = self.title.read(cx).value().to_string();
        todo.notes = self.notes.read(cx).value().to_string();
        todo.group_id =
            crate::views::group_select::selected_group_id(self.group_select.read(cx), &self.groups);
        todo.due_at = match self.due.read(cx).date_time() {
            DateTime::Single(value) => value.and_then(crate::state::from_civil),
            DateTime::Range(_, _) => None,
        };
        todo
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

    fn reload_children(&mut self, cx: &App) {
        if let Some(todo) = self
            .workspace
            .upgrade()
            .and_then(|workspace| workspace.read(cx).todo_snapshot(self.todo.id))
        {
            self.todo.steps = todo.steps;
            self.todo.attachments = todo.attachments;
        }
    }

    /// 写操作完成后同步步骤、附件与状态，避免异步落库导致界面陈旧。
    pub(crate) fn sync_children(&mut self, todo: &Todo, cx: &mut Context<Self>) {
        self.todo.steps = todo.steps.clone();
        self.todo.attachments = todo.attachments.clone();
        self.todo.status = todo.status;
        self.todo.priority = todo.priority;
        self.todo.starred = todo.starred;
        self.todo.group_id = todo.group_id;
        cx.notify();
    }
}

impl Render for DetailForm {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let workspace = self.workspace.clone();
        let form = cx.entity();
        let todo_id = self.todo.id;

        let mut status_row = h_flex().gap_2();
        for (status, key) in [
            (TodoStatus::Todo, "status.todo"),
            (TodoStatus::InProgress, "status.inProgress"),
            (TodoStatus::Done, "status.done"),
        ] {
            let active = self.todo.status == status;
            status_row = status_row.child(
                chip_button(
                    cx,
                    SharedString::from(format!("detail-status-{key}")),
                    t(key),
                    active,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.todo.status = status;
                    cx.notify();
                })),
            );
        }

        let priority_row = RadioGroup::horizontal("detail-priority-group")
            .selected_index(Some(match self.todo.priority {
                Priority::Normal => 0,
                Priority::Important => 1,
                Priority::Urgent => 2,
            }))
            .on_change(cx.listener(|this, index: &usize, _, cx| {
                this.todo.priority = match index {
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
                        Radio::new(("detail-priority", index as u64)).label(t(priority.label_key()))
                    })
                    .collect::<Vec<_>>(),
            );

        let group_control = Select::new(&self.group_select).w_full();

        let mut tag_row = h_flex().gap_2().flex_wrap();
        for tag in self.tags.clone() {
            let id = tag.id;
            let selected = self.todo.tag_ids.contains(&id);
            let name = tag.name.clone();
            let color = theme::color(tag.color);
            let tag_el = if selected {
                TagChip::primary()
                    .small()
                    .rounded_full()
                    .child(Label::new(SharedString::from(name)))
            } else {
                TagChip::custom(color.opacity(0.16), color, color.opacity(0.55))
                    .small()
                    .rounded_full()
                    .child(Label::new(SharedString::from(name)))
            };
            tag_row = tag_row.child(
                div()
                    .id(("detail-tag", id as u64))
                    .rounded_full()
                    .border_1()
                    .border_color(if selected {
                        theme::accent()
                    } else {
                        cx.theme().border.opacity(0.0)
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.todo.tag_ids = if selected { Vec::new() } else { vec![id] };
                        cx.notify();
                    }))
                    .child(tag_el),
            );
        }

        let mut step_list = v_flex().gap_1();
        for step in &self.todo.steps {
            let step_id = step.id;
            let done = step.done;
            step_list = step_list.child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        Checkbox::new(("detail-step", step_id as u64))
                            .small()
                            .checked(done)
                            .on_change(cx.listener(move |this, _, _, cx| {
                                if let Some(step) =
                                    this.todo.steps.iter_mut().find(|item| item.id == step_id)
                                {
                                    step.done = !step.done;
                                }
                                if let Some(workspace) = this.workspace.upgrade() {
                                    workspace.update(cx, |workspace, cx| {
                                        workspace.toggle_step(todo_id, step_id, cx);
                                    });
                                }
                                cx.notify();
                            })),
                    )
                    .child(div().flex_1().text_sm().child(
                        Label::new(step.title.clone()).text_color(if done {
                            muted
                        } else {
                            cx.theme().foreground
                        }),
                    ))
                    .child(
                        div()
                            .id(("detail-step-delete", step_id as u64))
                            .text_xs()
                            .text_color(muted)
                            .cursor_pointer()
                            .hover(move |this| this.text_color(theme::color(theme::DANGER)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.todo.steps.retain(|item| item.id != step_id);
                                if let Some(workspace) = this.workspace.upgrade() {
                                    workspace.update(cx, |workspace, cx| {
                                        workspace.delete_step(todo_id, step_id, cx);
                                    });
                                }
                                cx.notify();
                            }))
                            .child(Icon::new(IconName::X).size(px(12.0))),
                    ),
            );
        }
        if self.todo.steps.is_empty() {
            step_list = step_list.child(caption(t("step.noSteps")));
        }

        let mut attachment_list = v_flex().gap_1();
        for attachment in &self.todo.attachments {
            let attachment_id = attachment.id;
            let name = attachment.name.clone();
            let size = attachment.human_size();
            attachment_list = attachment_list.child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .w(px(24.0))
                            .h(px(24.0))
                            .rounded(px(5.0))
                            .bg(cx.theme().muted)
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_xs()
                            .text_color(muted)
                            .child(Icon::new(IconName::Paperclip).size(px(14.0))),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_sm()
                            .child(Label::new(SharedString::from(name))),
                    )
                    .child(caption(SharedString::from(size)))
                    .child(
                        div()
                            .id(("detail-attachment-delete", attachment_id as u64))
                            .text_xs()
                            .text_color(muted)
                            .cursor_pointer()
                            .hover(move |this| this.text_color(theme::color(theme::DANGER)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.todo
                                    .attachments
                                    .retain(|item| item.id != attachment_id);
                                if let Some(workspace) = this.workspace.upgrade() {
                                    workspace.update(cx, |workspace, cx| {
                                        workspace.delete_attachment(todo_id, attachment_id, cx);
                                    });
                                }
                                cx.notify();
                            }))
                            .child(Icon::new(IconName::X).size(px(12.0))),
                    ),
            );
        }
        if self.todo.attachments.is_empty() {
            attachment_list = attachment_list.child(caption(t("attachment.noAttachments")));
        }

        let scroll = v_flex()
            .id("detail-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .gap_4()
            .px_4()
            .pt_4()
            .pb_3()
            .child(
                v_flex()
                    .gap_2()
                    .child(field_label(t("common.status")))
                    .child(status_row),
            )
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
                            .id("detail-notes-resize")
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
                                app_button(cx, "detail-due-today")
                                    .small()
                                    .label(t("date.today"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.set_due_preset(0, window, cx)
                                    })),
                            )
                            .child(
                                app_button(cx, "detail-due-tomorrow")
                                    .small()
                                    .label(t("date.tomorrow"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.set_due_preset(1, window, cx)
                                    })),
                            )
                            .child(
                                app_button(cx, "detail-due-week")
                                    .small()
                                    .label(t("date.week"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.set_due_preset(7, window, cx)
                                    })),
                            )
                            .child(
                                app_button(cx, "detail-due-clear")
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
                    .child(field_label(t("common.priority")))
                    .child(priority_row),
            )
            .child(
                v_flex()
                    .gap_2()
                    .child(field_label(t("common.group")))
                    .child(group_control),
            )
            .child(
                v_flex()
                    .gap_2()
                    .child(field_label(t("common.tags")))
                    .child(tag_row),
            )
            .child(h_line(cx))
            .child(
                v_flex()
                    .gap_2()
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(field_label(t("step.title")))
                            .child(caption(SharedString::from(format!(
                                "{}/{}",
                                self.todo.done_steps(),
                                self.todo.steps.len()
                            )))),
                    )
                    .child(step_list)
                    .child(
                        h_flex()
                            .gap_2()
                            .child(Input::new(&self.new_step).flex_1())
                            .child(
                                app_button(cx, "detail-add-step")
                                    .small()
                                    .label(t("common.add"))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        let value =
                                            this.new_step.read(cx).value().trim().to_string();
                                        if value.is_empty() {
                                            return;
                                        }
                                        if let Some(workspace) = this.workspace.upgrade() {
                                            workspace.update(cx, |workspace, cx| {
                                                workspace.add_step(todo_id, &value, cx);
                                            });
                                        }
                                        this.reload_children(cx);
                                        this.new_step.update(cx, |state, cx| {
                                            state.set_value("", window, cx)
                                        });
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            .child(h_line(cx))
            .child(
                v_flex()
                    .gap_2()
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(field_label(t("attachment.title")))
                            .child(
                                app_button(cx, "detail-add-attachment")
                                    .small()
                                    .ghost()
                                    .icon(IconName::Upload)
                                    .label(t("attachment.upload"))
                                    .on_click(cx.listener(move |_this, _, window, cx| {
                                        let receiver = cx.prompt_for_paths(PathPromptOptions {
                                            files: true,
                                            directories: false,
                                            multiple: true,
                                            prompt: Some(SharedString::from(
                                                crate::constants::PROMPT_SELECT_ATTACHMENT,
                                            )),
                                        });
                                        cx.spawn_in(window, async move |this, cx| {
                                            let Ok(Ok(Some(paths))) = receiver.await else {
                                                return;
                                            };
                                            for path in paths {
                                                let _ = this.update_in(cx, |this, _window, cx| {
                                                    if let Some(workspace) =
                                                        this.workspace.upgrade()
                                                    {
                                                        workspace.update(cx, |workspace, cx| {
                                                            workspace.upload_attachment(
                                                                todo_id, &path, cx,
                                                            );
                                                        });
                                                    }
                                                    this.reload_children(cx);
                                                    cx.notify();
                                                });
                                            }
                                        })
                                        .detach();
                                    })),
                            ),
                    )
                    .child(attachment_list),
            )
            .child(h_line(cx))
            .child(
                v_flex()
                    .gap_1()
                    .child(caption(SharedString::from(format!(
                        "{} {}",
                        t("common.createdAt"),
                        format_datetime(self.todo.created_at)
                    ))))
                    .child(caption(SharedString::from(format!(
                        "{} {}",
                        t("common.updatedAt"),
                        format_datetime(self.todo.updated_at)
                    )))),
            );

        v_flex()
            .size_full()
            .min_h_0()
            .gap_3()
            .pb_3()
            .child(scroll)
            .when_some(self.error.clone(), |this, error| {
                // 与上方滚动区左右内边距保持一致，避免文字贴边。
                this.child(
                    div()
                        .px_4()
                        .text_xs()
                        .child(Label::new(error).text_color(theme::color(theme::DANGER))),
                )
            })
            .child(h_line(cx))
            .child(
                // 底部操作区跟随滚动区的左右内边距，否则删除/保存按钮会贴着抽屉边缘。
                h_flex()
                    .px_4()
                    .justify_between()
                    .gap_2()
                    .child(
                        app_button(cx, "detail-delete")
                            .when(self.confirm_delete, |this| this.danger())
                            .label(if self.confirm_delete {
                                t("todo.confirmDelete")
                            } else {
                                t("common.delete")
                            })
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if !this.confirm_delete {
                                    this.confirm_delete = true;
                                    cx.notify();
                                    return;
                                }
                                if let Some(workspace) = this.workspace.upgrade() {
                                    workspace.update(cx, |workspace, cx| {
                                        workspace.delete_todo(todo_id, cx);
                                        workspace.close_detail(cx);
                                    });
                                }
                                window.push_notification(
                                    gpui_kit::component::notification::Notification::success(t(
                                        "todo.deleteSuccess",
                                    )),
                                    cx,
                                );
                            })),
                    )
                    .child(
                        app_button(cx, "detail-save")
                            .primary()
                            .label(t("common.save"))
                            .on_click(move |_, window, cx| {
                                let todo = form.read(cx).build_todo(cx);
                                if todo.title.trim().is_empty() {
                                    form.update(cx, |this, cx| {
                                        this.error =
                                            Some(SharedString::from(t("todo.titleRequired")));
                                        cx.notify();
                                    });
                                    return;
                                }
                                if let Some(workspace) = workspace.upgrade() {
                                    workspace.update(cx, |workspace, cx| {
                                        workspace.save_todo(todo, cx);
                                        workspace.close_detail(cx);
                                    });
                                }
                                window.push_notification(
                                    gpui_kit::component::notification::Notification::success(t(
                                        "todo.updateSuccess",
                                    )),
                                    cx,
                                );
                            }),
                    ),
            )
    }
}
