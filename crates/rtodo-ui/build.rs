//! 为示例程序嵌入 Windows 应用清单。
//!
//! `gpui-fast` 要求宿主提供 Common Controls v6 清单，否则示例程序启动时
//! 会因找不到 `TaskDialogIndirect` 而失败。这里只作用于本包的示例目标，
//! 不会重复嵌入到 `rtodo-app` 的最终可执行文件。

#![deny(clippy::unwrap_used)]

/// 清单嵌入失败提示。
///
/// 只在 Windows 分支使用；其他平台该分支不参与编译，因此这里按平台条件编译，
/// 避免 CI 在 Linux 上因 `dead_code` 报错（本工作区开了 `-D warnings`）。
#[cfg(windows)]
const MSG_MANIFEST_FAILED: &str = "无法嵌入示例程序 Windows 应用清单";

fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=demo.rc");
        println!("cargo:rerun-if-changed=demo.manifest");
        let result = embed_resource::compile_for_examples("demo.rc", embed_resource::NONE)
            .manifest_required();
        if let Err(error) = result {
            eprintln!("{MSG_MANIFEST_FAILED}: {error}");
            std::process::exit(1);
        }
    }
}
