//! 全局快捷键服务。
//!
//! 负责把 Tauri 风格的快捷键字符串（例如 `CmdOrCtrl+Shift+T`）转换为
//! `global-hotkey` 的热键类型、注册到系统，并在按下时向 UI 发送事件。
//!
//! 平台限制：
//! - Windows：管理器依赖创建线程上的 Win32 消息循环，请在 UI 主线程创建。
//! - macOS：必须在主线程创建，且应用事件循环已启动。
//! - Linux：本 crate 未编译 `global-hotkey`，服务为空实现，不会发送事件。

// `PlatformResult` 在 Linux 的 stub 模块里也要用，保持顶层导入；
// `PlatformError` 只在非 Linux 的 `imp` 里使用，放到那个模块内导入，
// 否则 Linux 构建会报 unused import。
use crate::error::PlatformResult;
use crate::PlatformEvent;
use crossbeam_channel::Sender;

#[cfg(not(target_os = "linux"))]
mod imp {
    use super::*;
    use crate::error::PlatformError;
    use crossbeam_channel::{select, unbounded, Receiver};
    use global_hotkey::hotkey::{Code, HotKey, Modifiers};
    use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::sync::Arc;
    use std::thread::{self, JoinHandle};

    /// 全局快捷键服务。
    ///
    /// 服务持有管理器、当前热键与事件转发线程；`Drop` 时会自动注销热键并
    /// 结束转发线程，避免应用退出后快捷键仍然生效。
    pub struct GlobalHotkeyService {
        manager: GlobalHotKeyManager,
        current: Option<HotKey>,
        current_id: Arc<AtomicU32>,
        enabled: Arc<AtomicBool>,
        stop_tx: Sender<()>,
        worker: Option<JoinHandle<()>>,
    }

    impl GlobalHotkeyService {
        /// 解析并注册快捷键，同时启动事件转发线程。
        ///
        /// # Errors
        ///
        /// 快捷键为空、无法解析、系统拒绝注册（例如已被其他程序占用）时返回
        /// 包含具体快捷键文本的中文错误。
        pub fn new(shortcut: &str, tx: Sender<PlatformEvent>) -> PlatformResult<Self> {
            let hotkey = parse_shortcut(shortcut)?;
            let manager = GlobalHotKeyManager::new().map_err(|error| {
                PlatformError::Hotkey(format!("初始化全局快捷键管理器失败: {error}"))
            })?;

            manager.register(hotkey).map_err(|error| {
                PlatformError::Hotkey(format!("注册全局快捷键 \"{shortcut}\" 失败: {error}"))
            })?;

            let current_id = Arc::new(AtomicU32::new(hotkey.id()));
            let enabled = Arc::new(AtomicBool::new(true));
            let (stop_tx, stop_rx) = unbounded();

            let worker =
                Self::spawn_worker(tx, Arc::clone(&current_id), Arc::clone(&enabled), stop_rx);

            let worker = match worker {
                Ok(worker) => worker,
                Err(error) => {
                    // 线程创建失败时回滚注册，保证不留下悬空快捷键。
                    if let Err(unregister_error) = manager.unregister(hotkey) {
                        tracing::warn!(
                            %unregister_error,
                            "回滚全局快捷键注册失败"
                        );
                    }
                    return Err(PlatformError::Hotkey(format!(
                        "启动快捷键事件线程失败: {error}"
                    )));
                }
            };

            tracing::info!(shortcut, "全局快捷键注册成功");

            Ok(Self {
                manager,
                current: Some(hotkey),
                current_id,
                enabled,
                stop_tx,
                worker: Some(worker),
            })
        }

        /// 注销当前快捷键并注册新的快捷键。
        ///
        /// 先注册新快捷键再注销旧快捷键；新快捷键注册失败时保留原有绑定，
        /// 避免用户短暂失去快捷键能力。
        pub fn replace(&mut self, shortcut: &str) -> PlatformResult<()> {
            let new_hotkey = parse_shortcut(shortcut)?;

            if self.current.map(|current| current.id()) == Some(new_hotkey.id()) {
                return Ok(());
            }

            self.manager.register(new_hotkey).map_err(|error| {
                PlatformError::Hotkey(format!("注册全局快捷键 \"{shortcut}\" 失败: {error}"))
            })?;

            if let Some(old_hotkey) = self.current {
                if let Err(error) = self.manager.unregister(old_hotkey) {
                    tracing::warn!(%error, "注销旧全局快捷键失败");
                }
            }

            self.current = Some(new_hotkey);
            self.current_id.store(new_hotkey.id(), Ordering::Relaxed);
            self.enabled.store(true, Ordering::Relaxed);

            tracing::info!(shortcut, "全局快捷键已替换");
            Ok(())
        }

        /// 注销当前快捷键。
        ///
        /// 未注册任何快捷键时直接返回成功。
        pub fn unregister(&mut self) -> PlatformResult<()> {
            let Some(hotkey) = self.current.take() else {
                return Ok(());
            };

            self.enabled.store(false, Ordering::Relaxed);
            self.manager
                .unregister(hotkey)
                .map_err(|error| PlatformError::Hotkey(format!("注销全局快捷键失败: {error}")))?;

            tracing::info!("全局快捷键已注销");
            Ok(())
        }

        /// 返回当前快捷键的可读字符串（例如 `Ctrl+Shift+KeyT`）。
        pub fn shortcut(&self) -> Option<String> {
            self.current.map(|hotkey| hotkey.to_string())
        }

        /// 启动系统热键事件转发线程。
        fn spawn_worker(
            tx: Sender<PlatformEvent>,
            current_id: Arc<AtomicU32>,
            enabled: Arc<AtomicBool>,
            stop_rx: Receiver<()>,
        ) -> std::io::Result<JoinHandle<()>> {
            let event_rx = GlobalHotKeyEvent::receiver().clone();
            thread::Builder::new()
                .name("rtodo-hotkey-events".to_owned())
                .spawn(move || loop {
                    select! {
                        recv(stop_rx) -> _ => break,
                        recv(event_rx) -> message => {
                            let Ok(event) = message else {
                                break;
                            };
                            let is_current =
                                event.id == current_id.load(Ordering::Relaxed);
                            if event.state == HotKeyState::Pressed
                                && enabled.load(Ordering::Relaxed)
                                && is_current
                                && tx.send(PlatformEvent::HotkeyToggle).is_err()
                            {
                                break;
                            }
                        }
                    }
                })
        }
    }

    impl Drop for GlobalHotkeyService {
        fn drop(&mut self) {
            if let Some(hotkey) = self.current.take() {
                if let Err(error) = self.manager.unregister(hotkey) {
                    tracing::warn!(%error, "退出时注销全局快捷键失败");
                }
            }

            self.enabled.store(false, Ordering::Relaxed);
            let _ = self.stop_tx.send(());
            if let Some(worker) = self.worker.take() {
                if worker.join().is_err() {
                    tracing::warn!("快捷键事件线程异常退出");
                }
            }
        }
    }

    /// 将 Tauri 风格快捷键解析为 `global-hotkey` 热键。
    ///
    /// 支持 `CmdOrCtrl` / `CommandOrControl`（macOS 为 Command，其他平台为
    /// Control）、`Ctrl`、`Shift`、`Alt`、`Command` 等修饰键，以及字母、数字、
    /// 功能键与常用符号键。
    ///
    /// # Errors
    ///
    /// 字符串为空、缺少按键、出现多个按键或包含未知按键时返回中文错误。
    pub fn parse_shortcut(shortcut: &str) -> PlatformResult<HotKey> {
        let trimmed = shortcut.trim();
        if trimmed.is_empty() {
            return Err(PlatformError::Hotkey("快捷键字符串为空".to_owned()));
        }

        let mut modifiers = Modifiers::empty();
        let mut key = None;

        for part in trimmed
            .split('+')
            .map(str::trim)
            .filter(|part| !part.is_empty())
        {
            if apply_modifier(part, &mut modifiers) {
                continue;
            }

            let parsed_key = parse_key(part).ok_or_else(|| {
                PlatformError::Hotkey(format!(
                    "无法解析快捷键 \"{shortcut}\": 未知按键 \"{part}\""
                ))
            })?;

            if key.replace(parsed_key).is_some() {
                return Err(PlatformError::Hotkey(format!(
                    "无法解析快捷键 \"{shortcut}\": 包含多个按键"
                )));
            }
        }

        let Some(key) = key else {
            return Err(PlatformError::Hotkey(format!(
                "无法解析快捷键 \"{shortcut}\": 缺少按键部分"
            )));
        };

        let modifiers = (!modifiers.is_empty()).then_some(modifiers);
        Ok(HotKey::new(modifiers, key))
    }

    /// 识别修饰键；返回 `true` 表示该片段已被消费。
    fn apply_modifier(part: &str, modifiers: &mut Modifiers) -> bool {
        let lower = part.to_ascii_lowercase();
        let modifier = match lower.as_str() {
            "cmdorctrl" | "commandorcontrol" | "cmdorcontrol" => command_or_control(),
            "command" | "cmd" | "meta" | "super" | "win" | "windows" => Modifiers::META,
            "control" | "ctrl" => Modifiers::CONTROL,
            "shift" => Modifiers::SHIFT,
            "alt" | "option" => Modifiers::ALT,
            _ => return false,
        };

        *modifiers |= modifier;
        true
    }

    /// `CmdOrCtrl` 的平台映射：macOS 使用 Command，其他平台使用 Control。
    fn command_or_control() -> Modifiers {
        #[cfg(target_os = "macos")]
        {
            Modifiers::META
        }

        #[cfg(not(target_os = "macos"))]
        {
            Modifiers::CONTROL
        }
    }

    /// 把按键名称映射为 `global-hotkey` 的物理按键代码。
    fn parse_key(name: &str) -> Option<Code> {
        let upper = name.to_ascii_uppercase();

        if let Some(code) = parse_single_character(&upper) {
            return Some(code);
        }

        if let Some(code) = parse_function_key(&upper) {
            return Some(code);
        }

        if let Some(code) = parse_numpad_key(&upper) {
            return Some(code);
        }

        parse_named_key(&upper)
    }

    /// 单字符按键：`A`-`Z`、`0`-`9`。
    fn parse_single_character(name: &str) -> Option<Code> {
        let mut chars = name.chars();
        let character = chars.next()?;
        if chars.next().is_some() {
            return None;
        }

        match character {
            'A' => Some(Code::KeyA),
            'B' => Some(Code::KeyB),
            'C' => Some(Code::KeyC),
            'D' => Some(Code::KeyD),
            'E' => Some(Code::KeyE),
            'F' => Some(Code::KeyF),
            'G' => Some(Code::KeyG),
            'H' => Some(Code::KeyH),
            'I' => Some(Code::KeyI),
            'J' => Some(Code::KeyJ),
            'K' => Some(Code::KeyK),
            'L' => Some(Code::KeyL),
            'M' => Some(Code::KeyM),
            'N' => Some(Code::KeyN),
            'O' => Some(Code::KeyO),
            'P' => Some(Code::KeyP),
            'Q' => Some(Code::KeyQ),
            'R' => Some(Code::KeyR),
            'S' => Some(Code::KeyS),
            'T' => Some(Code::KeyT),
            'U' => Some(Code::KeyU),
            'V' => Some(Code::KeyV),
            'W' => Some(Code::KeyW),
            'X' => Some(Code::KeyX),
            'Y' => Some(Code::KeyY),
            'Z' => Some(Code::KeyZ),
            '0' => Some(Code::Digit0),
            '1' => Some(Code::Digit1),
            '2' => Some(Code::Digit2),
            '3' => Some(Code::Digit3),
            '4' => Some(Code::Digit4),
            '5' => Some(Code::Digit5),
            '6' => Some(Code::Digit6),
            '7' => Some(Code::Digit7),
            '8' => Some(Code::Digit8),
            '9' => Some(Code::Digit9),
            _ => None,
        }
    }

    /// 功能键 `F1` - `F24`。
    fn parse_function_key(name: &str) -> Option<Code> {
        let digits = name.strip_prefix('F')?;
        let number: u8 = digits.parse().ok()?;
        match number {
            1 => Some(Code::F1),
            2 => Some(Code::F2),
            3 => Some(Code::F3),
            4 => Some(Code::F4),
            5 => Some(Code::F5),
            6 => Some(Code::F6),
            7 => Some(Code::F7),
            8 => Some(Code::F8),
            9 => Some(Code::F9),
            10 => Some(Code::F10),
            11 => Some(Code::F11),
            12 => Some(Code::F12),
            13 => Some(Code::F13),
            14 => Some(Code::F14),
            15 => Some(Code::F15),
            16 => Some(Code::F16),
            17 => Some(Code::F17),
            18 => Some(Code::F18),
            19 => Some(Code::F19),
            20 => Some(Code::F20),
            21 => Some(Code::F21),
            22 => Some(Code::F22),
            23 => Some(Code::F23),
            24 => Some(Code::F24),
            _ => None,
        }
    }

    /// 小键盘数字键。
    fn parse_numpad_key(name: &str) -> Option<Code> {
        let digits = name.strip_prefix("NUMPAD")?;
        match digits {
            "0" => Some(Code::Numpad0),
            "1" => Some(Code::Numpad1),
            "2" => Some(Code::Numpad2),
            "3" => Some(Code::Numpad3),
            "4" => Some(Code::Numpad4),
            "5" => Some(Code::Numpad5),
            "6" => Some(Code::Numpad6),
            "7" => Some(Code::Numpad7),
            "8" => Some(Code::Numpad8),
            "9" => Some(Code::Numpad9),
            "ADD" => Some(Code::NumpadAdd),
            "SUBTRACT" => Some(Code::NumpadSubtract),
            "MULTIPLY" => Some(Code::NumpadMultiply),
            "DIVIDE" => Some(Code::NumpadDivide),
            "DECIMAL" => Some(Code::NumpadDecimal),
            "ENTER" => Some(Code::NumpadEnter),
            _ => None,
        }
    }

    /// 具名按键与符号键。
    fn parse_named_key(name: &str) -> Option<Code> {
        match name {
            "SPACE" | "SPACEBAR" => Some(Code::Space),
            "TAB" => Some(Code::Tab),
            "ENTER" | "RETURN" => Some(Code::Enter),
            "ESCAPE" | "ESC" => Some(Code::Escape),
            "BACKSPACE" | "BACK" => Some(Code::Backspace),
            "DELETE" | "DEL" => Some(Code::Delete),
            "INSERT" | "INS" => Some(Code::Insert),
            "HOME" => Some(Code::Home),
            "END" => Some(Code::End),
            "PAGEUP" | "PAGE_UP" | "PRIOR" => Some(Code::PageUp),
            "PAGEDOWN" | "PAGE_DOWN" | "NEXT" => Some(Code::PageDown),
            "UP" | "ARROWUP" | "ARROW_UP" => Some(Code::ArrowUp),
            "DOWN" | "ARROWDOWN" | "ARROW_DOWN" => Some(Code::ArrowDown),
            "LEFT" | "ARROWLEFT" | "ARROW_LEFT" => Some(Code::ArrowLeft),
            "RIGHT" | "ARROWRIGHT" | "ARROW_RIGHT" => Some(Code::ArrowRight),
            "MINUS" | "-" => Some(Code::Minus),
            "EQUAL" | "=" => Some(Code::Equal),
            "PLUS" | "+" => Some(Code::Equal),
            "BRACKETLEFT" | "BRACKET_LEFT" | "[" => Some(Code::BracketLeft),
            "BRACKETRIGHT" | "BRACKET_RIGHT" | "]" => Some(Code::BracketRight),
            "SEMICOLON" | ";" => Some(Code::Semicolon),
            "QUOTE" | "'" => Some(Code::Quote),
            "COMMA" | "," => Some(Code::Comma),
            "PERIOD" | "." => Some(Code::Period),
            "SLASH" | "/" => Some(Code::Slash),
            "BACKSLASH" | "\\" => Some(Code::Backslash),
            "BACKQUOTE" | "GRAVE" | "`" => Some(Code::Backquote),
            "CAPSLOCK" | "CAPS_LOCK" => Some(Code::CapsLock),
            "PRINTSCREEN" | "PRINT_SCREEN" => Some(Code::PrintScreen),
            "SCROLLLOCK" | "SCROLL_LOCK" => Some(Code::ScrollLock),
            "PAUSE" => Some(Code::Pause),
            "NUMLOCK" | "NUM_LOCK" => Some(Code::NumLock),
            _ => None,
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn parses_cmd_or_ctrl_shortcut() {
            let hotkey = parse_shortcut("CmdOrCtrl+Shift+T").expect("快捷键应能解析");
            assert_eq!(hotkey.key, Code::KeyT);
            assert!(hotkey.mods.contains(Modifiers::SHIFT));
            assert!(hotkey.mods.contains(command_or_control()));
        }

        #[test]
        fn parses_function_and_symbol_keys() {
            assert_eq!(
                parse_shortcut("Alt+F12").expect("F12 应能解析").key,
                Code::F12
            );
            assert_eq!(
                parse_shortcut("Ctrl+Minus").expect("Minus 应能解析").key,
                Code::Minus
            );
        }

        #[test]
        fn rejects_unknown_key() {
            let error = parse_shortcut("Ctrl+NotAKey").expect_err("未知按键应失败");
            assert!(error.to_string().contains("未知按键"));
        }

        #[test]
        fn rejects_empty_shortcut() {
            let error = parse_shortcut("   ").expect_err("空快捷键应失败");
            assert!(error.to_string().contains("为空"));
        }
    }
}

#[cfg(not(target_os = "linux"))]
pub use imp::{parse_shortcut, GlobalHotkeyService};

#[cfg(target_os = "linux")]
mod stub {
    use super::*;

    /// Linux 构建中的快捷键占位服务。
    ///
    /// 由于 Cargo.toml 只在非 Linux 平台引入 `global-hotkey`，Linux 版本不注册
    /// 任何系统快捷键，也不会发出 `HotkeyToggle` 事件。保留该类型是为了让 UI
    /// 层无需按平台条件编译。
    #[derive(Debug, Default)]
    pub struct GlobalHotkeyService {
        _private: (),
    }

    impl GlobalHotkeyService {
        /// 创建占位服务并记录一次警告。
        pub fn new(shortcut: &str, _tx: Sender<PlatformEvent>) -> PlatformResult<Self> {
            tracing::warn!(shortcut, "Linux 构建暂不支持全局快捷键，服务为空实现");
            Ok(Self::default())
        }

        /// 占位实现：更新快捷键文本但不注册系统热键。
        pub fn replace(&mut self, _shortcut: &str) -> PlatformResult<()> {
            tracing::warn!("Linux 构建暂不支持替换全局快捷键");
            Ok(())
        }

        /// 占位实现：无实际注销动作。
        pub fn unregister(&mut self) -> PlatformResult<()> {
            Ok(())
        }

        /// 占位实现：始终返回 `None`。
        pub fn shortcut(&self) -> Option<String> {
            None
        }
    }
}

#[cfg(target_os = "linux")]
pub use stub::GlobalHotkeyService;
