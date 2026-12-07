//! 日志初始化、动态级别与日志文件维护。
//!
//! 修复 D-13：
//!
//! - 使用 `tracing_subscriber::reload` 句柄，级别修改立即生效；
//! - 日志配置路径由调用方注入，默认位于用户配置目录；
//! - 仍会把可执行文件同目录的旧 `log-config.toml` 作为只读回退。

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::{non_blocking, rolling};
use tracing_subscriber::registry::Registry;
use tracing_subscriber::{fmt, prelude::*, registry, reload, EnvFilter};

use crate::config::{LOGS_DIR_NAME, LOG_CONFIG_FILE_NAME};
use crate::error::{CoreError, CoreResult, IoContext};

/// 日志文件名。
/// 日志文件名。
pub const LOG_FILE_NAME: &str = "rtodo.log";
/// 日志级别编码：跟踪。
pub const LOG_LEVEL_TRACE: &str = "trace";
/// 日志级别编码：调试。
pub const LOG_LEVEL_DEBUG: &str = "debug";
/// 日志级别编码：信息。
pub const LOG_LEVEL_INFO: &str = "info";
/// 日志级别编码：警告。
pub const LOG_LEVEL_WARN: &str = "warn";
/// 日志级别编码：错误。
pub const LOG_LEVEL_ERROR: &str = "error";
/// 默认单文件大小上限（MB）。
pub const DEFAULT_MAX_FILE_SIZE_MB: usize = 100;
/// 默认日志保留天数。
pub const DEFAULT_RETENTION_DAYS: usize = 30;

/// 日志后台线程守卫，必须与程序同生命周期。
pub struct LogWorkerGuards {
    _file_guard: WorkerGuard,
    _console_guard: Option<WorkerGuard>,
}

/// 可在运行时修改日志级别的句柄。
#[derive(Clone)]
pub struct LogReloadHandle {
    handle: Arc<reload::Handle<EnvFilter, Registry>>,
    level: Arc<Mutex<LogLevel>>,
}

impl LogReloadHandle {
    /// 创建句柄。
    fn new(handle: reload::Handle<EnvFilter, Registry>, level: LogLevel) -> Self {
        Self {
            handle: Arc::new(handle),
            level: Arc::new(Mutex::new(level)),
        }
    }

    /// 立即修改日志级别。
    pub fn set_level(&self, level: LogLevel) -> CoreResult<()> {
        let filter = EnvFilter::new(format!("rtodo={}", level.as_str()));
        self.handle
            .reload(filter)
            .map_err(|error| CoreError::Logging {
                context: "重载日志级别".to_string(),
                message: error.to_string(),
            })?;
        if let Ok(mut current) = self.level.lock() {
            *current = level;
        }
        Ok(())
    }

    /// 获取当前日志级别。
    pub fn get_level(&self) -> LogLevel {
        self.level
            .lock()
            .map(|level| *level)
            .unwrap_or(LogLevel::Info)
    }
}

/// 日志级别。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    /// 跟踪。
    Trace,
    /// 调试。
    Debug,
    /// 信息。
    #[default]
    Info,
    /// 警告。
    Warn,
    /// 错误。
    Error,
}

impl LogLevel {
    /// 转换为 tracing 级别字符串。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Trace => LOG_LEVEL_TRACE,
            Self::Debug => LOG_LEVEL_DEBUG,
            Self::Info => LOG_LEVEL_INFO,
            Self::Warn => LOG_LEVEL_WARN,
            Self::Error => LOG_LEVEL_ERROR,
        }
    }

    /// 转换为 tracing 级别。
    pub fn to_tracing(self) -> tracing::Level {
        match self {
            Self::Trace => tracing::Level::TRACE,
            Self::Debug => tracing::Level::DEBUG,
            Self::Info => tracing::Level::INFO,
            Self::Warn => tracing::Level::WARN,
            Self::Error => tracing::Level::ERROR,
        }
    }
}

impl std::str::FromStr for LogLevel {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.to_ascii_lowercase().as_str() {
            LOG_LEVEL_TRACE => Ok(Self::Trace),
            LOG_LEVEL_DEBUG => Ok(Self::Debug),
            LOG_LEVEL_INFO => Ok(Self::Info),
            LOG_LEVEL_WARN => Ok(Self::Warn),
            LOG_LEVEL_ERROR => Ok(Self::Error),
            other => Err(format!("未知日志级别: {other}")),
        }
    }
}

/// 日志滚动策略。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum RollingKind {
    /// 按天滚动。
    #[default]
    Daily,
    /// 按小时滚动。
    Hourly,
    /// 按分钟滚动。
    Minutely,
    /// 单文件，不滚动。
    Never,
}

/// 日志输出格式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LogFormat {
    /// 完整格式。
    #[default]
    Full,
    /// 紧凑格式。
    Compact,
    /// JSON 格式。
    Json,
}

/// 日志配置。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogConfig {
    /// 日志级别。
    #[serde(default)]
    pub level: LogLevel,
    /// 是否输出到控制台。
    #[serde(default = "default_console")]
    pub console: bool,
    /// 是否输出到文件。
    #[serde(default = "default_file")]
    pub file: bool,
    /// 日志目录；为空时使用传入的默认目录。
    #[serde(default)]
    pub log_dir: Option<String>,
    /// 输出格式。
    #[serde(default)]
    pub format: LogFormat,
    /// 滚动策略。
    #[serde(default)]
    pub rolling: RollingKind,
    /// 单文件大小上限（MB），保留字段兼容旧配置，当前未强制。
    #[serde(default)]
    pub max_file_size_mb: usize,
    /// 是否压缩旧日志。
    #[serde(default = "default_compress")]
    pub compress: bool,
    /// 日志保留天数。
    #[serde(default = "default_retention_days")]
    pub retention_days: usize,
}

impl Default for LogConfig {
    fn default() -> Self {
        Self {
            level: LogLevel::Info,
            console: true,
            file: true,
            log_dir: None,
            format: LogFormat::Full,
            rolling: RollingKind::Daily,
            max_file_size_mb: DEFAULT_MAX_FILE_SIZE_MB,
            compress: true,
            retention_days: DEFAULT_RETENTION_DAYS,
        }
    }
}

/// 解析实际日志目录。
pub fn resolve_log_dir(config: &LogConfig, default_dir: &Path) -> PathBuf {
    config
        .log_dir
        .as_deref()
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| default_dir.to_path_buf())
}

/// 初始化日志系统。
///
/// 返回的 [`LogWorkerGuards`] 必须保持存活到程序结束。
pub fn init_logging(
    config: &LogConfig,
    default_log_dir: &Path,
) -> CoreResult<(LogWorkerGuards, LogReloadHandle)> {
    let log_dir = resolve_log_dir(config, default_log_dir);
    std::fs::create_dir_all(&log_dir).io_ctx("创建日志目录", &log_dir)?;

    let file_appender = match config.rolling {
        RollingKind::Daily => rolling::daily(log_dir.clone(), LOG_FILE_NAME),
        RollingKind::Hourly => rolling::hourly(log_dir.clone(), LOG_FILE_NAME),
        RollingKind::Minutely => rolling::minutely(log_dir.clone(), LOG_FILE_NAME),
        RollingKind::Never => rolling::never(log_dir.clone(), LOG_FILE_NAME),
    };
    let (file_writer, file_guard) = non_blocking(file_appender);
    let (console_writer, console_guard) = if config.console {
        let (writer, guard) = non_blocking(std::io::stdout());
        (Some(writer), Some(guard))
    } else {
        (None, None)
    };

    let initial_filter = match EnvFilter::try_from_default_env() {
        Ok(filter) => filter,
        Err(_) => EnvFilter::new(format!("rtodo={}", config.level.as_str())),
    };
    let (filter_layer, reload_handle) = reload::Layer::new(initial_filter);

    match config.format {
        LogFormat::Full => {
            let file_layer = fmt::layer()
                .with_writer(file_writer)
                .with_ansi(false)
                .with_target(true)
                .with_file(true)
                .with_line_number(true);
            let console_layer = console_writer.map(|writer| {
                fmt::layer()
                    .with_writer(writer)
                    .with_ansi(true)
                    .with_target(true)
                    .with_file(true)
                    .with_line_number(true)
            });
            registry()
                .with(filter_layer)
                .with(console_layer)
                .with(file_layer)
                .try_init()
                .map_err(|error| CoreError::Logging {
                    context: "初始化日志订阅器".to_string(),
                    message: error.to_string(),
                })?;
        }
        LogFormat::Compact => {
            let file_layer = fmt::layer()
                .with_writer(file_writer)
                .with_ansi(false)
                .with_target(false)
                .with_file(false)
                .with_line_number(false);
            let console_layer = console_writer.map(|writer| {
                fmt::layer()
                    .with_writer(writer)
                    .with_ansi(true)
                    .with_target(false)
                    .with_file(false)
                    .with_line_number(false)
            });
            registry()
                .with(filter_layer)
                .with(console_layer)
                .with(file_layer)
                .try_init()
                .map_err(|error| CoreError::Logging {
                    context: "初始化日志订阅器".to_string(),
                    message: error.to_string(),
                })?;
        }
        LogFormat::Json => {
            let file_layer = fmt::layer()
                .json()
                .with_writer(file_writer)
                .with_file(true)
                .with_line_number(true);
            let console_layer = console_writer.map(|writer| {
                fmt::layer()
                    .json()
                    .with_writer(writer)
                    .with_file(true)
                    .with_line_number(true)
            });
            registry()
                .with(filter_layer)
                .with(console_layer)
                .with(file_layer)
                .try_init()
                .map_err(|error| CoreError::Logging {
                    context: "初始化日志订阅器".to_string(),
                    message: error.to_string(),
                })?;
        }
    }

    tracing::info!(
        "日志初始化完成: dir={}, level={}, format={:?}, rolling={:?}",
        log_dir.display(),
        config.level.as_str(),
        config.format,
        config.rolling
    );
    Ok((
        LogWorkerGuards {
            _file_guard: file_guard,
            _console_guard: console_guard,
        },
        LogReloadHandle::new(reload_handle, config.level),
    ))
}

/// 旧版日志配置路径：可执行文件同目录的 `log-config.toml`。
pub fn legacy_log_config_path() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|dir| dir.join(LOG_CONFIG_FILE_NAME)))
}

/// 从指定路径加载日志配置。
///
/// 顺序：目标文件 → 旧 exe 目录文件 → 默认值。成功读取旧文件时会尝试
/// 复制到新位置，便于后续统一维护。
pub fn load_config(path: &Path) -> LogConfig {
    if let Some(config) = read_config_file(path) {
        return config;
    }
    if let Some(legacy_path) = legacy_log_config_path() {
        if legacy_path != path {
            if let Some(config) = read_config_file(&legacy_path) {
                tracing::info!(
                    "使用旧日志配置 `{}`，并迁移到 `{}`",
                    legacy_path.display(),
                    path.display()
                );
                if let Err(error) = save_config(&config, path) {
                    tracing::warn!("迁移旧日志配置失败: {error}");
                }
                return config;
            }
        }
    }
    let config = LogConfig::default();
    if let Err(error) = save_config(&config, path) {
        tracing::warn!("写入默认日志配置失败: {error}");
    }
    config
}

/// 保存日志配置。
pub fn save_config(config: &LogConfig, path: &Path) -> CoreResult<()> {
    let content = toml::to_string_pretty(config).map_err(|error| CoreError::Toml {
        context: format!("序列化日志配置 `{}`", path.display()),
        message: error.to_string(),
    })?;
    crate::config::atomic_write(path, content.as_bytes())
}

/// 重新加载日志级别。
pub fn reload_log_level(handle: &LogReloadHandle, level: LogLevel) -> CoreResult<()> {
    handle.set_level(level)
}

/// 列出日志目录下的日志文件，按名称倒序。
pub fn get_log_files(log_dir: &Path) -> CoreResult<Vec<String>> {
    let mut files = Vec::new();
    let entries = match std::fs::read_dir(log_dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(files),
        Err(error) => return Err(CoreError::io("读取日志目录", log_dir, error)),
    };
    for entry in entries {
        let entry = entry.map_err(|error| CoreError::io("读取日志目录项", log_dir, error))?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name.ends_with(".log") || name.ends_with(".gz") {
            files.push(name);
        }
    }
    files.sort();
    files.reverse();
    Ok(files)
}

/// 压缩超过保留天数的日志文件。
pub fn compress_old_logs(log_dir: &Path, retention_days: usize) -> CoreResult<()> {
    let entries = match std::fs::read_dir(log_dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(CoreError::io("读取日志目录", log_dir, error)),
    };
    let now = chrono::Utc::now();
    let retention = chrono::Duration::days(retention_days as i64);
    for entry in entries {
        let entry = entry.map_err(|error| CoreError::io("读取日志目录项", log_dir, error))?;
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) != Some("log") {
            continue;
        }
        let metadata = entry
            .metadata()
            .map_err(|error| CoreError::io("读取日志元数据", &path, error))?;
        let modified = metadata
            .modified()
            .map_err(|error| CoreError::io("读取日志修改时间", &path, error))?;
        let modified = chrono::DateTime::<chrono::Utc>::from(modified);
        if now.signed_duration_since(modified) > retention {
            compress_log_file(&path)?;
        }
    }
    Ok(())
}

/// 压缩单个日志文件为 `.log.gz`。
fn compress_log_file(path: &Path) -> CoreResult<()> {
    let gz_path = path.with_extension("log.gz");
    let content = std::fs::read(path).io_ctx("读取待压缩日志", path)?;
    let file = std::fs::File::create(&gz_path).io_ctx("创建压缩日志", &gz_path)?;
    let mut encoder = flate2::write::GzEncoder::new(file, flate2::Compression::default());
    std::io::Write::write_all(&mut encoder, &content).io_ctx("写入压缩日志", &gz_path)?;
    encoder.finish().io_ctx("完成压缩日志", &gz_path)?;
    std::fs::remove_file(path).io_ctx("删除原始日志", path)?;
    Ok(())
}

/// 读取并解析日志配置文件。
fn read_config_file(path: &Path) -> Option<LogConfig> {
    let content = std::fs::read_to_string(path).ok()?;
    match toml::from_str::<LogConfig>(&content) {
        Ok(config) => Some(config),
        Err(error) => {
            tracing::warn!("解析日志配置 `{}` 失败: {error}", path.display());
            None
        }
    }
}

/// 默认日志目录名称，供外部组合默认路径。
pub fn default_log_dir_name() -> &'static str {
    LOGS_DIR_NAME
}

fn default_console() -> bool {
    true
}

fn default_file() -> bool {
    true
}

fn default_compress() -> bool {
    true
}

fn default_retention_days() -> usize {
    30
}
