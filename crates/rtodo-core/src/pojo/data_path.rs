//! 数据路径相关请求对象。

use serde::Deserialize;

/// 数据迁移请求。
#[derive(Debug, Clone, Deserialize)]
pub struct MigrateDataRequest {
    /// 目标目录。
    pub new_path: String,
    /// 是否保留源数据；默认保留，避免误删正在使用的数据库。
    #[serde(default = "default_keep_original")]
    pub keep_original: bool,
}

/// 默认保留源数据。
fn default_keep_original() -> bool {
    true
}

impl Default for MigrateDataRequest {
    fn default() -> Self {
        Self {
            new_path: String::new(),
            keep_original: true,
        }
    }
}
