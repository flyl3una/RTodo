# RTodo Native

RTodo 的原生重构版：Rust + [GPUI](https://gpui.rs) + [gpui-kit](https://gpui-kit.com)，
目标是用单进程原生桌面应用替代 Tauri + Vue 3 + Element Plus。

> 迁移方案与决策记录见 [`docs/`](./docs/)。

## 状态

当前完成 Phase 0–3 的 MVP：核心数据库/缺陷修复、平台层、GPUI 界面、旧库读取与 App 启动都已跑通。
i18n、设置持久化、平台事件与基础统计已接入；Windows/Linux/macOS 的 x86_64 / arm64
安装包与 GitHub Actions 流程见 [`packaging/README.md`](./packaging/README.md)，剩余已知项见
[`docs/IMPLEMENTATION_STATUS.md`](./docs/IMPLEMENTATION_STATUS.md)。

## 工作区

```
crates/
├── rtodo-core/      # 数据库、模型、导入导出、配置、日志、业务服务（无 GUI）
├── rtodo-platform/  # 托盘、全局快捷键、开机启动、窗口显隐
├── rtodo-ui/        # GPUI 视图、主题、i18n
└── rtodo-app/       # 组合根与 main
assets/              # 图标、语言包、主题
docs/                # 迁移方案、调研、ADR
```

## 工具链

需要 **Rust stable 1.100.1**（`rust-toolchain.toml` 使用 stable）。GPUI 的 `gpui-pre 0.3.15`
使用了 `trim_prefix_suffix` 等较晚稳定的标准库 API：1.92 缺 `slice_as_array`，1.93–1.96 缺
`trim_prefix_suffix`，都会编译失败。

- Windows：VS 2022 Build Tools（Desktop development with C++）、MSVC、CMake。
- macOS：macOS 15+、Xcode Command Line Tools。
- Linux：Ubuntu 24.04，需 Vulkan 驱动与 Wayland/X11 开发库。

## 常用命令

```sh
# 核心层测试
cargo +stable test -p rtodo-core

# 平台层编译
cargo +stable check -p rtodo-platform

# UI 编译 + 运行示例
cargo +stable build -p rtodo-ui --example demo
cargo +stable run -p rtodo-ui --example demo

# 整个工作区
cargo +stable fmt --all --check
cargo +stable clippy --workspace --all-targets -- -D warnings
cargo +stable test --workspace
```

## 打包

Windows / Linux / macOS 的 x86_64 / arm64 安装包与 CI 流程见
[`packaging/README.md`](./packaging/README.md)。

本地入口：

```powershell
.\scripts\package-windows.ps1
```

```bash
bash scripts/package-linux.sh
bash scripts/package-macos.sh
```

GitHub Actions：

- `.github/workflows/ci.yml`：三平台格式、Clippy、测试与构建；
- `.github/workflows/package.yml`：六种平台/架构组合打包，tag `v*` 自动创建 Release。

## 数据兼容

原生版直接打开旧版数据库：

- Windows/macOS：`%APPDATA%\rtodo\rtodo.db`
- Linux：`~/.local/share/rtodo/rtodo.db`
- 附件：同目录 `attachments/`
- 配置：`%APPDATA%\com.rtodo.app\config.json`

测试/便携模式可用环境变量覆盖目录（不会影响旧版数据）：

```sh
RTODO_CONFIG_DIR=/tmp/rtodo-test/config
RTODO_LOCAL_DATA_DIR=/tmp/rtodo-test/data
```

不迁移主题/语言等 WebView `localStorage` 设置；只保证任务、分组、标签、步骤、附件与旧版
CSV/ZIP 导出包继续可用。

## 许可证

MIT。第三方资源许可见 [`assets/README.md`](./assets/README.md)。
