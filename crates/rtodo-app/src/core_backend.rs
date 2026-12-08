//! 将 `rtodo-core` 的 SQLite 服务适配为 UI 层的 [`TodoBackend`]。
//!
//! 该适配层只做类型转换与错误降级：UI 的 trait 方法不返回 `Result`，
//! 因此数据库错误会记录日志并返回空值/`false`。后续可以在 Workspace 中
//! 增加错误提示通道，而不改变 UI 组件。

use chrono::{Local, NaiveDateTime, TimeZone};
use rtodo_core::db::Database;
use rtodo_core::models::{self, Patch, TodoStatus as CoreStatus};
use rtodo_core::pojo::{
    CreateGroupRequest, CreateStepRequest, CreateTagRequest, CreateTodoRequest, TodoFilter,
    TodoUpdate, UpdateGroupRequest, UpdateTagRequest, UploadAttachmentRequest,
};
use rtodo_core::services;
use rtodo_ui::backend::{TodoBackend, TodoPatch};
use rtodo_ui::state::{Attachment, Group, Priority, Step, Tag, Todo, TodoDraft, TodoStatus};

/// SQLite 后端的 UI 适配器。
pub struct CoreBackend {
    db: Database,
}

impl CoreBackend {
    /// 使用已打开的数据库创建后端。
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    fn map_group(group: models::TaskGroup) -> Group {
        Group {
            id: group.id,
            name: group.name,
            color: parse_color(group.color.as_deref()).unwrap_or(DEFAULT_COLOR),
            icon: group.icon.unwrap_or_default(),
        }
    }

    fn map_tag(tag: models::Tag) -> Tag {
        Tag {
            id: tag.id,
            name: tag.name,
            color: parse_color(Some(&tag.color)).unwrap_or(DEFAULT_COLOR),
        }
    }

    fn map_todo(todo: models::Todo) -> Todo {
        let tags = todo.tags.unwrap_or_default();
        let steps = todo
            .steps
            .unwrap_or_default()
            .into_iter()
            .map(|step| Step {
                id: step.id,
                title: step.title,
                done: step.is_completed,
            })
            .collect();
        let attachments = todo
            .attachments
            .unwrap_or_default()
            .into_iter()
            .map(|attachment| Attachment {
                id: attachment.id,
                name: attachment.name,
                size: u64::try_from(attachment.file_size).unwrap_or(0),
            })
            .collect();

        Todo {
            id: todo.id,
            title: todo.title,
            notes: todo.description.unwrap_or_default(),
            status: core_status_to_ui(todo.status),
            priority: map_priority(todo.priority),
            group_id: todo.group_id,
            tag_ids: tags.iter().map(|tag| tag.id).collect(),
            due_at: todo.due_date.and_then(from_millis),
            remind_at: None,
            steps,
            attachments,
            starred: todo.starred,
            created_at: from_millis(todo.created_at).unwrap_or_else(rtodo_ui::state::now),
            updated_at: from_millis(todo.updated_at).unwrap_or_else(rtodo_ui::state::now),
            completed_at: todo.completed_at.and_then(from_millis),
            sort_order: 0,
        }
    }
}

impl TodoBackend for CoreBackend {
    fn groups(&self) -> Vec<Group> {
        match services::group::list(&self.db) {
            Ok(groups) => groups.into_iter().map(Self::map_group).collect(),
            Err(error) => {
                tracing::warn!(%error, "读取任务组失败");
                Vec::new()
            }
        }
    }

    fn tags(&self) -> Vec<Tag> {
        match services::tag::list(&self.db) {
            Ok(tags) => tags.into_iter().map(Self::map_tag).collect(),
            Err(error) => {
                tracing::warn!(%error, "读取标签失败");
                Vec::new()
            }
        }
    }

    fn create_group(&mut self, name: &str, icon: &str, color: u32) -> Option<Group> {
        let request = CreateGroupRequest {
            name: name.to_string(),
            parent_id: None,
            icon: if icon.is_empty() {
                None
            } else {
                Some(icon.to_string())
            },
            color: Some(format!("#{color:06X}")),
        };
        match services::group::create(&self.db, &request) {
            Ok(group) => Some(Self::map_group(group)),
            Err(error) => {
                tracing::warn!(%error, "创建任务组失败");
                None
            }
        }
    }

    fn update_group(&mut self, id: i64, name: &str, icon: &str, color: u32) -> Option<Group> {
        let mut request = UpdateGroupRequest {
            id,
            name: Some(name.to_string()),
            parent_id: Patch::Unchanged,
            icon: Patch::Set(icon.to_string()),
            color: Patch::Set(format!("#{color:06X}")),
        };
        if name.trim().is_empty() {
            request.name = None;
        }
        match services::group::update(&self.db, &request) {
            Ok(group) => Some(Self::map_group(group)),
            Err(error) => {
                tracing::warn!(%error, group_id = id, "更新任务组失败");
                None
            }
        }
    }

    fn delete_group(&mut self, id: i64) -> bool {
        match services::group::delete(&self.db, id) {
            Ok(()) => true,
            Err(error) => {
                tracing::warn!(%error, group_id = id, "删除任务组失败");
                false
            }
        }
    }

    fn create_tag(&mut self, name: &str, color: u32) -> Option<Tag> {
        let request = CreateTagRequest {
            name: name.to_string(),
            color: Some(format!("#{color:06X}")),
        };
        match services::tag::create(&self.db, &request) {
            Ok(tag) => Some(Self::map_tag(tag)),
            Err(error) => {
                tracing::warn!(%error, "创建标签失败");
                None
            }
        }
    }

    fn update_tag(&mut self, id: i64, name: &str, color: u32) -> Option<Tag> {
        let request = UpdateTagRequest {
            id,
            name: if name.trim().is_empty() {
                None
            } else {
                Some(name.to_string())
            },
            color: Some(format!("#{color:06X}")),
        };
        match services::tag::update(&self.db, &request) {
            Ok(tag) => Some(Self::map_tag(tag)),
            Err(error) => {
                tracing::warn!(%error, tag_id = id, "更新标签失败");
                None
            }
        }
    }

    fn delete_tag(&mut self, id: i64) -> bool {
        match services::tag::delete(&self.db, id) {
            Ok(()) => true,
            Err(error) => {
                tracing::warn!(%error, tag_id = id, "删除标签失败");
                false
            }
        }
    }

    fn todos(&self) -> Vec<Todo> {
        match services::todo::list(&self.db, &TodoFilter::default()) {
            Ok(todos) => todos.into_iter().map(Self::map_todo).collect(),
            Err(error) => {
                tracing::warn!(%error, "读取任务失败");
                Vec::new()
            }
        }
    }

    fn todo(&self, id: i64) -> Option<Todo> {
        match services::todo::get(&self.db, id) {
            Ok(todo) => Some(Self::map_todo(todo)),
            Err(error) => {
                tracing::warn!(%error, todo_id = id, "读取任务详情失败");
                None
            }
        }
    }

    fn create_todo(&mut self, draft: TodoDraft) -> Option<Todo> {
        let starred = draft.starred;
        let request = CreateTodoRequest {
            title: draft.title,
            description: non_empty(draft.notes),
            group_id: draft.group_id,
            start_date: None,
            due_date: to_millis(draft.due_at),
            priority: Some(priority_value(draft.priority)),
            tag_ids: Some(draft.tag_ids),
        };
        match services::todo::create(&self.db, &request) {
            // 核心层的新建请求没有星标字段，为空时需要补一次更新；
            // 只有从“重要”页（或星标筛选）新建时才会走到这里。
            Ok(todo) => {
                let todo = if starred {
                    let mut update = TodoUpdate::new(todo.id);
                    update.starred = Patch::Set(true);
                    match services::todo::update(&self.db, &update) {
                        Ok(updated) => updated,
                        Err(error) => {
                            tracing::warn!(%error, todo_id = todo.id, "创建后设置星标失败");
                            todo
                        }
                    }
                } else {
                    todo
                };
                Some(Self::map_todo(todo))
            }
            Err(error) => {
                tracing::warn!(%error, "创建任务失败");
                None
            }
        }
    }

    fn update_todo(&mut self, patch: TodoPatch) -> Option<Todo> {
        let mut update = TodoUpdate::new(patch.id);
        if let Some(title) = patch.title {
            update.title = Patch::Set(title);
        }
        if let Some(notes) = patch.notes {
            update.description = match notes {
                Some(value) if !value.trim().is_empty() => Patch::Set(value),
                _ => Patch::Clear,
            };
        }
        if let Some(status) = patch.status {
            update.status = Patch::Set(ui_status_to_core(status));
        }
        if let Some(priority) = patch.priority {
            update.priority = Patch::Set(priority_value(priority));
        }
        if let Some(starred) = patch.starred {
            update.starred = Patch::Set(starred);
        }
        if let Some(group_id) = patch.group_id {
            update.group_id = match group_id {
                Some(value) => Patch::Set(value),
                None => Patch::Clear,
            };
        }
        if let Some(due_at) = patch.due_at {
            update.due_date = match to_millis(due_at) {
                Some(value) => Patch::Set(value),
                None => Patch::Clear,
            };
        }
        if let Some(tag_ids) = patch.tag_ids {
            update.tag_ids = Some(tag_ids);
        }
        match services::todo::update(&self.db, &update) {
            Ok(todo) => Some(Self::map_todo(todo)),
            Err(error) => {
                tracing::warn!(%error, todo_id = patch.id, "更新任务失败");
                None
            }
        }
    }

    fn delete_todo(&mut self, id: i64) -> bool {
        match services::todo::delete(&self.db, id) {
            Ok(()) => true,
            Err(error) => {
                tracing::warn!(%error, todo_id = id, "删除任务失败");
                false
            }
        }
    }

    fn set_status(&mut self, id: i64, status: TodoStatus) -> Option<Todo> {
        match services::todo::update_status(&self.db, id, ui_status_to_core(status)) {
            Ok(todo) => Some(Self::map_todo(todo)),
            Err(error) => {
                tracing::warn!(%error, todo_id = id, "更新任务状态失败");
                None
            }
        }
    }

    fn set_starred(&mut self, id: i64, starred: bool) -> Option<Todo> {
        let mut update = TodoUpdate::new(id);
        update.starred = Patch::Set(starred);
        match services::todo::update(&self.db, &update) {
            Ok(todo) => Some(Self::map_todo(todo)),
            Err(error) => {
                tracing::warn!(%error, todo_id = id, "更新星标失败");
                None
            }
        }
    }

    fn toggle_step(&mut self, todo_id: i64, step_id: i64) -> Option<Todo> {
        if let Err(error) = services::step::toggle(&self.db, step_id) {
            tracing::warn!(%error, step_id, "切换步骤状态失败");
            return None;
        }
        self.todo(todo_id)
    }

    fn add_step(&mut self, todo_id: i64, title: &str) -> Option<Todo> {
        let request = CreateStepRequest {
            todo_id,
            title: title.to_string(),
            sort_order: None,
        };
        if let Err(error) = services::step::create(&self.db, &request) {
            tracing::warn!(%error, todo_id, "创建步骤失败");
            return None;
        }
        self.todo(todo_id)
    }

    fn delete_step(&mut self, todo_id: i64, step_id: i64) -> Option<Todo> {
        if let Err(error) = services::step::delete(&self.db, step_id) {
            tracing::warn!(%error, step_id, "删除步骤失败");
            return None;
        }
        self.todo(todo_id)
    }

    fn add_attachment(&mut self, _todo_id: i64, _name: &str, _size: u64) -> Option<Todo> {
        // UI 的 MVP 附件接口只传元信息，没有源文件路径；真正上传走
        // `services::attachment::upload`，由文件选择器调用 upload_attachment。
        tracing::warn!("附件上传需要源文件路径，请使用 upload_attachment");
        None
    }

    fn upload_attachment(&mut self, todo_id: i64, path: &std::path::Path) -> Option<Todo> {
        let request = UploadAttachmentRequest {
            todo_id,
            source_path: path.to_string_lossy().to_string(),
            name: None,
        };
        if let Err(error) = services::attachment::upload(&self.db, &request) {
            tracing::warn!(%error, todo_id, path = %path.display(), "上传附件失败");
            return None;
        }
        self.todo(todo_id)
    }

    fn delete_attachment(&mut self, todo_id: i64, attachment_id: i64) -> Option<Todo> {
        if let Err(error) = services::attachment::delete(&self.db, attachment_id) {
            tracing::warn!(%error, attachment_id, "删除附件失败");
            return None;
        }
        self.todo(todo_id)
    }
}

/// 默认主题色，与旧版 Element Plus 主色一致。
const DEFAULT_COLOR: u32 = 0x409EFF;

/// 解析 `#RRGGBB` / `RRGGBB` 颜色，失败返回 `None`。
fn parse_color(value: Option<&str>) -> Option<u32> {
    let value = value?.trim().trim_start_matches('#');
    u32::from_str_radix(value, 16).ok()
}

/// 旧库状态整数 → UI 状态。
fn core_status_to_ui(status: CoreStatus) -> TodoStatus {
    match status {
        CoreStatus::Todo => TodoStatus::Todo,
        CoreStatus::InProgress => TodoStatus::InProgress,
        CoreStatus::Done => TodoStatus::Done,
    }
}

/// UI 状态 → 旧库状态整数。
fn ui_status_to_core(status: TodoStatus) -> CoreStatus {
    match status {
        TodoStatus::Todo => CoreStatus::Todo,
        TodoStatus::InProgress => CoreStatus::InProgress,
        TodoStatus::Done => CoreStatus::Done,
    }
}

/// 旧库优先级整数 → UI 优先级。
fn map_priority(priority: i32) -> Priority {
    match priority {
        models::priority::URGENT => Priority::Urgent,
        models::priority::IMPORTANT => Priority::Important,
        _ => Priority::Normal,
    }
}

/// UI 优先级 → 旧库优先级整数。
fn priority_value(priority: Priority) -> i32 {
    match priority {
        Priority::Normal => models::priority::NORMAL,
        Priority::Important => models::priority::IMPORTANT,
        Priority::Urgent => models::priority::URGENT,
    }
}

/// 毫秒时间戳 → 本地 `NaiveDateTime`。
fn from_millis(value: i64) -> Option<NaiveDateTime> {
    Local
        .timestamp_millis_opt(value)
        .single()
        .map(|date_time| date_time.naive_local())
}

/// 本地 `NaiveDateTime` → 毫秒时间戳。
fn to_millis(value: Option<NaiveDateTime>) -> Option<i64> {
    value.and_then(|date_time| {
        Local
            .from_local_datetime(&date_time)
            .earliest()
            .map(|date_time| date_time.timestamp_millis())
    })
}

/// 空白字符串转 `None`，避免写入空描述。
fn non_empty(value: String) -> Option<String> {
    if value.trim().is_empty() {
        None
    } else {
        Some(value)
    }
}
