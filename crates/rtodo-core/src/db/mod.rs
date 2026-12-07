//! 数据库管理与连接封装。
//!
//! 使用单连接 + `std::sync::Mutex`，所有服务函数同步执行。
//! UI 侧建议把调用放到后台线程，避免阻塞渲染线程。

pub mod connection;
pub mod migrations;
pub mod repositories;
pub mod schema;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use rusqlite::Connection;

use crate::config::{AppConfig, AppPaths, BaseDirs, ATTACHMENTS_DIR_NAME, DB_FILE_NAME};
use crate::error::{CoreResult, IoContext};

/// 数据库管理器。
///
/// 连接通过 [`Arc`] 共享，克隆 [`Database`] 只增加引用计数。
#[derive(Clone)]
pub struct Database {
    inner: Arc<Mutex<Connection>>,
    data_dir: PathBuf,
    attachments_dir: PathBuf,
}

impl Database {
    /// 在指定数据目录打开（或创建）数据库并执行建表与迁移。
    ///
    /// 调用方应先通过 [`AppPaths::resolve`] 校验自定义路径；
    /// 本函数本身不负责 D-01 的无效路径回退。
    pub fn open_at(data_dir: &Path) -> CoreResult<Self> {
        std::fs::create_dir_all(data_dir).io_ctx("创建数据目录", data_dir)?;
        let db_path = data_dir.join(DB_FILE_NAME);
        let conn = connection::open(&db_path)?;
        schema::init_database(&conn)?;
        migrations::run_migrations(&conn)?;

        let attachments_dir = data_dir.join(ATTACHMENTS_DIR_NAME);
        std::fs::create_dir_all(&attachments_dir).io_ctx("创建附件目录", &attachments_dir)?;

        tracing::info!("数据库已打开: {}", db_path.display());
        Ok(Self {
            inner: Arc::new(Mutex::new(conn)),
            data_dir: data_dir.to_path_buf(),
            attachments_dir,
        })
    }

    /// 按系统配置打开默认数据库。
    pub fn open_default() -> CoreResult<Self> {
        let base_dirs = BaseDirs::from_system()?;
        let config = AppConfig::load(&base_dirs.config_path())?;
        let paths = AppPaths::resolve(&config, &base_dirs);
        Self::open_with_paths(&paths)
    }

    /// 按已解析的 [`AppPaths`] 打开数据库。
    pub fn open_with_paths(paths: &AppPaths) -> CoreResult<Self> {
        Self::open_at(&paths.data_dir)
    }

    /// 数据目录。
    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    /// 附件目录。
    pub fn attachments_dir(&self) -> PathBuf {
        self.attachments_dir.clone()
    }

    /// 数据库文件路径。
    pub fn db_path(&self) -> PathBuf {
        self.data_dir.join(DB_FILE_NAME)
    }

    /// 获取连接锁。
    ///
    /// 若其他线程发生 panic 导致锁中毒，会恢复内部连接而不是再次 panic。
    pub fn connection(&self) -> MutexGuard<'_, Connection> {
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// 在连接上执行闭包。
    pub fn with_conn<T>(
        &self,
        operation: impl FnOnce(&Connection) -> CoreResult<T>,
    ) -> CoreResult<T> {
        let guard = self.connection();
        operation(&guard)
    }
}
