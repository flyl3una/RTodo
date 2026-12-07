//! 视图层常用 trait 与布局函数。
//!
//! GPUI 的 `theme()`、`.new()`、`.id()`、`.font_bold()`、`h_flex()` 等
//! 都依赖 trait 或 crate 级函数；集中在这里，避免每个视图重复导入。
