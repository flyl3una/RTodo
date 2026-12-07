//! 窗口显隐控制，独立于 GPUI 窗口类型。
//!
//! UI 层只需把原生窗口句柄（Windows HWND）转成 `isize` 传入，平台层通过
//! Win32 API 完成显示、隐藏、切换、聚焦与最小化。
//!
//! 平台限制：
//! - Windows：完整支持。
//! - macOS/Linux：目前没有接入原生窗口系统，除 `minimize`（空操作）外均返回
//!   `PlatformError::Unsupported`。UI 层可自行使用 GPUI 自带的窗口方法作为回退。

use crate::error::{PlatformError, PlatformResult};

/// 跨平台窗口控制器。
///
/// 在 Windows 上包装一个 HWND；其他平台仅保留占位字段，所有操作返回明确的
/// “不支持”错误，而不是静默失败。
#[derive(Debug, Clone, Copy)]
pub struct WindowController {
    #[cfg(target_os = "windows")]
    hwnd: isize,
    #[cfg(not(target_os = "windows"))]
    _private: (),
}

#[cfg(target_os = "windows")]
impl WindowController {
    /// 使用原生窗口句柄创建控制器。
    ///
    /// `hwnd` 由 UI 层从 GPUI 窗口取出后以 `isize` 形式传入；句柄无效时
    /// 各操作会返回 `PlatformError::Window`。
    pub const fn new(hwnd: isize) -> Self {
        Self { hwnd }
    }

    /// 返回内部保存的原始窗口句柄。
    pub const fn hwnd(&self) -> isize {
        self.hwnd
    }

    /// 显示窗口；若窗口处于最小化状态则先恢复。
    pub fn show(&self) -> PlatformResult<()> {
        use windows::Win32::UI::WindowsAndMessaging::{IsIconic, ShowWindow, SW_RESTORE, SW_SHOW};

        let hwnd = self.valid_handle()?;
        // SAFETY: hwnd 已通过 IsWindow 校验，属于当前进程窗口。
        unsafe {
            let command = if IsIconic(hwnd).as_bool() {
                SW_RESTORE
            } else {
                SW_SHOW
            };
            let _ = ShowWindow(hwnd, command);
        }
        Ok(())
    }

    /// 隐藏窗口。
    pub fn hide(&self) -> PlatformResult<()> {
        use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};

        let hwnd = self.valid_handle()?;
        // SAFETY: hwnd 已通过 IsWindow 校验。
        unsafe {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
        Ok(())
    }

    /// 切换窗口显隐，返回切换后是否可见。
    pub fn toggle(&self) -> PlatformResult<bool> {
        use windows::Win32::UI::WindowsAndMessaging::{
            IsIconic, IsWindowVisible, ShowWindow, SW_HIDE, SW_RESTORE, SW_SHOW,
        };

        let hwnd = self.valid_handle()?;
        // SAFETY: hwnd 已通过 IsWindow 校验。
        let visible = unsafe { IsWindowVisible(hwnd).as_bool() };
        unsafe {
            if visible {
                let _ = ShowWindow(hwnd, SW_HIDE);
            } else {
                let command = if IsIconic(hwnd).as_bool() {
                    SW_RESTORE
                } else {
                    SW_SHOW
                };
                let _ = ShowWindow(hwnd, command);
            }
        }
        Ok(!visible)
    }

    /// 将窗口带到前台并尝试聚焦。
    ///
    /// Windows 的前台窗口锁可能拒绝 `SetForegroundWindow`，此时返回错误，
    /// 调用方可选择先模拟用户输入或仅显示窗口。
    pub fn focus(&self) -> PlatformResult<()> {
        use windows::Win32::UI::WindowsAndMessaging::{
            IsIconic, SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW,
        };

        let hwnd = self.valid_handle()?;
        // SAFETY: hwnd 已通过 IsWindow 校验。
        unsafe {
            if IsIconic(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_RESTORE);
            } else {
                let _ = ShowWindow(hwnd, SW_SHOW);
            }
            if SetForegroundWindow(hwnd).as_bool() {
                Ok(())
            } else {
                Err(PlatformError::Window(
                    "无法将窗口置前，系统可能阻止了焦点切换".to_owned(),
                ))
            }
        }
    }

    /// 最小化窗口。
    pub fn minimize(&self) -> PlatformResult<()> {
        use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_MINIMIZE};

        let hwnd = self.valid_handle()?;
        // SAFETY: hwnd 已通过 IsWindow 校验。
        unsafe {
            let _ = ShowWindow(hwnd, SW_MINIMIZE);
        }
        Ok(())
    }

    /// 校验句柄，避免把无效 HWND 传给 Win32。
    fn valid_handle(&self) -> PlatformResult<windows::Win32::Foundation::HWND> {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::WindowsAndMessaging::IsWindow;

        if self.hwnd == 0 {
            return Err(PlatformError::Window("窗口句柄为空".to_owned()));
        }

        let hwnd = HWND(self.hwnd as *mut core::ffi::c_void);
        // SAFETY: 仅调用只读的 IsWindow 判断句柄是否有效。
        if unsafe { IsWindow(hwnd).as_bool() } {
            Ok(hwnd)
        } else {
            Err(PlatformError::Window("窗口句柄无效或窗口已销毁".to_owned()))
        }
    }
}

#[cfg(not(target_os = "windows"))]
impl WindowController {
    /// 创建占位控制器；`hwnd` 在非 Windows 平台会被忽略。
    pub const fn new(_hwnd: isize) -> Self {
        Self { _private: () }
    }

    /// 非 Windows 平台没有原生句柄，返回 0。
    pub const fn hwnd(&self) -> isize {
        0
    }

    /// 非 Windows 平台尚未实现窗口显示。
    pub fn show(&self) -> PlatformResult<()> {
        Err(PlatformError::Unsupported(
            "窗口显示当前仅支持 Windows，请使用 UI 框架自带的窗口方法",
        ))
    }

    /// 非 Windows 平台尚未实现窗口隐藏。
    pub fn hide(&self) -> PlatformResult<()> {
        Err(PlatformError::Unsupported(
            "窗口隐藏当前仅支持 Windows，请使用 UI 框架自带的窗口方法",
        ))
    }

    /// 非 Windows 平台尚未实现窗口切换。
    pub fn toggle(&self) -> PlatformResult<bool> {
        Err(PlatformError::Unsupported(
            "窗口显隐切换当前仅支持 Windows，请使用 UI 框架自带的窗口方法",
        ))
    }

    /// 非 Windows 平台尚未实现窗口聚焦。
    pub fn focus(&self) -> PlatformResult<()> {
        Err(PlatformError::Unsupported(
            "窗口聚焦当前仅支持 Windows，请使用 UI 框架自带的窗口方法",
        ))
    }

    /// 回退实现：非 Windows 平台不执行任何操作。
    ///
    /// 这里保留空实现，便于 UI 层统一调用而不必到处判断平台。
    pub fn minimize(&self) -> PlatformResult<()> {
        Ok(())
    }
}
