//! 任务仓库：筛选、CRUD 与关联数据批量加载。

use std::collections::HashMap;

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension, ToSql};

use crate::error::{CoreError, CoreResult, SqlContext};
use crate::models::{
    constants::status, Attachment, Patch, Tag, TaskGroup, Todo, TodoStatus, TodoStep,
};
use crate::pojo::TodoFilter;

/// 任务仓库。
pub struct TodoRepository;

impl TodoRepository {
    /// 按筛选条件查询任务，并批量加载标签、步骤、附件与任务组。
    ///
    /// 修复 D-04：日期范围 OR 条件整体加括号，避免绕开其他筛选。
    /// 修复 D-10：关联数据使用 `WHERE todo_id IN (...)` 批量加载。
    pub fn list(conn: &Connection, filter: &TodoFilter) -> CoreResult<Vec<Todo>> {
        let mut query = String::from("SELECT t.* FROM todos t WHERE 1 = 1");
        let mut clauses: Vec<String> = Vec::new();
        let mut params: Vec<Box<dyn ToSql>> = Vec::new();

        if let Some(group_ids) = filter.group_ids.as_ref().filter(|ids| !ids.is_empty()) {
            clauses.push(format!("t.group_id IN ({})", placeholders(group_ids.len())));
            for id in group_ids {
                params.push(Box::new(*id));
            }
        }

        if let Some(tag_ids) = filter.tag_ids.as_ref().filter(|ids| !ids.is_empty()) {
            let tag_clauses = tag_ids
                .iter()
                .map(|_| {
                    "EXISTS (SELECT 1 FROM todo_tags tt \
                     WHERE tt.todo_id = t.id AND tt.tag_id = ?)"
                })
                .collect::<Vec<_>>();
            clauses.push(format!("({})", tag_clauses.join(" OR ")));
            for id in tag_ids {
                params.push(Box::new(*id));
            }
        }

        if let Some(value) = filter.status {
            clauses.push("t.status = ?".to_string());
            params.push(Box::new(value));
        }

        if let Some(value) = filter.priority {
            clauses.push("t.priority = ?".to_string());
            params.push(Box::new(value));
        }

        if let Some(keyword) = filter.search.as_deref().filter(|value| !value.is_empty()) {
            clauses.push("(t.title LIKE ? OR t.description LIKE ?)".to_string());
            let pattern = format!("%{keyword}%");
            params.push(Box::new(pattern.clone()));
            params.push(Box::new(pattern));
        }

        match (filter.start_date, filter.end_date) {
            (Some(start), Some(end)) => {
                clauses.push(
                    "((t.start_date >= ? AND t.start_date < ?) \
                     OR (t.due_date >= ? AND t.due_date < ?))"
                        .to_string(),
                );
                params.push(Box::new(start));
                params.push(Box::new(end));
                params.push(Box::new(start));
                params.push(Box::new(end));
            }
            (Some(start), None) => {
                clauses.push("((t.start_date >= ?) OR (t.due_date >= ?))".to_string());
                params.push(Box::new(start));
                params.push(Box::new(start));
            }
            (None, Some(end)) => {
                clauses.push("((t.start_date < ?) OR (t.due_date < ?))".to_string());
                params.push(Box::new(end));
                params.push(Box::new(end));
            }
            (None, None) => {}
        }

        if !clauses.is_empty() {
            query.push_str(" AND ");
            query.push_str(&clauses.join(" AND "));
        }
        query.push_str(&order_by_clause());

        let mut stmt = conn.prepare(&query).ctx("准备任务列表查询")?;
        let param_refs = param_refs(&params);
        let rows = stmt
            .query_map(param_refs.as_slice(), row_to_todo)
            .ctx("执行任务列表查询")?;
        let mut todos = rows
            .collect::<rusqlite::Result<Vec<_>>>()
            .ctx("解析任务列表")?;
        Self::load_relations_batch(conn, &mut todos)?;
        Ok(todos)
    }

    /// 按 ID 查询单个任务；不存在时返回 `None`。
    pub fn get(conn: &Connection, id: i64) -> CoreResult<Option<Todo>> {
        let mut stmt = conn
            .prepare("SELECT * FROM todos WHERE id = ?1")
            .ctx("准备任务查询")?;
        let todo = stmt
            .query_row(params![id], row_to_todo)
            .optional()
            .ctx("执行任务查询")?;
        match todo {
            Some(mut todo) => {
                Self::load_relations_batch(conn, std::slice::from_mut(&mut todo))?;
                Ok(Some(todo))
            }
            None => Ok(None),
        }
    }

    /// 创建任务并写入标签关联。
    #[expect(
        clippy::too_many_arguments,
        reason = "参数对应 todos 表的固定列集合，拆结构体会增加调用方样板"
    )]
    pub fn create(
        conn: &Connection,
        title: &str,
        description: Option<&str>,
        group_id: Option<i64>,
        start_date: Option<i64>,
        due_date: Option<i64>,
        priority: i32,
        tag_ids: Option<&[i64]>,
    ) -> CoreResult<Todo> {
        let tx = conn.unchecked_transaction().ctx("开始创建任务事务")?;
        let now = Utc::now().timestamp_millis();
        tx.execute(
            "INSERT INTO todos
                (title, description, status, priority, group_id, start_date, due_date,
                 created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                title,
                description,
                status::TODO,
                priority,
                group_id,
                start_date,
                due_date,
                now,
                now,
            ],
        )
        .ctx("插入任务")?;
        let id = tx.last_insert_rowid();
        if let Some(tag_ids) = tag_ids {
            for tag_id in tag_ids {
                tx.execute(
                    "INSERT INTO todo_tags (todo_id, tag_id) VALUES (?1, ?2)",
                    params![id, tag_id],
                )
                .ctx("插入任务标签关联")?;
            }
        }
        let todo =
            Self::get(&tx, id)?.ok_or_else(|| CoreError::not_found("任务", id.to_string()))?;
        tx.commit().ctx("提交创建任务事务")?;
        Ok(todo)
    }

    /// 更新任务，支持通过 [`Patch`] 清空可空字段。
    pub fn update(conn: &Connection, update: &crate::pojo::TodoUpdate) -> CoreResult<Todo> {
        let tx = conn.unchecked_transaction().ctx("开始更新任务事务")?;
        let now = Utc::now().timestamp_millis();
        let mut sets: Vec<String> = Vec::new();
        let mut params: Vec<Box<dyn ToSql>> = Vec::new();

        match &update.title {
            Patch::Unchanged => {}
            Patch::Clear => {
                return Err(CoreError::validation("title", "任务标题不可清空"));
            }
            Patch::Set(value) => {
                sets.push("title = ?".to_string());
                params.push(Box::new(value.clone()));
            }
        }

        match &update.description {
            Patch::Unchanged => {}
            Patch::Clear => {
                sets.push("description = ?".to_string());
                params.push(Box::new(None::<String>));
            }
            Patch::Set(value) => {
                sets.push("description = ?".to_string());
                params.push(Box::new(value.clone()));
            }
        }

        match &update.status {
            Patch::Unchanged => {}
            Patch::Clear => {
                return Err(CoreError::validation("status", "任务状态不可清空"));
            }
            Patch::Set(value) => {
                sets.push("status = ?".to_string());
                params.push(Box::new(value.as_i32()));
                sets.push("completed_at = ?".to_string());
                if value.is_done() {
                    params.push(Box::new(Some(now)));
                } else {
                    params.push(Box::new(None::<i64>));
                }
            }
        }

        match &update.priority {
            Patch::Unchanged => {}
            Patch::Clear => {
                return Err(CoreError::validation("priority", "优先级不可清空"));
            }
            Patch::Set(value) => {
                sets.push("priority = ?".to_string());
                params.push(Box::new(*value));
            }
        }

        match &update.starred {
            Patch::Unchanged => {}
            Patch::Clear => {
                return Err(CoreError::validation("starred", "星标不可清空"));
            }
            Patch::Set(value) => {
                sets.push("starred = ?".to_string());
                params.push(Box::new(i64::from(*value)));
            }
        }

        match &update.group_id {
            Patch::Unchanged => {}
            Patch::Clear => {
                sets.push("group_id = ?".to_string());
                params.push(Box::new(None::<i64>));
            }
            Patch::Set(value) => {
                sets.push("group_id = ?".to_string());
                params.push(Box::new(*value));
            }
        }

        match &update.assignee {
            Patch::Unchanged => {}
            Patch::Clear => {
                sets.push("assignee = ?".to_string());
                params.push(Box::new(None::<String>));
            }
            Patch::Set(value) => {
                sets.push("assignee = ?".to_string());
                params.push(Box::new(value.clone()));
            }
        }

        match &update.start_date {
            Patch::Unchanged => {}
            Patch::Clear => {
                sets.push("start_date = ?".to_string());
                params.push(Box::new(None::<i64>));
            }
            Patch::Set(value) => {
                sets.push("start_date = ?".to_string());
                params.push(Box::new(*value));
            }
        }

        match &update.due_date {
            Patch::Unchanged => {}
            Patch::Clear => {
                sets.push("due_date = ?".to_string());
                params.push(Box::new(None::<i64>));
            }
            Patch::Set(value) => {
                sets.push("due_date = ?".to_string());
                params.push(Box::new(*value));
            }
        }

        sets.push("updated_at = ?".to_string());
        params.push(Box::new(now));

        let sql = format!("UPDATE todos SET {} WHERE id = ?", sets.join(", "));
        let mut refs = param_refs(&params);
        refs.push(&update.id);
        let affected = tx.execute(&sql, refs.as_slice()).ctx("更新任务")?;
        if affected == 0 {
            return Err(CoreError::not_found("任务", update.id.to_string()));
        }

        if let Some(tag_ids) = update.tag_ids.as_ref() {
            // 只处理真实差异，避免每次保存都全删全插。
            let existing: Vec<i64> = {
                let mut stmt = tx
                    .prepare("SELECT tag_id FROM todo_tags WHERE todo_id = ?1")
                    .ctx("读取旧任务标签")?;
                let rows = stmt
                    .query_map(params![update.id], |row| row.get::<_, i64>(0))
                    .ctx("查询旧任务标签")?;
                rows.collect::<rusqlite::Result<Vec<_>>>()
                    .ctx("收集旧任务标签")?
            };
            let mut old_set = existing;
            old_set.sort_unstable();
            old_set.dedup();
            let mut new_set = tag_ids.clone();
            new_set.sort_unstable();
            new_set.dedup();

            if old_set != new_set {
                for tag_id in old_set.iter().filter(|id| !new_set.contains(id)) {
                    tx.execute(
                        "DELETE FROM todo_tags WHERE todo_id = ?1 AND tag_id = ?2",
                        params![update.id, tag_id],
                    )
                    .ctx("删除任务标签关联")?;
                }
                for tag_id in new_set.iter().filter(|id| !old_set.contains(id)) {
                    tx.execute(
                        "INSERT OR IGNORE INTO todo_tags (todo_id, tag_id) VALUES (?1, ?2)",
                        params![update.id, tag_id],
                    )
                    .ctx("写入任务标签关联")?;
                }
            }
        }

        let todo = Self::get(&tx, update.id)?
            .ok_or_else(|| CoreError::not_found("任务", update.id.to_string()))?;
        tx.commit().ctx("提交更新任务事务")?;
        Ok(todo)
    }

    /// 删除任务，关联数据由外键级联删除。
    pub fn delete(conn: &Connection, id: i64) -> CoreResult<()> {
        let affected = conn
            .execute("DELETE FROM todos WHERE id = ?1", params![id])
            .ctx("删除任务")?;
        if affected == 0 {
            return Err(CoreError::not_found("任务", id.to_string()));
        }
        Ok(())
    }

    /// 更新任务状态，并按状态维护完成时间。
    pub fn update_status(conn: &Connection, id: i64, status: TodoStatus) -> CoreResult<Todo> {
        let now = Utc::now().timestamp_millis();
        let completed_at = if status.is_done() { Some(now) } else { None };
        let affected = conn
            .execute(
                "UPDATE todos SET status = ?1, completed_at = ?2, updated_at = ?3 WHERE id = ?4",
                params![status.as_i32(), completed_at, now, id],
            )
            .ctx("更新任务状态")?;
        if affected == 0 {
            return Err(CoreError::not_found("任务", id.to_string()));
        }
        Self::get(conn, id)?.ok_or_else(|| CoreError::not_found("任务", id.to_string()))
    }

    /// 批量加载任务关联数据。
    ///
    /// 调用方必须保证 `todos` 里的 `id` 有效。使用 4 次查询覆盖任意数量的任务：
    /// 标签、步骤、附件、任务组各一次。
    pub(crate) fn load_relations_batch(conn: &Connection, todos: &mut [Todo]) -> CoreResult<()> {
        if todos.is_empty() {
            return Ok(());
        }
        let ids = todos.iter().map(|todo| todo.id).collect::<Vec<_>>();
        let in_clause = placeholders(ids.len());
        let id_refs = ids.iter().map(|id| id as &dyn ToSql).collect::<Vec<_>>();

        let mut tag_stmt = conn
            .prepare(&format!(
                "SELECT tt.todo_id, t.id, t.name, t.color, t.created_at
                 FROM tags t
                 JOIN todo_tags tt ON t.id = tt.tag_id
                 WHERE tt.todo_id IN ({in_clause})
                 ORDER BY t.name ASC"
            ))
            .ctx("准备批量标签查询")?;
        let tag_rows = tag_stmt
            .query_map(id_refs.as_slice(), |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    Tag {
                        id: row.get(1)?,
                        name: row.get(2)?,
                        color: row.get(3)?,
                        created_at: row.get(4)?,
                    },
                ))
            })
            .ctx("执行批量标签查询")?;
        let mut tag_map: HashMap<i64, Vec<Tag>> = HashMap::new();
        for row in tag_rows {
            let (todo_id, tag) = row.ctx("解析批量标签")?;
            tag_map.entry(todo_id).or_default().push(tag);
        }

        let mut step_stmt = conn
            .prepare(&format!(
                "SELECT todo_id, id, todo_id, title, is_completed, sort_order, created_at
                 FROM todo_steps
                 WHERE todo_id IN ({in_clause})
                 ORDER BY todo_id ASC, sort_order ASC"
            ))
            .ctx("准备批量步骤查询")?;
        let step_rows = step_stmt
            .query_map(id_refs.as_slice(), |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    TodoStep {
                        id: row.get(1)?,
                        todo_id: row.get(2)?,
                        title: row.get(3)?,
                        is_completed: row.get::<_, i64>(4)? != 0,
                        sort_order: row.get(5)?,
                        created_at: row.get(6)?,
                    },
                ))
            })
            .ctx("执行批量步骤查询")?;
        let mut step_map: HashMap<i64, Vec<TodoStep>> = HashMap::new();
        for row in step_rows {
            let (todo_id, step) = row.ctx("解析批量步骤")?;
            step_map.entry(todo_id).or_default().push(step);
        }

        let mut attachment_stmt = conn
            .prepare(&format!(
                "SELECT todo_id, id, todo_id, name, file_path, file_size, mime_type, created_at
                 FROM attachments
                 WHERE todo_id IN ({in_clause})
                 ORDER BY todo_id ASC, created_at DESC"
            ))
            .ctx("准备批量附件查询")?;
        let attachment_rows = attachment_stmt
            .query_map(id_refs.as_slice(), |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    Attachment {
                        id: row.get(1)?,
                        todo_id: row.get(2)?,
                        name: row.get(3)?,
                        file_path: row.get(4)?,
                        file_size: row.get::<_, Option<i64>>(5)?.unwrap_or(0),
                        mime_type: row.get(6)?,
                        created_at: row.get(7)?,
                    },
                ))
            })
            .ctx("执行批量附件查询")?;
        let mut attachment_map: HashMap<i64, Vec<Attachment>> = HashMap::new();
        for row in attachment_rows {
            let (todo_id, attachment) = row.ctx("解析批量附件")?;
            attachment_map.entry(todo_id).or_default().push(attachment);
        }

        let group_ids = todos
            .iter()
            .filter_map(|todo| todo.group_id)
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let mut group_map: HashMap<i64, TaskGroup> = HashMap::new();
        if !group_ids.is_empty() {
            let group_refs = group_ids
                .iter()
                .map(|id| id as &dyn ToSql)
                .collect::<Vec<_>>();
            let mut group_stmt = conn
                .prepare(&format!(
                    "SELECT id, name, parent_id, icon, color, sort_order, created_at, updated_at
                     FROM task_groups
                     WHERE id IN ({})",
                    placeholders(group_ids.len())
                ))
                .ctx("准备批量任务组查询")?;
            let group_rows = group_stmt
                .query_map(group_refs.as_slice(), |row| {
                    Ok(TaskGroup {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        parent_id: row.get(2)?,
                        icon: row.get(3)?,
                        color: row.get(4)?,
                        sort_order: row.get(5)?,
                        created_at: row.get(6)?,
                        updated_at: row.get(7)?,
                    })
                })
                .ctx("执行批量任务组查询")?;
            for row in group_rows {
                let group = row.ctx("解析批量任务组")?;
                group_map.insert(group.id, group);
            }
        }

        for todo in todos.iter_mut() {
            todo.tags = tag_map.remove(&todo.id);
            todo.steps = step_map.remove(&todo.id);
            todo.attachments = attachment_map.remove(&todo.id);
            todo.group_info = todo.group_id.and_then(|id| group_map.get(&id).cloned());
        }
        Ok(())
    }
}

/// 列表排序：未完成优先、优先级降序、截止时间升序、创建时间倒序、完成时间倒序。
fn order_by_clause() -> String {
    format!(
        " ORDER BY
    CASE WHEN t.status = {done} THEN 1 ELSE 0 END,
    CASE WHEN t.status != {done} THEN t.priority END DESC,
    CASE WHEN t.status != {done} THEN t.due_date END ASC,
    CASE WHEN t.status != {done} THEN t.created_at END DESC,
    t.completed_at DESC",
        done = status::DONE
    )
}

/// 生成 `?, ?, ?` 形式的占位符。
fn placeholders(count: usize) -> String {
    std::iter::repeat_n("?", count)
        .collect::<Vec<_>>()
        .join(", ")
}

/// 收集参数引用。
fn param_refs(params: &[Box<dyn ToSql>]) -> Vec<&dyn ToSql> {
    params.iter().map(|value| value.as_ref()).collect()
}

/// 将查询行映射为任务实体。
fn row_to_todo(row: &rusqlite::Row<'_>) -> rusqlite::Result<Todo> {
    let status_value: i32 = row.get("status")?;
    Ok(Todo::from_row_values(
        row.get("id")?,
        row.get("title")?,
        row.get("description")?,
        TodoStatus::from_i32(status_value),
        row.get("priority")?,
        row.get::<_, Option<i64>>("starred")?.unwrap_or(0) != 0,
        row.get("group_id")?,
        row.get("assignee")?,
        row.get("start_date")?,
        row.get("due_date")?,
        row.get("completed_at")?,
        row.get("created_at")?,
        row.get("updated_at")?,
    ))
}
