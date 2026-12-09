//! 字体选择器的数据与索引映射。
//!
//! 设置页需要一个「可搜索的 Select」列出操作系统里的所有字体。
//! `SelectState` 只认字符串，这里负责：
//! - 生成选项列表（首项是「系统默认」）；
//! - 把当前 `font_family` 映射回选项索引；
//! - 把选中的选项映射回真正写入主题的字体族。

use crate::constants::DEFAULT_FONT_FAMILY;
use crate::i18n::t;
use gpui_kit::component::IndexPath;

/// 「系统默认」选项的显示文本（走 i18n）。
pub(crate) fn default_label() -> String {
    t("settings.fontSystem")
}

/// 生成字体选项：首项为「系统默认」，其余为系统字体（已排序去重）。
pub(crate) fn items(fonts: Vec<String>) -> Vec<String> {
    let mut items = Vec::with_capacity(fonts.len() + 1);
    items.push(default_label());
    items.extend(fonts);
    items
}

/// 当前字体族对应的选项索引；找不到时回落到「系统默认」。
pub(crate) fn selected_index(items: &[String], family: &str) -> IndexPath {
    let target = if family.is_empty() {
        default_label()
    } else {
        family.to_string()
    };
    let row = items.iter().position(|item| *item == target).unwrap_or(0);
    IndexPath::new(row)
}

/// 把选中的选项转换为写入主题的字体族。
pub(crate) fn family_from(value: &str) -> String {
    if value == default_label() {
        DEFAULT_FONT_FAMILY.to_string()
    } else {
        value.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<String> {
        items(vec!["Inter".to_string(), "Segoe UI".to_string()])
    }

    #[test]
    fn first_item_is_system_default() {
        let items = sample();
        assert_eq!(
            items.first().map(String::as_str),
            Some(default_label().as_str())
        );
    }

    #[test]
    fn maps_family_to_index() {
        let items = sample();
        assert_eq!(selected_index(&items, "Segoe UI"), IndexPath::new(2));
        // 未知字体回落到首项。
        assert_eq!(selected_index(&items, "No Such Font"), IndexPath::new(0));
        // 默认字体族映射到「系统默认」。
        assert_eq!(
            selected_index(&items, DEFAULT_FONT_FAMILY),
            IndexPath::new(0)
        );
    }

    #[test]
    fn maps_default_label_back_to_family() {
        assert_eq!(family_from(&default_label()), DEFAULT_FONT_FAMILY);
        assert_eq!(family_from("Inter"), "Inter");
    }
}
