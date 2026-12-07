//! 数据路径与迁移服务。
//!
//! 修复 D-01：解析后的自定义路径必须包含 `rtodo.db`，否则
//! [`crate::config::AppPaths::resolve`] 回退默认目录。
//!
//! 修复 D-02：迁移时先 `VACUUM INTO` 到临时目录，校验数据库完整性、
//! 行数与外键后再替换目标；默认保留源数据。
//!
//! 修复 D-03：备份目录名使用 `with_file_name`，兼容含点号的目录名。

use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::config::AppConfig;
use crate::db::Database;
use crate::error::{CoreError, CoreResult, IoContext};
use crate::pojo::MigrateDataRequest;

/// 迁移结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrationOutcome {
    /// 新的数据目录。
    pub target_dir: PathBuf,
    /// 目标目录原有数据被备份到的位置。
    pub backup_dir: Option<PathBuf>,
    /// 源数据是否仍保留。
    pub source_preserved: bool,
    /// 是否需要上层在关闭数据库后清理源数据。
    pub source_cleanup_required: bool,
}

/// 需要忽略的系统文件，判断目录是否为空时使用。
const SYSTEM_FILES: &[&str] = &[
    "desktop.ini",
    "Thumbs.db",
    ".DS_Store",
    ".Spotlight-V100",
    ".Trashes",
    "$RECYCLE.BIN",
    "System Volume Information",
];

/// 数据库校验涉及的统计表。
const CHECKED_TABLES: &[&str] = &[
    "task_groups",
    "tags",
    "todos",
    "todo_tags",
    "todo_steps",
    "attachments",
];

/// 目录可写性测试写入的占位内容。
const WRITE_PROBE_CONTENT: &[u8] = b"rtodo";

/// 迁移前记录源库行数。
struct TableCounts {
    values: Vec<(String, i64)>,
}

/// 检查目录是否为空或只包含系统文件。
pub fn check_directory_empty(path: &Path) -> CoreResult<bool> {
    if !path.exists() {
        return Ok(true);
    }
    let entries = std::fs::read_dir(path).io_ctx("读取目标目录", path)?;
    for entry in entries {
        let entry = entry.map_err(|error| CoreError::io("读取目标目录项", path, error))?;
        let name = entry.file_name().to_string_lossy().to_string();
        if !SYSTEM_FILES.contains(&name.as_str()) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// 设置数据路径，要求目标目录中已存在 `rtodo.db`。
pub fn set_data_path(
    config: &mut AppConfig,
    config_path: &Path,
    new_path: &Path,
) -> CoreResult<()> {
    let target = absolutize(new_path)?;
    if !target.join(crate::config::DB_FILE_NAME).is_file() {
        return Err(CoreError::validation(
            "data_path",
            format!(
                "目标目录 `{}` 中不存在 {}，请先执行数据迁移",
                target.display(),
                crate::config::DB_FILE_NAME
            ),
        ));
    }
    ensure_writable(&target)?;
    config.data_path = Some(target.to_string_lossy().to_string());
    config.save(config_path)
}

/// 重置为默认数据路径。
pub fn reset_data_path(config: &mut AppConfig, config_path: &Path) -> CoreResult<()> {
    config.data_path = None;
    config.save(config_path)
}

/// 迁移数据库与附件到新目录，并更新配置。
///
/// 迁移完成后当前 [`Database`] 仍指向旧目录；UI 应提示用户重启，
/// 重启后 [`crate::config::AppPaths::resolve`] 会使用新路径。
pub fn migrate_data(
    db: &Database,
    config: &mut AppConfig,
    config_path: &Path,
    request: &MigrateDataRequest,
) -> CoreResult<MigrationOutcome> {
    if request.new_path.trim().is_empty() {
        return Err(CoreError::validation("new_path", "目标路径不能为空"));
    }
    let target = absolutize(Path::new(&request.new_path))?;
    let source = db.data_dir().to_path_buf();
    if same_path(&source, &target) {
        return Err(CoreError::validation(
            "new_path",
            "目标路径与当前数据目录相同",
        ));
    }

    let parent = target
        .parent()
        .ok_or_else(|| CoreError::validation("new_path", "目标路径缺少父目录"))?;
    std::fs::create_dir_all(parent).io_ctx("创建目标父目录", parent)?;
    let timestamp = chrono::Utc::now().timestamp_millis();
    let temp_dir = parent.join(format!(".rtodo-migrate-{}-{timestamp}", std::process::id()));

    let outcome = run_migration(db, &target, &temp_dir, timestamp, request);
    if outcome.is_err() {
        let _ = std::fs::remove_dir_all(&temp_dir);
    }
    let outcome = outcome?;

    config.data_path = Some(target.to_string_lossy().to_string());
    config.save(config_path)?;

    if !request.keep_original {
        tracing::warn!(
            "用户选择删除源数据，但当前数据库仍在使用；源目录 `{}` 已保留，\
             需重启后由上层调用 remove_source_data 清理",
            source.display()
        );
    }
    Ok(outcome)
}

/// 删除迁移后的源数据目录（应在关闭数据库、应用重启后调用）。
pub fn remove_source_data(source_dir: &Path) -> CoreResult<()> {
    let db_files = [
        source_dir.join(crate::config::DB_FILE_NAME),
        source_dir.join(format!("{}-wal", crate::config::DB_FILE_NAME)),
        source_dir.join(format!("{}-shm", crate::config::DB_FILE_NAME)),
    ];
    for path in db_files {
        if path.exists() {
            std::fs::remove_file(&path).io_ctx("删除源数据库文件", &path)?;
        }
    }
    let attachments = source_dir.join(crate::config::ATTACHMENTS_DIR_NAME);
    if attachments.exists() {
        std::fs::remove_dir_all(&attachments).io_ctx("删除源附件目录", &attachments)?;
    }
    Ok(())
}

fn run_migration(
    db: &Database,
    target: &Path,
    temp_dir: &Path,
    timestamp: i64,
    request: &MigrateDataRequest,
) -> CoreResult<MigrationOutcome> {
    std::fs::create_dir_all(temp_dir).io_ctx("创建迁移临时目录", temp_dir)?;
    let temp_db = temp_dir.join(crate::config::DB_FILE_NAME);

    let source_counts = db.with_conn(collect_counts)?;
    db.with_conn(|conn| {
        let escaped = temp_db.to_string_lossy().replace('\'', "''");
        conn.execute(&format!("VACUUM INTO '{escaped}'"), [])
            .map_err(|source| CoreError::db("复制数据库到临时目录", source))?;
        Ok(())
    })?;

    let source_attachments = db.attachments_dir();
    if source_attachments.is_dir() {
        copy_dir_recursive(
            &source_attachments,
            &temp_dir.join(crate::config::ATTACHMENTS_DIR_NAME),
        )?;
    }

    validate_migrated_database(&temp_db, &source_counts)?;

    let backup_dir = prepare_target(target, timestamp)?;
    if let Err(error) = replace_directory(temp_dir, target) {
        if let Some(backup) = backup_dir.as_ref() {
            let _ = std::fs::rename(backup, target);
        }
        return Err(error);
    }

    Ok(MigrationOutcome {
        target_dir: target.to_path_buf(),
        backup_dir,
        source_preserved: true,
        source_cleanup_required: !request.keep_original,
    })
}

/// 备份或清理目标目录。
fn prepare_target(target: &Path, timestamp: i64) -> CoreResult<Option<PathBuf>> {
    if !target.exists() {
        return Ok(None);
    }
    if check_directory_empty(target)? {
        std::fs::remove_dir_all(target).io_ctx("删除空目标目录", target)?;
        return Ok(None);
    }

    let file_name = target
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| CoreError::validation("new_path", "目标路径缺少有效目录名"))?;
    let backup = target.with_file_name(format!("{file_name}.bak-{timestamp}"));
    if backup.exists() {
        return Err(CoreError::validation(
            "backup_path",
            format!("备份路径已存在: {}", backup.display()),
        ));
    }
    std::fs::rename(target, &backup).io_ctx("备份目标目录", &backup)?;
    Ok(Some(backup))
}

/// 用临时目录替换目标目录。
fn replace_directory(temp_dir: &Path, target: &Path) -> CoreResult<()> {
    match std::fs::rename(temp_dir, target) {
        Ok(()) => Ok(()),
        Err(error) => {
            tracing::warn!(
                "重命名迁移目录失败，尝试复制: {} -> {} ({error})",
                temp_dir.display(),
                target.display()
            );
            copy_dir_recursive(temp_dir, target)?;
            std::fs::remove_dir_all(temp_dir).io_ctx("删除迁移临时目录", temp_dir)?;
            Ok(())
        }
    }
}

/// 收集源库行数。
fn collect_counts(conn: &Connection) -> CoreResult<TableCounts> {
    let mut values = Vec::with_capacity(CHECKED_TABLES.len());
    for table in CHECKED_TABLES {
        let sql = format!("SELECT COUNT(*) FROM {table}");
        let count: i64 = conn
            .query_row(&sql, [], |row| row.get(0))
            .map_err(|error| CoreError::db("统计源库行数", error))?;
        values.push(((*table).to_string(), count));
    }
    Ok(TableCounts { values })
}

/// 校验新库完整性与行数。
fn validate_migrated_database(path: &Path, expected: &TableCounts) -> CoreResult<()> {
    let conn =
        Connection::open(path).map_err(|error| CoreError::db("打开迁移后的数据库", error))?;
    let integrity: String = conn
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .map_err(|error| CoreError::db("检查迁移后数据库完整性", error))?;
    if !integrity.eq_ignore_ascii_case("ok") {
        return Err(CoreError::validation(
            "migration",
            format!("迁移后数据库完整性检查失败: {integrity}"),
        ));
    }
    let violations: i64 = conn
        .query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |row| {
            row.get(0)
        })
        .map_err(|error| CoreError::db("检查迁移后外键", error))?;
    if violations > 0 {
        return Err(CoreError::validation(
            "migration",
            format!("迁移后数据库存在 {violations} 条外键冲突"),
        ));
    }
    for (table, expected_count) in &expected.values {
        let sql = format!("SELECT COUNT(*) FROM {table}");
        let actual: i64 = conn
            .query_row(&sql, [], |row| row.get(0))
            .map_err(|error| CoreError::db("校验迁移后行数", error))?;
        if actual != *expected_count {
            return Err(CoreError::validation(
                "migration",
                format!("表 {table} 行数不一致：源库 {expected_count}，新库 {actual}"),
            ));
        }
    }
    Ok(())
}

/// 递归复制目录。
fn copy_dir_recursive(source: &Path, target: &Path) -> CoreResult<()> {
    std::fs::create_dir_all(target).io_ctx("创建复制目标目录", target)?;
    let entries = std::fs::read_dir(source).io_ctx("读取复制源目录", source)?;
    for entry in entries {
        let entry = entry.map_err(|error| CoreError::io("读取复制源目录项", source, error))?;
        let source_path = entry.path();
        let target_path = target.join(entry.file_name());
        let file_type = entry
            .file_type()
            .map_err(|error| CoreError::io("读取复制源文件类型", &source_path, error))?;
        if file_type.is_dir() {
            copy_dir_recursive(&source_path, &target_path)?;
        } else {
            std::fs::copy(&source_path, &target_path).io_ctx("复制文件", &target_path)?;
        }
    }
    Ok(())
}

/// 测试目录是否可写。
fn ensure_writable(path: &Path) -> CoreResult<()> {
    std::fs::create_dir_all(path).io_ctx("创建目标目录", path)?;
    let probe = path.join(format!(".rtodo-write-test-{}", std::process::id()));
    std::fs::write(&probe, WRITE_PROBE_CONTENT).io_ctx("测试目标目录写入", &probe)?;
    std::fs::remove_file(&probe).io_ctx("清理写入测试文件", &probe)?;
    Ok(())
}

/// 将路径转为绝对路径。
fn absolutize(path: &Path) -> CoreResult<PathBuf> {
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }
    let current = std::env::current_dir().io_ctx("读取当前工作目录", Path::new("."))?;
    Ok(current.join(path))
}

/// 判断两个路径是否指向同一位置。
fn same_path(left: &Path, right: &Path) -> bool {
    match (left.canonicalize(), right.canonicalize()) {
        (Ok(left), Ok(right)) => left == right,
        _ => left == right,
    }
}
