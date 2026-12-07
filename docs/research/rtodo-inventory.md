# 旧项目代码盘点与复用评估

- 源项目：`F:\program\Rust\tauri\rtodo`
- 版本：v0.1.5（Cargo）/ 0.1.5（tauri.conf.json）
- 盘点日期：2026-12-03
- 用途：为 [GPUI 重构方案](../GPUI_MIGRATION_PLAN.md) 提供事实依据；所有路径均相对 `F:\program\Rust\tauri\rtodo`。

---

## 1. 规模

| 部分 | 文件数 | 行数 | 说明 |
|---|---:|---:|---|
| 前端 `frontend/src` | 53 | 13,857 | 26 个 `.vue`（8,453 行），其余 stores/composables/api/locales/types |
| 后端 `src-tauri/src` | 45 | 6,124 | 命令层 ~1.8k、数据层 ~3k、导出工具 864 |
| 测试 | 0 | 0 | 无 `#[test]`、无前端测试 |
| CI | 1 | — | `.github/workflows/build.yml`，只构建 |

技术栈：Tauri 2 + Vue 3.4 + Pinia + Vue Router + vue-i18n 9 + Element Plus 2.5 + Tailwind 3 + Vite 5；后端 rusqlite 0.30（bundled/backup）、tokio、chrono、uuid、tracing、zip/flate2/csv。

---

## 2. 前端结构

### 2.1 文件清单（按目录）

```
frontend/src/
├── App.vue                     # 布局切换、主题初始化、右键/DevTools 拦截
├── main.ts
├── router/index.ts             # / /stats /settings /about
├── api/tauri.ts                # 55 个 invoke 封装
├── stores/{ui,todo,group,tag,index}.ts
├── composables/{useLayout,useTodoList,useTodoFilters}.ts
├── views/
│   ├── HomeView.vue / StatsView.vue / SettingsView.vue / AboutView.vue
│   ├── desktop/{DesktopHomeView,DesktopSettingsView,DesktopStatsView}.vue
│   └── mobile/{MobileHomeView,MobileSettingsView,MobileStatsView}.vue
├── components/
│   ├── layout/desktop/{DesktopMainLayout,DesktopHeader,DesktopSidebar}.vue
│   ├── layout/mobile/{MobileMainLayout,MobileTopBar,MobileNav,MobileDrawer}.vue
│   ├── todo/{CreateTodoDialog,TodoDetailPanel}.vue
│   ├── group/GroupManageDialog.vue
│   ├── tag/{TagCreateDialog,TagManageDialog}.vue
│   ├── common/{ColorPicker,IconPicker}.vue
│   └── icon/logo.vue
├── locales/{index,zh-CN,zh-TW,en-US,ja-JP}.ts
├── config/{colors,icons}.ts
├── types/{index,filters}.ts
├── utils/{device,priority-helpers,tauri-helpers}.ts
├── constants/delays.ts
└── assets/styles/main.css
```

### 2.2 页面与交互要点

| 页面 | 文件 | 主要行为 |
|---|---|---|
| 主布局 | `components/layout/desktop/DesktopMainLayout.vue` | Sidebar + Header + router-view + CreateDialog |
| 侧边栏 | `DesktopSidebar.vue` | 240/60px 折叠；快速访问 6 项；组扁平列表（多选）；标签 chips（多选）；右键编辑；底部统计/设置 |
| 顶栏 | `DesktopHeader.vue` | 搜索（无防抖）、筛选 Popover（状态/优先级/组/标签/日期）、列表/卡片、新建；设置/统计页隐藏 |
| 任务列表 | `views/desktop/DesktopHomeView.vue` | 列表/卡片；勾选、优先级、描述截断、日期/附件/组/标签、展开步骤、星标、编辑、删除；详情抽屉 40% |
| 任务详情 | `components/todo/TodoDetailPanel.vue` | 查看态 + 编辑态；步骤本地编辑；附件选择/上传/删除；保存流水线 |
| 新建任务 | `components/todo/CreateTodoDialog.vue` | 桌面 550px / 移动全屏；字段；步骤；附件；提交 |
| 组管理 | `components/group/GroupManageDialog.vue` | 名称 1–20、图标、颜色、随机、删除 |
| 标签管理 | `components/tag/TagCreateDialog.vue` | 名称 1–15、颜色、删除；`TagManageDialog` 未被引用 |
| 设置 | `views/desktop/DesktopSettingsView.vue` | 应用/快捷键/数据/日志/关于 5 页；数据路径迁移进度 |
| 统计 | `views/desktop/DesktopStatsView.vue` | 仪表盘（KPI/明细/柱状图/组进度/标签）+ 汇报（文本/复制） |

### 2.3 状态与持久化

**Pinia stores**

| Store | 关键状态 | 后端调用 |
|---|---|---|
| `ui` | sidebar、viewMode、density、theme、language、themeColor、developerMode、globalShortcut、closeBehavior、selectedTodoId、dialog 状态 | `set_global_shortcut`、`set_close_behavior` |
| `todo` | todos、currentTodo、loading/error、filterGroupIds/TagIds/Status/Priority/Search/StartDate/EndDate、isOverdueView/isTodoView | Todo/Step/Attachment/Stats 命令 |
| `group` | groups/loading/error | `get/create/update/delete_task_group` |
| `tag` | tags/loading/error | `get/create/update/delete_tag` |

**localStorage（7 项）**：`rtodo-theme`、`rtodo-language`、`rtodo-theme-color`、`rtodo-developer-mode`、`rtodo-density-mode`、`rtodo-global-shortcut`、`rtodo-close-behavior`。

**后端配置**：`config.json` 的 `auto_launch`、`close_behavior`、`global_shortcut`、`data_path`（其中 `data_path` 实际未被 DB 使用）。

### 2.4 前端已知问题（与重构相关）

| 问题 | 位置 |
|---|---|
| 优先级“紧急”筛选传 2，实际值 3 | `DesktopHeader.vue:66`、`MobileTopBar.vue:60,88` |
| 标签筛选只取第一个 id | `DesktopHeader.vue:277-279` |
| `filterPriority` 未从 store 导出 | `stores/todo.ts:338-377` |
| 搜索无防抖，每次击键 invoke | `DesktopHeader.vue:254-256` |
| `MobileTopBar` 读取不存在的 `filterGroupId/filterTagId` | `MobileTopBar.vue:47-95` |
| 统计明细用 `task.group`，类型是 `group_info` | `DesktopStatsView.vue:128,148,168` |
| 自定义日期分支少 `.value` | `DesktopStatsView.vue:474` |
| 设置页 `onUnmounted` 写在 `onMounted` 内 | `DesktopSettingsView.vue:875-878` |
| 移动抽屉删除只 `console.log` | `MobileDrawer.vue:287-289` |
| 主题初始化重复 | `App.vue:32-38` 与 `stores/ui.ts:53-62` |
| `TagManageDialog` 死代码 | 未被任何视图引用 |

---

## 3. 后端结构

### 3.1 模块与 Tauri 耦合

| 文件 | 行数 | 职责 | Tauri 耦合 |
|---|---:|---|---|
| `main.rs` | 393 | 入口、插件、托盘、菜单、快捷键、关闭行为、命令注册 | 重 |
| `config.rs` | 115 | `config.json` 读写 | 轻（`AppHandle` 取路径） |
| `logging.rs` | 500 | tracing、滚动、压缩、文件列表 | 无 |
| `commands/mod.rs` | 13 | 导出 | 无 |
| `commands/todo_commands.rs` | 208 | 任务 CRUD | 重（`State`/属性） |
| `commands/group_commands.rs` | 84 | 组 CRUD | 重 |
| `commands/tag_commands.rs` | 76 | 标签 CRUD | 重 |
| `commands/step_commands.rs` | 89 | 步骤 CRUD | 重 |
| `commands/attachment_commands.rs` | 218 | 附件上传/删除/打开/下载 | 重（`AppHandle` + shell） |
| `commands/stats_commands.rs` | 61 | 统计 | 重（仅 `State`） |
| `commands/data_path_commands.rs` | 417 | 数据路径/迁移 | 重（`AppHandle`/`emit`） |
| `commands/data_manager_command.rs` | 186 | JSON/CSV-ZIP 导入导出/清空 | 轻（`State`） |
| `commands/app_commands.rs` | 296 | 快捷键/窗口/关闭/开机启动/托盘 | 极重 |
| `commands/log_commands.rs` | 188 | 日志配置 | 中（`State`/未用 `AppHandle`） |
| `database/mod.rs` | 48 | 单连接管理器 | 无 |
| `database/connection.rs` | 73 | 连接 + PRAGMA + 路径 | 无 |
| `database/schema.rs` | 152 | 建表/索引 | 无 |
| `database/migrations/mod.rs` | 481 | UUID→INTEGER、TEXT status→INTEGER | 无 |
| `database/repositories/*` | 1,728 | 7 个仓库 | 无 |
| `models/*` | 235 | 实体/常量/导出结构 | 无 |
| `pojo/request/*` | 235 | 请求 DTO | 无 |
| `utils/data_export.rs` | 864 | CSV/ZIP/附件 | 无 |
| `utils/mod.rs` | 16 | `now_timestamp`/`new_uuid`（未被调用） | 无 |

### 3.2 数据库

- 连接：`Database { conn: Arc<tokio::sync::Mutex<DbConnection>> }`；**单连接**，所有操作串行。
- PRAGMA：`journal_mode=WAL`、`synchronous=NORMAL`、`cache_size=-64000`、`foreign_keys=ON`、`temp_store=MEMORY`。
- 启动：`Database::new()` → `init_database()` → `run_migrations()`。
- 无版本号机制；迁移用 `typeof(col)` 探测。
- 时间戳：`Utc::now().timestamp_millis()`。

**表**

| 表 | 关键列/索引 |
|---|---|
| `task_groups` | id, name, parent_id, icon, color, sort_order, created_at, updated_at；`idx_task_groups_parent`；parent FK CASCADE |
| `tags` | id, name UNIQUE, color, created_at |
| `todos` | id, title, description, status INTEGER, priority, group_id, assignee, start_date, due_date, completed_at, created_at, updated_at；`idx_todos_group/status/due_date` |
| `todo_tags` | (todo_id, tag_id) PK；两个 CASCADE；两个索引 |
| `todo_steps` | id, todo_id, title, is_completed, sort_order, created_at；CASCADE |
| `attachments` | id, todo_id, name, file_path, file_size, mime_type, created_at；CASCADE |
| `export_history` | id, version, exported_at, file_path（全项目未使用） |

**路径**

| 数据 | 路径 |
|---|---|
| DB | Windows/macOS `dirs::config_dir()/rtodo/rtodo.db`；Linux `dirs::data_local_dir()/rtodo/rtodo.db` |
| 附件 | 同目录 `attachments/` |
| 配置 | Tauri `app_config_dir()` → Windows `%APPDATA%\com.rtodo.app\config.json` |
| 日志 | 默认 `%LOCALAPPDATA%\rtodo\logs` |
| 日志配置 | 可执行文件同目录 `log-config.toml` |

### 3.3 全部 55 个命令

> 统一签名：`Result<T, String>`；均 `async`；通过 `State<'_, Database>` 取连接。这里列出核心签名与调用。

**Todo（6）**

| 命令 | 参数 | 返回 | 说明 |
|---|---|---|---|
| `get_todos` | `payload: GetTodosRequest` | `Vec<Todo>` | `list_with_filters`；`group_ids` 优先，否则 `group_id` |
| `get_todo` | `id: i64` | `Todo` | 找不到 → `Todo not found: {id}` |
| `create_todo` | `payload: CreateTodoRequest` | `Todo` | `priority.unwrap_or(0)`；不收 assignee |
| `update_todo` | `payload: UpdateTodoRequest` | `Todo` | 日期/组无法置空（D-05） |
| `delete_todo` | `id: i64` | `()` | 级联删关联行；不删附件文件 |
| `update_todo_status` | `payload: UpdateTodoStatusRequest` | `Todo` | Done 写 `completed_at`，否则 NULL |

**Group（4）**：`get_task_groups` → `Vec<TaskGroup>`；`create/update_task_group` → `TaskGroup`；`delete_task_group` → `()`（先把 todos.group_id 置 NULL）。

**Tag（4）**：`get_tags`；`create/update_tag`；`delete_tag`（先删关联）。

**Step（5）**：`get_todo_steps(todo_id)`；`create_step(payload)` → 自动 `MAX(sort_order)+10`；`toggle_step(id)`；`update_step(payload)`（只改 title）；`delete_step(id)`。

**Attachment（5）**：`get_attachments(todo_id)`；`upload_attachment(todo_id, file_path, file_name)`（50MB、复制到 `attachments/<uuid>.<ext>`、mime_guess）；`delete_attachment(id)`（删库+删文件）；`open_attachment(attachment_id)`（`shell().open`）；`download_attachment(payload)`（复制到目标路径）。

**Stats（3）**：`get_stats(payload)`；`get_stats_by_date(payload)`（day/week/month/custom）；`get_stats_with_details(payload)`（不加载关联）。

**DataPath（5）**：`get_data_path()`；`check_directory_empty(path)`；`set_data_path(newPath)`（只写配置）；`reset_data_path()`；`migrate_data(payload)`（VACUUM + 复制附件 + 事件；不重开连接）。

**DataManager（5）**：`export_all_data()` → `ExportData`；`import_data(data)`（不导入 steps/attachments）；`export_data_as_csv(file_path)`（6 CSV + ZIP + 附件）；`import_data_from_csv(file_path)`（先 DELETE 关联表）；`clear_all_data()`（删 6 表行，不删附件文件）。

**App（10）**：`set_global_shortcut`、`get_global_shortcut`、`toggle_window_visibility`、`show_window`、`hide_window`、`set_close_behavior`、`get_close_behavior`、`set_auto_launch`、`get_auto_launch`、`toggle_auto_launch`。

**Log（8）**：`get_log_config`、`set_log_level`、`set_log_directory`、`set_log_rolling`、`set_log_compress`、`set_log_retention_days`、`get_log_files`、`compress_logs`。

### 3.4 领域逻辑位置

| 逻辑 | 位置 |
|---|---|
| 过滤/排序 | `database/repositories/todo_repo.rs:16-165`、`460-600` |
| 关联加载（N+1） | `todo_repo.rs:619-728` |
| 统计分桶 | `database/repositories/stats_repo.rs:117-196` |
| 导出/导入 | `database/repositories/data_repo.rs`、`utils/data_export.rs` |
| 附件文件 | `commands/attachment_commands.rs:34-218` |
| 数据迁移 | `commands/data_path_commands.rs:146-399`、`copy_dir_recursive:402` |
| 日志滚动/压缩 | `logging.rs:182-500` |
| 配置读写 | `config.rs:49-115` |

### 3.5 平台集成

| 能力 | 位置 | crate |
|---|---|---|
| 托盘/菜单 | `main.rs:174-302` | `tauri` tray-icon、`tauri::menu` |
| 全局快捷键 | `main.rs:104-121,149-157`；`app_commands.rs:56-98` | `tauri-plugin-global-shortcut` |
| 开机启动 | `app_commands.rs:191-237`；`main.rs:43-86` | `winreg` / `auto-launch` |
| 关闭到托盘 | `main.rs:364-390` | `tauri::WindowEvent` |
| 打开附件 | `attachment_commands.rs:182` | `tauri-plugin-shell` |
| 错误弹窗 | `main.rs:288` | `tauri-plugin-dialog` |
| 文件选择 | 前端 `plugin-dialog` | `@tauri-apps/plugin-dialog` |
| 事件 | `migrate-progress` 7 处；`autolaunch-changed` 2 处 | `emit` |

### 3.6 线程/异步

- `#[tokio::main]`；DB 用 `tokio::sync::Mutex`；rusqlite 同步调用直接在 async 命令中。
- 无 `spawn_blocking`。
- `std::sync::Mutex` 用于 `AppState`/`AppConfig`/`LogState`；`tokio::sync::RwLock` 用于 `LogReloadHandle`。
- `export_data_as_csv` 全程持 DB 锁；`import_data_from_csv` 解压附件时仍持锁。
- 背景线程只有 `tracing_appender` 写日志；无定时压缩。

---

## 4. 复用分级（逐文件）

### A. 原样迁入 `rtodo-core`

| 文件 | 行数 | 备注 |
|---|---:|---|
| `models/**` | 235 | serde 实体 |
| `pojo/**` | 235 | 请求 DTO |
| `utils/data_export.rs` | 864 | CSV/ZIP/附件 |
| `database/schema.rs` | 152 | 纯 SQL |
| `database/migrations/mod.rs` | 481 | 建议修 D-16/D-15 |
| `database/repositories/*` | 1,728 | 建议修 D-04/D-17 |
| `logging.rs` | 500 | 建议修 D-13 |

### B. 小改迁入

| 文件 | 改法 |
|---|---|
| `config.rs` | `config_path(&AppHandle)` → `config_path(base: &Path)`；`load/save` 去 `AppHandle` |
| `database/connection.rs` | `get_data_dir()` 接受根目录；接入 `data_path` |
| `database/mod.rs` | 改为 `DbHandle` worker 线程（ADR-004） |
| `commands/data_manager_command.rs` | 逻辑搬到 `services/export` |
| `commands/attachment_commands.rs` | 逻辑搬到 `services/attachments`，`open` 用 `opener` |
| `commands/data_path_commands.rs` | 逻辑搬到 `services/migration`，去掉 `emit` |
| `commands/log_commands.rs` | 搬到 `logging` 更新函数 |

### C. 重写

| 文件 | 原因 |
|---|---|
| `main.rs` | Tauri Builder/插件/托盘/命令注册 |
| `commands/*` 薄壳 | `#[tauri::command]` + `State` |
| `commands/app_commands.rs` | 窗口/托盘/快捷键/注册表 |
| `build.rs` | `tauri_build::build()` |

### D. 删除

`tauri.conf.json`、`capabilities/`、`gen/schemas/`、`frontend/`、`node_modules/`、`build/`（Python 打包）、`build-cli.py`、`.github` 中 Tauri 构建步骤。

---

## 5. Tauri API → 原生替代

| Tauri | 用途 | 原生 |
|---|---|---|
| `Builder/plugin/setup/invoke_handler/run` | 生命周期 | `gpui_kit::application().run` |
| `#[tauri::command]` + `generate_handler!` | IPC | 普通服务函数 |
| `State<Database/AppState/LogState>` | 注入 | `AppServices`/GPUI Global |
| `AppHandle` | 万能句柄 | 路径用 `dirs`；状态用 `Arc`；事件用通道 |
| `app_config_dir()` | 配置目录 | `dirs::config_dir()/com.rtodo.app` |
| `product_name` | 开机启动名 | 常量 `"RTodo"` |
| `Window` show/hide/focus | 窗口 | `activate_window`、`minimize_window`；隐藏用平台 API |
| `CloseRequested` + `prevent_close` | 关闭到托盘 | `on_window_should_close` + 隐藏 |
| `TrayIconBuilder` | 托盘 | `tray-icon` + `muda` |
| `tauri-plugin-global-shortcut` | 快捷键 | `global-hotkey` |
| `DialogExt` | 弹窗 | `open_alert_dialog` / `rfd` |
| `shell().open` | 打开附件 | `opener` |
| `emit` | 后端→前端 | `AppEvent` 通道 |
| `async_runtime::spawn` | 异步 | `cx.background_spawn` |
| `run_on_main_thread` | 主线程 | GPUI 主线程 update |
| `app.exit(0)` | 退出 | `cx.quit()` |
| `include_image!` | 托盘图 | `include_bytes!` + image |

---

## 6. 测试/构建现状

- 测试：0。
- `build.rs`：`tauri_build::build()`。
- 打包：`build-cli.py` → `build/build.py` → 平台脚本，全部以 `cargo tauri build` 为核心；`build/configs/version.json` 仍写 0.1.0（与 Cargo 0.1.5 不一致）。
- CI：`.github/workflows/build.yml` 4 个矩阵目标，`cargo tauri build`，无测试；Linux 依赖 WebKitGTK。
- 图标：`src-tauri/icons/*`、`tray-icon.png` 可复用。

---

## 7. 复用结论

- **可复用代码约 5,000+ 行**（A+B 级），主要集中在数据层与导出。
- **必须重写约 2,000 行**（命令壳 + main + 平台）。
- **需要新写约 8,000–10,000 行 UI**。
- 旧项目作为 **oracle / 参考实现** 保留；新项目建议放在 `rtodo2`，避免边改边迁。
