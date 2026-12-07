//! 集成测试公共设施。
#![allow(dead_code)]

use std::path::Path;

use rtodo_core::db::Database;
use tempfile::TempDir;

/// 测试数据库与临时目录。
///
/// 字段顺序保证 `db` 先于 `temp` 释放，避免 Windows 上目录被占用。
pub struct TestEnv {
    /// 已打开的数据库。
    pub db: Database,
    /// 临时目录。
    pub temp: TempDir,
}

impl TestEnv {
    /// 创建空数据库环境。
    pub fn new() -> Self {
        let temp = TempDir::new().expect("创建临时目录失败");
        let db = Database::open_at(temp.path()).expect("打开测试数据库失败");
        Self { db, temp }
    }

    /// 数据目录路径。
    pub fn dir(&self) -> &Path {
        self.temp.path()
    }
}
