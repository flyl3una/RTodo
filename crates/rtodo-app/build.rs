//! 为 Windows 可执行文件嵌入应用清单。
//!
//! `gpui-fast` 使用 `windows-manifest-provided-by-host`，不会自带清单；
//! 若宿主不提供 Common Controls v6 清单，运行时将找不到
//! `TaskDialogIndirect` 等 comctl32 v6 入口。

#![deny(clippy::unwrap_used)]

/// 清单嵌入失败提示。
///
/// 只在 Windows 分支使用；其他平台该分支不参与编译，因此这里按平台条件编译，
/// 避免 CI 在 Linux 上因 `dead_code` 报错（本工作区开了 `-D warnings`）。
#[cfg(windows)]
const MSG_MANIFEST_FAILED: &str = "无法嵌入 Windows 应用清单";

fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=rtodo.rc");
        println!("cargo:rerun-if-changed=rtodo.manifest");
        let result = embed_resource::compile("rtodo.rc", embed_resource::NONE).manifest_required();
        if let Err(error) = result {
            eprintln!("{MSG_MANIFEST_FAILED}: {error}");
            std::process::exit(1);
        }
    }
}
