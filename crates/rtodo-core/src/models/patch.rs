//! 可清空字段的补丁语义。

use serde::{Deserialize, Deserializer};

/// 表示“保持原值 / 清空 / 设置新值”三态。
///
/// 与 `Option<Option<T>>` 相比，该枚举能明确表达每个字段的意图：
///
/// - [`Patch::Unchanged`]：不更新该字段；
/// - [`Patch::Clear`]：将可空字段置为 `NULL`，对非空字段会返回校验错误；
/// - [`Patch::Set`]：写入新值。
///
/// 对于 `description`、`assignee`、`group_id`、`start_date`、`due_date`
/// 等可空列，`Clear` 表示清空；对于 `title`、`status`、`priority`
/// 等非空列，调用方应使用 [`Patch::Set`]。
///
/// JSON 反序列化约定：字段缺失（配合 `#[serde(default)]`）为
/// [`Patch::Unchanged`]，`null` 为 [`Patch::Clear`]，其他值为
/// [`Patch::Set`]。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Patch<T> {
    /// 保持原值，不参与更新。
    #[default]
    Unchanged,
    /// 清空为 `NULL`。
    Clear,
    /// 设置为指定值。
    Set(T),
}

impl<T> Patch<T> {
    /// 构造“设置为新值”的补丁。
    pub fn set(value: T) -> Self {
        Self::Set(value)
    }

    /// 构造“清空”补丁。
    pub fn clear() -> Self {
        Self::Clear
    }

    /// 判断是否为“保持原值”。
    pub fn is_unchanged(&self) -> bool {
        matches!(self, Self::Unchanged)
    }

    /// 判断是否为“清空”。
    pub fn is_clear(&self) -> bool {
        matches!(self, Self::Clear)
    }

    /// 以 `Option<Option<&T>>` 形式查看补丁：
    ///
    /// - `None` 表示不更新；
    /// - `Some(None)` 表示清空；
    /// - `Some(Some(value))` 表示设置为 `value`。
    pub fn as_opt_ref(&self) -> Option<Option<&T>> {
        match self {
            Self::Unchanged => None,
            Self::Clear => Some(None),
            Self::Set(value) => Some(Some(value)),
        }
    }

    /// 转换为拥有所有权的 `Option<Option<T>>`。
    pub fn into_opt(self) -> Option<Option<T>> {
        match self {
            Self::Unchanged => None,
            Self::Clear => Some(None),
            Self::Set(value) => Some(Some(value)),
        }
    }
}

impl<T> From<Patch<T>> for Option<Option<T>> {
    fn from(patch: Patch<T>) -> Self {
        patch.into_opt()
    }
}

impl<'de, T> Deserialize<'de> for Patch<T>
where
    T: Deserialize<'de>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = Option::<T>::deserialize(deserializer)?;
        Ok(match value {
            Some(value) => Self::Set(value),
            None => Self::Clear,
        })
    }
}
