//! 界面内的数据缓存。
//!
//! 所有渲染路径只读本缓存；数据库只在启动时加载一次，之后由写操作返回的
//! 增量实体更新。这样每帧都不再触发 SQL 查询。
//!
//! 缓存保持与 `TodoBackend` 返回的数据一致；分组/标签删除时按其语义
//! 同步修正任务引用（与内存后端行为相同）。

use std::collections::HashMap;

use crate::backend::TodoBackend;
use crate::state::{FilterState, Group, Page, Tag, Todo};

/// 界面数据缓存。
pub struct TodoStore {
    groups: Vec<Group>,
    tags: Vec<Tag>,
    todos: Vec<Todo>,
    group_index: HashMap<i64, usize>,
    tag_index: HashMap<i64, usize>,
    todo_index: HashMap<i64, usize>,
}

impl TodoStore {
    /// 从后端一次性加载全部数据。
    pub fn load(backend: &dyn TodoBackend) -> Self {
        let mut store = Self {
            groups: backend.groups(),
            tags: backend.tags(),
            todos: backend.todos(),
            group_index: HashMap::new(),
            tag_index: HashMap::new(),
            todo_index: HashMap::new(),
        };
        store.rebuild_indexes();
        store
    }

    fn rebuild_indexes(&mut self) {
        self.group_index = self
            .groups
            .iter()
            .enumerate()
            .map(|(index, group)| (group.id, index))
            .collect();
        self.tag_index = self
            .tags
            .iter()
            .enumerate()
            .map(|(index, tag)| (tag.id, index))
            .collect();
        self.todo_index = self
            .todos
            .iter()
            .enumerate()
            .map(|(index, todo)| (todo.id, index))
            .collect();
    }

    /// 全部任务组。
    pub fn groups(&self) -> &[Group] {
        &self.groups
    }

    /// 全部标签。
    pub fn tags(&self) -> &[Tag] {
        &self.tags
    }

    /// 全部任务。
    pub fn todos(&self) -> &[Todo] {
        &self.todos
    }

    /// 按 id 查任务组。
    pub fn group(&self, id: i64) -> Option<&Group> {
        self.group_index.get(&id).map(|index| &self.groups[*index])
    }

    /// 按 id 查标签。
    pub fn tag(&self, id: i64) -> Option<&Tag> {
        self.tag_index.get(&id).map(|index| &self.tags[*index])
    }

    /// 按 id 查任务。
    pub fn todo(&self, id: i64) -> Option<&Todo> {
        self.todo_index.get(&id).map(|index| &self.todos[*index])
    }

    /// 插入或更新任务。
    pub fn upsert_todo(&mut self, todo: Todo) {
        match self.todo_index.get(&todo.id).copied() {
            Some(index) => self.todos[index] = todo,
            None => {
                self.todo_index.insert(todo.id, self.todos.len());
                self.todos.push(todo);
            }
        }
    }

    /// 删除任务。
    pub fn remove_todo(&mut self, id: i64) {
        if let Some(index) = self.todo_index.remove(&id) {
            self.todos.swap_remove(index);
            if let Some(moved) = self.todos.get(index) {
                self.todo_index.insert(moved.id, index);
            }
        }
    }

    /// 插入或更新任务组。
    pub fn upsert_group(&mut self, group: Group) {
        match self.group_index.get(&group.id).copied() {
            Some(index) => self.groups[index] = group,
            None => {
                self.group_index.insert(group.id, self.groups.len());
                self.groups.push(group);
            }
        }
    }

    /// 删除任务组，并把引用该组的任务移出分组。
    pub fn remove_group(&mut self, id: i64) {
        if let Some(index) = self.group_index.remove(&id) {
            self.groups.swap_remove(index);
            if let Some(moved) = self.groups.get(index) {
                self.group_index.insert(moved.id, index);
            }
        }
        for todo in &mut self.todos {
            if todo.group_id == Some(id) {
                todo.group_id = None;
            }
        }
    }

    /// 插入或更新标签。
    pub fn upsert_tag(&mut self, tag: Tag) {
        match self.tag_index.get(&tag.id).copied() {
            Some(index) => self.tags[index] = tag,
            None => {
                self.tag_index.insert(tag.id, self.tags.len());
                self.tags.push(tag);
            }
        }
    }

    /// 删除标签，并从所有任务中移除该标签引用。
    pub fn remove_tag(&mut self, id: i64) {
        if let Some(index) = self.tag_index.remove(&id) {
            self.tags.swap_remove(index);
            if let Some(moved) = self.tags.get(index) {
                self.tag_index.insert(moved.id, index);
            }
        }
        for todo in &mut self.todos {
            todo.tag_ids.retain(|tag_id| *tag_id != id);
        }
    }

    /// 当前页面可见任务（已应用搜索与筛选，已排序）。
    pub fn visible(
        &self,
        page: Page,
        search: &str,
        filter: &FilterState,
        timestamp: chrono::NaiveDateTime,
    ) -> Vec<&Todo> {
        // 任务组/标签页只按归属过滤：不叠加其他筛选条件，
        // 且已完成任务保留（列表用删除线区分），避免“选中组后任务莫名消失”。
        let scoped = matches!(page, Page::Group(_) | Page::Tag(_));
        let mut todos: Vec<&Todo> = self
            .todos
            .iter()
            .filter(|todo| todo.matches_page(page, timestamp))
            .filter(|todo| {
                scoped
                    || match page {
                        Page::AllTodos => true,
                        Page::Completed => todo.status.is_done(),
                        _ => !todo.status.is_done(),
                    }
            })
            .filter(|todo| todo.matches_search(search))
            .filter(|todo| scoped || filter.matches(todo))
            .collect();
        crate::state::sort_todo_refs(&mut todos);
        todos
    }

    /// 指定页面的任务数量（不受搜索与筛选影响）。
    pub fn count_for(&self, page: Page, timestamp: chrono::NaiveDateTime) -> usize {
        // 与 `visible` 保持一致：任务组/标签页统计时也包含已完成任务。
        let scoped = matches!(page, Page::Group(_) | Page::Tag(_));
        self.todos
            .iter()
            .filter(|todo| todo.matches_page(page, timestamp))
            .filter(|todo| {
                scoped
                    || match page {
                        Page::AllTodos => true,
                        Page::Completed => todo.status.is_done(),
                        _ => !todo.status.is_done(),
                    }
            })
            .count()
    }

    /// 逾期任务数量。
    pub fn overdue_count(&self, timestamp: chrono::NaiveDateTime) -> usize {
        self.todos
            .iter()
            .filter(|todo| todo.is_overdue(timestamp))
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::MockBackend;
    use crate::state::now;

    #[test]
    fn loads_and_indexes_backend_data() {
        let store = TodoStore::load(&MockBackend::new());
        assert_eq!(store.groups().len(), 3);
        assert_eq!(store.tags().len(), 4);
        assert!(store.todos().len() >= 8);
        assert!(store.group(1).is_some());
        assert!(store.tag(1).is_some());
        assert!(store.todo(1).is_some());
        assert_eq!(store.count_for(Page::AllTodos, now()), store.todos().len());
    }

    #[test]
    fn removing_group_clears_references() {
        let mut store = TodoStore::load(&MockBackend::new());
        store.remove_group(1);
        assert!(store.group(1).is_none());
        assert!(store.todos().iter().all(|todo| todo.group_id != Some(1)));
    }

    #[test]
    fn removing_tag_strips_tag_ids() {
        let mut store = TodoStore::load(&MockBackend::new());
        store.remove_tag(1);
        assert!(store.tag(1).is_none());
        assert!(store.todos().iter().all(|todo| !todo.tag_ids.contains(&1)));
    }

    #[test]
    fn starred_tasks_are_listed_under_important() {
        let mut store = TodoStore::load(&MockBackend::new());
        let mut todo = store.todo(2).cloned().expect("示例任务");
        todo.starred = true;
        store.upsert_todo(todo);

        let visible = store.visible(Page::Important, "", &FilterState::default(), now());
        assert!(visible.iter().any(|todo| todo.id == 2));
    }

    /// 任务组页应包含已完成任务（用删除线区分），不能隐藏。
    #[test]
    fn group_page_keeps_completed_todos() {
        let store = TodoStore::load(&MockBackend::new());
        // 示例数据里 id=4 是已完成任务，属于任务组 2。
        let visible = store.visible(Page::Group(2), "", &FilterState::default(), now());
        assert!(visible.iter().any(|todo| todo.id == 4));
    }

    /// 任务组页只按归属过滤，不叠加筛选条件。
    #[test]
    fn group_page_ignores_other_filters() {
        let store = TodoStore::load(&MockBackend::new());
        let filter = FilterState {
            // 这个优先级在该任务组里没有匹配项，若生效就会把列表清空。
            priority: Some(crate::state::Priority::Urgent),
            ..Default::default()
        };

        let visible = store.visible(Page::Group(2), "", &filter, now());
        assert!(!visible.is_empty());
        assert!(visible.iter().all(|todo| todo.group_id == Some(2)));
    }

    /// 标签页同样保留已完成任务。
    #[test]
    fn tag_page_keeps_completed_todos() {
        let store = TodoStore::load(&MockBackend::new());
        let visible = store.visible(Page::Tag(4), "", &FilterState::default(), now());
        assert!(visible.iter().any(|todo| todo.id == 4));
    }

    /// 侧边栏计数与列表保持一致：任务组页也统计已完成任务。
    #[test]
    fn group_count_matches_visible_list() {
        let store = TodoStore::load(&MockBackend::new());
        let page = Page::Group(2);
        let visible = store.visible(page, "", &FilterState::default(), now());
        assert_eq!(store.count_for(page, now()), visible.len());
        assert!(visible.iter().any(|todo| todo.id == 4));
    }
}
