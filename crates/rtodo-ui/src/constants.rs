//! 界面层共享常量。
//!
//! 逻辑判断、持久化编码、窗口尺寸、阈值与超时统一放在这里，避免散落的
//! 魔法字符串与魔法数字。

use std::time::Duration;

use crate::theme;

/// 应用名称。
pub const APP_NAME: &str = "RTodo";
/// 应用版本。
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// 主窗口默认宽度。
pub const WINDOW_WIDTH: f32 = 1076.0;
/// 主窗口默认高度。
pub const WINDOW_HEIGHT: f32 = 760.0;
/// 主窗口最小宽度。
pub const WINDOW_MIN_WIDTH: f32 = 760.0;
/// 主窗口最小高度。
pub const WINDOW_MIN_HEIGHT: f32 = 520.0;

/// 默认全局快捷键。
pub const DEFAULT_SHORTCUT: &str = "CmdOrCtrl+Shift+T";
/// 新建任务组/标签的默认图标。
pub const DEFAULT_COLLECTION_ICON: &str = "📁";
/// 默认界面语言。
pub const DEFAULT_LANGUAGE: &str = "zh-CN";
/// 默认界面字体。
pub const DEFAULT_FONT_FAMILY: &str = "SystemUIFont";
/// 字体下拉框的兜底文本。
pub const FONT_FALLBACK_LABEL: &str = "System";
/// 默认字号（px）。
pub const DEFAULT_FONT_SIZE: u16 = 15;
/// 字号下限。
pub const MIN_FONT_SIZE: u16 = 10;
/// 字号上限。
pub const MAX_FONT_SIZE: u16 = 32;
/// 默认圆角（px）。
pub const DEFAULT_CORNER_RADIUS: u16 = 6;
/// 默认主题色。
pub const DEFAULT_ACCENT: u32 = theme::PRIMARY;
/// 默认透明度。
pub const DEFAULT_OPACITY: u8 = 100;
/// 应用透明度下限（百分比）。
pub const MIN_APP_OPACITY: u8 = 50;
/// 透明度上限（百分比）。
pub const MAX_OPACITY: u8 = 100;
/// 背景模糊上限（px）。
pub const MAX_BACKGROUND_BLUR: u8 = 40;
/// 百分比换算倍数。
pub const PERCENT_SCALE: f32 = 100.0;
/// 统计：本周天数。
pub const STATS_WEEK_DAYS: i64 = 7;
/// 统计：本月天数。
pub const STATS_MONTH_DAYS: i64 = 30;
/// 统计：全部范围展示天数。
pub const STATS_ALL_DAYS: i64 = 14;
/// 默认日志级别。
pub const DEFAULT_LOG_LEVEL: &str = "info";
/// 默认日志滚动策略。
pub const DEFAULT_LOG_ROLLING: &str = "daily";
/// 默认日志保留天数。
pub const DEFAULT_LOG_RETENTION_DAYS: u32 = 7;
/// 日志保留天数下限。
pub const MIN_LOG_RETENTION_DAYS: u32 = 1;

/// 设置持久化防抖时长。
pub const SETTINGS_PERSIST_DEBOUNCE: Duration = Duration::from_millis(600);
/// 平台事件轮询间隔。
pub const HOST_EVENT_POLL_INTERVAL: Duration = Duration::from_millis(120);
/// 数据库写线程名称。
pub const DB_THREAD_NAME: &str = "rtodo-db";

/// 任务卡片最小高度。
pub const CARD_MIN_HEIGHT: f32 = 120.0;
/// 任务卡片最小宽度。
pub const CARD_MIN_WIDTH: f32 = 260.0;
/// 任务卡片最大宽度。
pub const CARD_MAX_WIDTH: f32 = 420.0;
/// 任务描述最多显示行数。
pub const DESCRIPTION_MAX_LINES: usize = 3;
/// 详情抽屉默认宽度。
pub const DETAIL_DEFAULT_WIDTH: f32 = 440.0;
/// 详情抽屉最小宽度。
pub const DETAIL_MIN_WIDTH: f32 = 320.0;
/// 详情抽屉最大宽度。
pub const DETAIL_MAX_WIDTH: f32 = 760.0;
/// 新建任务备注默认高度。
pub const CREATE_NOTES_DEFAULT_HEIGHT: f32 = 92.0;
/// 详情备注默认高度。
pub const DETAIL_NOTES_DEFAULT_HEIGHT: f32 = 100.0;
/// 备注最小高度。
pub const NOTES_MIN_HEIGHT: f32 = 80.0;
/// 备注最大高度。
pub const NOTES_MAX_HEIGHT: f32 = 420.0;
/// 任务组对话框宽度。
pub const GROUP_DIALOG_WIDTH: f32 = 400.0;
/// 标签对话框宽度。
pub const TAG_DIALOG_WIDTH: f32 = 380.0;
/// 侧边栏：宽松宽度。
pub const SIDEBAR_WIDTH_LOOSE: f32 = 256.0;
/// 侧边栏：舒适宽度。
pub const SIDEBAR_WIDTH_COMFORTABLE: f32 = 248.0;
/// 侧边栏：紧凑宽度。
pub const SIDEBAR_WIDTH_COMPACT: f32 = 232.0;
/// 侧边栏：折叠宽度。
pub const SIDEBAR_WIDTH_COLLAPSED: f32 = 64.0;
/// 抽屉遮罩透明度。
pub const DETAIL_BACKDROP_ALPHA: f32 = 0.10;
/// 抽屉遮罩颜色。
pub const DETAIL_BACKDROP_COLOR: u32 = 0x000000;

/// 背景图临时文件前缀。
pub const BACKGROUND_TEMP_PREFIX: &str = "rtodo-bg-";
/// 背景图临时文件扩展名。
pub const BACKGROUND_TEMP_EXTENSION: &str = "png";

/// 尺寸单位文本。
pub const UNIT_PX: &str = "px";
/// 滑块轨道宽度。
pub const SLIDER_TRACK_WIDTH: f32 = 220.0;
/// 滑块数值/计数标签宽度。
pub const VALUE_LABEL_WIDTH: f32 = 48.0;
/// 百分比后缀。
pub const PERCENT_SUFFIX: &str = "%";

/// 文件选择：附件提示。
pub const PROMPT_SELECT_ATTACHMENT: &str = "选择附件";
/// 文件选择：背景图提示。
pub const PROMPT_SELECT_BACKGROUND: &str = "选择背景图片";
/// 侧边栏收起提示。
pub const TOOLTIP_COLLAPSE_SIDEBAR: &str = "收起侧边栏";
/// 侧边栏展开提示。
pub const TOOLTIP_EXPAND_SIDEBAR: &str = "展开侧边栏";
/// 返回菜单提示。
pub const TOOLTIP_BACK_TO_MENU: &str = "返回菜单";
/// 主题切换提示。
pub const TOOLTIP_THEME: &str = "主题";
/// 日志目录占位文本。
pub const LOG_DIR_PLACEHOLDER: &str = "默认路径";

/// 主题色预设。
pub const THEME_COLOR_PRESETS: [u32; 6] = [
    theme::PRIMARY,
    theme::SUCCESS,
    theme::WARNING,
    theme::DANGER,
    theme::PURPLE,
    theme::TEXT_PRIMARY,
];

/// 快捷键预设。
pub const SHORTCUT_PRESETS: [&str; 4] = [
    DEFAULT_SHORTCUT,
    "CmdOrCtrl+Alt+T",
    "Alt+Space",
    "CmdOrCtrl+Shift+Space",
];

/// 日志级别预设。
pub const LOG_LEVEL_PRESETS: [&str; 4] = ["debug", "info", "warn", "error"];

/// 日志滚动策略预设（值、文案键）。
pub const LOG_ROLLING_PRESETS: [(&str, &str); 4] = [
    ("daily", "settings.rollingDaily"),
    ("hourly", "settings.rollingHourly"),
    ("minutely", "settings.rollingMinutely"),
    ("never", "settings.rollingNever"),
];

/// 背景材质的数值参数。
pub mod material_effect {
    /// 实心：额外模糊。
    pub const SOLID_EXTRA_BLUR: u8 = 0;
    /// 亚克力：额外模糊。
    pub const ACRYLIC_EXTRA_BLUR: u8 = 16;
    /// 液态玻璃：额外模糊。
    pub const LIQUID_GLASS_EXTRA_BLUR: u8 = 28;

    /// 实心：侧边栏透明度。
    pub const SOLID_SIDEBAR_ALPHA: f32 = 1.0;
    /// 亚克力：侧边栏透明度。
    pub const ACRYLIC_SIDEBAR_ALPHA: f32 = 0.72;
    /// 液态玻璃：侧边栏透明度。
    pub const LIQUID_GLASS_SIDEBAR_ALPHA: f32 = 0.55;

    /// 实心：内容表面透明度。
    pub const SOLID_SURFACE_ALPHA: f32 = 1.0;
    /// 亚克力：内容表面透明度。
    pub const ACRYLIC_SURFACE_ALPHA: f32 = 0.86;
    /// 液态玻璃：内容表面透明度。
    pub const LIQUID_GLASS_SURFACE_ALPHA: f32 = 0.72;

    /// 实心：根背景透明度。
    pub const SOLID_ROOT_ALPHA: f32 = 1.0;
    /// 亚克力：根背景透明度。
    pub const ACRYLIC_ROOT_ALPHA: f32 = 0.90;
    /// 液态玻璃：根背景透明度。
    pub const LIQUID_GLASS_ROOT_ALPHA: f32 = 0.78;

    /// 实心：色调遮罩透明度。
    pub const SOLID_TINT_ALPHA: f32 = 0.0;
    /// 亚克力：色调遮罩透明度。
    pub const ACRYLIC_TINT_ALPHA: f32 = 0.12;
    /// 液态玻璃：色调遮罩透明度。
    pub const LIQUID_GLASS_TINT_ALPHA: f32 = 0.06;
}

/// 持久化编码：主题。
pub mod theme_code {
    /// 跟随系统。
    pub const SYSTEM: &str = "system";
    /// 浅色。
    pub const LIGHT: &str = "light";
    /// 深色。
    pub const DARK: &str = "dark";
}

/// 持久化编码：密度。
pub mod density_code {
    /// 宽松。
    pub const LOOSE: &str = "loose";
    /// 舒适。
    pub const COMFORTABLE: &str = "comfortable";
    /// 紧凑。
    pub const COMPACT: &str = "compact";
}

/// 持久化编码：视图模式。
pub mod view_mode_code {
    /// 列表。
    pub const LIST: &str = "list";
    /// 卡片。
    pub const CARD: &str = "card";
}

/// 持久化编码：背景材质。
pub mod material_code {
    /// 实心。
    pub const SOLID: &str = "solid";
    /// 亚克力。
    pub const ACRYLIC: &str = "acrylic";
    /// 液态玻璃。
    pub const LIQUID_GLASS: &str = "liquid_glass";
}

/// 持久化编码：统计范围。
pub mod stats_range_code {
    /// 最近 7 天。
    pub const WEEK: &str = "week";
    /// 最近 30 天。
    pub const MONTH: &str = "month";
    /// 全部。
    pub const ALL: &str = "all";
}
