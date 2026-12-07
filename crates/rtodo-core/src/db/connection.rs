//! 数据库连接与 PRAGMA 配置。

use std::path::Path;
use std::time::Duration;

use rusqlite::Connection;

use crate::error::{CoreResult, SqlContext};

/// SQLite 页缓存大小（KiB 的负数表示以 KiB 为单位）。
const CACHE_SIZE_KIB: i64 = -64_000;
/// 数据库忙等待时间。
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// 打开数据库连接并应用 PRAGMA。
///
/// 修复 D-16：`foreign_keys` 在连接建立后、任何事务开始前设置，
/// 避免在事务内执行无效。
pub fn open(path: &Path) -> CoreResult<Connection> {
    let conn = Connection::open(path).ctx("打开数据库")?;
    configure(&conn)?;
    Ok(conn)
}

/// 应用性能与一致性相关 PRAGMA。
pub fn configure(conn: &Connection) -> CoreResult<()> {
    conn.pragma_update(None, "journal_mode", "WAL")
        .ctx("设置 journal_mode")?;
    conn.pragma_update(None, "synchronous", "NORMAL")
        .ctx("设置 synchronous")?;
    conn.pragma_update(None, "cache_size", CACHE_SIZE_KIB)
        .ctx("设置 cache_size")?;
    conn.pragma_update(None, "foreign_keys", true)
        .ctx("启用 foreign_keys")?;
    conn.pragma_update(None, "temp_store", "MEMORY")
        .ctx("设置 temp_store")?;
    conn.busy_timeout(BUSY_TIMEOUT).ctx("设置 busy_timeout")?;
    Ok(())
}
