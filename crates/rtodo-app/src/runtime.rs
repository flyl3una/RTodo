//! 应用启动期资源：配置、路径、数据库与日志。
//!
//! 这些资源在 GPUI 窗口创建前初始化，并保持到进程结束。

use anyhow::{Context, Result};
use rtodo_core::config::{AppConfig, AppPaths, BaseDirs};
use rtodo_core::db::Database;
use rtodo_core::logging::{self, LogReloadHandle, LogWorkerGuards};

/// 启动期资源集合。
pub struct AppRuntime {
    /// 系统基础目录，用于保存配置。
    pub base_dirs: BaseDirs,
    /// 当前配置。
    pub config: AppConfig,
    /// 解析后的数据/日志路径。
    pub paths: AppPaths,
    /// 已打开的数据库。
    pub db: Database,
    /// 日志级别句柄，供设置页修改。
    pub log_reload: LogReloadHandle,
    /// 日志 Worker 守卫，必须与进程同生命周期。
    _log_guards: LogWorkerGuards,
}

impl AppRuntime {
    /// 加载配置、解析路径、打开数据库并初始化日志。
    pub fn init() -> Result<Self> {
        let base_dirs = BaseDirs::from_system().context("无法获取系统目录")?;
        let config = AppConfig::load(&base_dirs.config_path())
            .map_err(|error| anyhow::anyhow!(error.to_string()))
            .context("加载应用配置失败")?;
        let paths = AppPaths::resolve(&config, &base_dirs);

        let log_config = logging::load_config(&base_dirs.log_config_path());
        let (log_guards, log_reload) = logging::init_logging(&log_config, &paths.log_dir)
            .map_err(|error| anyhow::anyhow!(error.to_string()))
            .context("初始化日志失败")?;

        tracing::info!(
            data_dir = %paths.data_dir.display(),
            config = %paths.config_path.display(),
            "RTodo 启动"
        );

        let db = Database::open_at(&paths.data_dir)
            .map_err(|error| anyhow::anyhow!(error.to_string()))
            .context("打开数据库失败")?;

        Ok(Self {
            base_dirs,
            config,
            paths,
            db,
            log_reload,
            _log_guards: log_guards,
        })
    }
}
