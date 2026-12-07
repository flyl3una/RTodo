//! 日志服务包装。

use crate::config::BaseDirs;
use crate::error::CoreResult;
use crate::logging::{self, LogConfig, LogLevel, LogReloadHandle, LogWorkerGuards, RollingKind};

/// 从默认用户配置目录加载日志配置。
pub fn load_config(base_dirs: &BaseDirs) -> LogConfig {
    logging::load_config(&base_dirs.log_config_path())
}

/// 保存日志配置到默认用户配置目录。
pub fn save_config(config: &LogConfig, base_dirs: &BaseDirs) -> CoreResult<()> {
    logging::save_config(config, &base_dirs.log_config_path())
}

/// 初始化日志。
pub fn init(
    config: &LogConfig,
    base_dirs: &BaseDirs,
) -> CoreResult<(LogWorkerGuards, LogReloadHandle)> {
    logging::init_logging(config, &base_dirs.default_log_dir())
}

/// 立即修改日志级别。
pub fn set_level(handle: &LogReloadHandle, level: LogLevel) -> CoreResult<()> {
    handle.set_level(level)
}

/// 获取当前日志级别。
pub fn get_level(handle: &LogReloadHandle) -> LogLevel {
    handle.get_level()
}

/// 修改日志级别并持久化配置。
pub fn update_level(
    handle: &LogReloadHandle,
    config: &mut LogConfig,
    level: LogLevel,
    base_dirs: &BaseDirs,
) -> CoreResult<()> {
    handle.set_level(level)?;
    config.level = level;
    save_config(config, base_dirs)
}

/// 修改日志目录并持久化；需要重启后生效。
pub fn set_log_dir(
    config: &mut LogConfig,
    directory: Option<String>,
    base_dirs: &BaseDirs,
) -> CoreResult<()> {
    config.log_dir = directory.filter(|value| !value.trim().is_empty());
    save_config(config, base_dirs)
}

/// 修改滚动策略并持久化；需要重启后生效。
pub fn set_rolling(
    config: &mut LogConfig,
    rolling: RollingKind,
    base_dirs: &BaseDirs,
) -> CoreResult<()> {
    config.rolling = rolling;
    save_config(config, base_dirs)
}

/// 修改压缩开关并持久化；需要重启后生效。
pub fn set_compress(
    config: &mut LogConfig,
    compress: bool,
    base_dirs: &BaseDirs,
) -> CoreResult<()> {
    config.compress = compress;
    save_config(config, base_dirs)
}

/// 修改保留天数并持久化。
pub fn set_retention_days(
    config: &mut LogConfig,
    days: usize,
    base_dirs: &BaseDirs,
) -> CoreResult<()> {
    config.retention_days = days;
    save_config(config, base_dirs)
}

/// 列出日志文件。
pub fn list_files(config: &LogConfig, base_dirs: &BaseDirs) -> CoreResult<Vec<String>> {
    let directory = logging::resolve_log_dir(config, &base_dirs.default_log_dir());
    logging::get_log_files(&directory)
}

/// 压缩旧日志。
pub fn compress(config: &LogConfig, base_dirs: &BaseDirs) -> CoreResult<()> {
    let directory = logging::resolve_log_dir(config, &base_dirs.default_log_dir());
    logging::compress_old_logs(&directory, config.retention_days)
}
