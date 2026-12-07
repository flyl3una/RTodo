# gpui-kit 技术调研（2026-12）

- 目的：为 RTodo 原生重构评估 GPUI + gpui-kit 的能力、限制与集成方式。
- 版本锚点：**gpui-kit 0.12.0 / gpui-component 0.12.0**（2026-11-30 发布），内部固定 **gpui-pre 0.3.15**（Zed GPUI 快照）。
- 原则：只引用一手来源（官方文档、docs.rs、crates.io、官方仓库）；无法确认的标 **UNCONFIRMED**。

---

## 1. 它是什么

```
gpui-kit
├── gpui-pre           Zed GPUI 快照（=0.3.15）
├── gpui-base          无样式行为/状态/基础设施
├── gpui-component     60+ / 75+ 样式化组件
└── gpui-kit-assets    Lucide 图标与默认资源
```

- 依赖一行：`gpui-kit = "0.12.0"`；`use gpui_kit::*;` 即 GPUI API；组件在 `gpui_kit::component`。
- 可选引擎：`features = ["gpui-fast"]` 切换到 GPUI Fast（0.1.x），API 不变。
- 许可：代码 Apache-2.0；文档 CC BY 4.0（需署名）。

来源：
- https://gpui-kit.com/docs/getting-started
- https://gpui-kit.com/docs/installation
- https://docs.rs/gpui-kit/0.12.0/gpui_kit/
- https://crates.io/api/v1/crates/gpui-kit

---

## 2. 平台与构建要求（重要）

| 平台 | 要求 |
|---|---|
| Windows | **Windows 10+**；VS 2022 Build Tools（Desktop development with C++，MSVC + Windows SDK）；**MSVC toolchain**；`cmake` 在 PATH |
| macOS | **macOS 15+**；Xcode Command Line Tools |
| Linux | Ubuntu 24.04 基线：`gcc g++ clang libfontconfig-dev libwayland-dev libxkbcommon-x11-dev libx11-xcb-dev libssl-dev libzstd-dev libvulkan1 vulkan-validationlayers`；**需要真实图形会话 + 可用 Vulkan 驱动** |
| Rust | **stable 1.100.1**（实测：1.92 缺 `slice_as_array`，1.93–1.96 缺 `trim_prefix_suffix`；gpui-kit 文档写的 1.92 与实际锁定快照不符） |

渲染：
- macOS：Metal；`gpui-kit` 已启用 `font-kit`。
- Windows/Linux：`gpui-pre-wgpu`（wgpu 30 / D3D12 / Vulkan 类后端）；Windows 使用 Win32 窗口、DirectWrite 文本、DirectComposition 合成。具体 DX12/Vulkan 选择 **UNCONFIRMED**。
- Linux 仅 Wayland 可用 `default-features = false, features = ["component","assets"]`。
- Debug 构建很慢；官方建议对 `gpui-pre`/`gpui-component`/`gpui-kit` 等设置 `opt-level = 3`。

**对 RTodo 的影响：** macOS 最低版本从 10.13 提到 15，是一次明确的兼容性取舍；Linux 需要 Vulkan 驱动，发布说明必须写清。

来源：
- https://gpui-kit.com/docs/installation
- https://docs.rs/gpui-pre/0.3.15/gpui/
- https://crates.io/api/v1/crates/gpui-pre-wgpu/0.3.15/dependencies

---

## 3. 编程模型（速查）

```rust
fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            rust_i18n::i18n!("locales", fallback = "zh-CN");
            use gpui_kit::component as gpui_component;
            rust_i18n::extend!(gpui_component);
            gpui_kit::init(cx);
            gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
                cx.new(|cx| Workspace::new(window, cx))
            }).expect("open window");
        });
}
```

| 概念 | 说明 |
|---|---|
| `Entity<T>` | 跨帧保留状态；`cx.new` 创建，`read`/`update` 访问 |
| `Render` | 视图每帧重建元素树 |
| `RenderOnce` | 一次性可复用组件 |
| `div()` / `h_flex()` / `v_flex()` | Tailwind 风格链式布局（taffy flexbox） |
| `Context<T>` | `cx.notify()`、listener、spawn、subscribe |
| `Window` | 单窗口焦点/输入/绘制；不可长期保存 |
| `Task<T>` | 丢弃即取消；存于 View 字段或 `.detach()` |
| `cx.spawn` / `background_spawn` | 前台/后台执行器；**不是 Tokio** |
| `Action` + `KeyBinding` | 类型化命令 + 快捷键 |
| `cx.subscribe` | 事件订阅；`Subscription` 必须保存 |

窗口/生命周期 API：
- `window.on_window_should_close(cx, |window, cx| -> bool)` 可拦截关闭（返回 `false`）。
- `cx.on_window_closed(...)` 在关闭后回调；`cx.quit()` 退出。
- `window.minimize_window()`、`activate_window()`、`remove_window()`、`set_window_title()`。
- **没有 `Window::hide`**；`App::hide()` 是隐藏整个应用（macOS 风格）。per-window 隐藏需平台 API（UNCONFIRMED for GPUI）。
- `cx.restart()` 可重启应用；`set_restart_path` 可指定重启路径。

来源：
- https://gpui-kit.com/docs/getting-started
- https://gpui-kit.com/docs/window
- https://gpui-kit.com/docs/task
- https://docs.rs/gpui-pre/0.3.15/gpui/struct.Window.html
- https://docs.rs/gpui-pre/0.3.15/gpui/struct.App.html

---

## 4. 组件清单（与 RTodo 相关）

| 需求 | gpui-component | 备注 |
|---|---|---|
| 按钮/图标按钮 | `Button` | `.primary()/.ghost()/.small()/.icon()` |
| 输入/多行 | `Input` + `InputState`、`Textarea` | 受控状态、IME |
| 复选/开关/单选 | `Checkbox`、`Switch`、`RadioGroup` | |
| 单选下拉 | `Select` | |
| **多选下拉** | `Combobox.multiple(true)` | 支持搜索、自定义 trigger、分组 |
| 数字输入 | `NumberInput` | 日志保留天数 |
| 日期 | `DatePicker` + `DatePickerState` | `time_precision(Minute)` 支持日期时间 |
| 时间 | `TimeField` | |
| 颜色 | `ColorPicker` + `ColorPickerState` | 预设色、hex、alpha |
| 弹窗 | `window.open_dialog` | `Root` 托管 overlay |
| 侧滑面板 | `window.open_sheet_at(Placement::Right)` | `resizable(true)`，适合详情 |
| 确认框 | `open_alert_dialog` | |
| Toast | `Notification` / `window.push_notification` | 可 `.system()` 发系统通知 |
| 系统通知 | `cx.show_system_notification` | macOS 需 .app 包 |
| 标签 | `Tag` / `Badge` | |
| 进度 | `Progress` | |
| 折叠 | `Accordion` / `Collapsible` | 统计明细 |
| 空态/骨架 | `Empty` / `Skeleton` | |
| 侧边栏 | `Sidebar` + `SidebarGroup/Menu/MenuItem` | 折叠、嵌套、context menu |
| 树 | `Tree` + `TreeState` | 分组树 v2 可用 |
| 虚拟列表 | `List` + `ListDelegate` / `v_virtual_list` | 任务列表 |
| 虚拟表格 | `DataTable` | 现阶段不需要 |
| 图表 | `BarChart` / `LineChart` / `AreaChart` / `PieChart` ... | 统计趋势 |
| 设置页 | `Settings` + `SettingPage/Group/Item/Field` | 5 页设置 |
| 标签页 | `TabBar` + `Tab`（模块名 `tab`） | 设置页可选 |
| 菜单 | `PopupMenu` / `NativeMenu` / `AppMenuBar` | 右键/原生菜单 |
| 标题栏 | `TitleBar` + `TitleBar::window_options()` | 自定义窗口控件 |
| 分隔/可拉伸 | `Resizable` | |
| Markdown/只读文本 | `TextView` | 汇报文本可选用 |
| 剪贴板 | `cx.write_to_clipboard` / `Clipboard` | 复制报告 |

该版本组件目录（官方）：Basic 31、Form 12、Layout 13、Advanced 14；docs.rs 实际导出 76 个模块。命名坑：Tabs 在 `tab` 模块；Table/DataTable 都在 `table`；Select 旧版叫 Dropdown。

来源：
- https://gpui-kit.com/component
- https://docs.rs/gpui-component/0.12.0/gpui_component/
- 各组件页（`/component/checkbox`、`/component/combobox`、`/component/date-picker`、`/component/sheet`、`/component/chart`、`/component/sidebar`、`/component/settings`、`/component/title-bar` 等）

---

## 5. 主题、字体、图标

- 主题：`ActiveTheme` → `cx.theme().primary/background/foreground/...`；内置 20+（官网对比表写 38 套）；支持 `ThemeRegistry::watch_dir` 热加载 JSON。
- 修改：`Theme::change(mode, window, cx)`（Light/Dark）、`Theme::sync_system_appearance(window, cx)`、`Theme::update(cx, |theme| ...)`。
- `ThemeMode` 只有 `Light` / `Dark`，**没有 System 变体**；“跟随系统”需观察 `window.appearance()` / `observe_window_appearance` 后映射。
- 自定义 token：`{"colors": {"button.primary.background": "#4F46E5"}}`；支持渐变色值。
- 字体：系统字体 CoreText/DirectWrite/fontconfig；`Theme::update` 改 `font_family/font_size`；`text_system().add_fonts(include_bytes!(...))` 内置字体。
- 图标：默认 Lucide 101 个，完整 1,830 个；`assets::Assets` 必须 `with_assets` 注册。

来源：
- https://gpui-kit.com/component/theme
- https://gpui-kit.com/docs/fonts
- https://gpui-kit.com/docs/assets
- https://docs.rs/gpui-component/0.12.0/gpui_component/theme/struct.Theme.html

---

## 6. i18n

- 基于 `rust-i18n 4.2`；组件内置 `en/zh-CN/zh-HK/zh-TW/it`。
- 应用放 `locales/ui.yml`；组件覆盖放 `gpui_component` 命名空间。
- 启动顺序：`rust_i18n::i18n!` → `rust_i18n::extend!(gpui_component)` → `gpui_kit::init`。
- 切换：`set_locale("ja-JP")` + `cx.refresh_windows()`；不会自动重绘，需通知。
- 明确限制：不做 RTL 镜像；不做日期/数字/复数格式化；应用 `t!` 不能读组件内置文案。
- CJK 需要字体覆盖真实字形，否则方块/行高变化。

来源：
- https://gpui-kit.com/docs/i18n
- https://gpui-kit.com/docs/fonts

---

## 7. 异步与 SQLite

- GPUI 执行器与平台事件循环集成，**不是 Tokio**。
- `cx.spawn` 前台（可更新 Entity）；`cx.background_spawn` 后台（`Send` 数据）；`Task` 丢弃即取消。
- 官方建议：阻塞工作放 `background_spawn`；结果回前台 `this.update(cx, ...)`；用 request id 防旧结果覆盖。
- rusqlite 没有官方集成；推荐专用 worker 线程/通道，或 `background_spawn` 中打开连接执行。
- 使用 Tokio 生态（reqwest/sqlx）时，官方示例用独立 `LazyLock<tokio::runtime::Runtime>`，不要与 GPUI 执行器混用。

来源：
- https://gpui-kit.com/docs/task
- https://docs.rs/gpui-pre/0.3.15/gpui/

---

## 8. 桌面能力缺口

| 能力 | 状态 | 方案 |
|---|---|---|
| 托盘 | **GPUI/gpui-kit 不提供** | `tray-icon` + `muda`；需独立事件循环/线程 |
| 全局快捷键 | **不提供** | `global-hotkey` |
| 单实例 | **不提供** | `single-instance` |
| 文件对话框 | **提供** `App::prompt_for_paths` / `prompt_for_new_path` | 无扩展名过滤，需手动校验 |
| 剪贴板 | **提供** | `write_to_clipboard` / `read_from_clipboard` |
| 打开文件/URL | **提供** `open_with_system` / `open_url` | 或 `opener` |
| 系统通知 | **提供** | macOS 需 .app；Linux 不支持 tag 替换/撤回 |
| 原生菜单栏 | **提供** `App::set_menus`、`NativeMenu`、`AppMenuBar` | Linux 回退为 GPUI 菜单 |
| 自动更新 | **不提供** | `self_update`/安装器 |
| 可访问性 | AccessKit 内置；官方对比表标“partial” | 用 accessibility 树做测试 |
| IME/中文 | 核心有输入处理器与组合状态；需实测 | Phase 0 验证 |
| 拖拽 | 内部 drag/drop 支持 | 组排序 v2 |

来源：
- https://docs.rs/gpui-pre/0.3.15/gpui/struct.App.html
- https://docs.rs/gpui-pre/0.3.15/gpui/all.html
- https://gpui-kit.com/docs/system-notification
- https://gpui-kit.com/docs/native-extension

---

## 9. 打包

- `cargo build --release` 只产出可执行文件；安装器需自备。
- macOS：`.app` 目录 + `Info.plist` → Developer ID 签名 → DMG → 公证/装订；通知必须在 bundle 内运行。
- Windows：ZIP 或 Inno Setup；签名 exe 后再打包；`AppId` 稳定以支持升级；需要 `#![windows_subsystem = "windows"]` 隐藏控制台。
- Linux：`.tar.gz` + `install.sh` 或 `.deb`；需 Vulkan 运行时。
- 图标/字体默认嵌入二进制；运行时读取的文件必须随包发布并从稳定路径解析。

来源：
- https://gpui-kit.com/docs/packaging

---

## 10. 真实项目与成熟度

- 官方 showcase 收录 125 个应用；Featured 包括 Longbridge Pro、OpenLogi、disktree、Zedis 等（https://gpui-kit.com/apps）。
- Zed 本身是 GPUI 的参考应用。
- crates.io：`gpui-component` 约 96.5 万下载，`gpui-kit` 约 67.7 万下载（2026-12 查询）。
- 结论：生产可用，但仍是 0.x；需要锁版本与回归测试。

---

## 11. 对 RTodo 的映射结论

| RTodo 需求 | 结论 |
|---|---|
| 三栏布局 | Sidebar + 主内容 + 右侧 Sheet ✅ |
| 任务列表虚拟化 | `List`/`v_virtual_list` ✅ |
| 筛选面板（多选标签） | `Popover` + `Combobox.multiple` ✅ |
| 日期时间选择 | `DatePicker.time_precision(Minute)` ✅ |
| 颜色选择 | `ColorPicker` ✅ |
| 统计柱状图 | `BarChart` ✅ |
| 设置 5 页 | `Settings` ✅ |
| 4 语言 | `rust-i18n` ✅ |
| 主题/密度 | Theme + `Metrics` ✅（主题色需验证派生 token） |
| 托盘/全局快捷键/隐藏 | 需平台层 ⚠️ |
| 中文/emoji | 需字体与 IME 验证 ⚠️ |
| 旧数据 | 纯 Rust 直接访问 SQLite ✅ |
| 打包 | Inno/.app/.deb，需自建 CI ⚠️ |

---

## 12. Phase 0 必须验证的清单

1. `gpui-kit = "=0.12.0"` 在本机 Windows/MSVC 编译通过（见下方“本机记录”）。
2. 窗口 1000×760、最小 800×560、标题栏、`#![windows_subsystem]`。
3. 中文 IME：拼音组合、候选、提交、删除。
4. 中文字体/emoji 显示。
5. 后台线程 SQLite → UI 更新不卡顿。
6. `tray-icon` 创建托盘、菜单、左键显示窗口。
7. `global-hotkey` 注册/触发/注销。
8. Windows `ShowWindow(SW_HIDE/SW_SHOW)` 隐藏/恢复主窗口。
9. Inno Setup 安装/卸载/开机启动。
10. 记录 `cargo tree`、冷启动、内存、二进制大小。

### 本机记录（2026-12-03）

- `rustc 1.100.1`、`cargo 1.100.1`、MSVC 工具链、`cmake 3.31.8`。
- 在 `C:\Users\luna\AppData\Local\Temp\opencode\gpui-spike` 新建最小项目并 `cargo check`：
  - 依赖解析成功（能拉取 gpui-kit 0.12.0）；
  - 在编译 `serde_core 1.0.229` 的 build script 时 **rustc ICE**（`rustc_codegen_ssa::back::link::ensure_removed` unwrap panic），报 “the compiler unexpectedly panicked”。
  - 这是工具链/环境级问题（不是 gpui-kit 的编译错误）；Phase 0 需先复现并排除：清理 `target`、换 `CARGO_TARGET_DIR`、尝试稳定版 Rust 1.92–1.9x、检查杀毒/文件锁。
- 结论：**可行性尚未被本机编译验证**；Phase 0 必须先通过这一关，再投入 UI 开发。

---

## 13. 主要来源索引

- 文档站：https://gpui-kit.com/docs/getting-started、`/installation`、`/window`、`/task`、`/i18n`、`/system-notification`、`/packaging`、`/fonts`、`/assets`、`/native-extension`
- 组件：https://gpui-kit.com/component
- API：https://docs.rs/gpui-kit/0.12.0/gpui_kit/、https://docs.rs/gpui-component/0.12.0/gpui_component/、https://docs.rs/gpui-pre/0.3.15/gpui/
- crates.io：https://crates.io/api/v1/crates/gpui-kit、`/gpui-component`、`/gpui-pre/0.3.15`
- 仓库：https://github.com/longbridge/gpui-kit
- 全量文档文本：https://gpui-kit.com/llms-full.txt
