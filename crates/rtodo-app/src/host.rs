//! 应用宿主实现：设置持久化、平台事件与日志/快捷键直连。

use std::path::PathBuf;
use std::sync::Mutex;

use crossbeam_channel::Receiver;
use rtodo_core::config::{AppConfig, CLOSE_BEHAVIOR_DIRECT, CLOSE_BEHAVIOR_MINIMIZE_TO_TRAY};
use rtodo_core::logging::{LogLevel, LogReloadHandle};
use rtodo_platform::{PlatformEvent, PlatformRuntime, WindowController};
use rtodo_ui::host::{AppHost, HostEvent, PersistedUi};

/// RTodo 的宿主实现。
pub struct RtodoHost {
    config: Mutex<AppConfig>,
    config_path: PathBuf,
    platform: Mutex<Option<PlatformRuntime>>,
    window: Mutex<Option<WindowController>>,
    events: Mutex<Option<Receiver<PlatformEvent>>>,
    log_reload: Option<LogReloadHandle>,
}

impl RtodoHost {
    /// 创建宿主。
    pub fn new(
        config: AppConfig,
        config_path: PathBuf,
        platform: Option<PlatformRuntime>,
        events: Option<Receiver<PlatformEvent>>,
        log_reload: Option<LogReloadHandle>,
    ) -> Self {
        Self {
            config: Mutex::new(config),
            config_path,
            platform: Mutex::new(platform),
            window: Mutex::new(None),
            events: Mutex::new(events),
            log_reload,
        }
    }

    /// 保存当前配置；失败只记录日志，不打断界面。
    fn persist(&self, config: &AppConfig) {
        if let Err(error) = config.save(&self.config_path) {
            tracing::warn!(%error, path = %self.config_path.display(), "保存配置失败");
        }
    }
}

impl AppHost for RtodoHost {
    fn initial_ui(&self) -> Option<PersistedUi> {
        self.config.lock().ok().map(|config| PersistedUi {
            theme: config.ui.theme.clone(),
            language: config.ui.language.clone(),
            density: config.ui.density.clone(),
            view_mode: config.ui.view_mode.clone(),
            accent: config.ui.accent.clone(),
            sidebar_collapsed: config.ui.sidebar_collapsed,
            sidebar_width: config.ui.sidebar_width,
            font_family: config.ui.font_family.clone(),
            font_size: config.ui.font_size,
            corner_radius: config.ui.corner_radius,
            background_color: config.ui.background_color,
            surface_color: config.ui.surface_color,
            background_image: config.ui.background_image.clone(),
            background_opacity: config.ui.background_opacity,
            app_opacity: config.ui.app_opacity,
            background_blur: config.ui.background_blur,
            background_material: config.ui.background_material.clone(),
            developer_mode: config.ui.developer_mode,
            global_shortcut: config.ui.global_shortcut.clone(),
            log_level: config.ui.log_level.clone(),
            log_rolling: config.ui.log_rolling.clone(),
            log_compress: config.ui.log_compress,
            log_retention_days: config.ui.log_retention_days,
            stats_range: config.ui.stats_range.clone(),
            stats_report_mode: config.ui.stats_report_mode,
            auto_launch: config.auto_launch,
            close_to_tray: config.close_behavior == CLOSE_BEHAVIOR_MINIMIZE_TO_TRAY,
        })
    }

    fn poll_event(&self) -> Option<HostEvent> {
        let event = self
            .events
            .lock()
            .ok()
            .and_then(|events| events.as_ref().and_then(|rx| rx.try_recv().ok()))?;
        Some(match event {
            PlatformEvent::TrayShow => HostEvent::ShowWindow,
            PlatformEvent::TrayQuit => HostEvent::Quit,
            PlatformEvent::TrayToggleAutolaunch(enabled) => HostEvent::ToggleAutolaunch(enabled),
            PlatformEvent::HotkeyToggle => HostEvent::ToggleWindow,
            PlatformEvent::AutolaunchChanged(enabled) => HostEvent::AutolaunchChanged(enabled),
        })
    }

    fn save_ui(&self, ui: &PersistedUi) {
        let Ok(mut config) = self.config.lock() else {
            return;
        };
        config.ui.theme = ui.theme.clone();
        config.ui.language = ui.language.clone();
        config.ui.density = ui.density.clone();
        config.ui.view_mode = ui.view_mode.clone();
        config.ui.accent = ui.accent.clone();
        config.ui.sidebar_collapsed = ui.sidebar_collapsed;
        config.ui.sidebar_width = ui.sidebar_width;
        config.ui.font_family = ui.font_family.clone();
        config.ui.font_size = ui.font_size;
        config.ui.corner_radius = ui.corner_radius;
        config.ui.background_color = ui.background_color;
        config.ui.surface_color = ui.surface_color;
        config.ui.background_image = ui.background_image.clone();
        config.ui.background_opacity = ui.background_opacity;
        config.ui.app_opacity = ui.app_opacity;
        config.ui.background_blur = ui.background_blur;
        config.ui.background_material = ui.background_material.clone();
        config.ui.developer_mode = ui.developer_mode;
        config.ui.global_shortcut = ui.global_shortcut.clone();
        config.ui.log_level = ui.log_level.clone();
        config.ui.log_rolling = ui.log_rolling.clone();
        config.ui.log_compress = ui.log_compress;
        config.ui.log_retention_days = ui.log_retention_days;
        config.ui.stats_range = ui.stats_range.clone();
        config.ui.stats_report_mode = ui.stats_report_mode;
        config.auto_launch = ui.auto_launch;
        config.close_behavior = if ui.close_to_tray {
            CLOSE_BEHAVIOR_MINIMIZE_TO_TRAY.to_string()
        } else {
            CLOSE_BEHAVIOR_DIRECT.to_string()
        };
        self.persist(&config);
    }

    fn set_log_level(&self, level: &str) {
        let level = level.parse::<LogLevel>().unwrap_or(LogLevel::Info);
        if let Some(log_reload) = &self.log_reload {
            if let Err(error) = log_reload.set_level(level) {
                tracing::warn!(%error, "应用日志级别失败");
            }
        }
    }

    fn attach_window(&self, handle: isize) {
        if let Ok(mut window) = self.window.lock() {
            *window = Some(WindowController::new(handle));
        }
    }

    fn show_window(&self) -> bool {
        let Ok(window) = self.window.lock() else {
            return false;
        };
        let Some(window) = window.as_ref() else {
            return false;
        };
        let _ = window.show();
        let _ = window.focus();
        true
    }

    fn hide_window(&self) -> bool {
        let Ok(window) = self.window.lock() else {
            return false;
        };
        window.as_ref().is_some_and(|window| window.hide().is_ok())
    }

    fn toggle_window(&self) -> bool {
        let Ok(window) = self.window.lock() else {
            return false;
        };
        window
            .as_ref()
            .is_some_and(|window| window.toggle().is_ok())
    }

    fn set_hotkey(&self, shortcut: Option<&str>) {
        let shortcut = shortcut.filter(|value| !value.trim().is_empty());

        // 只有用户显式修改快捷键时才写入顶层配置，避免默认值被自动注册。
        if let Ok(mut config) = self.config.lock() {
            config.global_shortcut = shortcut.map(|value| value.to_string());
            self.persist(&config);
        }

        let Ok(mut platform) = self.platform.lock() else {
            return;
        };
        if let Some(platform) = platform.as_mut() {
            if let Err(error) = platform.set_hotkey(shortcut) {
                tracing::warn!(%error, "更新全局快捷键失败");
            }
        }
    }

    fn set_autolaunch(&self, enabled: bool) -> Result<(), String> {
        let platform = self
            .platform
            .lock()
            .map_err(|_| "平台状态不可用".to_string())?;
        let result = match platform.as_ref() {
            Some(platform) => platform
                .set_autolaunch(enabled)
                .map_err(|error| error.to_string()),
            None => {
                rtodo_platform::autolaunch::set_enabled(enabled).map_err(|error| error.to_string())
            }
        };
        if let Err(error) = &result {
            tracing::warn!(%error, enabled, "更新开机启动失败");
            // 失败时恢复托盘勾选为系统实际状态。
            if let Some(platform) = platform.as_ref() {
                if let Some(tray) = platform.tray() {
                    tray.set_autolaunch_checked(rtodo_platform::autolaunch::is_enabled());
                }
            }
        }
        result
    }

    fn set_close_to_tray(&self, enabled: bool) {
        let Ok(mut config) = self.config.lock() else {
            return;
        };
        config.close_behavior = if enabled {
            CLOSE_BEHAVIOR_MINIMIZE_TO_TRAY.to_string()
        } else {
            CLOSE_BEHAVIOR_DIRECT.to_string()
        };
        self.persist(&config);
    }
}

#[cfg(test)]
#[allow(clippy::field_reassign_with_default)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn saves_and_restores_ui_settings() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|value| value.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("rtodo-host-test-{unique}"));
        std::fs::create_dir_all(&dir).expect("创建临时目录");
        let path = dir.join("config.json");

        let host = RtodoHost::new(AppConfig::default(), path.clone(), None, None, None);
        let mut ui = PersistedUi::default();
        ui.theme = "dark".to_string();
        ui.language = "en-US".to_string();
        ui.accent = "#123456".to_string();
        ui.app_opacity = 60;
        ui.background_material = "liquid_glass".to_string();
        ui.close_to_tray = false;
        host.save_ui(&ui);

        let config = AppConfig::load(&path).expect("读取配置");
        assert_eq!(config.ui.theme, "dark");
        assert_eq!(config.ui.language, "en-US");
        assert_eq!(config.ui.accent, "#123456");
        assert_eq!(config.ui.app_opacity, 60);
        assert_eq!(config.ui.background_material, "liquid_glass");
        assert_eq!(config.close_behavior, CLOSE_BEHAVIOR_DIRECT);
        // 未显式修改快捷键时，不应把 UI 默认值写入顶层配置。
        assert_eq!(config.global_shortcut, None);

        let restored = host.initial_ui().expect("恢复设置");
        assert_eq!(restored, ui);

        std::fs::remove_dir_all(&dir).ok();
    }
}
