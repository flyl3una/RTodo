//! 数据导入导出：CSV 编解码与 ZIP 打包。
//!
//! ZIP 结构保持旧版兼容：
//!
//! ```text
//! tables/{task_groups,tags,todos,todo_tags,steps,attachments}.csv
//! data/attachments/**
//! ```

pub mod csv_io;
pub mod parse;
pub mod zip_archive;

pub use csv_io::{
    export_attachments_to_csv, export_groups_to_csv, export_steps_to_csv, export_tags_to_csv,
    export_todo_tags_to_csv, export_todos_to_csv,
};
pub use parse::{
    parse_attachment_csv, parse_step_csv, parse_tag_csv, parse_task_group_csv, parse_todo_csv,
    parse_todo_tag_csv,
};
pub use zip_archive::{
    build_export_zip, create_zip_archive_with_attachments, extract_attachments_from_zip,
    extract_csv_from_zip, ZipCsvData,
};
