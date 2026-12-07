//! 数据库写线程。
//!
//! 所有写操作都投递到独立线程执行，界面线程只负责提交任务并读取内存缓存。
//! 任务按提交顺序串行执行，因此不会出现并发写同一连接的问题。

use std::sync::mpsc::{channel, Sender};

use futures::channel::oneshot;

use crate::backend::TodoBackend;
use crate::constants::DB_THREAD_NAME;

type Job = Box<dyn FnOnce(&mut dyn TodoBackend) + Send + 'static>;

/// 数据库写线程句柄。
pub struct DbWorker {
    tx: Sender<Job>,
}

impl DbWorker {
    /// 启动写线程并接管后端实例。
    pub fn start(mut backend: Box<dyn TodoBackend + Send>) -> Self {
        let (tx, rx) = channel::<Job>();
        let spawn_result = std::thread::Builder::new()
            .name(DB_THREAD_NAME.to_string())
            .spawn(move || {
                while let Ok(job) = rx.recv() {
                    let backend: &mut dyn TodoBackend = backend.as_mut();
                    // 单个写任务 panic 不应杀死整个写线程；丢弃该结果并继续处理后续任务。
                    let result =
                        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job(backend)));
                    if result.is_err() {
                        tracing::error!("数据库写操作发生 panic，已跳过该任务");
                    }
                }
            });
        if let Err(error) = spawn_result {
            tracing::error!(%error, "无法创建 RTodo 数据库写线程，后续写入将失败");
        }
        Self { tx }
    }

    /// 提交一个写操作，返回其结果。
    ///
    /// 调用方在界面线程中等待返回的 `oneshot`，等待期间不会阻塞渲染。
    pub fn submit<T, F>(&self, operation: F) -> oneshot::Receiver<T>
    where
        T: Send + 'static,
        F: FnOnce(&mut dyn TodoBackend) -> T + Send + 'static,
    {
        let (tx, rx) = oneshot::channel();
        let job: Job = Box::new(move |backend| {
            let _ = tx.send(operation(backend));
        });
        if self.tx.send(job).is_err() {
            tracing::warn!("数据库写线程已退出，写入被丢弃");
        }
        rx
    }
}
