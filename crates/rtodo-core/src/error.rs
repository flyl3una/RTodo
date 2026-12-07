//! 核心层错误类型。
//!
//! 所有对外 API 统一返回 [`CoreResult`]，错误信息包含操作位置与路径上下文，
//! 便于 UI 展示并定位问题。

use std::path::PathBuf;

use thiserror::Error;

/// 核心层统一错误类型。
#[derive(Debug, Error)]
pub enum CoreError {
    /// SQLite 操作失败，`operation` 描述失败的具体步骤。
    #[error("数据库操作失败（{operation}）: {source}")]
    Db {
        /// 失败的操作描述，例如 `插入任务`。
        operation: &'static str,
        /// rusqlite 原始错误。
        #[source]
        source: rusqlite::Error,
    },

    /// 文件系统操作失败。
    #[error("文件操作失败（{operation}，路径 `{path}`）: {source}")]
    Io {
        /// 失败的操作描述，例如 `写入导出文件`。
        operation: &'static str,
        /// 相关文件或目录路径。
        path: PathBuf,
        /// 标准库 IO 错误。
        #[source]
        source: std::io::Error,
    },

    /// 请求的资源不存在。
    #[error("未找到{entity}: {id}")]
    NotFound {
        /// 资源类型，例如 `任务`。
        entity: &'static str,
        /// 资源标识。
        id: String,
    },

    /// 参数校验失败。
    #[error("参数校验失败（{field}）: {message}")]
    Validation {
        /// 校验失败的字段名。
        field: &'static str,
        /// 具体失败原因。
        message: String,
    },

    /// 配置文件读写或解析失败。
    #[error("配置处理失败（`{path}`）: {message}")]
    Config {
        /// 配置文件路径。
        path: PathBuf,
        /// 失败原因。
        message: String,
    },

    /// CSV 读写失败。
    #[error("CSV 处理失败（{context}）: {source}")]
    Csv {
        /// 失败上下文，例如 `读取任务 CSV`。
        context: String,
        /// csv crate 原始错误。
        #[source]
        source: csv::Error,
    },

    /// ZIP 读写失败。
    #[error("ZIP 处理失败（{context}）: {message}")]
    Zip {
        /// 失败上下文，例如 `创建导出包`。
        context: String,
        /// 失败原因。
        message: String,
    },

    /// JSON 序列化或反序列化失败。
    #[error("JSON 处理失败（{context}）: {source}")]
    Json {
        /// 失败上下文。
        context: String,
        /// serde_json 原始错误。
        #[source]
        source: serde_json::Error,
    },

    /// TOML 解析或序列化失败。
    #[error("TOML 处理失败（{context}）: {message}")]
    Toml {
        /// 失败上下文。
        context: String,
        /// 失败原因。
        message: String,
    },

    /// 日志初始化或重载失败。
    #[error("日志处理失败（{context}）: {message}")]
    Logging {
        /// 失败上下文。
        context: String,
        /// 失败原因。
        message: String,
    },
}

/// 核心层统一结果类型。
pub type CoreResult<T> = Result<T, CoreError>;

impl CoreError {
    /// 构造数据库错误。
    pub fn db(operation: &'static str, source: rusqlite::Error) -> Self {
        Self::Db { operation, source }
    }

    /// 构造文件系统错误。
    pub fn io(operation: &'static str, path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Self::Io {
            operation,
            path: path.into(),
            source,
        }
    }

    /// 构造资源不存在错误。
    pub fn not_found(entity: &'static str, id: impl Into<String>) -> Self {
        Self::NotFound {
            entity,
            id: id.into(),
        }
    }

    /// 构造参数校验错误。
    pub fn validation(field: &'static str, message: impl Into<String>) -> Self {
        Self::Validation {
            field,
            message: message.into(),
        }
    }

    /// 构造配置错误。
    pub fn config(path: impl Into<PathBuf>, message: impl Into<String>) -> Self {
        Self::Config {
            path: path.into(),
            message: message.into(),
        }
    }
}

impl From<rusqlite::Error> for CoreError {
    fn from(source: rusqlite::Error) -> Self {
        Self::db("未标注的数据库操作", source)
    }
}

/// 为 rusqlite 结果补充操作上下文。
pub trait SqlContext<T> {
    /// 将 rusqlite 错误转换为带操作描述的核心错误。
    fn ctx(self, operation: &'static str) -> CoreResult<T>;
}

impl<T> SqlContext<T> for rusqlite::Result<T> {
    fn ctx(self, operation: &'static str) -> CoreResult<T> {
        self.map_err(|source| CoreError::db(operation, source))
    }
}

/// 为标准库 IO 结果补充路径上下文。
pub trait IoContext<T> {
    /// 将 IO 错误转换为带操作描述与路径的核心错误。
    fn io_ctx(self, operation: &'static str, path: impl Into<PathBuf>) -> CoreResult<T>;
}

impl<T> IoContext<T> for std::io::Result<T> {
    fn io_ctx(self, operation: &'static str, path: impl Into<PathBuf>) -> CoreResult<T> {
        self.map_err(|source| CoreError::io(operation, path, source))
    }
}
