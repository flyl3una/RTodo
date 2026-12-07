//! 开机启动管理。
//!
//! Windows 直接读写当前用户注册表 `Software\Microsoft\Windows\CurrentVersion\Run`，
//! 与旧版 Tauri 实现保持一致；macOS/Linux 使用 `auto-launch` crate。
//!
//! 注意：Windows 下注册表写入通常不需要管理员权限，但被安全软件拦截时会失败，
//! 因此错误消息保留了旧 UI 的“可能需要管理员权限”提示。

/// 应用在注册表 / LaunchAgent 中使用的名称。
pub const APP_NAME: &str = "RTodo";

/// Windows 当前用户开机启动注册表路径。
#[cfg(target_os = "windows")]
const RUN_KEY_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

/// 查询当前是否已设置开机启动。
///
/// 返回值只表示“系统当前状态”，读取失败时记录日志并返回 `false`，
/// 避免 UI 初始化因注册表 / LaunchAgent 异常而中断。
pub fn is_enabled() -> bool {
    match try_is_enabled() {
        Ok(enabled) => enabled,
        Err(error) => {
            tracing::warn!(%error, "读取开机启动状态失败，按未启用处理");
            false
        }
    }
}

/// 设置开机启动状态。
///
/// # Errors
///
/// 无法获取程序路径、访问注册表、写入注册表或调用系统 API 时返回错误，
/// 错误消息为可直接展示给用户的中文文本。
pub fn set_enabled(enabled: bool) -> anyhow::Result<()> {
    #[cfg(target_os = "windows")]
    {
        set_enabled_windows(enabled)
    }

    #[cfg(not(target_os = "windows"))]
    {
        set_enabled_auto_launch(enabled)
    }
}

/// 切换开机启动状态并返回切换后的状态。
pub fn toggle() -> anyhow::Result<bool> {
    let next = !is_enabled();
    set_enabled(next)?;
    Ok(next)
}

#[cfg(target_os = "windows")]
fn try_is_enabled() -> anyhow::Result<bool> {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ};
    use winreg::RegKey;

    let exe = current_exe_string()?;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let run_key = hkcu
        .open_subkey_with_flags(RUN_KEY_PATH, KEY_READ)
        .map_err(|error| anyhow::anyhow!("无法访问注册表，可能需要管理员权限: {error}"))?;

    match run_key.get_value::<String, _>(APP_NAME) {
        Ok(value) => Ok(paths_equal(&value, &exe)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(anyhow::anyhow!("读取开机启动注册表项失败: {error}")),
    }
}

#[cfg(target_os = "windows")]
fn set_enabled_windows(enabled: bool) -> anyhow::Result<()> {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_WRITE};
    use winreg::RegKey;

    let exe = current_exe_string()?;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let run_key = hkcu
        .open_subkey_with_flags(RUN_KEY_PATH, KEY_WRITE)
        .map_err(|error| anyhow::anyhow!("无法访问注册表，可能需要管理员权限: {error}"))?;

    if enabled {
        // 路径可能包含空格，写入时加引号；查询时会统一去除引号再比较。
        let value = format!("\"{exe}\"");
        run_key
            .set_value(APP_NAME, &value)
            .map_err(|error| anyhow::anyhow!("设置开机启动失败: {error}"))?;
    } else if let Err(error) = run_key.delete_value(APP_NAME) {
        if error.kind() != std::io::ErrorKind::NotFound {
            return Err(anyhow::anyhow!("设置开机启动失败: {error}"));
        }
    }

    tracing::info!(enabled, "开机启动状态已更新");
    Ok(())
}

#[cfg(not(target_os = "windows"))]
fn try_is_enabled() -> anyhow::Result<bool> {
    let launcher = build_auto_launch()?;
    launcher
        .is_enabled()
        .map_err(|error| anyhow::anyhow!("读取开机启动状态失败: {error}"))
}

#[cfg(not(target_os = "windows"))]
fn set_enabled_auto_launch(enabled: bool) -> anyhow::Result<()> {
    let launcher = build_auto_launch()?;
    let result = if enabled {
        launcher.enable()
    } else {
        launcher.disable()
    };

    result.map_err(|error| anyhow::anyhow!("设置开机启动失败: {error}"))?;
    tracing::info!(enabled, "开机启动状态已更新");
    Ok(())
}

#[cfg(not(target_os = "windows"))]
fn build_auto_launch() -> anyhow::Result<auto_launch::AutoLaunch> {
    use auto_launch::AutoLaunchBuilder;

    let exe = current_exe_string()?;
    AutoLaunchBuilder::new()
        .set_app_name(APP_NAME)
        .set_app_path(&exe)
        .build()
        .map_err(|error| anyhow::anyhow!("初始化开机启动设置失败: {error}"))
}

/// 取当前可执行文件路径并转为字符串。
fn current_exe_string() -> anyhow::Result<String> {
    let path =
        std::env::current_exe().map_err(|error| anyhow::anyhow!("无法获取程序路径: {error}"))?;
    Ok(path.to_string_lossy().into_owned())
}

#[cfg(target_os = "windows")]
fn paths_equal(left: &str, right: &str) -> bool {
    normalize_windows_path(left) == normalize_windows_path(right)
}

/// 统一 Windows 路径格式：去引号、统一分隔符、忽略大小写。
#[cfg(target_os = "windows")]
fn normalize_windows_path(path: &str) -> String {
    path.trim()
        .trim_matches('"')
        .replace('\\', "/")
        .to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    #[cfg(target_os = "windows")]
    #[test]
    fn windows_paths_are_normalized() {
        use super::paths_equal;

        assert!(paths_equal(
            r#""C:\Program Files\RTodo\rtodo.exe""#,
            r"C:/program files/rtodo/RTodo.exe"
        ));
        assert!(!paths_equal(
            r"C:\Program Files\RTodo\rtodo.exe",
            r"C:\Program Files\Other\rtodo.exe"
        ));
    }
}
