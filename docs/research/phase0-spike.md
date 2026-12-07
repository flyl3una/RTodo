# Phase 0 技术验证记录

- 日期：2026-12-03
- 目标：验证 GPUI + gpui-kit 在本机可编译、可运行，并验证托盘/快捷键/隐藏窗口/SQLite/打包。
- 结论：**编译通过**（`cargo +stable check` 于 2026-12-03 完成，耗时约 5m31s）；托盘/快捷键/窗口/打包待验证。

## 1. 工具链

| 工具 | 版本 |
|---|---|
| rustc / cargo（默认 stable） | 1.100.1 (20ddd0171 2026-11-25) |
| 已安装其他版本 | 1.92、1.93、1.94、1.95.0、1.96.0、nightly 等 |
| cmake | 3.31.8 |
| 目标 | x86_64-pc-windows-msvc |

### 1.1 关键发现

`gpui-pre 0.3.15` 使用了两个后来才稳定的标准库 API：

- `slice::as_array`（`core_slice_as_array`，2025-11 稳定）
- `str::trim_prefix` / `trim_suffix`（`trim_prefix_suffix`，2026-09 稳定）

因此：

| Rust | 结果 |
|---|---|
| 1.92 | 编译 `gpui-pre-util` 失败：`slice_as_array` unstable |
| 1.93 / 1.94 / 1.95.0 / 1.96.0 | `trim_prefix_suffix` 仍 unstable，`gpui-pre-macros` 失败 |
| **1.100.1 stable** | **通过**：`cargo +stable check` 完成，无 ICE |

> gpui-kit 文档写“Rust 1.92+”，但 0.12.0 锁定的 `gpui-pre 0.3.15` 实际要求 1.100 级别的 stable。项目已用 `rust-toolchain.toml` 固定 `stable`。

### 1.2 首次 ICE 的处理

首次 `cargo check` 在 `serde_core` build script 链接阶段出现 rustc ICE；在全新目录、`-j 1` 重试后 stable 完整编译通过。判断为旧的 `target` 缓存/文件锁导致的偶发问题，不是 gpui-kit 或 stable 本身的稳定缺陷。建议 CI/本地首次构建使用干净 `target`。

## 2. 编译验证

- [x] `cargo +stable check` 最小 gpui-kit 项目通过（5m31s）
- [x] 窗口打开（`demo.exe` 运行 8s 无崩溃）
- [x] 后台 SQLite → App 启动冒烟（临时目录生成 DB/WAL/日志，10s 无崩溃）
- [x] 托盘/全局快捷键随 App 启动（未做点击/按键交互验证）
- [ ] 中文显示/中文 IME 人工验证
- [ ] Windows 隐藏/恢复窗口交互验证
- [ ] Inno Setup 安装包实际执行

## 3. 本机项目结构

- 临时验证项目：`C:\Users\luna\AppData\Local\Temp\opencode\gpui-spike*`
- 正式工作区：`F:\program\Rust\tauri\rtodo2`
