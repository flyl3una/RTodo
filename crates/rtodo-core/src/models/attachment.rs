//! 附件实体。

use serde::{Deserialize, Serialize};

/// 附件记录。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attachment {
    /// 主键。
    pub id: i64,
    /// 所属任务 ID。
    pub todo_id: i64,
    /// 展示名称。
    pub name: String,
    /// 相对于数据目录的存储路径（通常为 `attachments/<uuid>.<ext>`）。
    pub file_path: String,
    /// 文件大小（字节）。
    pub file_size: i64,
    /// MIME 类型。
    pub mime_type: Option<String>,
    /// 创建时间（毫秒时间戳）。
    pub created_at: i64,
}
