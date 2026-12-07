//! 任务组下拉选择（gpui-kit `Select`）的公共辅助函数。

use crate::state::Group;
use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::select::SelectState;
use gpui_kit::component::IndexPath;

/// “无任务组”选项的显示文本。
pub(crate) const NO_GROUP: &str = "无任务组";

/// 生成下拉选项：第一项为“无任务组”，其余为任务组名称。
pub(crate) fn items(groups: &[Group]) -> Vec<String> {
    std::iter::once(NO_GROUP.to_string())
        .chain(groups.iter().map(|group| group.name.clone()))
        .collect()
}

/// 根据当前任务组 id 计算下拉选中索引。
pub(crate) fn selected_index(groups: &[Group], group_id: Option<i64>) -> IndexPath {
    let row = group_id
        .and_then(|id| groups.iter().position(|group| group.id == id))
        .map(|index| index + 1)
        .unwrap_or(0);
    IndexPath::new(row)
}

/// 从下拉状态读取任务组 id。
pub(crate) fn selected_group_id(
    state: &SelectState<SearchableVec<String>>,
    groups: &[Group],
) -> Option<i64> {
    let value = state.selected_value()?;
    if value == NO_GROUP {
        return None;
    }
    groups
        .iter()
        .find(|group| group.name == *value)
        .map(|group| group.id)
}
