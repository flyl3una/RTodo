//! 应用宿主能力：平台事件、设置持久化与日志/快捷键设置。
//!
//! 界面层不依赖 `rtodo-platform` 或 `rtodo-core`，由应用层实现本 trait，
//! 通过[`crate::Workspace::with_host`]注入。所有调用都是同进程直接方法调用。

use crate::state::{BackgroundMaterial, Density, StatsRange, ThemePreference, UiState, ViewMode};

/// 平台层转交给界面的事件。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostEvent {
    /// 显示并聚焦窗口。
    ShowWindow,
    /// 退出应用。
    Quit,
    /// 切换窗口显隐。
    ToggleWindow,
    /// 托盘请求切换开机启动。
    ToggleAutolaunch(bool),
    /// 开机启动状态已变化。
    AutolaunchChanged(bool),
}

/// 可持久化的界面设置快照。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersistedUi {
    /// 主题。
    pub theme: String,
    /// 语言。
    pub language: String,
    /// 密度。
    pub density: String,
    /// 视图模式。
    pub view_mode: String,
    /// 主题色（`#RRGGBB`）。
    pub accent: String,
    /// 侧边栏是否收起。
    pub sidebar_collapsed: bool,
    /// 侧边栏自定义宽度（px）。
    pub sidebar_width: Option<u16>,
    /// 字体族。
    pub font_family: String,
    /// 字号。
    pub font_size: u16,
    /// 圆角。
    pub corner_radius: u16,
    /// 背景色。
    pub background_color: Option<u32>,
    /// 前景色。
    pub surface_color: Option<u32>,
    /// 背景图片。
    pub background_image: Option<String>,
    /// 背景图片透明度。
    pub background_opacity: u8,
    /// 应用透明度。
    pub app_opacity: u8,
    /// 背景模糊。
    pub background_blur: u8,
    /// 背景材质。
    pub background_material: String,
    /// 开发模式。
    pub developer_mode: bool,
    /// 全局快捷键。
    pub global_shortcut: String,
    /// 日志级别。
    pub log_level: String,
    /// 日志回滚策略。
    pub log_rolling: String,
    /// 是否压缩日志。
    pub log_compress: bool,
    /// 日志保留天数。
    pub log_retention_days: u32,
    /// 统计范围。
    pub stats_range: String,
    /// 统计汇报视图。
    pub stats_report_mode: bool,
    /// 开机启动。
    pub auto_launch: bool,
    /// 关闭时最小化到托盘。
    pub close_to_tray: bool,
}

impl Default for PersistedUi {
    fn default() -> Self {
        Self::from_state(&UiState::default())
    }
}

impl PersistedUi {
    /// 从当前界面状态生成快照。
    pub fn from_state(state: &UiState) -> Self {
        Self {
            theme: state.theme.as_code().to_string(),
            language: state.language.clone(),
            density: state.density.as_code().to_string(),
            view_mode: state.view_mode.as_code().to_string(),
            accent: hex(state.theme_color),
            sidebar_collapsed: state.sidebar_collapsed,
            sidebar_width: state.sidebar_width,
            font_family: state.font_family.clone(),
            font_size: state.font_size,
            corner_radius: state.corner_radius,
            background_color: state.background_color,
            surface_color: state.surface_color,
            background_image: state.background_image.clone(),
            background_opacity: state.background_opacity,
            app_opacity: state.app_opacity,
            background_blur: state.background_blur,
            background_material: state.background_material.as_code().to_string(),
            developer_mode: state.developer_mode,
            global_shortcut: state.global_shortcut.clone(),
            log_level: state.log_level.clone(),
            log_rolling: state.log_rolling.clone(),
            log_compress: state.log_compress,
            log_retention_days: state.log_retention_days,
            stats_range: state.stats_range.as_code().to_string(),
            stats_report_mode: state.stats_report_mode,
            auto_launch: state.auto_launch,
            close_to_tray: state.close_to_tray,
        }
    }

    /// 应用到界面状态。
    pub fn apply_to(&self, state: &mut UiState) {
        state.theme = ThemePreference::from_code(&self.theme);
        state.language = self.language.clone();
        state.density = Density::from_code(&self.density);
        state.view_mode = ViewMode::from_code(&self.view_mode);
        state.theme_color = parse_hex(&self.accent).unwrap_or(state.theme_color);
        state.sidebar_collapsed = self.sidebar_collapsed;
        state.sidebar_width = self.sidebar_width;
        state.font_family = self.font_family.clone();
        state.font_size = self.font_size;
        state.corner_radius = self.corner_radius;
        state.background_color = self.background_color;
        state.surface_color = self.surface_color;
        state.background_image = self.background_image.clone();
        state.background_opacity = self.background_opacity;
        state.app_opacity = self.app_opacity.clamp(
            crate::constants::MIN_APP_OPACITY,
            crate::constants::MAX_OPACITY,
        );
        state.background_blur = self.background_blur;
        state.background_material = BackgroundMaterial::from_code(&self.background_material);
        state.developer_mode = self.developer_mode;
        state.global_shortcut = self.global_shortcut.clone();
        state.log_level = self.log_level.clone();
        state.log_rolling = self.log_rolling.clone();
        state.log_compress = self.log_compress;
        state.log_retention_days = self.log_retention_days;
        state.stats_range = StatsRange::from_code(&self.stats_range);
        state.stats_report_mode = self.stats_report_mode;
        state.auto_launch = self.auto_launch;
        state.close_to_tray = self.close_to_tray;
    }
}

/// 应用宿主能力。
///
/// 所有方法都在界面线程调用，因此实现方无需考虑跨线程同步。
pub trait AppHost {
    /// 启动时恢复的界面设置。
    fn initial_ui(&self) -> Option<PersistedUi> {
        None
    }

    /// 非阻塞读取一个平台事件。
    fn poll_event(&self) -> Option<HostEvent> {
        None
    }

    /// 保存界面设置。
    fn save_ui(&self, ui: &PersistedUi);

    /// 绑定原生窗口句柄（Windows HWND），供托盘与关闭到托盘使用。
    fn attach_window(&self, _handle: isize) {}

    /// 显示并聚焦窗口；返回是否已由宿主处理。
    fn show_window(&self) -> bool {
        false
    }

    /// 隐藏窗口到托盘；返回是否已由宿主处理。
    fn hide_window(&self) -> bool {
        false
    }

    /// 切换窗口显隐；返回是否已由宿主处理。
    fn toggle_window(&self) -> bool {
        false
    }

    /// 应用日志级别。
    fn set_log_level(&self, _level: &str) {}

    /// 应用全局快捷键。
    fn set_hotkey(&self, _shortcut: Option<&str>) {}

    /// 应用开机启动状态。
    fn set_autolaunch(&self, _enabled: bool) -> Result<(), String> {
        Ok(())
    }

    /// 应用关闭行为。
    fn set_close_to_tray(&self, _enabled: bool) {}
}

fn hex(value: u32) -> String {
    format!("#{value:06X}")
}

fn parse_hex(value: &str) -> Option<u32> {
    u32::from_str_radix(value.trim().trim_start_matches('#'), 16).ok()
}

#[cfg(test)]
#[allow(clippy::field_reassign_with_default)]
mod tests {
    use super::*;
    use crate::state::{BackgroundMaterial, Density, StatsRange, ThemePreference, ViewMode};

    #[test]
    fn persisted_ui_roundtrip() {
        let mut state = UiState::default();
        state.theme = ThemePreference::Dark;
        state.language = "en-US".to_string();
        state.density = Density::Compact;
        state.view_mode = ViewMode::Card;
        state.theme_color = 0x12AB34;
        state.sidebar_collapsed = true;
        state.font_family = "Microsoft YaHei".to_string();
        state.font_size = 17;
        state.corner_radius = 10;
        state.background_color = Some(0x101010);
        state.surface_color = Some(0x202020);
        state.background_image = Some("C:/bg.png".to_string());
        state.background_opacity = 80;
        state.app_opacity = 70;
        state.background_blur = 12;
        state.background_material = BackgroundMaterial::LiquidGlass;
        state.developer_mode = true;
        state.global_shortcut = "Alt+Space".to_string();
        state.log_level = "debug".to_string();
        state.log_rolling = "hourly".to_string();
        state.log_compress = false;
        state.log_retention_days = 14;
        state.stats_range = StatsRange::Month;
        state.stats_report_mode = true;
        state.auto_launch = true;
        state.close_to_tray = false;

        let snapshot = PersistedUi::from_state(&state);
        let mut restored = UiState::default();
        snapshot.apply_to(&mut restored);
        assert_eq!(PersistedUi::from_state(&restored), snapshot);
        assert_eq!(restored.theme_color, 0x12AB34);
        assert_eq!(
            restored.background_material,
            BackgroundMaterial::LiquidGlass
        );
    }

    #[test]
    fn app_opacity_is_clamped_on_restore() {
        let mut state = UiState::default();
        state.app_opacity = 10;
        let snapshot = PersistedUi::from_state(&state);
        let mut restored = UiState::default();
        restored.app_opacity = 100;
        snapshot.apply_to(&mut restored);
        assert_eq!(restored.app_opacity, 50);
    }

    #[test]
    fn persistence_codes_roundtrip() {
        for value in [
            ThemePreference::System,
            ThemePreference::Light,
            ThemePreference::Dark,
        ] {
            assert_eq!(ThemePreference::from_code(value.as_code()), value);
        }
        for value in [Density::Loose, Density::Comfortable, Density::Compact] {
            assert_eq!(Density::from_code(value.as_code()), value);
        }
        for value in [ViewMode::List, ViewMode::Card] {
            assert_eq!(ViewMode::from_code(value.as_code()), value);
        }
        for value in [
            BackgroundMaterial::Solid,
            BackgroundMaterial::Acrylic,
            BackgroundMaterial::LiquidGlass,
        ] {
            assert_eq!(BackgroundMaterial::from_code(value.as_code()), value);
        }
        for value in [StatsRange::Week, StatsRange::Month, StatsRange::All] {
            assert_eq!(StatsRange::from_code(value.as_code()), value);
        }
    }
}
