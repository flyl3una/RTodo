//! 附件相关请求对象。

use serde::Deserialize;

/// 创建附件记录请求（仅写数据库，不复制文件）。
#[derive(Debug, Clone, Deserialize)]
pub struct CreateAttachmentRequest {
    /// 所属任务 ID。
    pub todo_id: i64,
    /// 相对存储路径。
    pub file_path: String,
    /// 展示名称。
    pub name: String,
}

/// 上传附件请求。
#[derive(Debug, Clone, Deserialize)]
pub struct UploadAttachmentRequest {
    /// 所属任务 ID。
    pub todo_id: i64,
    /// 源文件绝对路径。
    pub source_path: String,
    /// 展示名称；为空时使用源文件名。
    #[serde(default)]
    pub name: Option<String>,
}

/// 下载附件请求。
#[derive(Debug, Clone, Deserialize)]
pub struct DownloadAttachmentRequest {
    /// 附件 ID。
    pub attachment_id: i64,
    /// 目标路径。
    pub target_path: String,
}
