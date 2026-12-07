# RTodo → GPUI + gpui-kit 原生重构方案

- 文档状态：**待审阅**（v0.1，2026-12-03）
- 源项目：`F:\program\Rust\tauri\rtodo`（Tauri 2 + Vue 3，v0.1.5）
- 目标项目：`F:\program\Rust\tauri\rtodo2`（GPUI + gpui-kit 原生应用）
- 配套文档：
  - [功能映射矩阵](./GPUI_FEATURE_MATRIX.md)
  - [待决策 ADR](./GPUI_DECISIONS.md)
  - [gpui-kit 技术调研](./research/gpui-kit-2026-12.md)
  - [旧项目代码盘点](./research/rtodo-inventory.md)

---

## 0. 结论摘要

**可行，建议做，但要按“后端冻结复用、UI 重写、平台能力逐个验证”的方式做，不能一次性推倒。**

| 项目 | 结论 |
|---|---|
| 后端复用 | 约 **5,000+ 行**数据层/模型/导入导出/日志代码与 Tauri 无关，可原样迁入 `rtodo-core`；55 个命令只是薄壳，改写成普通服务函数 |
| 前端重写 | 26 个 Vue 文件、约 **8,450 行**；原生 UI 预计 **8,000–10,000 行 Rust**；**已确认放弃移动端** |
| 新增平台层 | 托盘、全局快捷键、开机启动、隐藏窗口约 **800–1,200 行**（含平台分支）；**保留，Linux 降级为最小化** |
| 缺陷修复 | **本期修复全部 18 项已知缺陷**（D-01…D-18），每项独立 ADR + 测试；其中 D-06 时区、D-11 导入、D-12 清空附件属于有意的行为变更 |
| 总工期 | 1 名熟练 Rust 开发者约 **10–13 周**（含缺陷修复）；2 人并行可压到 **7–9 周** |
| 首发平台 | **Windows 10/11 首发**；macOS 15+、Linux 随后 |
| 最大技术风险 | GPUI 0.x API 仍在演进；GPUI 无托盘/全局快捷键/窗口隐藏能力，需要 `tray-icon`、`global-hotkey` 和平台窗口 API 补齐 |
| 最大数据风险 | 现有 `data_path` 设置实际未生效、迁移逻辑可能删除正在使用的数据库；**已确认本期修复** |
| 最大兼容风险 | macOS 最低版本从 10.13 提升到 **15**；不做主题/语言迁移，**只保证 DB、附件、ZIP 导出包等笔记数据兼容** |

**推荐路线：** 先做 1–2 天技术验证（GPUI 窗口、中文输入、托盘、全局快捷键、隐藏窗口、SQLite 线程、打包），通过后按 Phase 1–8 逐波迁移。每个 Phase 结束都有明确 Gate，Gate 不通过不进入下一阶段。

### 已确认决策（2026-12-03）

| 决策 | 结论 |
|---|---|
| 移动端 | **放弃**，只做桌面自适应 |
| 首发平台 | **Windows 10/11 首发**，macOS/Linux 随后 |
| 托盘 / 全局快捷键 | **保留**；Linux 接受“最小化”降级 |
| 缺陷 | **本期全部修复**（D-01…D-18） |
| 设置迁移 | **不导出主题/语言**；只保证现有 DB、附件、ZIP 导出包等笔记数据可用 |

其余未明确项（主题色/密度、分组树、产品标识、首个执行单元）按文档推荐值执行，若你有不同意见再调整。

---

## 1. 目标、非目标与验收基线

### 1.1 目标

1. **单进程原生桌面应用**：Rust + GPUI + gpui-kit，不启动 WebView，不依赖 Node/Vite/Element Plus。
2. **功能对等**：以当前 v0.1.5 的实际行为为基线，覆盖任务 CRUD、筛选、搜索、任务组、标签、步骤、附件、统计、设置、导入导出、托盘、全局快捷键、开机启动、关闭到托盘。
3. **数据兼容**：直接打开现有 `rtodo.db`；不丢数据、不改表结构（本期缺陷修复所需的迁移/索引除外）；继续支持现有 CSV/ZIP 导出包。
4. **体验提升**：启动更快、列表滚动更稳、中文输入正常、主题/语言切换即时生效、原生文件对话框与通知。
5. **可维护**：核心逻辑与 UI 解耦，核心层有自动化测试，UI 层有可注入的平台服务抽象。

### 1.2 非目标（本期不做）

- 不做移动端布局。现有桌面窗口 `minWidth = 800`，宽度断点实际不可达；原生版只做桌面自适应。
- 不做云同步、账号体系、协作。
- 不做自动更新（可后续用 `self_update` 或安装器方案补）。
- 不重写数据库 schema，不做多用户。
- 不追求像素级复刻 Element Plus 外观；以现有信息层次和交互为准，视觉按 GPUI 主题体系重做。
- 不新增富文本/Markdown 描述（现状是纯文本 textarea）。

### 1.3 验收基线

| 维度 | 基线 |
|---|---|
| 功能 | `GPUI_FEATURE_MATRIX.md` 中阶段 2–7 的 ✅/⚠️ 项全部通过 |
| 数据 | 用现有 `rtodo.db`、含附件目录、旧版 ZIP 导出包做兼容测试，全部通过 |
| 行为 | 核心 oracle 用例 100% 一致（时间戳/自增 ID 归一化后） |
| 平台 | Windows 10/11 完整通过；macOS 15+、Ubuntu 24.04 至少完成启动、列表、输入、托盘冒烟 |
| 性能 | 冷启动 < 1.5s；10,000 条任务滚动无明显卡顿；空闲内存 < 150MB |
| 质量 | `cargo fmt --check`、`cargo clippy -D warnings`、`cargo test` 全绿；无 `unsafe`（平台层例外需 SAFETY 注释） |

---

## 2. 现状评估

### 2.1 代码规模

| 部分 | 文件数 | 行数 | 说明 |
|---|---:|---:|---|
| Vue/TS 前端 | 53 | 13,857 | 26 个 `.vue`（8,453 行）+ stores/composables/api/locales |
| Rust 后端 | 45 | 6,124 | 命令层 ~1.8k，数据层 ~3k，导出工具 864 行 |
| 实际页面 | 3 | — | Home / Stats / Settings（About 是 Settings 内 Tab） |
| 测试 | 0 | 0 | 后端无单元测试，前端无测试；CI 只构建 |

### 2.2 前端要点

- 技术栈：Vue 3 + Pinia + Vue Router + vue-i18n + Element Plus + TailwindCSS。
- 4 种语言：`zh-CN`（默认/回退）、`zh-TW`、`en-US`、`ja-JP`，22 个命名空间。
- 主要状态在 3 个 Pinia store：`ui`、`todo`、`group/tag`；筛选状态分散在 `useTodoFilters` 和 `DesktopHeader` 两套逻辑中。
- 55 个后端命令全部经 `invoke()` 调用；参数存在 `{payload: {...}}` 与扁平参数混用。
- 设置项中 7 项仅存 `localStorage`：主题、语言、主题色、开发模式、密度、全局快捷键、关闭行为。
- 统计图表是**手写 DIV 柱状图**，不是 ECharts；报告模式是纯文本 textarea + 剪贴板复制。

### 2.3 后端要点

- 数据访问：**单连接 + `tokio::sync::Mutex`**，所有 DB 操作串行；rusqlite 同步 API 直接在 async 命令里执行。
- 路径：
  - DB/附件：Windows/macOS `dirs::config_dir()/rtodo`，Linux `~/.local/share/rtodo`。
  - `config.json`：Tauri `app_config_dir()`，即 Windows `%APPDATA%\com.rtodo.app`。
  - 日志配置：**可执行文件同目录**的 `log-config.toml`；日志文件默认 `%LOCALAPPDATA%\rtodo\logs`。
- schema：7 张表（含未使用的 `export_history`），无版本号机制，靠 `typeof` 探测做两次一次性迁移。
- 平台能力：托盘、全局快捷键、开机启动、关闭到托盘、`shell().open` 打开附件，全部依赖 Tauri 插件。

### 2.4 复用分级

| 等级 | 内容 | 处理方式 |
|---|---|---|
| A. 原样复用 | `models/`、`pojo/`、`utils/data_export.rs`、`database/{schema,migrations,repositories}` | 迁入 `rtodo-core`，只改 `crate::` 路径；迁移前先补 oracle 测试 |
| B. 小改复用 | `config.rs`、`database/connection.rs`、`database/mod.rs`、`logging.rs`、`data_manager/data_path/attachment` 中的业务逻辑 | 去掉 `AppHandle/State`，路径改为注入 |
| C. 重写 | `main.rs`、10 个 `commands/*` 薄壳、`app_commands.rs` | 变成 `services/*` + GPUI 调用 |
| D. 删除 | `build.rs`、`tauri.conf.json`、`capabilities/`、`gen/schemas`、`frontend/`、`node_modules/` | 原生打包替代 |

详细清单见 [旧项目代码盘点](./research/rtodo-inventory.md)。

### 2.5 现有缺陷（本期全部修复）

> 原则：**先冻结行为，再逐项修复**。Phase 1 完成后，用 oracle 记录旧行为；Phase 1.5 起按 D-01…D-18 逐项修复，每项都要有 ADR、测试和变更说明，不能借“重写”悄悄改变行为。
>
> 已确认：**这 18 项全部纳入本期**。其中 D-06（统计时区）、D-11（非破坏导入）、D-12（清空附件文件）会改变用户可见行为，会单独在发布说明中标注。

| # | 缺陷 | 影响 | 建议 |
|---|---|---|---|
| D-01 | `AppConfig.data_path` 从未被 `DbConnection::get_data_dir()` 读取 | 设置数据路径后数据仍写默认目录；迁移功能形同虚设 | **本期修复**：路径解析统一走 `AppPaths` |
| D-02 | `migrate_data` 迁移后不重开连接；`keep_original=false` 时删除正在使用的 DB | 可能数据丢失（Linux 上尤其） | **本期修复**：迁移→校验→关闭连接→切换→重启 |
| D-03 | `backup_path = target.with_extension(".bak")` 对含点路径生成错误文件名 | 备份路径不可预期 | **本期修复**为 `target.with_file_name(...)` |
| D-04 | 日期筛选 SQL 的 `OR` 未加括号，绕开其他筛选条件 | 筛选结果错误 | **本期修复**，补查询测试 |
| D-05 | `update_todo` 无法把 `group_id/start_date/due_date` 清空 | 详情页“清除日期/分组”无效 | **本期修复**为 `Option<Option<T>>` 或显式 patch 语义 |
| D-06 | 统计按 **UTC 日界** 分桶 | 东八区用户统计错位 8 小时 | **本期修复**为本地时区（行为变更，发布说明标注） |
| D-07 | 前端优先级筛选“紧急”传 `2`，实际值是 `3` | 紧急筛选无效 | UI 重写时自然修复 |
| D-08 | `DesktopHeader` 标签筛选只取第一个 id；侧边栏支持多选 | 两处筛选行为不一致 | 统一为多选 |
| D-09 | 搜索无防抖，每次击键查库 | 输入卡顿 | 加 150–250ms 防抖 |
| D-10 | `get_todos` 无分页 + 每条任务 4 次关联查询（N+1） | 大量任务慢 | 虚拟列表 + 批量加载关联 |
| D-11 | JSON 导入不导入步骤/附件；CSV 导入先 `DELETE` 关联表 | 部分导入会清空现有数据 | 先校验包完整性，再事务导入；或标注限制 |
| D-12 | `clear_all` 不删除附件物理文件 | 磁盘残留 | 修复（需用户确认） |
| D-13 | 日志“立即生效”是假的；`max_file_size_mb` 未实现；配置写在 exe 目录 | 安装到 Program Files 后配置写不进去 | 重写日志 reload（`EnvFilter` reload handle），配置移到用户配置目录 |
| D-14 | `set_close_behavior` 只改内存，不落盘 | 重启后关闭行为丢失 | 修复 |
| D-15 | `todo_tags` 旧数据迁移按“位置 + 第一个 tag”硬凑 | 有损 | 用真实旧库夹具验证；无法恢复的接受并记录 |
| D-16 | `migrations` 在事务内执行 `PRAGMA foreign_keys`（实际无效） | 迁移期间 FK 仍生效，可能级联删除 | 移到事务外，或改用重建顺序 |
| D-17 | 统计明细 `get_stats_with_details` 不加载 `group_info` | 统计页组名不显示 | 修复或 UI 用 group 映射 |
| D-18 | 设置页在 `onMounted` 内注册 `onUnmounted`；移动抽屉删除只 `console.log` | 清理失效/功能缺失 | 原生重写时删除死逻辑 |

---

## 3. 目标架构

### 3.1 进程与线程模型

```
┌─────────────────────────────────────────────────────────────┐
│                    GPUI 主线程（UI / 渲染 / 输入）             │
│  Workspace (Entity)                                          │
│   ├─ Sidebar / Header / TodoList / DetailSheet               │
│   ├─ Settings / Stats / Dialogs                              │
│   └─ AppServices (Arc)                                       │
│         ├─ TodoService / GroupService / ...                  │
│         ├─ SettingsService                                  │
│         └─ DbHandle ───────────────┐                         │
└────────────────────────────────────┼─────────────────────────┘
                                     │ 命令 / oneshot 结果
                          ┌──────────▼──────────┐
                          │  DB Worker 线程      │
                          │  rusqlite Connection │
                          │  schema + migrations │
                          └──────────────────────┘

平台线程 / 系统回调：
  tray-icon 事件 ─┐
  global-hotkey ─┼──> AppEvent 通道 ──> GPUI 主线程（cx.spawn 收流）
  开机启动/通知 ──┘
```

**关键约束：**

- UI 线程绝不执行 SQLite、ZIP、文件复制。
- DB Worker 独占写连接；UI 通过 `DbHandle::run(|conn| ...)` 发送闭包，返回 `oneshot` 结果。
- 平台回调只发送 `AppEvent`，不直接改 UI 状态。
- 长任务（导出、迁移）通过进度事件更新 UI，并支持取消/防重入。

### 3.2 Crate 结构

建议在 `rtodo2` 建 workspace：

```
rtodo2/
├── Cargo.toml                  # [workspace]
├── Cargo.lock                  # 锁定 gpui-kit 精确版本
├── crates/
│   ├── rtodo-core/             # 无 GUI 依赖
│   │   └── src/
│   │       ├── models/         # 复用旧 models
│   │       ├── pojo/           # 请求 DTO
│   │       ├── db/             # connection/schema/migrations/repositories
│   │       ├── services/       # 从 commands 抽出的业务逻辑
│   │       ├── export/         # CSV/ZIP/附件
│   │       ├── config/         # AppConfig + UiState（路径注入）
│   │       ├── logging/        # 日志初始化 + reload
│   │       ├── error.rs        # CoreError (thiserror)
│   │       └── events.rs       # AppEvent / MigrateProgress
│   ├── rtodo-platform/         # 与 GPUI 解耦的系统能力
│   │   └── src/
│   │       ├── tray.rs         # tray-icon + muda（Windows/macOS）
│   │       ├── hotkey.rs       # global-hotkey + 快捷键解析
│   │       ├── autolaunch.rs   # winreg / auto-launch
│   │       ├── window.rs       # hide/show/focus 平台实现
│   │       └── single_instance.rs（可选）
│   ├── rtodo-ui/               # 所有 GPUI 视图
│   │   └── src/
│   │       ├── app.rs          # Workspace 根视图
│   │       ├── theme/          # 主题、密度、字体
│   │       ├── i18n/           # rust-i18n 封装 + 语言切换
│   │       ├── actions.rs      # GPUI Action + KeyBinding
│   │       ├── components/     # 自定义组件（任务行、标签 chip、统计卡）
│   │       └── views/          # home / detail / create / settings / stats
│   └── rtodo-app/              # 组合根 + main.rs + 打包资源
│       ├── src/main.rs
│       ├── assets/             # 图标、字体、主题 JSON、locales
│       └── packaging/          # Inno Setup / .app / .deb
├── tests/                      # 跨 crate 集成测试
└── tools/
    ├── oracle/                 # 旧核心行为快照（只读引用旧仓库）
    └── xtask/                  # 打包/生成任务（可选）
```

**依赖方向：** `rtodo-app → rtodo-ui → rtodo-core`；`rtodo-app → rtodo-platform → rtodo-core`。禁止反向依赖。

### 3.3 依赖清单

```toml
[workspace.dependencies]
# UI
gpui-kit = "=0.12.0"            # 建议锁精确版本；含 gpui-pre =0.3.15
rust-i18n = "4.2"
jiff = "0.2"                    # 以 gpui-component 的 DatePicker 依赖为准；若版本冲突，跟随其要求调整

# 核心（尽量沿用现有版本，减少无关变更）
rusqlite = { version = "0.30", features = ["bundled", "backup"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
serde_repr = "0.1"
chrono = { version = "0.4", features = ["serde"] }
uuid = { version = "1", features = ["v4", "serde"] }
anyhow = "1"
thiserror = "1"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "fmt", "json"] }
tracing-appender = "0.2"
dirs = "5"
toml = "0.8"
csv = "1.3"
zip = { version = "2.1", features = ["deflate"] }
flate2 = "1"
mime_guess = "2"

# 平台（版本以 Phase 0 实际依赖图为准）
tray-icon = "0.28"
# muda 由 tray-icon 传递依赖锁定；不要单独拔高
global-hotkey = "0.11"
auto-launch = "0.6"
opener = "0.9"                  # 打开附件（或 gpui 的 open_with_system）
# windows / objc2 仅在 Phase 7 隐藏窗口时按目标平台引入，版本在 spike 中确定
```

> 版本以 Phase 0 的 `cargo tree` 为准；`gpui-kit` 必须精确锁定，升级时连同 `Cargo.lock` 一起提交。

### 3.4 状态与数据流

```rust
// 组合根
struct AppServices {
    db: DbHandle,
    todos: TodoService,
    groups: GroupService,
    tags: TagService,
    steps: StepService,
    attachments: AttachmentService,
    stats: StatsService,
    export: ExportService,
    settings: SettingsService,
    logging: LoggingService,
    paths: AppPaths,
    events: EventBus,
}

// UI 全局状态（GPUI Global 或 Arc）
struct UiState {
    page: Page,                 // Home / Stats / Settings
    sidebar_collapsed: bool,
    view_mode: ViewMode,        // List / Card
    filter: FilterState,        // 统一筛选结构
    theme: ThemePreference,     // Light / Dark / System
    locale: Locale,             // zh-CN / zh-TW / en-US / ja-JP
    density: Density,           // Comfortable / Compact
    accent: Hsla,
    selected_todo: Option<i64>,
}
```

- 页面切换用 `Page` 枚举，不引入 router。
- 筛选统一为 `FilterState { base_view, group_ids, tag_ids, status, priority, search, date_range }`，消除现有两套筛选逻辑。
- 所有持久化 UI 状态写入 `config.json` 的新字段（带 serde 默认值），不再依赖 `localStorage`。

### 3.5 数据库访问

```rust
pub struct DbHandle { tx: flume::Sender<DbCommand>, ... }

pub async fn run<T, F>(&self, f: F) -> Result<T, CoreError>
where
    T: Send + 'static,
    F: FnOnce(&mut Connection) -> Result<T, CoreError> + Send + 'static,
{
    // 发送 Box<dyn FnOnce> + oneshot；worker 线程执行后返回
}
```

- Worker 线程启动时：打开 DB → `init_database` → `run_migrations` → 进入循环。
- 查询使用 `DbContext` 包装 `&mut Connection`，服务函数全部同步、可单测。
- 列表关联加载改为**批量查询**：先查 todos，再 `WHERE todo_id IN (...)` 一次性取 tags/steps/attachments/group，避免 N+1。
- 统计查询可在同一连接上执行；不再用 `format!` 拼 SQL，全部参数化。
- DB 文件路径来自 `AppPaths { data_dir, attachments_dir }`，`SettingsService` 负责解析 `data_path`。

### 3.6 平台服务抽象

为可测试性，UI 不直接调用 `tray-icon`/`rfd`/系统 API，而是依赖 trait：

```rust
pub trait FilePicker: Send + Sync {
    fn pick_files(&self, multiple: bool) -> Receiver<Option<Vec<PathBuf>>>;
    fn pick_folder(&self) -> Receiver<Option<PathBuf>>;
    fn save_file(&self, suggested: &str) -> Receiver<Option<PathBuf>>;
}
pub trait Opener: Send + Sync { fn open(&self, path: &Path) -> Result<(), String>; }
pub trait Notifier: Send + Sync { fn toast(&self, kind: ToastKind, text: &str); }
pub trait Tray: Send + Sync { fn set_autolaunch_checked(&self, checked: bool); }
```

- 生产实现用 GPUI `App::prompt_for_paths/prompt_for_new_path`、`opener`、gpui-kit `Notification`、`tray-icon`。
- 测试实现用内存假对象，GPUI headless 测试即可跑完整流程。

### 3.7 错误与日志

- `CoreError` 用 `thiserror` 分类：`Db`、`NotFound`、`Validation`、`Io`、`Import`、`Migration`、`Platform`。
- UI 统一 `error_to_user_message(&CoreError)`；禁止 `unwrap/expect`（除启动期不可恢复错误，加 `// INFALLIBLE:` 注释）。
- `tracing` 初始化在 `main` 最前面；日志配置放用户配置目录，保留旧路径只读回退。
- 日志级别改用 `tracing_subscriber::reload::Layer`，实现真正的运行时切换。

---

## 4. UI 设计

### 4.1 窗口与布局

```
┌──────────────────────────────────────────────────────────────┐
│ TitleBar（自绘）：Logo + RTodo + 页面标题        [— □ ×]      │ 34px
├────────────┬─────────────────────────────────┬───────────────┤
│ Sidebar    │ Header                          │ Detail Sheet  │
│ 240/60px   │ 搜索 / 筛选 / 列表·卡片 / 新建   │ 420px 可拉伸  │
│            ├─────────────────────────────────┤ （选中任务时） │
│ 快速访问    │ TodoList / Stats / Settings      │               │
│ 任务组      │                                 │               │
│ 标签        │                                 │               │
│            │                                 │               │
│ 统计/设置   │                                 │               │
└────────────┴─────────────────────────────────┴───────────────┘
```

- 窗口默认 `1000×760`，最小 `800×560`（与现状一致）。
- 使用 `TitleBar::window_options()` + `WindowOptions { window_min_size, .. }`。
- 详情用 `window.open_sheet_at(Placement::Right, ...)`，`resizable(true)`，宽度 420；窗口 < 900px 时改为全宽 Sheet。
- 不再做移动端布局；< 900px 仅收起侧边栏、详情全宽。

### 4.2 页面与导航

| 页面 | 入口 | 内容 |
|---|---|---|
| Home | 侧边栏快速访问/组/标签 | 任务列表（列表/卡片）、搜索、筛选、新建 |
| Stats | 侧边栏底部 | 仪表盘 + 汇报模式 |
| Settings | 侧边栏底部 | 应用/快捷键/数据/日志/关于 5 页 |

页面切换用 `Page` 枚举 + `Workspace` 状态；返回首页时保留筛选。

### 4.3 Element Plus → gpui-kit 映射

| 现有 | 原生 | 说明 |
|---|---|---|
| `el-button` | `Button` | `.primary()/.ghost()/.small()` |
| `el-input` / textarea | `Input`/`Textarea` + `InputState` | 受控状态放 Entity |
| `el-checkbox` | `Checkbox` | 任务完成、步骤完成 |
| `el-switch` | `Switch` | 设置开关 |
| `el-radio-group` | `RadioGroup` | 主题/密度/优先级 |
| `el-select` 单选 | `Select` | 状态、任务组 |
| `el-select` 多选 | `Combobox.multiple(true)` | 标签多选、统计筛选 |
| `el-date-picker` date | `DatePicker` | 筛选、统计范围 |
| `el-date-picker` datetime | `DatePickerState::time_precision(Minute)` | 任务开始/截止 |
| `el-color-picker` | `ColorPicker` | 主题色、标签/组颜色 |
| `el-dialog` | `window.open_dialog` | 新建/编辑/确认/迁移 |
| `el-drawer` | `window.open_sheet_at(Right)` | 任务详情 |
| `el-message` | `window.push_notification` | 成功/失败提示 |
| `el-tabs` | `TabBar` + `Tab`（模块 `tab`） | 设置页 |
| `el-collapse` | `Accordion`/`Collapsible` | 统计明细 |
| `el-progress` | `Progress` | 组完成度/迁移进度 |
| `el-empty` | `Empty` | 空态 |
| `el-skeleton` | `Skeleton` | 加载态 |
| `el-tag` | `Tag` | 优先级/分组/标签 |
| `el-badge` | `Badge` | 筛选数量 |
| `el-popover` | `Popover` | 筛选面板 |
| `el-input-number` | `NumberInput` | 日志保留天数 |
| `el-segmented` | `ToggleGroup` 或 `TabBar` | 列表/卡片、日/周/月 |
| 手写 DIV 柱状图 | `BarChart` | 完成趋势 |
| 右键菜单 | `PopupMenu` / `NativeMenu` | 组/标签编辑 |
| emoji 图标网格 | 自定义 grid | 保持 emoji；后续可换 Icon |
| `el-upload` | `Attachment` + `FilePicker` | 仅表面；传输逻辑在 core |

### 4.4 列表与虚拟化

- 任务列表用 `List` + `ListDelegate`（固定行高、内建虚拟滚动），或 `v_virtual_list`（行高可变）。
- 列表模式行高：宽松 88px / 紧凑 64px；卡片模式用 flex-wrap 每行 3 张（窗口 < 1100px 时 2 张，< 820px 时 1 张）。
- 任务行自定义组件：Checkbox、优先级 Tag、标题（完成删除线）、描述 2 行截断、日期/附件/组/标签元信息、星标/编辑/删除按钮、步骤展开区。
- 卡片模式：描述 3 行截断、标签最多 3 个 + `+N`、步骤展开。
- 空态/加载态用 `Empty`/`Skeleton`。
- 滚动位置在页面切换后保留；筛选变化后回到顶部。

### 4.5 详情、新建、编辑

**详情 Sheet（查看态）**

- 头部：完成 Checkbox、标题、星标、编辑、删除。
- 元信息：状态 Tag、优先级 Tag、描述、开始/截止时间、标签 chips。
- 步骤：勾选切换；点击标题进入内联编辑（Enter 保存、Esc 取消）。
- 附件：文件名点击打开；删除确认。

**编辑态**

- 字段：标题（必填）、描述（多行）、状态、任务组、优先级（0/1/3）、开始/截止（datetime）、标签多选。
- 步骤：待新增列表（Enter 确认）、已有步骤内联编辑/勾选/删除（本地标记，保存时提交）。
- 附件：选择文件（50MB 上限、路径去重、待上传标记），保存时上传。
- 保存：主任务 → 步骤差量 → 附件上传/删除；**建议新增后端批量事务接口**，避免中途失败留下半成品（行为变更，需批准）。
- 详情 Sheet 的编辑状态必须在打开时创建为 `Entity`，不能放在 builder 内，否则 overlay 重建会丢状态。

**新建弹窗**

- 与编辑态相同字段 + 步骤/附件草稿。
- 打开时用当前筛选预填任务组/标签（与现状一致）。
- 提交成功后刷新列表、关闭弹窗、toast。
- 移动端全屏逻辑删除。

### 4.6 设置与统计

**设置（`Settings` 组件，5 页）**

1. 应用：主题（浅色/深色/跟随系统）、语言（4 种）、主题色、密度（宽松/紧凑）、关闭行为（直接关闭/最小化到托盘）、开机启动。
2. 快捷键：全局快捷键输入 + 格式说明 + 注册失败提示。
3. 数据：数据路径（浏览/重置/迁移进度）、导出 ZIP、导入 ZIP、清空数据。
4. 日志：级别、目录、滚动策略、自动压缩、保留天数、文件列表、手动压缩。
5. 关于：Logo、版本、描述、技术栈（Tauri/Vue 改为 GPUI/gpui-kit/SQLite）。

**统计**

- 顶部：视图模式（仪表盘/汇报）、时间范围（日/周/月/自定义）、任务组多选、标签多选、自定义日期。
- 仪表盘：5 张 KPI 卡（总计/待办/进行中/已完成/重要）、按状态可折叠明细、`BarChart` 完成趋势（已完成 vs 已创建）、任务组完成度 `Progress`、标签使用 chips。
- 汇报：显示时间/标签开关、状态多选、复制按钮、只读 `TextView`。
- 日期分桶：先在 core 层实现并测试；是否改本地时区见 D-06。

### 4.7 i18n

- 用 `rust-i18n 4.2`，把现有 4 份 TS 语言包转成 `locales/ui.yml`（保留 22 个命名空间和 key）。
- 组件内置文案通过 `rust_i18n::extend!(gpui_component)` 覆盖；应用文案用 `t!("todo.deleteConfirm", title = ...)`。
- 启动顺序：`rust_i18n::i18n!` → `extend!` → `gpui_kit::init`。
- 切换语言：`set_locale` + `cx.refresh_windows()`；菜单/缓存文案手动重建。
- 增加测试：4 个语言包的 key 集合一致；插值参数存在。
- 日期格式：不要依赖系统 locale（GPUI 不提供格式化）；在语言包中定义格式模板，月/日名称从 i18n 取。

### 4.8 主题、密度、字体

- 默认主题：基于 gpui-kit Default Light/Dark，自定义 `primary = #409EFF`，半径 8/12，字号 14/16。
- 跟随系统：`Theme::sync_system_appearance` + `window.observe_window_appearance`；`ThemeMode` 只有 Light/Dark，系统模式由观察结果映射。
- 主题色：通过 `Theme::update` 修改 `primary` 及相关 token；需验证派生色（hover/active）也更新，否则只改主色会导致对比度问题。
- 密度：定义 `Metrics { row_height, padding, font_size, gap }`；组件读取 `UiState.density`。不建议只改全局 font_size（会影响所有布局）。
- 字体：Windows DirectWrite、macOS CoreText、Linux fontconfig。中文需确保字体覆盖：
  - Windows：微软雅黑/等线；macOS：苹方；Linux：Noto Sans CJK。
  - 建议随包内置 **Noto Sans SC Regular/Medium**（OFL）兜底，启动时 `text_system().add_fonts()`。
- emoji 图标：保留现有 emoji；Linux 需 Noto Color Emoji，否则显示方框。Phase 4 评估是否改为内置 Lucide 图标。

### 4.9 快捷键与 Action

| 快捷键 | Action | 说明 |
|---|---|---|
| `Ctrl/Cmd+N` | `NewTodo` | 打开新建弹窗 |
| `Ctrl/Cmd+F` | `FocusSearch` | 聚焦搜索框 |
| `Ctrl/Cmd+B` | `ToggleSidebar` | 收起/展开侧边栏 |
| `Esc` | `CloseOverlay` | 关闭弹窗/Sheet/取消编辑 |
| `Enter` | `Submit` | 表单提交/步骤确认 |
| `Delete` | `DeleteSelected` | 删除选中任务（需确认） |

> 现有应用没有应用级快捷键；以上默认纳入本期，若不需要可移除。

---

## 5. 平台集成

| 能力 | 现状（Tauri） | 原生方案 | 风险 |
|---|---|---|---|
| 托盘图标/菜单 | `TrayIconBuilder` + `Menu` | `tray-icon` + `muda`；专用线程 + 事件通道 | 中：GPUI 无内置，Linux 依赖 GTK/AppIndicator |
| 全局快捷键 | `tauri-plugin-global-shortcut` | `global-hotkey`；解析 `CmdOrCtrl` | 中：macOS 主线程/X11 事件循环需验证 |
| 开机启动 | `winreg` / `auto-launch` | 复用同一套代码 | 低 |
| 隐藏到托盘 | `window.hide()` | Windows `ShowWindow(SW_HIDE)`；macOS `orderOut`；Linux 最小化兜底 | 中：GPUI 无 per-window hide |
| 文件对话框 | `plugin-dialog` | GPUI `prompt_for_paths` / `prompt_for_new_path` | 低；无扩展名过滤，需手动校验 |
| 打开附件 | `plugin-shell` | `opener` 或 `cx.open_with_system` | 低 |
| 剪贴板 | `navigator.clipboard` | `cx.write_to_clipboard` | 低 |
| 系统通知 | 无 | gpui-kit `Notification` + `SystemNotification` | 低；macOS 需打包 .app |
| 单实例 | 无 | `single-instance`（可选） | 低；建议加，避免双托盘/双写 |
| 自动更新 | 无 | 本期不做 | — |

### 5.1 托盘

- 菜单：显示 / 开机启动（复选）/ 退出。
- 左键单击、双击：显示并聚焦主窗口。
- 事件回调只发 `AppEvent::TrayShow/TrayQuit/TrayToggleAutolaunch`。
- Windows/macOS 优先；Linux 若 tray-icon 与 GPUI 事件循环冲突，则降级为“最小化到任务栏”，并在发布说明中标注。

### 5.2 全局快捷键

- 保留 `CmdOrCtrl+Shift+T` 默认值与现有格式说明。
- 解析器：`CmdOrCtrl` → macOS `Command`，其他 `Control`；再交给 `global-hotkey`。
- 注册失败（冲突/权限）→ toast + 保留旧快捷键。
- 触发 → `AppEvent::ToggleWindow`。

### 5.3 开机启动

- Windows 写 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`，值名 `RTodo`（与现状一致）。
- macOS/Linux 用 `auto-launch`。
- 失败时提示“可能需要管理员权限/密码”，并回滚开关状态。

### 5.4 关闭到托盘

- `window.on_window_should_close(cx, |...| -> bool)`：`Direct` 返回 true；`MinimizeToTray` 返回 false + 平台隐藏。
- 隐藏实现放 `rtodo-platform::window`：
  - Windows：`ShowWindow(hwnd, SW_HIDE)`；恢复 `SW_SHOW` + `SetForegroundWindow`。
  - macOS：`NSWindow.orderOut` / `makeKeyAndOrderFront`。
  - Linux：`window.minimize_window()` 兜底；X11 可尝试 `XUnmapWindow`，Wayland 不做。
- 设置改变时持久化到 `config.json`。
- 托盘“退出”调用 `cx.quit()`。

### 5.5 文件、剪贴板、通知

- 附件选择：`prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: true, prompt: Some(...) })`。
- 导出保存：`prompt_for_new_path(dir, Some("rtodo-export.zip"))`；手动校验 `.zip` 扩展名。
- 导入/数据目录：`prompt_for_paths`/`prompt_for_new_path`。
- 附件大小：`std::fs::metadata`，沿用 50MB 上限。
- 统计报告复制：`cx.write_to_clipboard(ClipboardItem::new_string(report))`。
- 迁移完成/失败：`Notification`；长时间任务用 in-app toast，切到后台用 `.system()`（可选）。

### 5.6 单实例（建议）

- 用 `single-instance` crate；第二次启动时激活已有窗口。
- 现状没有此能力，属于体验改进；如果时间紧可延后。

---

## 6. 数据兼容与迁移

### 6.1 路径保持不变

| 数据 | 路径 | 说明 |
|---|---|---|
| DB | Windows/macOS `%APPDATA%\rtodo\rtodo.db`；Linux `~/.local/share/rtodo/rtodo.db` | 与现状完全一致 |
| 附件 | 同目录 `attachments/` | 与现状一致 |
| 配置 | `%APPDATA%\com.rtodo.app\config.json`（Tauri app_config_dir） | 原生版复刻同一路径 |
| 日志 | `%LOCALAPPDATA%\rtodo\logs`（默认） | 保持 |
| 日志配置 | 旧：exe 同目录 `log-config.toml` | 新：用户配置目录；启动时只读回退旧路径 |

复刻 Tauri 配置目录时不要用 `directories::ProjectDirs` 猜，直接：

```rust
let config_dir = dirs::config_dir()?.join("com.rtodo.app");
```

### 6.2 Schema 与迁移

- 保持 7 张表、列名、类型、索引完全不变。
- 启动时执行同样的 `init_database` + `run_migrations`。
- 迁移前自动备份：`rtodo.db.bak-<timestamp>`（复制，不删除源）；迁移失败回滚。
- 新增索引（如 `todos(completed_at)`、`todo_tags(tag_id, todo_id)`）需先 `EXPLAIN` 验证，且通过 `CREATE INDEX IF NOT EXISTS` 不改变旧库语义。
- 修复 D-16（PRAGMA 在事务内无效）需单独 ADR + 旧库夹具测试。

### 6.3 设置迁移（已确认：不迁移主题/语言）

**决策：不导出 localStorage 中的主题、语言、主题色、密度、开发模式、全局快捷键、关闭行为。** 原生版首次启动使用默认值；用户重新选择即可。

**只保证笔记数据兼容：**

- 现有 `rtodo.db` 直接打开，任务、任务组、标签、步骤、附件记录全部保留。
- `attachments/` 目录原样可用。
- 旧版导出的 CSV/ZIP 包可继续导入。
- 不做 WebView2 LevelDB 解析，不发 Tauri 桥接版本。

`config.json` 新增字段（全部 `#[serde(default)]`，旧文件可读）：

```json
{
  "auto_launch": false,
  "close_behavior": "direct",
  "global_shortcut": null,
  "data_path": null,
  "ui": {
    "theme": "system",
    "language": "zh-CN",
    "density": "comfortable",
    "view_mode": "list",
    "accent": "#409EFF",
    "sidebar_collapsed": false
  }
}
```

> 注意：原生版首次启动时，旧版的 `global_shortcut` / `close_behavior` 仍在 `config.json` 中，会继续沿用；只有纯前端的主题/语言/密度等需要重设。

### 6.4 导入导出兼容

- 继续使用现有 ZIP 结构：`tables/*.csv` + `data/attachments/**`，CSV 列顺序不变。
- 用旧版导出的真实 ZIP 做夹具，导入后对比 7 张表内容与附件文件。
- 修复 D-11：导入前先校验包内必需表；在事务中导入；失败不删除现有数据。
- JSON 导入（`export_all_data`/`import_data`）当前无 UI 调用；原生版**只保留 CSV/ZIP 导入导出**，不暴露 JSON 导入，避免维护未使用路径。

### 6.5 `data_path` 修复（D-01/D-02）

原生版必须做到：

1. `AppPaths::resolve(config)` 读取 `data_path`；为空用默认目录。
2. DB、附件、导出临时目录全部走同一个根。
3. 切换路径：校验目标可写 → 备份 → `VACUUM INTO` 新库 → 复制附件 → 校验 → 关闭旧连接 → 更新配置 → **重启应用**（`cx.restart()`）。
4. 删除源数据前必须确认新库可打开且行数一致；默认保留源，提供“删除原数据”复选。
5. 首次启动若 `config.data_path` 指向的目录没有 `rtodo.db`，回退默认目录并提示（避免旧 bug 留下的无效配置导致空库）。

### 6.6 回滚

- 原生版与旧版共用同一数据目录，不能同时运行（SQLite WAL 可承受并发，但托盘/快捷键会冲突）。
- 发布前提供 `rtodo.db.bak-<timestamp>`；回滚只需装回旧版，数据仍在默认路径。
- 旧版 WebView 数据（localStorage）不回写；主题/语言可能需重设。

---

## 7. 实施路线

> 每个 Phase 结束都是一个 Gate；Gate 通过才进入下一阶段。每个 Phase 的产出都提交到 `rtodo2`，旧仓库保持只读参考。

### Phase 0：技术验证（1–2 天）

**目标：** 用最小程序验证所有“可能卡死”的能力。

- [ ] `cargo new` + `gpui-kit = "=0.12.0"`，打开 1000×760 窗口，显示中文。
- [ ] 中文 IME 输入（拼音候选、组合输入）在 `InputState` 中正常。
- [ ] 从后台线程读 SQLite，更新列表（`cx.spawn` + `background_spawn`）。
- [ ] `tray-icon` + `muda` 在 Windows 创建托盘、菜单、点击显示窗口。
- [ ] `global-hotkey` 注册 `CmdOrCtrl+Shift+T` 并触发事件。
- [ ] Windows 隐藏/恢复窗口（`ShowWindow`）。
- [ ] `#![windows_subsystem = "windows"]` + Inno Setup 最小安装包。
- [ ] 记录 `cargo tree`、冷启动时间、二进制大小。

**Gate 0：** 上述全部通过，或对失败项给出明确降级方案。产出 `docs/research/phase0-spike.md`。

> 本机首次 `cargo check gpui-kit` 曾出现 rustc ICE（`serde_core` build script 链接阶段），属于工具链/环境问题；Phase 0 第一件事是固定 Rust 版本并复现/排除。

### Phase 1：核心抽取 + 行为冻结（4–6 天）

- [ ] 建 workspace/crate 骨架。
- [ ] 迁入 A 级文件：models/pojo/db/export。
- [ ] 拆出 B 级：config、connection、logging（路径注入）。
- [ ] 把 55 个命令的业务逻辑抽成 `services/*`（同步函数，无 GPUI/Tauri）。
- [ ] `DbHandle` worker 线程 + `run` API。
- [ ] `tools/oracle`：用 `#[path]` 引用旧仓库纯模块，生成场景快照。
- [ ] 旧库夹具：v0.1.5 真实 DB、旧 ZIP、附件目录。

**Gate 1：** `cargo test` 全绿；oracle 场景 100% 一致（时间戳/ID 归一化）；旧库可打开并读出相同数据。

### Phase 1.5：核心缺陷修复（5–7 天）

> 先有 oracle 基线，再修；每项都要有 ADR、回归测试和变更说明。

- [ ] **D-01** `data_path` 真正参与 `AppPaths` 解析（DB/附件/导出统一根目录）
- [ ] **D-02** 迁移后关闭旧连接、校验新库、再切换；默认保留源数据
- [ ] **D-03** 备份路径改为 `with_file_name`，覆盖含点目录
- [ ] **D-04** 日期筛选 SQL 加括号，补组合筛选测试
- [ ] **D-05** `update_todo` 支持清空组/日期（显式 patch 语义）
- [ ] **D-06** 统计分桶改用本地时区（行为变更）
- [ ] **D-10** 列表关联批量加载，消除 N+1；必要时新增索引
- [ ] **D-11** 导入前校验包完整性，事务导入，失败不清空现有数据
- [ ] **D-12** 清空数据时删除附件物理文件（确认后）
- [ ] **D-13** 日志 reload 真正生效；配置移到用户配置目录
- [ ] **D-14** `close_behavior` 持久化到 `config.json`
- [ ] **D-15** 修复 `todo_tags` 迁移算法；已丢失的数据只记录、不伪造
- [ ] **D-16** 把 `PRAGMA foreign_keys` 移出事务，补旧库迁移测试
- [ ] **D-17** 统计明细加载 `group_info`
- [ ] **D-18** 删除死代码/死表引用（`export_history` 保留建表以兼容，但不使用）

**Gate 1.5：** 18 项全部有测试；oracle 基线中“有意变更”项用 `known-diffs` 记录；旧库迁移演练通过。

### Phase 2：应用外壳 + 设计系统（5–7 天）

- [ ] `main.rs`：`gpui_kit::application().with_assets(...).run` + `init` + `open_window`。
- [ ] TitleBar + 窗口最小尺寸 + `windows_subsystem`。
- [ ] `Workspace` 根视图、`Page` 切换、侧边栏（快速访问/组/标签/底部）。
- [ ] 主题（Light/Dark/System、#409EFF 主色）、密度、字体。
- [ ] i18n：4 语言 YAML、`set_locale`、组件文案覆盖。
- [ ] Toast/Dialog/Sheet 基础设施、错误展示。
- [ ] 空态/加载态/骨架。

**Gate 2：** 应用能启动、切换页面、切换主题/语言/密度；headless 测试覆盖导航与主题切换；无 panic。

### Phase 3：任务 MVP（8–10 天）

- [ ] 列表/卡片视图、虚拟列表、行组件。
- [ ] 搜索（防抖）、状态/优先级/组/标签/日期筛选、筛选面板、筛选计数。
- [ ] 新建任务弹窗（标题/描述/组/日期/优先级/标签/步骤）。
- [ ] 详情 Sheet 查看态 + 编辑态。
- [ ] 状态切换、星标、删除确认、步骤勾选/内联编辑。
- [ ] 统一 `FilterState`，修复 D-07/D-08；搜索加 200ms 防抖（D-09）。

**Gate 3：** 端到端流程 headless 测试通过；10,000 条任务滚动流畅；与旧版同库操作结果一致。

### Phase 4：任务组/标签/附件（5–7 天）

- [ ] 任务组/标签管理弹窗（名称、颜色、图标、随机、去重）。
- [ ] 侧边栏右键编辑、多选筛选。
- [ ] 附件选择、50MB 限制、去重、上传、打开、删除、下载（可选）。
- [ ] 附件物理文件清理策略。
- [ ] 组/标签删除确认与级联行为。

**Gate 4：** 附件文件与 DB 记录一致；删除组不删除任务；UI 测试覆盖。

### Phase 5：设置/数据/日志（6–8 天）

- [ ] 设置 5 页。
- [ ] 数据路径修复（D-01/D-02/D-03）+ 迁移进度 + `cx.restart()`。
- [ ] 导出/导入 ZIP + 旧包兼容 + 非破坏导入（D-11）。
- [ ] 清空数据（含附件文件，D-12）。
- [ ] 日志配置（reload、路径、滚动、压缩）。
- [ ] 关于页版本/技术栈。

**Gate 5：** 旧 ZIP 导入导出回归；迁移前后行数/附件数一致；日志配置重启后保留。

### Phase 6：统计与汇报（5–7 天）

- [ ] KPI 卡、按状态明细、`BarChart`、组完成度、标签使用。
- [ ] 日/周/月/自定义范围 + 组/标签筛选。
- [ ] 汇报文本生成 + 复制。
- [ ] 时区/分桶测试（D-06 已改为本地时区，按 ADR 记录差异）。

**Gate 6：** 与旧版同数据同范围统计一致（仅时区口径差异，已记录）。

### Phase 7：平台集成（5–7 天）

- [ ] 托盘（显示/开机启动/退出）。
- [ ] 全局快捷键（注册/注销/冲突）。
- [ ] 开机启动（注册表/auto-launch）。
- [ ] 关闭到托盘 + 平台隐藏（含 D-14 关闭行为持久化）。
- [ ] 单实例（可选）。
- [ ] 系统通知（可选）。

**Gate 7：** Windows 完整通过；macOS/Linux 冒烟；托盘与快捷键在打包后可用。

### Phase 8：打包/发布/切换（5–7 天）

- [ ] Windows Inno Setup；macOS .app/DMG；Linux .deb/tar.gz。
- [ ] CI：三平台 fmt/clippy/test/build；Linux 安装 Vulkan/Wayland 依赖；macOS 15 runner。
- [ ] 数据迁移演练：旧版→新版→回滚。
- [ ] Beta 与旧版并行验证（同库复制，避免同时运行）。
- [ ] 发布说明、已知限制、回滚步骤。
- [ ] 移除 Tauri/WebView/Node 依赖与旧构建脚本。

**Gate 8：** 安装包在干净 VM 上安装/升级/卸载；旧数据可用；性能达标；DoD 全部满足。

### 7.1 依赖关系

```
Phase 0 ──> Phase 1 ──> Phase 1.5 ──> Phase 2 ──> Phase 3 ──> Phase 4
                                              │
                                              ├──> Phase 5
                                              └──> Phase 6
Phase 7 可与 Phase 4/5/6 并行（平台层独立）
Phase 8 依赖 Phase 1–7 全部 Gate
```

### 7.2 里程碑

| 里程碑 | 内容 | 预计 |
|---|---|---|
| M0 | 技术验证通过 | 第 1 周 |
| M1 | 核心抽取 + oracle | 第 2 周 |
| M1.5 | 核心缺陷修复 | 第 3 周 |
| M2 | 外壳 + 设计系统 | 第 4 周 |
| M3 | 任务 MVP 可日常使用 | 第 5–6 周 |
| M4 | 组/标签/附件/设置/统计完整 | 第 9–10 周 |
| M5 | 平台能力 + 打包 | 第 11–12 周 |
| M6 | Beta / 切换 | 第 13 周 |

---

## 8. 测试与验收

### 8.1 核心 oracle（行为冻结）

在 `tools/oracle` 中用 `#[path]` 引入旧仓库纯模块，生成 JSON 快照：

- CRUD：create/list/get/update/delete/status。
- 筛选：组、标签（多选）、状态、优先级、关键词、日期范围、组合条件（覆盖 D-04）。
- 组/标签：创建、重名、删除级联、任务置空。
- 步骤：排序、toggle、更新、删除。
- 附件：上传（含 50MB 边界）、删除、路径、mime。
- 统计：day/week/month/custom、组/标签过滤、明细。
- 导入导出：旧 ZIP 导入、CSV 列顺序、附件解压。
- 迁移：旧 UUID schema、TEXT status schema、当前 schema。
- 配置：旧 config.json 读取、缺失字段默认值。

归一化：时间戳、自增 ID、UUID 文件名、绝对路径 → 占位符；其余逐字段比较。

### 8.2 UI headless 测试（gpui-kit test-support）

```rust
#[gpui_kit::test]
fn create_todo_flow(cx: &mut TestAppContext) { ... }
```

覆盖：

- 启动 → 首页 → 空态。
- 新建任务 → 列表出现 → 详情查看 → 编辑 → 删除。
- 状态切换、星标、步骤勾选。
- 搜索/筛选/清除。
- 语言/主题/密度切换。
- 设置页开关、数据路径对话框（用假 FilePicker）。
- 统计页渲染与复制（用假 Clipboard）。
- 错误提示（DB 失败注入）。

断言优先用 accessibility 树（label/role/bounds）与实体状态，不依赖像素截图。

### 8.3 兼容性夹具

- `fixtures/db/v0.1.5-default.db`（脱敏）。
- `fixtures/export/v0.1.5-export.zip`（含附件）。
- `fixtures/config/v0.1.5-config.json`。
- `fixtures/db/uuid-schema.db`、`text-status.db`（迁移测试）。

### 8.4 平台矩阵

| 平台 | 必测 |
|---|---|
| Windows 10/11 | 启动、输入法、托盘、快捷键、关闭到托盘、安装/卸载、通知 |
| macOS 15+ | 启动、中文、标题栏交通灯、托盘、快捷键、隐藏、.app 通知 |
| Ubuntu 24.04 | 启动、Vulkan、中文/emoji、托盘（或降级）、快捷键、.deb |

### 8.5 性能指标

| 指标 | 目标 |
|---|---|
| 冷启动 | < 1.5s（SSD） |
| 10,000 条任务首屏 | < 300ms |
| 滚动 | 稳定 60fps（120Hz 屏可 120fps） |
| 内存 | 空闲 < 150MB |
| 二进制 | Windows 安装包 < 40MB（含字体/图标） |
| DB 查询 | 首屏 ≤ 5 次查询（批量关联） |

### 8.6 Definition of Done

- [ ] 无 `tauri`/`tauri-plugin-*`/`@tauri-apps/*`/Vue/Node 依赖。
- [ ] `cargo fmt --check`、`cargo clippy -D warnings`、`cargo test` 全绿。
- [ ] oracle 100%、UI 流程测试全过。
- [ ] 旧库、旧 ZIP、旧 config 兼容。
- [ ] 三平台安装包可安装/启动；Windows 完整功能。
- [ ] 文档：README、构建说明、已知限制、回滚步骤。
- [ ] `docs/GPUI_FEATURE_MATRIX.md` 中阶段 2–7 的 ✅/⚠️ 项全部打勾。

---

## 9. 风险与缓解

| 风险 | 概率 | 影响 | 缓解 |
|---|---|---|---|
| GPUI 0.x API 变更 | 高 | 编译失败/返工 | 锁 `=0.12.0`，封装组件适配层，升级单独 PR |
| 托盘/全局快捷键与 GPUI 事件循环冲突 | 中 | 功能缺失 | Phase 0 验证；Linux 降级；平台层独立线程 |
| GPUI 无窗口隐藏 | 中 | 关闭到托盘不可用 | 平台 API 实现；Linux 用最小化兜底 |
| 中文/emoji 字体缺失 | 中 | 界面方块 | 内置 Noto Sans SC；Linux 提示安装 Noto Color Emoji |
| 中文 IME | 中 | 无法输入 | Phase 0 实测；必要时用 `EntityInputHandler` 定制 |
| macOS 15 最低版本 | 高 | 老用户无法升级 | 发布说明；或评估 GPUI Fast/旧版分支（不保证） |
| 数据路径/迁移缺陷 | 高 | 数据丢失 | 先备份、只读校验、不删源、重启切换 |
| 旧设置丢失 | 中 | 体验下降 | 桥接版本导出 localStorage |
| 导入包不兼容 | 中 | 用户数据无法恢复 | 旧包夹具回归；导入前校验 |
| 组件能力不足（多选/日期） | 低 | 需自研 | Combobox/DatePicker 已覆盖；不足则自研小组件 |
| 性能回归（N+1） | 中 | 大列表卡顿 | 批量查询 + 虚拟列表 |
| 打包/签名复杂 | 中 | 发布延期 | Phase 8 预留一周；先出 ZIP 内测 |

---

## 10. 成本估算

| 工作 | 新增/修改行数（估） | 人日（1 人） |
|---|---:|---:|
| 核心抽取 + 服务层 + oracle | +1,500（胶水/测试） | 8–10 |
| 核心缺陷修复（D-01…D-18）+ 回归 | +800 | 5–7 |
| 应用外壳/主题/i18n | +1,800 | 7–9 |
| Home/列表/筛选/详情/新建 | +3,500 | 15–18 |
| 组/标签/附件 | +1,200 | 6–8 |
| 设置/数据/日志 | +1,800 | 8–10 |
| 统计/汇报 | +1,000 | 5–7 |
| 平台层 | +1,000 | 6–8 |
| 打包/CI/测试/文档 | +1,500 | 8–10 |
| **合计** | **约 +13,800** | **68–87 人日** |

> 不含设计稿、法务/签名、用户支持。熟练 Rust + 已有 GPUI 经验的开发者取下限；首次接触 GPUI 取上限。

---

## 11. 决策状态

### 已确认（2026-12-03）

1. **D1 范围**：放弃移动端布局，只做桌面自适应。
2. **D2 平台**：Windows 10/11 首发，macOS 15+/Linux 随后。
3. **D3 托盘**：保留托盘与全局快捷键；Linux 接受“最小化”兜底。
4. **D4 缺陷修复**：本期修复全部 D-01…D-18。
5. **D5 设置迁移**：不导出主题/语言；只保证 DB、附件、ZIP 等笔记数据兼容。

### 按推荐值执行（如有异议请提出）

6. **D6 数据路径**：修复并真正生效（已包含在 D-01/D-02/D-03 中）。
7. **D7 主题色/密度**：保留。
8. **D8 分组树/拖拽**：本期保持扁平，v2 再做。
9. **D9 产品标识**：沿用 `com.rtodo.app` 与 “RTodo”；Beta 可用 “RTodo Next” 并行。
10. **D10 首个执行单元**：Phase 0 技术验证，然后 Phase 1 核心抽取。

详见 [GPUI_DECISIONS.md](./GPUI_DECISIONS.md)。

---

## 12. 下一步

D1–D5 已确认。建议按以下顺序开始：

1. 把 `GPUI_DECISIONS.md` 中对应 ADR 的状态更新为 `accepted (2026-12-03)`。
2. 在 `rtodo2` 建 workspace，执行 **Phase 0 技术验证**，产出 `docs/research/phase0-spike.md`。
3. Phase 0 通过后，锁定 `gpui-kit` 版本与 `Cargo.lock`，开始 **Phase 1 核心抽取**。
4. Phase 1 结束后先做 **Phase 1.5 缺陷修复**，再进入 UI。
5. 每个 Phase 结束提交 Gate 报告；Gate 不通过不进入下一阶段。

> 旧仓库 `F:\program\Rust\tauri\rtodo` 在切换完成前保持只读参考，不删除、不改动。
