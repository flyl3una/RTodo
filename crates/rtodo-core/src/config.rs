//! 应用配置与路径解析。
//!
//! 配置路径与数据路径全部通过注入的 [`BaseDirs`] 计算，不依赖 GUI 框架，
//! 可在测试中指向临时目录。

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{CoreError, CoreResult, IoContext};

/// 数据目录名称。
pub const DATA_DIR_NAME: &str = "rtodo";
/// 数据库文件名。
pub const DB_FILE_NAME: &str = "rtodo.db";
/// 附件目录名称。
pub const ATTACHMENTS_DIR_NAME: &str = "attachments";
/// 日志目录名称。
pub const LOGS_DIR_NAME: &str = "logs";
/// Tauri 复刻的配置目录名称。
pub const APP_CONFIG_DIR_NAME: &str = "com.rtodo.app";
/// 配置文件名称。
pub const CONFIG_FILE_NAME: &str = "config.json";
/// 日志配置文件名称。
pub const LOG_CONFIG_FILE_NAME: &str = "log-config.toml";
/// 关闭行为：直接关闭。
pub const CLOSE_BEHAVIOR_DIRECT: &str = "direct";
/// 关闭行为：最小化到托盘。
pub const CLOSE_BEHAVIOR_MINIMIZE_TO_TRAY: &str = "minimize_to_tray";
/// 默认界面主题。
pub const DEFAULT_THEME: &str = "system";
/// 默认界面语言。
pub const DEFAULT_LANGUAGE: &str = "zh-CN";
/// 默认界面密度。
pub const DEFAULT_DENSITY: &str = "comfortable";
/// 默认列表视图。
pub const DEFAULT_VIEW_MODE: &str = "list";
/// 默认主题色。
pub const DEFAULT_ACCENT: &str = "#409EFF";
/// 默认字体。
pub const DEFAULT_FONT_FAMILY: &str = "SystemUIFont";
/// 默认字号（px）。
pub const DEFAULT_FONT_SIZE: u16 = 15;
/// 默认圆角（px）。
pub const DEFAULT_CORNER_RADIUS: u16 = 6;
/// 默认透明度（百分比）。
pub const DEFAULT_OPACITY: u8 = 100;
/// 默认背景材质。
pub const DEFAULT_MATERIAL: &str = "solid";
/// 默认全局快捷键。
pub const DEFAULT_SHORTCUT: &str = "CmdOrCtrl+Shift+T";
/// 默认日志级别。
pub const DEFAULT_LOG_LEVEL: &str = "info";
/// 默认日志滚动策略。
pub const DEFAULT_LOG_ROLLING: &str = "daily";
/// 默认日志保留天数。
pub const DEFAULT_LOG_RETENTION_DAYS: u32 = 7;
/// 默认统计范围。
pub const DEFAULT_STATS_RANGE: &str = "week";

/// 系统基础目录，测试时可替换为临时目录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaseDirs {
    /// 用户配置根目录（Windows 为 `%APPDATA%`）。
    pub config_dir: PathBuf,
    /// 本地数据根目录（Windows 为 `%LOCALAPPDATA%`）。
    pub data_local_dir: PathBuf,
}

impl BaseDirs {
    /// 从操作系统获取基础目录。
    ///
    /// 支持用 `RTODO_CONFIG_DIR` / `RTODO_LOCAL_DATA_DIR` 覆盖，便于测试、
    /// 便携模式或打包验证时把数据放到临时目录。
    pub fn from_system() -> CoreResult<Self> {
        let config_dir = match std::env::var_os("RTODO_CONFIG_DIR") {
            Some(path) => PathBuf::from(path),
            None => dirs::config_dir().ok_or_else(|| {
                CoreError::config(
                    PathBuf::from("<system>"),
                    "无法获取系统配置目录".to_string(),
                )
            })?,
        };
        let data_local_dir = match std::env::var_os("RTODO_LOCAL_DATA_DIR") {
            Some(path) => PathBuf::from(path),
            None => dirs::data_local_dir().ok_or_else(|| {
                CoreError::config(
                    PathBuf::from("<system>"),
                    "无法获取系统本地数据目录".to_string(),
                )
            })?,
        };
        Ok(Self {
            config_dir,
            data_local_dir,
        })
    }

    /// 使用显式目录构造，供测试或嵌入式场景使用。
    pub fn new(config_dir: impl Into<PathBuf>, data_local_dir: impl Into<PathBuf>) -> Self {
        Self {
            config_dir: config_dir.into(),
            data_local_dir: data_local_dir.into(),
        }
    }

    /// 默认数据目录：Windows/macOS 使用配置目录，Linux 使用本地数据目录。
    pub fn default_data_dir(&self) -> PathBuf {
        if cfg!(any(target_os = "windows", target_os = "macos")) {
            self.config_dir.join(DATA_DIR_NAME)
        } else {
            self.data_local_dir.join(DATA_DIR_NAME)
        }
    }

    /// 默认日志目录。
    pub fn default_log_dir(&self) -> PathBuf {
        self.data_local_dir.join(DATA_DIR_NAME).join(LOGS_DIR_NAME)
    }

    /// 配置文件路径。
    pub fn config_path(&self) -> PathBuf {
        self.config_dir
            .join(APP_CONFIG_DIR_NAME)
            .join(CONFIG_FILE_NAME)
    }

    /// 新日志配置路径（用户配置目录）。
    pub fn log_config_path(&self) -> PathBuf {
        self.config_dir
            .join(APP_CONFIG_DIR_NAME)
            .join(LOG_CONFIG_FILE_NAME)
    }
}

/// 解析后的应用路径集合。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppPaths {
    /// 数据库与附件根目录。
    pub data_dir: PathBuf,
    /// 附件目录。
    pub attachments_dir: PathBuf,
    /// 配置文件路径。
    pub config_path: PathBuf,
    /// 日志目录。
    pub log_dir: PathBuf,
}

impl AppPaths {
    /// 根据配置解析实际路径。
    ///
    /// 修复 D-01：`data_path` 必须真实生效。若自定义目录不存在
    /// `rtodo.db`，说明配置无效或迁移尚未完成，此时回退默认目录并记录警告，
    /// 绝不在自定义目录静默创建空库。
    pub fn resolve(config: &AppConfig, base_dirs: &BaseDirs) -> Self {
        let default_data_dir = base_dirs.default_data_dir();
        let data_dir = match config.data_path.as_deref() {
            Some(raw) if !raw.trim().is_empty() => {
                let candidate = PathBuf::from(raw);
                if candidate.join(DB_FILE_NAME).is_file() {
                    candidate
                } else {
                    tracing::warn!(
                        "配置的数据目录 `{}` 中不存在 {}，回退默认目录 `{}`",
                        candidate.display(),
                        DB_FILE_NAME,
                        default_data_dir.display()
                    );
                    default_data_dir
                }
            }
            _ => default_data_dir,
        };

        Self {
            attachments_dir: data_dir.join(ATTACHMENTS_DIR_NAME),
            data_dir,
            config_path: base_dirs.config_path(),
            log_dir: base_dirs.default_log_dir(),
        }
    }

    /// 使用系统目录与默认配置解析路径。
    pub fn resolve_system() -> CoreResult<Self> {
        let base_dirs = BaseDirs::from_system()?;
        let config = AppConfig::load(&base_dirs.config_path())?;
        Ok(Self::resolve(&config, &base_dirs))
    }
}

/// 界面状态，持久化到 `config.json` 的 `ui` 字段。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiState {
    /// 主题：`system`、`light`、`dark`。
    #[serde(default = "default_theme")]
    pub theme: String,
    /// 语言。
    #[serde(default = "default_language")]
    pub language: String,
    /// 密度：`comfortable`、`compact`、`loose`。
    #[serde(default = "default_density")]
    pub density: String,
    /// 列表视图：`list`、`card`。
    #[serde(default = "default_view_mode")]
    pub view_mode: String,
    /// 主题色。
    #[serde(default = "default_accent")]
    pub accent: String,
    /// 侧边栏是否收起。
    #[serde(default)]
    pub sidebar_collapsed: bool,
    /// 侧边栏自定义宽度（px）；为空时按当前密度取默认值。
    #[serde(default)]
    pub sidebar_width: Option<u16>,
    /// 界面字体族。
    #[serde(default = "default_font_family")]
    pub font_family: String,
    /// 基准字号（px）。
    #[serde(default = "default_font_size")]
    pub font_size: u16,
    /// 基础圆角（px）。
    #[serde(default = "default_corner_radius")]
    pub corner_radius: u16,
    /// 背景色（0xRRGGBB）。
    #[serde(default)]
    pub background_color: Option<u32>,
    /// 前景色（0xRRGGBB）。
    #[serde(default)]
    pub surface_color: Option<u32>,
    /// 背景图片路径。
    #[serde(default)]
    pub background_image: Option<String>,
    /// 背景图片透明度（0–100）。
    #[serde(default = "default_percent")]
    pub background_opacity: u8,
    /// 应用整体透明度（0–100）。
    #[serde(default = "default_percent")]
    pub app_opacity: u8,
    /// 背景图片模糊度（px）。
    #[serde(default)]
    pub background_blur: u8,
    /// 背景材质：`solid`、`acrylic`、`liquid_glass`。
    #[serde(default = "default_material")]
    pub background_material: String,
    /// 是否开启开发模式。
    #[serde(default)]
    pub developer_mode: bool,
    /// 全局快捷键。
    #[serde(default = "default_shortcut")]
    pub global_shortcut: String,
    /// 日志级别。
    #[serde(default = "default_log_level")]
    pub log_level: String,
    /// 日志回滚策略。
    #[serde(default = "default_log_rolling")]
    pub log_rolling: String,
    /// 是否压缩日志。
    #[serde(default = "default_true")]
    pub log_compress: bool,
    /// 日志保留天数。
    #[serde(default = "default_log_retention")]
    pub log_retention_days: u32,
    /// 统计时间范围：`week`、`month`、`all`。
    #[serde(default = "default_stats_range")]
    pub stats_range: String,
    /// 统计是否展示汇报视图。
    #[serde(default)]
    pub stats_report_mode: bool,
}

fn default_font_family() -> String {
    DEFAULT_FONT_FAMILY.to_string()
}

fn default_font_size() -> u16 {
    DEFAULT_FONT_SIZE
}

fn default_corner_radius() -> u16 {
    DEFAULT_CORNER_RADIUS
}

fn default_percent() -> u8 {
    DEFAULT_OPACITY
}

fn default_material() -> String {
    DEFAULT_MATERIAL.to_string()
}

fn default_shortcut() -> String {
    DEFAULT_SHORTCUT.to_string()
}

fn default_log_level() -> String {
    DEFAULT_LOG_LEVEL.to_string()
}

fn default_log_rolling() -> String {
    DEFAULT_LOG_ROLLING.to_string()
}

fn default_log_retention() -> u32 {
    DEFAULT_LOG_RETENTION_DAYS
}

fn default_stats_range() -> String {
    DEFAULT_STATS_RANGE.to_string()
}

fn default_true() -> bool {
    true
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            theme: default_theme(),
            language: default_language(),
            density: default_density(),
            view_mode: default_view_mode(),
            accent: default_accent(),
            sidebar_collapsed: false,
            sidebar_width: None,
            font_family: default_font_family(),
            font_size: default_font_size(),
            corner_radius: default_corner_radius(),
            background_color: None,
            surface_color: None,
            background_image: None,
            background_opacity: default_percent(),
            app_opacity: default_percent(),
            background_blur: 0,
            background_material: default_material(),
            developer_mode: false,
            global_shortcut: default_shortcut(),
            log_level: default_log_level(),
            log_rolling: default_log_rolling(),
            log_compress: default_true(),
            log_retention_days: default_log_retention(),
            stats_range: default_stats_range(),
            stats_report_mode: false,
        }
    }
}

/// 应用配置。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppConfig {
    /// 开机启动是否启用。
    #[serde(default)]
    pub auto_launch: bool,
    /// 关闭行为，见 [`CLOSE_BEHAVIOR_DIRECT`] 与 [`CLOSE_BEHAVIOR_MINIMIZE_TO_TRAY`]。
    #[serde(default = "default_close_behavior")]
    pub close_behavior: String,
    /// 全局快捷键。
    #[serde(default)]
    pub global_shortcut: Option<String>,
    /// 自定义数据路径；为空时使用默认路径。
    #[serde(default)]
    pub data_path: Option<String>,
    /// 界面状态。
    #[serde(default)]
    pub ui: UiState,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            auto_launch: false,
            close_behavior: default_close_behavior(),
            global_shortcut: None,
            data_path: None,
            ui: UiState::default(),
        }
    }
}

impl AppConfig {
    /// 从指定路径加载配置；文件不存在时返回默认值。
    pub fn load(path: &Path) -> CoreResult<Self> {
        if !path.exists() {
            tracing::info!("配置文件 `{}` 不存在，使用默认配置", path.display());
            return Ok(Self::default());
        }
        let content = fs::read_to_string(path)
            .io_ctx("读取配置文件", path)
            .map_err(|err| CoreError::config(path, err.to_string()))?;
        serde_json::from_str(&content).map_err(|source| CoreError::Config {
            path: path.to_path_buf(),
            message: source.to_string(),
        })
    }

    /// 原子保存配置到指定路径。
    ///
    /// 先写入同目录临时文件，再重命名覆盖目标文件，避免写入中断导致配置损坏。
    pub fn save(&self, path: &Path) -> CoreResult<()> {
        let content = serde_json::to_string_pretty(self).map_err(|source| CoreError::Json {
            context: "序列化应用配置".to_string(),
            source,
        })?;
        atomic_write(path, content.as_bytes())
    }

    /// 更新开机启动并保存。
    pub fn update_auto_launch(&mut self, enabled: bool, path: &Path) -> CoreResult<()> {
        self.auto_launch = enabled;
        self.save(path)
    }

    /// 更新关闭行为并保存（修复 D-14：关闭行为持久化）。
    pub fn update_close_behavior(&mut self, behavior: &str, path: &Path) -> CoreResult<()> {
        if !is_valid_close_behavior(behavior) {
            return Err(CoreError::validation(
                "close_behavior",
                format!("未知关闭行为: {behavior}"),
            ));
        }
        self.close_behavior = behavior.to_string();
        self.save(path)
    }

    /// 更新全局快捷键并保存。
    pub fn update_global_shortcut(
        &mut self,
        shortcut: Option<String>,
        path: &Path,
    ) -> CoreResult<()> {
        self.global_shortcut = shortcut;
        self.save(path)
    }

    /// 更新数据路径并保存。
    pub fn update_data_path(&mut self, data_path: Option<String>, path: &Path) -> CoreResult<()> {
        self.data_path = data_path;
        self.save(path)
    }

    /// 判断当前关闭行为是否为最小化到托盘。
    pub fn minimizes_to_tray(&self) -> bool {
        self.close_behavior == CLOSE_BEHAVIOR_MINIMIZE_TO_TRAY
    }
}

/// 校验关闭行为字符串。
pub fn is_valid_close_behavior(value: &str) -> bool {
    matches!(
        value,
        CLOSE_BEHAVIOR_DIRECT | CLOSE_BEHAVIOR_MINIMIZE_TO_TRAY
    )
}

/// 原子写入文件。
pub fn atomic_write(path: &Path, content: &[u8]) -> CoreResult<()> {
    let parent = path
        .parent()
        .ok_or_else(|| CoreError::config(path, "目标文件缺少父目录".to_string()))?;
    if !parent.as_os_str().is_empty() {
        fs::create_dir_all(parent).io_ctx("创建配置目录", parent)?;
    }

    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| CoreError::config(path, "目标文件缺少有效文件名".to_string()))?;
    let temp_name = format!(".{file_name}.tmp-{}", std::process::id());
    let temp_path = parent.join(temp_name);

    fs::write(&temp_path, content).io_ctx("写入临时配置文件", &temp_path)?;
    if let Ok(file) = fs::File::open(&temp_path) {
        let _ = file.sync_all();
    }
    if let Err(source) = fs::rename(&temp_path, path) {
        let _ = fs::remove_file(&temp_path);
        return Err(CoreError::io("替换配置文件", path, source));
    }
    Ok(())
}

fn default_close_behavior() -> String {
    CLOSE_BEHAVIOR_DIRECT.to_string()
}

fn default_theme() -> String {
    DEFAULT_THEME.to_string()
}

fn default_language() -> String {
    DEFAULT_LANGUAGE.to_string()
}

fn default_density() -> String {
    DEFAULT_DENSITY.to_string()
}

fn default_view_mode() -> String {
    DEFAULT_VIEW_MODE.to_string()
}

fn default_accent() -> String {
    DEFAULT_ACCENT.to_string()
}
