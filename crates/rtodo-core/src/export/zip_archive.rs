//! ZIP 导入导出。
//!
//! 修复 D-11：导出包必须包含必需表，且 CSV 表头必须匹配旧格式；
//! 附件解压会拒绝目录穿越路径。

use std::io::{Cursor, Read, Seek, Write};
use std::path::{Component, Path, PathBuf};

use crate::error::{CoreError, CoreResult};
use crate::export::csv_io::{
    export_attachments_to_csv, export_groups_to_csv, export_steps_to_csv, export_tags_to_csv,
    export_todo_tags_to_csv, export_todos_to_csv,
};
use crate::models::{Attachment, Tag, TaskGroup, Todo, TodoStep};

/// ZIP 内的表目录。
pub const TABLES_DIR: &str = "tables";
/// ZIP 内的附件目录。
pub const ATTACHMENTS_ZIP_DIR: &str = "data/attachments";

/// 任务组 CSV 文件名。
pub const GROUPS_CSV: &str = "task_groups.csv";
/// 标签 CSV 文件名。
pub const TAGS_CSV: &str = "tags.csv";
/// 任务 CSV 文件名。
pub const TODOS_CSV: &str = "todos.csv";
/// 任务标签关联 CSV 文件名。
pub const TODO_TAGS_CSV: &str = "todo_tags.csv";
/// 步骤 CSV 文件名。
pub const STEPS_CSV: &str = "steps.csv";
/// 附件 CSV 文件名。
pub const ATTACHMENTS_CSV: &str = "attachments.csv";

/// 从 ZIP 中提取的 CSV 文本集合。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ZipCsvData {
    /// 任务组 CSV。
    pub groups_csv: String,
    /// 标签 CSV。
    pub tags_csv: String,
    /// 任务 CSV。
    pub todos_csv: String,
    /// 任务标签关联 CSV。
    pub todo_tags_csv: String,
    /// 步骤 CSV；旧包可能缺失。
    pub steps_csv: String,
    /// 附件 CSV；旧包可能缺失。
    pub attachments_csv: String,
}

/// 创建包含表与附件的 ZIP 包。
pub fn create_zip_archive_with_attachments(
    groups_csv: &[u8],
    tags_csv: &[u8],
    todos_csv: &[u8],
    todo_tags_csv: &[u8],
    steps_csv: &[u8],
    attachments_csv: &[u8],
    attachments_path: Option<&Path>,
) -> CoreResult<Vec<u8>> {
    let buffer = Cursor::new(Vec::new());
    let mut writer = zip::ZipWriter::new(buffer);
    let options: zip::write::FileOptions<()> =
        zip::write::FileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    write_zip_entry(&mut writer, GROUPS_CSV, groups_csv, options)?;
    write_zip_entry(&mut writer, TAGS_CSV, tags_csv, options)?;
    write_zip_entry(&mut writer, TODOS_CSV, todos_csv, options)?;
    write_zip_entry(&mut writer, TODO_TAGS_CSV, todo_tags_csv, options)?;
    write_zip_entry(&mut writer, STEPS_CSV, steps_csv, options)?;
    write_zip_entry(&mut writer, ATTACHMENTS_CSV, attachments_csv, options)?;

    if let Some(directory) = attachments_path.filter(|path| path.exists()) {
        add_dir_to_zip(&mut writer, directory, ATTACHMENTS_ZIP_DIR, options)?;
    }

    let result = writer.finish().map_err(|error| CoreError::Zip {
        context: "完成 ZIP 写入".to_string(),
        message: error.to_string(),
    })?;
    Ok(result.into_inner())
}

/// 从 ZIP 中提取 CSV 并校验必需表。
pub fn extract_csv_from_zip(zip_data: &[u8]) -> CoreResult<ZipCsvData> {
    let reader = Cursor::new(zip_data);
    let mut archive = zip::ZipArchive::new(reader).map_err(|error| CoreError::Zip {
        context: "打开导入 ZIP".to_string(),
        message: error.to_string(),
    })?;

    let groups_csv = read_optional_entry(&mut archive, GROUPS_CSV)?;
    let tags_csv = read_optional_entry(&mut archive, TAGS_CSV)?;
    let todos_csv = read_optional_entry(&mut archive, TODOS_CSV)?;
    let todo_tags_csv = read_optional_entry(&mut archive, TODO_TAGS_CSV)?;
    let steps_csv = read_optional_entry(&mut archive, STEPS_CSV)?;
    let attachments_csv = read_optional_entry(&mut archive, ATTACHMENTS_CSV)?;

    let data = ZipCsvData {
        groups_csv: groups_csv.unwrap_or_default(),
        tags_csv: tags_csv.unwrap_or_default(),
        todos_csv: todos_csv.unwrap_or_default(),
        todo_tags_csv: todo_tags_csv.unwrap_or_default(),
        steps_csv: steps_csv.unwrap_or_default(),
        attachments_csv: attachments_csv.unwrap_or_default(),
    };
    data.validate()?;
    Ok(data)
}

impl ZipCsvData {
    /// 校验必需表存在且表头正确。
    ///
    /// 必需表为任务组、标签、任务、任务标签关联；步骤与附件表可选，
    /// 以兼容旧版四表导出包。
    pub fn validate(&self) -> CoreResult<()> {
        validate_required(
            GROUPS_CSV,
            &self.groups_csv,
            &[
                "id",
                "name",
                "parent_id",
                "icon",
                "color",
                "sort_order",
                "created_at",
                "updated_at",
            ],
        )?;
        validate_required(
            TAGS_CSV,
            &self.tags_csv,
            &["id", "name", "color", "created_at"],
        )?;
        validate_required(
            TODOS_CSV,
            &self.todos_csv,
            &[
                "id",
                "title",
                "description",
                "status",
                "priority",
                "group_id",
                "assignee",
                "start_date",
                "due_date",
                "completed_at",
                "created_at",
                "updated_at",
            ],
        )?;
        validate_required(TODO_TAGS_CSV, &self.todo_tags_csv, &["todo_id", "tag_id"])?;
        if !self.steps_csv.is_empty() {
            validate_header(
                STEPS_CSV,
                &self.steps_csv,
                &[
                    "id",
                    "todo_id",
                    "title",
                    "is_completed",
                    "sort_order",
                    "created_at",
                ],
            )?;
        }
        if !self.attachments_csv.is_empty() {
            validate_header(
                ATTACHMENTS_CSV,
                &self.attachments_csv,
                &[
                    "id",
                    "todo_id",
                    "name",
                    "file_path",
                    "file_size",
                    "mime_type",
                    "created_at",
                ],
            )?;
        }
        Ok(())
    }
}

/// 从 ZIP 中解压附件到目标目录。
pub fn extract_attachments_from_zip(
    zip_data: &[u8],
    target_attachments_dir: &Path,
) -> CoreResult<()> {
    let reader = Cursor::new(zip_data);
    let mut archive = zip::ZipArchive::new(reader).map_err(|error| CoreError::Zip {
        context: "打开附件 ZIP".to_string(),
        message: error.to_string(),
    })?;
    extract_dir_from_zip(&mut archive, ATTACHMENTS_ZIP_DIR, target_attachments_dir)
}

/// 一次性导出全部实体到 ZIP 字节流。
pub fn build_export_zip(
    groups: &[TaskGroup],
    tags: &[Tag],
    todos: &[Todo],
    steps: &[TodoStep],
    attachments: &[Attachment],
    attachments_dir: Option<&Path>,
) -> CoreResult<Vec<u8>> {
    let groups_csv = export_groups_to_csv(groups)?;
    let tags_csv = export_tags_to_csv(tags)?;
    let todos_csv = export_todos_to_csv(todos)?;
    let todo_tags_csv = export_todo_tags_to_csv(todos)?;
    let steps_csv = export_steps_to_csv(steps)?;
    let attachments_csv = export_attachments_to_csv(attachments)?;
    create_zip_archive_with_attachments(
        &groups_csv,
        &tags_csv,
        &todos_csv,
        &todo_tags_csv,
        &steps_csv,
        &attachments_csv,
        attachments_dir,
    )
}

fn write_zip_entry<W: Write + Seek>(
    writer: &mut zip::ZipWriter<W>,
    name: &str,
    data: &[u8],
    options: zip::write::FileOptions<()>,
) -> CoreResult<()> {
    let path = format!("{TABLES_DIR}/{name}");
    writer
        .start_file(&path, options)
        .map_err(|error| CoreError::Zip {
            context: format!("创建 ZIP 条目 {path}"),
            message: error.to_string(),
        })?;
    writer.write_all(data).map_err(|error| CoreError::Zip {
        context: format!("写入 ZIP 条目 {path}"),
        message: error.to_string(),
    })
}

fn read_optional_entry(
    archive: &mut zip::ZipArchive<Cursor<&[u8]>>,
    file_name: &str,
) -> CoreResult<Option<String>> {
    let candidates = [format!("{TABLES_DIR}/{file_name}"), file_name.to_string()];
    for candidate in candidates {
        match archive.by_name(&candidate) {
            Ok(mut entry) => {
                let mut text = String::new();
                entry
                    .read_to_string(&mut text)
                    .map_err(|error| CoreError::Zip {
                        context: format!("读取 ZIP 条目 {candidate}"),
                        message: error.to_string(),
                    })?;
                return Ok(Some(text));
            }
            Err(zip::result::ZipError::FileNotFound) => continue,
            Err(error) => {
                return Err(CoreError::Zip {
                    context: format!("查找 ZIP 条目 {candidate}"),
                    message: error.to_string(),
                });
            }
        }
    }
    Ok(None)
}

fn validate_required(table: &str, text: &str, expected: &[&str]) -> CoreResult<()> {
    if text.is_empty() {
        return Err(CoreError::Zip {
            context: "校验导入包".to_string(),
            message: format!("缺少必需表 {table}"),
        });
    }
    validate_header(table, text, expected)
}

fn validate_header(table: &str, text: &str, expected: &[&str]) -> CoreResult<()> {
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(true)
        .from_reader(text.as_bytes());
    let headers = reader.headers().map_err(|source| CoreError::Csv {
        context: format!("读取 {table} 表头"),
        source,
    })?;
    let actual = headers
        .iter()
        .map(|value| value.trim_start_matches('\u{feff}'))
        .collect::<Vec<_>>();
    if actual.len() < expected.len() {
        return Err(CoreError::Zip {
            context: "校验导入包".to_string(),
            message: format!(
                "{table} 列数不足：期望 {} 列，实际 {} 列",
                expected.len(),
                actual.len()
            ),
        });
    }
    for (index, name) in expected.iter().enumerate() {
        if actual[index] != *name {
            return Err(CoreError::Zip {
                context: "校验导入包".to_string(),
                message: format!(
                    "{table} 第 {} 列应为 `{name}`，实际为 `{}`",
                    index + 1,
                    actual[index]
                ),
            });
        }
    }
    Ok(())
}

fn add_dir_to_zip<W: Write + Seek>(
    writer: &mut zip::ZipWriter<W>,
    dir_path: &Path,
    zip_prefix: &str,
    options: zip::write::FileOptions<()>,
) -> CoreResult<()> {
    let entries = std::fs::read_dir(dir_path)
        .map_err(|error| CoreError::io("读取附件目录", dir_path, error))?;
    for entry in entries {
        let entry = entry.map_err(|error| CoreError::io("读取附件目录项", dir_path, error))?;
        let path = entry.path();
        let file_type = entry
            .file_type()
            .map_err(|error| CoreError::io("读取附件目录项类型", &path, error))?;
        let relative = path
            .strip_prefix(dir_path)
            .map_err(|error| CoreError::validation("附件路径", error.to_string()))?;
        let zip_name = format!(
            "{zip_prefix}/{}",
            relative.to_string_lossy().replace('\\', "/")
        );
        if file_type.is_dir() {
            let dir_name = format!("{zip_name}/");
            writer
                .start_file(&dir_name, options)
                .map_err(|error| CoreError::Zip {
                    context: format!("创建 ZIP 目录 {dir_name}"),
                    message: error.to_string(),
                })?;
            add_dir_to_zip(writer, &path, zip_prefix, options)?;
        } else {
            writer
                .start_file(&zip_name, options)
                .map_err(|error| CoreError::Zip {
                    context: format!("创建 ZIP 文件 {zip_name}"),
                    message: error.to_string(),
                })?;
            let content = std::fs::read(&path)
                .map_err(|error| CoreError::io("读取附件文件", &path, error))?;
            writer.write_all(&content).map_err(|error| CoreError::Zip {
                context: format!("写入 ZIP 文件 {zip_name}"),
                message: error.to_string(),
            })?;
        }
    }
    Ok(())
}

fn extract_dir_from_zip(
    archive: &mut zip::ZipArchive<Cursor<&[u8]>>,
    prefix: &str,
    target_dir: &Path,
) -> CoreResult<()> {
    std::fs::create_dir_all(target_dir)
        .map_err(|error| CoreError::io("创建附件目标目录", target_dir, error))?;
    let prefix_with_slash = format!("{prefix}/");
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|error| CoreError::Zip {
            context: format!("读取 ZIP 第 {index} 项"),
            message: error.to_string(),
        })?;
        let name = entry.name().to_string();
        if !name.starts_with(&prefix_with_slash) {
            continue;
        }
        let relative = &name[prefix_with_slash.len()..];
        if relative.is_empty() {
            continue;
        }
        let target_path = safe_join(target_dir, relative)?;
        if name.ends_with('/') {
            std::fs::create_dir_all(&target_path)
                .map_err(|error| CoreError::io("创建附件子目录", &target_path, error))?;
            continue;
        }
        if let Some(parent) = target_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| CoreError::io("创建附件父目录", parent, error))?;
        }
        let mut file = std::fs::File::create(&target_path)
            .map_err(|error| CoreError::io("创建附件文件", &target_path, error))?;
        std::io::copy(&mut entry, &mut file)
            .map_err(|error| CoreError::io("写入附件文件", &target_path, error))?;
    }
    Ok(())
}

/// 安全拼接 ZIP 内相对路径，拒绝 `..` 与绝对路径。
fn safe_join(base: &Path, relative: &str) -> CoreResult<PathBuf> {
    let mut target = base.to_path_buf();
    for component in Path::new(relative).components() {
        match component {
            Component::Normal(part) => target.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(CoreError::validation(
                    "附件路径",
                    format!("ZIP 中存在不安全路径: {relative}"),
                ));
            }
        }
    }
    Ok(target)
}
