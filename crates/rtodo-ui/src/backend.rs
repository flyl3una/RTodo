//! 数据后端抽象与内存实现。
//!
//! MVP 阶段使用 [`MockBackend`] 提供示例数据，后续接入 SQLite 时只需实现
//! [`TodoBackend`] 并替换注入即可，界面层不感知数据来源。

use crate::state::{now, Attachment, Group, Priority, Step, Tag, Todo, TodoDraft, TodoStatus};
use chrono::{Duration, NaiveDateTime};

/// 任务补丁：只描述真正发生变化的字段。
///
/// UI 在保存详情表单时用 [`TodoPatch::between`] 与缓存中的旧值比较，
/// 避免每次保存都重写全部列与标签关联。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TodoPatch {
    /// 任务 ID。
    pub id: i64,
    /// 新标题。
    pub title: Option<String>,
    /// 新描述；`Some(None)` 表示清空。
    pub notes: Option<Option<String>>,
    /// 新状态。
    pub status: Option<TodoStatus>,
    /// 新优先级。
    pub priority: Option<Priority>,
    /// 新星标状态。
    pub starred: Option<bool>,
    /// 新任务组；`Some(None)` 表示移出分组。
    pub group_id: Option<Option<i64>>,
    /// 新截止时间；`Some(None)` 表示清空。
    pub due_at: Option<Option<NaiveDateTime>>,
    /// 新标签集合。
    pub tag_ids: Option<Vec<i64>>,
}

impl TodoPatch {
    /// 比较新旧任务，生成最小补丁。
    pub fn between(old: &Todo, new: &Todo) -> Self {
        Self {
            id: new.id,
            title: (old.title != new.title).then(|| new.title.clone()),
            notes: (old.notes != new.notes).then(|| {
                if new.notes.trim().is_empty() {
                    None
                } else {
                    Some(new.notes.clone())
                }
            }),
            status: (old.status != new.status).then_some(new.status),
            priority: (old.priority != new.priority).then_some(new.priority),
            starred: (old.starred != new.starred).then_some(new.starred),
            group_id: (old.group_id != new.group_id).then_some(new.group_id),
            due_at: (old.due_at != new.due_at).then_some(new.due_at),
            tag_ids: (old.tag_ids != new.tag_ids).then(|| new.tag_ids.clone()),
        }
    }

    /// 是否没有任何字段变化。
    pub fn is_empty(&self) -> bool {
        self.title.is_none()
            && self.notes.is_none()
            && self.status.is_none()
            && self.priority.is_none()
            && self.starred.is_none()
            && self.group_id.is_none()
            && self.due_at.is_none()
            && self.tag_ids.is_none()
    }
}

/// 界面所需的数据操作集合。
///
/// 所有方法同步执行；生产环境由 [`crate::db::DbWorker`] 在独立线程中调用，
/// 界面线程只读写内存缓存。
pub trait TodoBackend: Send {
    /// 全部任务组。
    fn groups(&self) -> Vec<Group>;

    /// 全部标签。
    fn tags(&self) -> Vec<Tag>;

    /// 新建任务组。
    fn create_group(&mut self, name: &str, icon: &str, color: u32) -> Option<Group>;

    /// 更新任务组名称、图标与颜色。
    fn update_group(&mut self, id: i64, name: &str, icon: &str, color: u32) -> Option<Group>;

    /// 删除任务组。
    fn delete_group(&mut self, id: i64) -> bool;

    /// 新建标签。
    fn create_tag(&mut self, name: &str, color: u32) -> Option<Tag>;

    /// 更新标签名称与颜色。
    fn update_tag(&mut self, id: i64, name: &str, color: u32) -> Option<Tag>;

    /// 删除标签。
    fn delete_tag(&mut self, id: i64) -> bool;

    /// 全部任务（未排序的原始顺序）。
    fn todos(&self) -> Vec<Todo>;

    /// 按 id 查询任务。
    fn todo(&self, id: i64) -> Option<Todo>;

    /// 新建任务并返回完整实体。
    fn create_todo(&mut self, draft: TodoDraft) -> Option<Todo>;

    /// 按最小补丁更新任务，返回更新后的实体。
    fn update_todo(&mut self, patch: TodoPatch) -> Option<Todo>;

    /// 删除任务。
    fn delete_todo(&mut self, id: i64) -> bool;

    /// 设置任务状态。
    fn set_status(&mut self, id: i64, status: TodoStatus) -> Option<Todo>;

    /// 设置星标。
    fn set_starred(&mut self, id: i64, starred: bool) -> Option<Todo>;

    /// 切换子步骤完成状态，返回所属任务。
    fn toggle_step(&mut self, todo_id: i64, step_id: i64) -> Option<Todo>;

    /// 新增子步骤，返回所属任务。
    fn add_step(&mut self, todo_id: i64, title: &str) -> Option<Todo>;

    /// 删除子步骤，返回所属任务。
    fn delete_step(&mut self, todo_id: i64, step_id: i64) -> Option<Todo>;

    /// 新增附件元信息，返回所属任务。
    fn add_attachment(&mut self, todo_id: i64, name: &str, size: u64) -> Option<Todo>;

    /// 从真实文件上传附件；默认实现不支持。
    fn upload_attachment(&mut self, _todo_id: i64, _path: &std::path::Path) -> Option<Todo> {
        None
    }

    /// 删除附件，返回所属任务。
    fn delete_attachment(&mut self, todo_id: i64, attachment_id: i64) -> Option<Todo>;
}

/// 内存后端，用于在接入数据库之前运行完整界面。
pub struct MockBackend {
    groups: Vec<Group>,
    tags: Vec<Tag>,
    todos: Vec<Todo>,
    next_todo_id: i64,
    next_step_id: i64,
    next_attachment_id: i64,
    next_group_id: i64,
    next_tag_id: i64,
}

impl MockBackend {
    /// 创建带示例数据的后端。
    pub fn new() -> Self {
        let groups = vec![
            Group {
                id: 1,
                name: "工作".to_string(),
                color: 0x409EFF,
                icon: "💼".to_string(),
            },
            Group {
                id: 2,
                name: "个人".to_string(),
                color: 0x67C23A,
                icon: "👤".to_string(),
            },
            Group {
                id: 3,
                name: "学习".to_string(),
                color: 0xE6A23C,
                icon: "📚".to_string(),
            },
        ];
        let tags = vec![
            Tag {
                id: 1,
                name: "紧急".to_string(),
                color: 0xF56C6C,
            },
            Tag {
                id: 2,
                name: "会议".to_string(),
                color: 0x909399,
            },
            Tag {
                id: 3,
                name: "阅读".to_string(),
                color: 0x409EFF,
            },
            Tag {
                id: 4,
                name: "运动".to_string(),
                color: 0x67C23A,
            },
        ];
        let base = now();
        let at = |base: NaiveDateTime, days: i64, hour: u32| {
            let date = base.date() + Duration::days(days);
            date.and_hms_opt(hour, 0, 0).unwrap_or(base)
        };
        let todos = vec![
            Todo {
                id: 1,
                title: "完成 GPUI 迁移原型".to_string(),
                notes: "把主界面、列表和详情面板串起来，先保证交互闭环。".to_string(),
                status: TodoStatus::InProgress,
                priority: Priority::Important,
                group_id: Some(1),
                tag_ids: vec![1],
                due_at: Some(at(base, 0, 18)),
                remind_at: None,
                steps: vec![
                    Step {
                        id: 1,
                        title: "搭好三栏布局".to_string(),
                        done: true,
                    },
                    Step {
                        id: 2,
                        title: "接入示例数据".to_string(),
                        done: true,
                    },
                    Step {
                        id: 3,
                        title: "补齐设置与统计页".to_string(),
                        done: false,
                    },
                ],
                attachments: vec![Attachment {
                    id: 1,
                    name: "migration-plan.pdf".to_string(),
                    size: 284_000,
                }],
                starred: true,
                created_at: at(base, -5, 9),
                updated_at: at(base, -1, 16),
                completed_at: None,
                sort_order: 0,
            },
            Todo {
                id: 2,
                title: "整理周一例会纪要".to_string(),
                notes: "把讨论结论同步到团队空间。".to_string(),
                status: TodoStatus::Todo,
                priority: Priority::Normal,
                group_id: Some(1),
                tag_ids: vec![2],
                due_at: Some(at(base, -1, 17)),
                remind_at: None,
                steps: vec![],
                attachments: vec![],
                starred: false,
                created_at: at(base, -6, 10),
                updated_at: at(base, -2, 11),
                completed_at: None,
                sort_order: 1,
            },
            Todo {
                id: 3,
                title: "阅读 gpui-kit 组件文档".to_string(),
                notes: "重点看 Input、Sheet、Chart 与 Settings。".to_string(),
                status: TodoStatus::Todo,
                priority: Priority::Important,
                group_id: Some(3),
                tag_ids: vec![3],
                due_at: Some(at(base, 2, 20)),
                remind_at: None,
                steps: vec![
                    Step {
                        id: 4,
                        title: "表单组件".to_string(),
                        done: true,
                    },
                    Step {
                        id: 5,
                        title: "布局与 Sheet".to_string(),
                        done: false,
                    },
                ],
                attachments: vec![],
                starred: false,
                created_at: at(base, -3, 8),
                updated_at: at(base, -1, 9),
                completed_at: None,
                sort_order: 2,
            },
            Todo {
                id: 4,
                title: "晨跑 5 公里".to_string(),
                notes: String::new(),
                status: TodoStatus::Done,
                priority: Priority::Normal,
                group_id: Some(2),
                tag_ids: vec![4],
                due_at: Some(at(base, -1, 7)),
                remind_at: None,
                steps: vec![],
                attachments: vec![],
                starred: false,
                created_at: at(base, -2, 6),
                updated_at: at(base, -1, 7),
                completed_at: Some(at(base, -1, 7)),
                sort_order: 3,
            },
            Todo {
                id: 5,
                title: "修复登录页暗色模式样式".to_string(),
                notes: "输入框在深色主题下边框几乎不可见。".to_string(),
                status: TodoStatus::Todo,
                priority: Priority::Urgent,
                group_id: Some(1),
                tag_ids: vec![1],
                due_at: Some(base + Duration::hours(4)),
                remind_at: None,
                steps: vec![
                    Step {
                        id: 6,
                        title: "复现问题".to_string(),
                        done: true,
                    },
                    Step {
                        id: 7,
                        title: "补充主题 token".to_string(),
                        done: false,
                    },
                    Step {
                        id: 8,
                        title: "回归测试".to_string(),
                        done: false,
                    },
                ],
                attachments: vec![],
                starred: true,
                created_at: at(base, -1, 14),
                updated_at: at(base, 0, 9),
                completed_at: None,
                sort_order: 4,
            },
            Todo {
                id: 6,
                title: "更新项目 README".to_string(),
                notes: "补充 GPUI 版本构建步骤与已知限制。".to_string(),
                status: TodoStatus::Todo,
                priority: Priority::Normal,
                group_id: Some(3),
                tag_ids: vec![],
                due_at: Some(at(base, 5, 22)),
                remind_at: None,
                steps: vec![
                    Step {
                        id: 9,
                        title: "整理构建命令".to_string(),
                        done: false,
                    },
                    Step {
                        id: 10,
                        title: "截图".to_string(),
                        done: false,
                    },
                ],
                attachments: vec![],
                starred: false,
                created_at: at(base, -2, 15),
                updated_at: at(base, -2, 15),
                completed_at: None,
                sort_order: 5,
            },
            Todo {
                id: 7,
                title: "准备季度汇报材料".to_string(),
                notes: "汇总三条业务线的完成率与下季度计划。".to_string(),
                status: TodoStatus::InProgress,
                priority: Priority::Urgent,
                group_id: Some(1),
                tag_ids: vec![1, 2],
                due_at: Some(at(base, 3, 10)),
                remind_at: None,
                steps: vec![
                    Step {
                        id: 11,
                        title: "收集数据".to_string(),
                        done: true,
                    },
                    Step {
                        id: 12,
                        title: "制作图表".to_string(),
                        done: true,
                    },
                    Step {
                        id: 13,
                        title: "撰写结论".to_string(),
                        done: false,
                    },
                    Step {
                        id: 14,
                        title: "内部评审".to_string(),
                        done: false,
                    },
                ],
                attachments: vec![
                    Attachment {
                        id: 2,
                        name: "q4-data.xlsx".to_string(),
                        size: 1_240_000,
                    },
                    Attachment {
                        id: 3,
                        name: "outline.md".to_string(),
                        size: 12_800,
                    },
                ],
                starred: true,
                created_at: at(base, -7, 9),
                updated_at: at(base, 0, 8),
                completed_at: None,
                sort_order: 6,
            },
            Todo {
                id: 8,
                title: "购买下周食材".to_string(),
                notes: "鸡胸肉、蔬菜、酸奶。".to_string(),
                status: TodoStatus::Done,
                priority: Priority::Normal,
                group_id: Some(2),
                tag_ids: vec![],
                due_at: Some(at(base, 0, 12)),
                remind_at: None,
                steps: vec![],
                attachments: vec![],
                starred: false,
                created_at: at(base, -1, 20),
                updated_at: at(base, 0, 12),
                completed_at: Some(at(base, 0, 12)),
                sort_order: 7,
            },
        ];
        Self {
            groups,
            tags,
            todos,
            next_todo_id: 9,
            next_step_id: 15,
            next_attachment_id: 4,
            next_group_id: 4,
            next_tag_id: 5,
        }
    }
}

impl Default for MockBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl MockBackend {
    /// 按 id 查找任务。
    fn find(&self, id: i64) -> Option<&Todo> {
        self.todos.iter().find(|todo| todo.id == id)
    }

    /// 按 id 查找可变任务。
    fn find_mut(&mut self, id: i64) -> Option<&mut Todo> {
        self.todos.iter_mut().find(|todo| todo.id == id)
    }
}

impl TodoBackend for MockBackend {
    fn groups(&self) -> Vec<Group> {
        self.groups.clone()
    }

    fn tags(&self) -> Vec<Tag> {
        self.tags.clone()
    }

    fn create_group(&mut self, name: &str, icon: &str, color: u32) -> Option<Group> {
        let name = name.trim();
        if name.is_empty() {
            return None;
        }
        let id = self.next_group_id;
        self.next_group_id += 1;
        let group = Group {
            id,
            name: name.to_string(),
            color,
            icon: icon.to_string(),
        };
        self.groups.push(group.clone());
        Some(group)
    }

    fn update_group(&mut self, id: i64, name: &str, icon: &str, color: u32) -> Option<Group> {
        let name = name.trim();
        let group = self.groups.iter_mut().find(|group| group.id == id)?;
        if !name.is_empty() {
            group.name = name.to_string();
        }
        group.icon = icon.to_string();
        group.color = color;
        Some(group.clone())
    }

    fn delete_group(&mut self, id: i64) -> bool {
        let before = self.groups.len();
        self.groups.retain(|group| group.id != id);
        for todo in &mut self.todos {
            if todo.group_id == Some(id) {
                todo.group_id = None;
            }
        }
        self.groups.len() != before
    }

    fn create_tag(&mut self, name: &str, color: u32) -> Option<Tag> {
        let name = name.trim();
        if name.is_empty() {
            return None;
        }
        let id = self.next_tag_id;
        self.next_tag_id += 1;
        let tag = Tag {
            id,
            name: name.to_string(),
            color,
        };
        self.tags.push(tag.clone());
        Some(tag)
    }

    fn update_tag(&mut self, id: i64, name: &str, color: u32) -> Option<Tag> {
        let name = name.trim();
        let tag = self.tags.iter_mut().find(|tag| tag.id == id)?;
        if !name.is_empty() {
            tag.name = name.to_string();
        }
        tag.color = color;
        Some(tag.clone())
    }

    fn delete_tag(&mut self, id: i64) -> bool {
        let before = self.tags.len();
        self.tags.retain(|tag| tag.id != id);
        for todo in &mut self.todos {
            todo.tag_ids.retain(|tag_id| *tag_id != id);
        }
        self.tags.len() != before
    }

    fn todos(&self) -> Vec<Todo> {
        self.todos.clone()
    }

    fn todo(&self, id: i64) -> Option<Todo> {
        self.find(id).cloned()
    }

    fn create_todo(&mut self, draft: TodoDraft) -> Option<Todo> {
        let id = self.next_todo_id;
        self.next_todo_id += 1;
        let timestamp = now();
        let todo = Todo {
            id,
            title: draft.title,
            notes: draft.notes,
            status: TodoStatus::Todo,
            priority: draft.priority,
            starred: draft.starred,
            group_id: draft.group_id,
            tag_ids: draft.tag_ids,
            due_at: draft.due_at,
            remind_at: None,
            steps: vec![],
            attachments: vec![],
            created_at: timestamp,
            updated_at: timestamp,
            completed_at: None,
            sort_order: id,
        };
        self.todos.push(todo.clone());
        Some(todo)
    }

    fn update_todo(&mut self, patch: TodoPatch) -> Option<Todo> {
        let timestamp = now();
        let todo = self.find_mut(patch.id)?;
        if let Some(title) = patch.title {
            todo.title = title;
        }
        if let Some(notes) = patch.notes {
            todo.notes = notes.unwrap_or_default();
        }
        if let Some(status) = patch.status {
            todo.status = status;
            todo.completed_at = status.is_done().then_some(timestamp);
        }
        if let Some(priority) = patch.priority {
            todo.priority = priority;
        }
        if let Some(starred) = patch.starred {
            todo.starred = starred;
        }
        if let Some(group_id) = patch.group_id {
            todo.group_id = group_id;
        }
        if let Some(due_at) = patch.due_at {
            todo.due_at = due_at;
        }
        if let Some(tag_ids) = patch.tag_ids {
            todo.tag_ids = tag_ids;
        }
        todo.updated_at = timestamp;
        Some(todo.clone())
    }

    fn delete_todo(&mut self, id: i64) -> bool {
        let before = self.todos.len();
        self.todos.retain(|todo| todo.id != id);
        self.todos.len() != before
    }

    fn set_status(&mut self, id: i64, status: TodoStatus) -> Option<Todo> {
        let timestamp = now();
        let todo = self.find_mut(id)?;
        todo.status = status;
        todo.updated_at = timestamp;
        todo.completed_at = status.is_done().then_some(timestamp);
        Some(todo.clone())
    }

    fn set_starred(&mut self, id: i64, starred: bool) -> Option<Todo> {
        let todo = self.find_mut(id)?;
        todo.starred = starred;
        todo.updated_at = now();
        Some(todo.clone())
    }

    fn toggle_step(&mut self, todo_id: i64, step_id: i64) -> Option<Todo> {
        let todo = self.find_mut(todo_id)?;
        let step = todo.steps.iter_mut().find(|step| step.id == step_id)?;
        step.done = !step.done;
        todo.updated_at = now();
        Some(todo.clone())
    }

    fn add_step(&mut self, todo_id: i64, title: &str) -> Option<Todo> {
        let title = title.trim();
        if title.is_empty() {
            return None;
        }
        let id = self.next_step_id;
        self.next_step_id += 1;
        let todo = self.find_mut(todo_id)?;
        todo.steps.push(Step {
            id,
            title: title.to_string(),
            done: false,
        });
        todo.updated_at = now();
        Some(todo.clone())
    }

    fn delete_step(&mut self, todo_id: i64, step_id: i64) -> Option<Todo> {
        let todo = self.find_mut(todo_id)?;
        let before = todo.steps.len();
        todo.steps.retain(|step| step.id != step_id);
        if todo.steps.len() == before {
            return None;
        }
        todo.updated_at = now();
        Some(todo.clone())
    }

    fn add_attachment(&mut self, todo_id: i64, name: &str, size: u64) -> Option<Todo> {
        let name = name.trim();
        if name.is_empty() {
            return None;
        }
        let id = self.next_attachment_id;
        self.next_attachment_id += 1;
        let todo = self.find_mut(todo_id)?;
        todo.attachments.push(Attachment {
            id,
            name: name.to_string(),
            size,
        });
        todo.updated_at = now();
        Some(todo.clone())
    }

    fn upload_attachment(&mut self, todo_id: i64, path: &std::path::Path) -> Option<Todo> {
        let name = path.file_name()?.to_string_lossy().to_string();
        let size = std::fs::metadata(path).map(|meta| meta.len()).unwrap_or(0);
        self.add_attachment(todo_id, &name, size)
    }

    fn delete_attachment(&mut self, todo_id: i64, attachment_id: i64) -> Option<Todo> {
        let todo = self.find_mut(todo_id)?;
        let before = todo.attachments.len();
        todo.attachments
            .retain(|attachment| attachment.id != attachment_id);
        if todo.attachments.len() == before {
            return None;
        }
        todo.updated_at = now();
        Some(todo.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Todo {
        MockBackend::new().todo(1).expect("示例任务")
    }

    #[test]
    fn patch_between_ignores_unchanged_fields() {
        let old = sample();
        let patch = TodoPatch::between(&old, &old);
        assert!(patch.is_empty());
    }

    #[test]
    fn patch_between_tracks_changes() {
        let old = sample();
        let mut new = old.clone();
        new.title = "新标题".to_string();
        new.status = TodoStatus::Done;
        new.starred = !old.starred;
        let patch = TodoPatch::between(&old, &new);
        assert_eq!(patch.title.as_deref(), Some("新标题"));
        assert_eq!(patch.status, Some(TodoStatus::Done));
        assert_eq!(patch.starred, Some(new.starred));
        assert!(patch.notes.is_none());
        assert!(patch.tag_ids.is_none());
    }
}
