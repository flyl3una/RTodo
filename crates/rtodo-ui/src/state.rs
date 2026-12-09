//! 界面层使用的纯数据类型与全局界面状态。
//!
//! 该模块不依赖 GPUI，也不访问数据库，便于后续在 headless 测试中复用。
//! 数据库接入时只需把 [`crate::backend::TodoBackend`] 的实现替换为 SQLite 版本。

use chrono::{Datelike, Local, NaiveDate, NaiveDateTime, Timelike};
use std::collections::HashSet;

use crate::constants::{
    density_code, material_code, material_effect, stats_range_code, theme_code, view_mode_code,
    DEFAULT_ACCENT, DEFAULT_CORNER_RADIUS, DEFAULT_FONT_FAMILY, DEFAULT_FONT_SIZE, DEFAULT_OPACITY,
    DEFAULT_SHORTCUT,
};

/// 任务状态，与旧版 `status` 文案键一一对应。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TodoStatus {
    /// 待办。
    #[default]
    Todo,
    /// 进行中。
    InProgress,
    /// 已完成。
    Done,
}

impl TodoStatus {
    /// 对应的 i18n 文案键。
    pub fn label_key(self) -> &'static str {
        match self {
            Self::Todo => "status.todo",
            Self::InProgress => "status.inProgress",
            Self::Done => "status.done",
        }
    }

    /// 是否已完成（用于划线、统计与筛选）。
    pub fn is_done(self) -> bool {
        matches!(self, Self::Done)
    }

    /// 循环切换到下一个状态，用于点击复选框。
    pub fn next(self) -> Self {
        match self {
            Self::Todo => Self::InProgress,
            Self::InProgress => Self::Done,
            Self::Done => Self::Todo,
        }
    }
}

/// 任务优先级。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Priority {
    /// 普通。
    #[default]
    Normal,
    /// 重要。
    Important,
    /// 紧急。
    Urgent,
}

impl Priority {
    /// 对应的 i18n 文案键。
    pub fn label_key(self) -> &'static str {
        match self {
            Self::Normal => "priority.normal",
            Self::Important => "priority.important",
            Self::Urgent => "priority.urgent",
        }
    }

    /// 数值越大优先级越高，用于排序。
    pub fn rank(self) -> u8 {
        match self {
            Self::Normal => 0,
            Self::Important => 1,
            Self::Urgent => 2,
        }
    }
}

/// 导航页面。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    /// 所有任务。
    #[default]
    AllTodos,
    /// 待办任务（未完成）。
    Todo,
    /// 今天到期。
    Today,
    /// 即将到来。
    Upcoming,
    /// 已完成。
    Completed,
    /// 已逾期。
    Overdue,
    /// 重要任务。
    Important,
    /// 紧急任务。
    Urgent,
    /// 指定任务组。
    Group(i64),
    /// 指定标签。
    Tag(i64),
    /// 设置页。
    Settings,
    /// 统计页。
    Stats,
}

impl Page {
    /// 页面标题，用于主内容区域顶部。
    pub fn title_key(self) -> &'static str {
        match self {
            Self::AllTodos => "nav.allTodos",
            Self::Todo => "nav.todo",
            Self::Today => "nav.today",
            Self::Upcoming => "nav.upcoming",
            Self::Completed => "nav.completed",
            Self::Overdue => "nav.overdue",
            Self::Important => "nav.important",
            Self::Urgent => "nav.urgent",
            Self::Group(_) => "group.title",
            Self::Tag(_) => "tag.title",
            Self::Settings => "settings.title",
            Self::Stats => "stats.title",
        }
    }

    /// 是否属于任务列表类页面。
    pub fn is_list(self) -> bool {
        !matches!(self, Self::Settings | Self::Stats)
    }
}

/// 列表 / 卡片视图。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ViewMode {
    /// 列表。
    #[default]
    List,
    /// 卡片。
    Card,
}

impl ViewMode {
    /// 持久化编码。
    pub fn as_code(self) -> &'static str {
        match self {
            Self::List => view_mode_code::LIST,
            Self::Card => view_mode_code::CARD,
        }
    }

    /// 从持久化编码解析。
    pub fn from_code(value: &str) -> Self {
        match value {
            view_mode_code::CARD => Self::Card,
            _ => Self::List,
        }
    }
}

/// 界面密度。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Density {
    /// 宽松。
    Loose,
    /// 舒适。
    #[default]
    Comfortable,
    /// 紧凑。
    Compact,
}

impl Density {
    /// 持久化编码。
    pub fn as_code(self) -> &'static str {
        match self {
            Self::Loose => density_code::LOOSE,
            Self::Comfortable => density_code::COMFORTABLE,
            Self::Compact => density_code::COMPACT,
        }
    }

    /// 从持久化编码解析。
    pub fn from_code(value: &str) -> Self {
        match value {
            density_code::LOOSE => Self::Loose,
            density_code::COMPACT => Self::Compact,
            _ => Self::Comfortable,
        }
    }
}

/// 背景材质。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BackgroundMaterial {
    /// 实心。
    #[default]
    Solid,
    /// 亚克力。
    Acrylic,
    /// 液态玻璃（macOS 26 Liquid Glass 风格）。
    LiquidGlass,
}

impl BackgroundMaterial {
    /// 文案键。
    pub fn label_key(self) -> &'static str {
        match self {
            Self::Solid => "settings.materialSolid",
            Self::Acrylic => "settings.materialAcrylic",
            Self::LiquidGlass => "settings.materialLiquidGlass",
        }
    }

    /// 持久化编码。
    pub fn as_code(self) -> &'static str {
        match self {
            Self::Solid => material_code::SOLID,
            Self::Acrylic => material_code::ACRYLIC,
            Self::LiquidGlass => material_code::LIQUID_GLASS,
        }
    }

    /// 从持久化编码解析。
    pub fn from_code(value: &str) -> Self {
        match value {
            material_code::ACRYLIC => Self::Acrylic,
            material_code::LIQUID_GLASS => Self::LiquidGlass,
            _ => Self::Solid,
        }
    }

    /// 侧边栏透明度。
    pub fn sidebar_alpha(self) -> f32 {
        match self {
            Self::Solid => material_effect::SOLID_SIDEBAR_ALPHA,
            Self::Acrylic => material_effect::ACRYLIC_SIDEBAR_ALPHA,
            Self::LiquidGlass => material_effect::LIQUID_GLASS_SIDEBAR_ALPHA,
        }
    }

    /// 窗口根背景透明度。
    pub fn root_alpha(self) -> f32 {
        match self {
            Self::Solid => material_effect::SOLID_ROOT_ALPHA,
            Self::Acrylic => material_effect::ACRYLIC_ROOT_ALPHA,
            Self::LiquidGlass => material_effect::LIQUID_GLASS_ROOT_ALPHA,
        }
    }

    /// 内容表面透明度。
    pub fn surface_alpha(self) -> f32 {
        match self {
            Self::Solid => material_effect::SOLID_SURFACE_ALPHA,
            Self::Acrylic => material_effect::ACRYLIC_SURFACE_ALPHA,
            Self::LiquidGlass => material_effect::LIQUID_GLASS_SURFACE_ALPHA,
        }
    }

    /// 内容上方色调遮罩透明度。
    pub fn tint_alpha(self) -> f32 {
        match self {
            Self::Solid => material_effect::SOLID_TINT_ALPHA,
            Self::Acrylic => material_effect::ACRYLIC_TINT_ALPHA,
            Self::LiquidGlass => material_effect::LIQUID_GLASS_TINT_ALPHA,
        }
    }
}

/// 主题偏好。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemePreference {
    /// 浅色。
    Light,
    /// 深色。
    Dark,
    /// 跟随系统。
    #[default]
    System,
}

impl ThemePreference {
    /// 持久化编码。
    pub fn as_code(self) -> &'static str {
        match self {
            Self::Light => theme_code::LIGHT,
            Self::Dark => theme_code::DARK,
            Self::System => theme_code::SYSTEM,
        }
    }

    /// 从持久化编码解析。
    pub fn from_code(value: &str) -> Self {
        match value {
            theme_code::LIGHT => Self::Light,
            theme_code::DARK => Self::Dark,
            _ => Self::System,
        }
    }
}

/// 设置页标签页。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SettingsTab {
    /// 外观。
    #[default]
    Appearance,
    /// 应用。
    App,
    /// 快捷键。
    Shortcuts,
    /// 数据。
    Data,
    /// 日志。
    Logging,
    /// 关于。
    About,
}

impl SettingsTab {
    /// 全部标签页，顺序与界面一致。
    pub const ALL: [SettingsTab; 6] = [
        SettingsTab::Appearance,
        SettingsTab::App,
        SettingsTab::Shortcuts,
        SettingsTab::Data,
        SettingsTab::Logging,
        SettingsTab::About,
    ];

    /// 标签文案键。
    pub fn label_key(self) -> &'static str {
        match self {
            Self::Appearance => "settings.appearance",
            Self::App => "settings.app",
            Self::Shortcuts => "settings.shortcuts",
            Self::Data => "settings.dataManagement",
            Self::Logging => "settings.logging",
            Self::About => "settings.about",
        }
    }
}

/// 统计时间范围。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StatsRange {
    /// 最近 7 天。
    #[default]
    Week,
    /// 最近 30 天。
    Month,
    /// 全部。
    All,
}

impl StatsRange {
    /// 持久化编码。
    pub fn as_code(self) -> &'static str {
        match self {
            Self::Week => stats_range_code::WEEK,
            Self::Month => stats_range_code::MONTH,
            Self::All => stats_range_code::ALL,
        }
    }

    /// 从持久化编码解析。
    pub fn from_code(value: &str) -> Self {
        match value {
            stats_range_code::MONTH => Self::Month,
            stats_range_code::ALL => Self::All,
            _ => Self::Week,
        }
    }
}

/// 任务组。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    /// 主键。
    pub id: i64,
    /// 名称。
    pub name: String,
    /// 主题色（0xRRGGBB）。
    pub color: u32,
    /// 图标名（Lucide 风格，仅作展示）。
    pub icon: String,
}

/// 标签。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tag {
    /// 主键。
    pub id: i64,
    /// 名称。
    pub name: String,
    /// 主题色（0xRRGGBB）。
    pub color: u32,
}

/// 子步骤。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// 主键。
    pub id: i64,
    /// 标题。
    pub title: String,
    /// 是否完成。
    pub done: bool,
}

/// 附件元信息（MVP 阶段不读取真实文件）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attachment {
    /// 主键。
    pub id: i64,
    /// 文件名。
    pub name: String,
    /// 文件大小（字节）。
    pub size: u64,
}

impl Attachment {
    /// 人类可读的文件大小。
    pub fn human_size(&self) -> String {
        const KB: f64 = 1024.0;
        const MB: f64 = KB * 1024.0;
        let size = self.size as f64;
        if size >= MB {
            format!("{:.1} MB", size / MB)
        } else if size >= KB {
            format!("{:.1} KB", size / KB)
        } else {
            format!("{} B", self.size)
        }
    }
}

/// 一条任务。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Todo {
    /// 主键。
    pub id: i64,
    /// 标题。
    pub title: String,
    /// 描述。
    pub notes: String,
    /// 状态。
    pub status: TodoStatus,
    /// 优先级。
    pub priority: Priority,
    /// 所属任务组。
    pub group_id: Option<i64>,
    /// 标签集合。
    pub tag_ids: Vec<i64>,
    /// 截止时间。
    pub due_at: Option<NaiveDateTime>,
    /// 提醒时间。
    pub remind_at: Option<NaiveDateTime>,
    /// 子步骤。
    pub steps: Vec<Step>,
    /// 附件。
    pub attachments: Vec<Attachment>,
    /// 是否星标。
    pub starred: bool,
    /// 创建时间。
    pub created_at: NaiveDateTime,
    /// 更新时间。
    pub updated_at: NaiveDateTime,
    /// 完成时间。
    pub completed_at: Option<NaiveDateTime>,
    /// 手动排序值，越小越靠前。
    pub sort_order: i64,
}

impl Todo {
    /// 已完成的子步骤数量。
    pub fn done_steps(&self) -> usize {
        self.steps.iter().filter(|step| step.done).count()
    }

    /// 子步骤完成比例（0.0 ~ 1.0）。
    pub fn step_progress(&self) -> f32 {
        if self.steps.is_empty() {
            return 0.0;
        }
        self.done_steps() as f32 / self.steps.len() as f32
    }

    /// 是否已逾期。
    pub fn is_overdue(&self, now: NaiveDateTime) -> bool {
        !self.status.is_done() && self.due_at.is_some_and(|due| due < now)
    }

    /// 是否今天到期。
    pub fn is_due_today(&self, now: NaiveDateTime) -> bool {
        self.due_at
            .is_some_and(|due| due.date() == now.date() && !self.status.is_done())
    }

    /// 是否未来 7 天内到期（不含今天）。
    pub fn is_due_soon(&self, now: NaiveDateTime) -> bool {
        self.due_at.is_some_and(|due| {
            let days = (due.date() - now.date()).num_days();
            (1..=7).contains(&days) && !self.status.is_done()
        })
    }

    /// 是否命中搜索关键字（标题、描述、步骤）。
    pub fn matches_search(&self, needle: &str) -> bool {
        if needle.is_empty() {
            return true;
        }
        let needle = needle.to_lowercase();
        self.title.to_lowercase().contains(&needle)
            || self.notes.to_lowercase().contains(&needle)
            || self
                .steps
                .iter()
                .any(|step| step.title.to_lowercase().contains(&needle))
    }

    /// 是否命中当前页面。
    pub fn matches_page(&self, page: Page, now: NaiveDateTime) -> bool {
        match page {
            Page::AllTodos => true,
            Page::Todo => !self.status.is_done(),
            Page::Today => self.is_due_today(now) || self.is_overdue(now),
            Page::Upcoming => self.is_due_soon(now),
            Page::Completed => self.status.is_done(),
            Page::Overdue => self.is_overdue(now),
            Page::Important => self.starred,
            Page::Urgent => self.priority == Priority::Urgent,
            Page::Group(id) => self.group_id == Some(id),
            Page::Tag(id) => self.tag_ids.contains(&id),
            Page::Settings | Page::Stats => true,
        }
    }
}

/// 新建任务时提交的数据。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TodoDraft {
    /// 标题。
    pub title: String,
    /// 描述。
    pub notes: String,
    /// 任务组。
    pub group_id: Option<i64>,
    /// 标签。
    pub tag_ids: Vec<i64>,
    /// 优先级。
    pub priority: Priority,
    /// 是否星标（“重要”页按星标过滤，从该页新建时需要预置）。
    pub starred: bool,
    /// 截止时间。
    pub due_at: Option<NaiveDateTime>,
}

/// 新建任务的预填值。
///
/// 由当前页面与筛选条件推导：在某个任务组/标签页里点“新建”时，
/// 表单应直接带上该任务组/标签，而不是让用户再选一次。
/// 这里只做纯数据推导，不依赖 GPUI，方便单元测试。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateDefaults {
    /// 预选任务组。
    pub group_id: Option<i64>,
    /// 预选标签。
    pub tag_ids: Vec<i64>,
    /// 预选优先级。
    pub priority: Option<Priority>,
    /// 预置星标。
    pub starred: bool,
}

impl CreateDefaults {
    /// 根据当前界面状态推导预填值。
    ///
    /// 优先级：页面 > 筛选栏。页面语义更具体（例如“紧急”页必然都是紧急），
    /// 因此先用页面推断，页面没有语义时才看筛选栏。
    pub fn from_state(state: &UiState) -> Self {
        let mut defaults = Self::default();

        match state.page {
            Page::Group(id) => defaults.group_id = Some(id),
            Page::Tag(id) => defaults.tag_ids = vec![id],
            // “紧急”页按优先级过滤，“重要”页按星标过滤（见 `matches_page`），
            // 两者语义不同，分别预置。
            Page::Urgent => defaults.priority = Some(Priority::Urgent),
            Page::Important => {
                defaults.starred = true;
                defaults.priority = Some(Priority::Important);
            }
            _ => {}
        }

        if defaults.group_id.is_none() {
            defaults.group_id = state.filter.group_id;
        }
        if defaults.tag_ids.is_empty() {
            // 新建表单的标签是单选，多个筛选标签时取第一个。
            defaults.tag_ids = state.filter.tag_ids.iter().copied().take(1).collect();
        }
        if defaults.priority.is_none() {
            defaults.priority = state.filter.priority;
        }
        if state.filter.starred_only {
            defaults.starred = true;
        }

        defaults
    }

    /// 过滤掉已不存在的任务组/标签，避免预填到已删除的项。
    pub fn sanitize(mut self, groups: &[Group], tags: &[Tag]) -> Self {
        if let Some(id) = self.group_id {
            if !groups.iter().any(|group| group.id == id) {
                self.group_id = None;
            }
        }
        self.tag_ids
            .retain(|id| tags.iter().any(|tag| tag.id == *id));
        self
    }
}

/// 筛选条件。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FilterState {
    /// 状态筛选。
    pub status: Option<TodoStatus>,
    /// 优先级筛选。
    pub priority: Option<Priority>,
    /// 任务组筛选。
    pub group_id: Option<i64>,
    /// 标签筛选。
    pub tag_ids: Vec<i64>,
    /// 只显示星标。
    pub starred_only: bool,
    /// 只显示有截止时间。
    pub has_due_only: bool,
}

impl FilterState {
    /// 是否没有任何筛选条件。
    pub fn is_empty(&self) -> bool {
        self.status.is_none()
            && self.priority.is_none()
            && self.group_id.is_none()
            && self.tag_ids.is_empty()
            && !self.starred_only
            && !self.has_due_only
    }

    /// 生效的筛选条件数量，用于顶部角标。
    pub fn active_count(&self) -> usize {
        let mut count = 0;
        if self.status.is_some() {
            count += 1;
        }
        if self.priority.is_some() {
            count += 1;
        }
        if self.group_id.is_some() {
            count += 1;
        }
        if !self.tag_ids.is_empty() {
            count += 1;
        }
        if self.starred_only {
            count += 1;
        }
        if self.has_due_only {
            count += 1;
        }
        count
    }

    /// 清空全部条件。
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// 判断任务是否满足筛选条件。
    pub fn matches(&self, todo: &Todo) -> bool {
        if let Some(status) = self.status {
            if todo.status != status {
                return false;
            }
        }
        if let Some(priority) = self.priority {
            if todo.priority != priority {
                return false;
            }
        }
        if let Some(group_id) = self.group_id {
            if todo.group_id != Some(group_id) {
                return false;
            }
        }
        if !self.tag_ids.is_empty() && !self.tag_ids.iter().all(|id| todo.tag_ids.contains(id)) {
            return false;
        }
        if self.starred_only && !todo.starred {
            return false;
        }
        if self.has_due_only && todo.due_at.is_none() {
            return false;
        }
        true
    }
}

/// 当前界面状态，全部保存在 [`crate::views::Workspace`] 中。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiState {
    /// 当前页面。
    pub page: Page,
    /// 当前视图模式。
    pub view_mode: ViewMode,
    /// 界面密度。
    pub density: Density,
    /// 侧边栏自定义宽度（px）；为空时按当前密度取默认值。
    pub sidebar_width: Option<u16>,
    /// 主题偏好。
    pub theme: ThemePreference,
    /// 界面字体族；`SystemUIFont` 表示跟随系统。
    pub font_family: String,
    /// 基准字号（px）。
    pub font_size: u16,
    /// 基础圆角（px）。
    pub corner_radius: u16,
    /// 侧边栏是否折叠。
    pub sidebar_collapsed: bool,
    /// 搜索关键字。
    pub search: String,
    /// 筛选条件。
    pub filter: FilterState,
    /// 设置页当前标签。
    pub settings_tab: SettingsTab,
    /// 语言（仅保存，实际文案由 i18n 层提供）。
    pub language: String,
    /// 主题色（0xRRGGBB）。
    pub theme_color: u32,
    /// 背景色；`None` 表示跟随主题。
    pub background_color: Option<u32>,
    /// 前景（卡片/抽屉/内容区）颜色；`None` 表示跟随主题。
    pub surface_color: Option<u32>,
    /// 背景图片路径。
    pub background_image: Option<String>,
    /// 背景图片透明度（0–100）。
    pub background_opacity: u8,
    /// 应用整体透明度（0–100）。
    pub app_opacity: u8,
    /// 背景图片模糊度（px）。
    pub background_blur: u8,
    /// 背景材质。
    pub background_material: BackgroundMaterial,
    /// 是否开机启动。
    pub auto_launch: bool,
    /// 关闭时是否最小化到托盘。
    pub close_to_tray: bool,
    /// 是否开启开发模式。
    pub developer_mode: bool,
    /// 全局快捷键。
    pub global_shortcut: String,
    /// 日志级别。
    pub log_level: String,
    /// 日志目录。
    pub log_dir: String,
    /// 日志回滚策略。
    pub log_rolling: String,
    /// 是否自动压缩日志。
    pub log_compress: bool,
    /// 日志保留天数。
    pub log_retention_days: u32,
    /// 统计时间范围。
    pub stats_range: StatsRange,
    /// 统计是否展示汇报视图。
    pub stats_report_mode: bool,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            page: Page::AllTodos,
            view_mode: ViewMode::List,
            density: Density::Comfortable,
            theme: ThemePreference::System,
            font_family: DEFAULT_FONT_FAMILY.to_string(),
            font_size: DEFAULT_FONT_SIZE,
            corner_radius: DEFAULT_CORNER_RADIUS,
            sidebar_collapsed: false,
            sidebar_width: None,
            search: String::new(),
            filter: FilterState::default(),
            settings_tab: SettingsTab::Appearance,
            language: crate::constants::DEFAULT_LANGUAGE.to_string(),
            theme_color: DEFAULT_ACCENT,
            background_color: None,
            surface_color: None,
            background_image: None,
            background_opacity: DEFAULT_OPACITY,
            app_opacity: DEFAULT_OPACITY,
            background_blur: 0,
            background_material: BackgroundMaterial::Solid,
            auto_launch: false,
            close_to_tray: true,
            developer_mode: false,
            global_shortcut: DEFAULT_SHORTCUT.to_string(),
            log_level: crate::constants::DEFAULT_LOG_LEVEL.to_string(),
            log_dir: crate::constants::LOG_DIR_PLACEHOLDER.to_string(),
            log_rolling: crate::constants::DEFAULT_LOG_ROLLING.to_string(),
            log_compress: true,
            log_retention_days: crate::constants::DEFAULT_LOG_RETENTION_DAYS,
            stats_range: StatsRange::Week,
            stats_report_mode: false,
        }
    }
}

/// 统计页使用的一组 KPI。
#[derive(Clone, Copy, Debug, Default)]
pub struct StatsSummary {
    /// 总任务数。
    pub total: usize,
    /// 已完成数量。
    pub completed: usize,
    /// 进行中数量。
    pub in_progress: usize,
    /// 待办数量。
    pub todo: usize,
    /// 逾期数量。
    pub overdue: usize,
    /// 完成率（0.0 ~ 1.0）。
    pub completion_rate: f32,
}

impl StatsSummary {
    /// 根据任务列表计算 KPI。
    pub fn from_todos(todos: &[Todo], now: NaiveDateTime) -> Self {
        let total = todos.len();
        let completed = todos.iter().filter(|t| t.status.is_done()).count();
        let in_progress = todos
            .iter()
            .filter(|t| t.status == TodoStatus::InProgress)
            .count();
        let todo = todos
            .iter()
            .filter(|t| t.status == TodoStatus::Todo)
            .count();
        let overdue = todos.iter().filter(|t| t.is_overdue(now)).count();
        let completion_rate = if total == 0 {
            0.0
        } else {
            completed as f32 / total as f32
        };
        Self {
            total,
            completed,
            in_progress,
            todo,
            overdue,
            completion_rate,
        }
    }
}

/// 统计趋势的一天。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrendPoint {
    /// 日期标签，例如 "12-01"。
    pub label: String,
    /// 当天创建数量。
    pub created: u32,
    /// 当天完成数量。
    pub completed: u32,
}

/// 依据任务列表生成最近 `days` 天的趋势数据。
pub fn build_trend(todos: &[Todo], now: NaiveDateTime, days: i64) -> Vec<TrendPoint> {
    let days = days.max(1);
    (0..days)
        .map(|offset| {
            let date = now.date() - chrono::Duration::days(days - 1 - offset);
            let created = todos
                .iter()
                .filter(|todo| todo.created_at.date() == date)
                .count() as u32;
            let completed = todos
                .iter()
                .filter(|todo| {
                    todo.completed_at
                        .is_some_and(|completed| completed.date() == date)
                })
                .count() as u32;
            TrendPoint {
                label: format!("{:02}-{:02}", date.month(), date.day()),
                created,
                completed,
            }
        })
        .collect()
}

/// 计算当前时间（去掉时区，便于界面比较）。
pub fn now() -> NaiveDateTime {
    Local::now().naive_local()
}

/// 生成一组“今天 / 明天 / 下周”的快捷截止时间。
pub fn due_preset(days: i64) -> NaiveDateTime {
    let base = now();
    let date = base.date() + chrono::Duration::days(days);
    date.and_hms_opt(18, 0, 0).unwrap_or(base)
}

/// 比较两个任务的界面顺序：未完成在前、优先级高在前、截止时间早在前。
pub fn compare_todos(a: &Todo, b: &Todo) -> std::cmp::Ordering {
    let done = a.status.is_done().cmp(&b.status.is_done());
    done.then_with(|| b.priority.rank().cmp(&a.priority.rank()))
        .then_with(|| match (a.due_at, b.due_at) {
            (Some(left), Some(right)) => left.cmp(&right),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => a.sort_order.cmp(&b.sort_order),
        })
        .then_with(|| b.id.cmp(&a.id))
}

/// 按界面顺序对任务排序。
pub fn sort_todos(todos: &mut [Todo]) {
    todos.sort_by(compare_todos);
}

/// 按界面顺序对任务引用排序，避免复制任务数据。
pub fn sort_todo_refs(todos: &mut [&Todo]) {
    todos.sort_by(|a, b| compare_todos(a, b));
}

/// 从一组 id 中移除指定 id。
pub fn remove_id(ids: &mut Vec<i64>, id: i64) {
    ids.retain(|existing| *existing != id);
}

/// 将 id 插入或移出集合。
pub fn toggle_in_vec(ids: &mut Vec<i64>, id: i64) {
    if let Some(index) = ids.iter().position(|existing| *existing == id) {
        ids.remove(index);
    } else {
        ids.push(id);
    }
}

/// 判断集合中是否包含指定 id。
pub fn contains_id(ids: &HashSet<i64>, id: i64) -> bool {
    ids.contains(&id)
}

/// 格式化时间，仅显示月日与时分。
pub fn format_due(value: NaiveDateTime) -> String {
    format!(
        "{:02}-{:02} {:02}:{:02}",
        value.month(),
        value.day(),
        value.hour(),
        value.minute()
    )
}

/// 解析用户输入的截止时间。
///
/// 支持 `YYYY-MM-DD HH:MM`、`YYYY-MM-DD`、`MM-DD HH:MM`、`MM-DD` 四种格式，
/// 空字符串或格式错误返回 `None`。
pub fn parse_due(input: &str) -> Option<NaiveDateTime> {
    let input = input.trim();
    if input.is_empty() {
        return None;
    }
    let current_year = now().year();
    if let Ok(value) = NaiveDateTime::parse_from_str(input, "%Y-%m-%d %H:%M") {
        return Some(value);
    }
    if let Ok(value) = NaiveDateTime::parse_from_str(input, "%Y-%m-%d %H:%M:%S") {
        return Some(value);
    }
    if let Ok(date) = NaiveDate::parse_from_str(input, "%Y-%m-%d") {
        return date.and_hms_opt(18, 0, 0);
    }
    if let Ok(value) = NaiveDateTime::parse_from_str(input, "%m-%d %H:%M") {
        return NaiveDate::from_ymd_opt(current_year, value.month(), value.day())
            .and_then(|date| date.and_hms_opt(value.hour(), value.minute(), 0));
    }
    if let Ok(date) = NaiveDate::parse_from_str(input, "%m-%d") {
        return NaiveDate::from_ymd_opt(current_year, date.month(), date.day())
            .and_then(|date| date.and_hms_opt(18, 0, 0));
    }
    None
}

/// `chrono` 本地时间 → gpui-kit 日期选择器使用的 `jiff` 民用时间。
pub fn to_civil(value: NaiveDateTime) -> Option<jiff::civil::DateTime> {
    jiff::civil::DateTime::new(
        value.year() as i16,
        value.month() as i8,
        value.day() as i8,
        value.hour() as i8,
        value.minute() as i8,
        0,
        0,
    )
    .ok()
}

/// `jiff` 民用时间 → `chrono` 本地时间。
pub fn from_civil(value: jiff::civil::DateTime) -> Option<NaiveDateTime> {
    NaiveDate::from_ymd_opt(
        value.year() as i32,
        value.month() as u32,
        value.day() as u32,
    )?
    .and_hms_opt(
        value.hour() as u32,
        value.minute() as u32,
        value.second() as u32,
    )
}

/// 将截止时间格式化为输入框可编辑的文本。
pub fn format_due_input(value: NaiveDateTime) -> String {
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}",
        value.year(),
        value.month(),
        value.day(),
        value.hour(),
        value.minute()
    )
}

/// 格式化日期时间（创建/更新时间）。
pub fn format_datetime(value: NaiveDateTime) -> String {
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}",
        value.year(),
        value.month(),
        value.day(),
        value.hour(),
        value.minute()
    )
}

/// 生成用于界面展示的汇报文本。
pub fn build_report(
    summary: &StatsSummary,
    groups: &[(String, usize)],
    tags: &[(String, usize)],
) -> String {
    let mut text = String::new();
    text.push_str("RTodo 任务汇报\n\n");
    text.push_str(&format!("总任务：{}\n", summary.total));
    text.push_str(&format!("已完成：{}\n", summary.completed));
    text.push_str(&format!("进行中：{}\n", summary.in_progress));
    text.push_str(&format!("待办：{}\n", summary.todo));
    text.push_str(&format!("已逾期：{}\n", summary.overdue));
    text.push_str(&format!(
        "完成率：{:.1}%\n",
        summary.completion_rate * crate::constants::PERCENT_SCALE
    ));
    text.push_str("\n任务组分布：\n");
    for (name, count) in groups {
        text.push_str(&format!("- {name}：{count}\n"));
    }
    text.push_str("\n标签使用：\n");
    for (name, count) in tags {
        text.push_str(&format!("- {name}：{count}\n"));
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 构造一个只改页面的界面状态。
    fn state_on(page: Page) -> UiState {
        UiState {
            page,
            ..Default::default()
        }
    }

    #[test]
    fn group_page_prefills_group() {
        let defaults = CreateDefaults::from_state(&state_on(Page::Group(7)));
        assert_eq!(defaults.group_id, Some(7));
        assert!(defaults.tag_ids.is_empty());
        assert_eq!(defaults.priority, None);
        assert!(!defaults.starred);
    }

    #[test]
    fn tag_page_prefills_tag() {
        let defaults = CreateDefaults::from_state(&state_on(Page::Tag(3)));
        assert_eq!(defaults.tag_ids, vec![3]);
        assert_eq!(defaults.group_id, None);
    }

    #[test]
    fn urgent_page_prefills_urgent_priority() {
        let defaults = CreateDefaults::from_state(&state_on(Page::Urgent));
        assert_eq!(defaults.priority, Some(Priority::Urgent));
        assert!(!defaults.starred);
    }

    #[test]
    fn important_page_prefills_starred_and_priority() {
        // “重要”页按星标过滤，所以必须预置 starred，否则新建的任务
        // 不会出现在当前页面上。
        let defaults = CreateDefaults::from_state(&state_on(Page::Important));
        assert!(defaults.starred);
        assert_eq!(defaults.priority, Some(Priority::Important));
    }

    #[test]
    fn filter_prefills_when_page_has_no_semantics() {
        let mut state = state_on(Page::AllTodos);
        state.filter.group_id = Some(5);
        state.filter.tag_ids = vec![9, 11];
        state.filter.priority = Some(Priority::Urgent);

        let defaults = CreateDefaults::from_state(&state);
        assert_eq!(defaults.group_id, Some(5));
        // 新建表单标签单选，只取第一个。
        assert_eq!(defaults.tag_ids, vec![9]);
        assert_eq!(defaults.priority, Some(Priority::Urgent));
    }

    #[test]
    fn page_takes_precedence_over_filter() {
        let mut state = state_on(Page::Group(2));
        state.filter.group_id = Some(5);

        let defaults = CreateDefaults::from_state(&state);
        assert_eq!(defaults.group_id, Some(2));
    }

    #[test]
    fn starred_filter_prefills_starred() {
        let mut state = state_on(Page::AllTodos);
        state.filter.starred_only = true;

        assert!(CreateDefaults::from_state(&state).starred);
    }

    #[test]
    fn sanitize_drops_missing_group_and_tags() {
        let groups = vec![Group {
            id: 1,
            name: "G".to_string(),
            icon: String::new(),
            color: 0,
        }];
        let tags: Vec<Tag> = Vec::new();

        let defaults = CreateDefaults {
            group_id: Some(99),
            tag_ids: vec![42],
            priority: None,
            starred: false,
        }
        .sanitize(&groups, &tags);

        assert_eq!(defaults.group_id, None);
        assert!(defaults.tag_ids.is_empty());
    }
}
