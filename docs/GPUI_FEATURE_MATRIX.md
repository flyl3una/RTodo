# RTodo 功能映射矩阵（Vue/Element Plus → GPUI）

- 对应方案：[GPUI_MIGRATION_PLAN.md](./GPUI_MIGRATION_PLAN.md)
- 基线：`F:\program\Rust\tauri\rtodo` v0.1.5
- 状态标记：✅ 对等 / 🔁 改写 / ➕ 新增 / ⚠️ 行为变化 / ❌ 不做

> 本表用于逐项验收。阶段 2–7 的 ✅/⚠️ 项在对应 Phase 完成并打勾；未标阶段或标 “—” 的项可延后。

---

## 1. 应用外壳

| # | 功能 | 现状（文件） | 原生实现 | 阶段 | 对等性 |
|---|---|---|---|---|---|
| 1.1 | 主窗口 1000×760，最小 800×560 | `tauri.conf.json:12-22` | `WindowOptions { window_bounds, window_min_size }` | 2 | ✅ |
| 1.2 | 自绘标题栏 | 无（系统标题栏） | `TitleBar` + `TitleBar::window_options()` | 2 | ➕ 视觉变化 |
| 1.3 | 窗口标题 “RTodo” | `tauri.conf.json:14` | `window.set_window_title("RTodo")` | 2 | ✅ |
| 1.4 | Windows release 隐藏控制台 | `main.rs:5` | `#![windows_subsystem = "windows"]` | 8 | ✅ |
| 1.5 | 单实例 | 无 | `single-instance`（可选） | 7 | ➕ |
| 1.6 | 路由 `/` `/stats` `/settings` `/about` | `router/index.ts` | `Page` 枚举；About 并入 Settings | 2 | ✅/🔁 |
| 1.7 | 桌面/移动布局切换 | `App.vue:25-27`、`device.ts` | 删除移动布局；<900px 自适应 | 2 | ❌ 移动端 |
| 1.8 | 右键/DevTools 拦截 | `App.vue:54-81` | 不再需要（无 webview） | 2 | ❌ 删除 |

---

## 2. 侧边栏

| # | 功能 | 现状 | 原生实现 | 阶段 | 备注 |
|---|---|---|---|---|---|
| 2.1 | 240px / 60px 折叠 | `DesktopSidebar.vue:295-307` | `Sidebar::collapsible(true).collapsed(bool).width(240/60)` | 2 | ✅ |
| 2.2 | Logo + 点击折叠 | `DesktopSidebar.vue:4-15` | `SidebarHeader` 点击 `ToggleSidebar` | 2 | ✅ |
| 2.3 | 快速访问 6 项：待办/所有/重要/紧急/已完成/滞后 | `DesktopSidebar.vue:23-78` | `SidebarGroup` + `SidebarMenuItem`，`active` 高亮 | 3 | ✅ |
| 2.4 | 折叠态仅图标 + tooltip | `DesktopSidebar.vue:80-135` | `SidebarMenuItem.icon + tooltip` | 3 | ✅ |
| 2.5 | 快速访问与组/标签组合筛选 | `useTodoFilters.ts:64-136` | `FilterState.base_view + group_ids/tag_ids` | 3 | ✅ |
| 2.6 | 任务组扁平列表 | `DesktopSidebar.vue:146-160` | `SidebarMenu` 动态 items | 4 | ✅ 扁平 |
| 2.7 | 组点击多选筛选 | `useTodoFilters.ts:138-199` | `FilterState.group_ids` 切换 | 4 | ✅ |
| 2.8 | 组右键编辑 | `DesktopSidebar.vue:154` | `SidebarMenuItem.context_menu` 或 `PopupMenu` | 4 | ✅ |
| 2.9 | 添加组 | `DesktopSidebar.vue:142-144` | GroupDialog | 4 | ✅ |
| 2.10 | 标签彩色 chips、多选、右键编辑 | `DesktopSidebar.vue:164-189` | 自定义 `TagChip` + context menu | 4 | ✅ |
| 2.11 | 无标签空态 + 添加 | `DesktopSidebar.vue:185-188` | `Empty` + Button | 4 | ✅ |
| 2.12 | 底部统计/设置入口 | `DesktopSidebar.vue:193-202` | `SidebarFooter` | 2 | ✅ |
| 2.13 | 组树形嵌套/拖拽排序 | 未实现（后端有 `parent_id`） | 本期保持扁平；`Tree` 留待 v2 | — | ❌ 本期 |

---

## 3. 顶部工具栏

| # | 功能 | 现状 | 原生实现 | 阶段 | 备注 |
|---|---|---|---|---|---|
| 3.1 | 折叠按钮 | `DesktopHeader.vue:4-8` | Button `ToggleSidebar` | 3 | ✅ |
| 3.2 | 搜索框（无防抖） | `DesktopHeader.vue:10-17` | `InputState` + 200ms 防抖 | 3 | ⚠️ 加防抖 |
| 3.3 | 筛选面板 Popover | `DesktopHeader.vue:18-159` | `Popover` + Form | 3 | ✅ |
| 3.4 | 状态单选 | 同上 | `Select` | 3 | ✅ |
| 3.5 | 优先级单选（现状传 2，bug） | 同上 `:66` | `Select` 0/1/3 | 3 | ⚠️ 修复 |
| 3.6 | 任务组单选 | 同上 | `Select` | 3 | ⚠️ 与侧边栏统一多选？见 D8 |
| 3.7 | 标签多选（现状只取第一个） | 同上 `:94-121,277-279` | `Combobox.multiple(true)` | 3 | ⚠️ 修复 |
| 3.8 | 开始/结束日期 | 同上 | `DatePicker` | 3 | ✅ |
| 3.9 | 重置筛选 | 同上 | Button | 3 | ✅ |
| 3.10 | 活跃筛选数量 Badge | 同上 `:29-34` | `Badge` | 3 | ✅ |
| 3.11 | 列表/卡片切换 | `DesktopHeader.vue:163-178` | `ToggleGroup`/`TabBar` | 3 | ✅ |
| 3.12 | 新建任务按钮 | 同上 `:182-188` | Button `NewTodo` | 3 | ✅ |
| 3.13 | 设置/统计页隐藏工具栏 | `DesktopHeader.vue:2` | `Page != Home` 时不渲染 | 2 | ✅ |

---

## 4. 任务列表（列表视图）

| # | 功能 | 现状 | 原生实现 | 阶段 | 备注 |
|---|---|---|---|---|---|
| 4.1 | 全量 v-for 渲染 | `DesktopHomeView.vue:4-109` | `List` + `ListDelegate` 虚拟化 | 3 | ➕ 性能 |
| 4.2 | 完成勾选 | 同上 `:13-17` | `Checkbox` → `update_status` | 3 | ✅ |
| 4.3 | 优先级 Tag（>0） | 同上 `:20-27` | `Tag` | 3 | ✅ |
| 4.4 | 标题、完成删除线、降透明度 | 同上 CSS `:323-330` | `.line_through()` + opacity | 3 | ✅ |
| 4.5 | 描述 2 行截断 | CSS `-webkit-line-clamp` | `.line_clamp(2)`/手动截断 | 3 | ⚠️ 需确认 API |
| 4.6 | 开始/截止时间、逾期红字 + 标签 | 同上 `:34-42` | 文本 + `Tag` + danger 色 | 3 | ✅ |
| 4.7 | 附件数量指示 | 同上 `:43-46` | Icon + 数字 | 4 | ✅ |
| 4.8 | 任务组 Tag | 同上 `:47-54` | `Tag` | 4 | ✅ |
| 4.9 | 标签彩色 chips | 同上 `:55-62` | `TagChip` | 4 | ✅ |
| 4.10 | 展开步骤按钮 | 同上 `:67-73` | Button + `expanded` set | 3 | ✅ |
| 4.11 | 星标（priority 0→1→3→0） | `useTodoList.ts:55-66` | Button + `cycle_priority` | 3 | ✅ |
| 4.12 | 编辑（进入详情编辑态） | 同上 `:123-127` | 打开 Sheet + `edit_mode` | 3 | ✅ |
| 4.13 | 删除（确认框） | 同上 `:129-154` | `open_alert_dialog` + service | 3 | ✅ |
| 4.14 | 内联步骤展开/勾选 | 同上 `:95-107` | 自定义步骤列表 | 3 | ✅ |
| 4.15 | 空态 `el-empty` | `DesktopHomeView.vue:231-234` | `Empty` | 3 | ✅ |
| 4.16 | 加载骨架 | 同上 `:237-239` | `Skeleton` | 3 | ✅ |
| 4.17 | 详情抽屉 40% 右侧 | 同上 `:242-257` | `open_sheet_at(Right)`, 420px, resizable | 3 | ✅ |
| 4.18 | 卡片视图 | 同上 `:112-228` | flex-wrap 卡片 | 3 | ✅ |
| 4.19 | 卡片描述 3 行、标签最多 3 个 +N | 同上 | 自定义 | 3 | ✅ |
| 4.20 | 紧凑密度 | CSS `[data-density]` | `Metrics` | 3 | ✅ |
| 4.21 | 无排序/分页/虚拟滚动 | — | 虚拟滚动为新增；排序仍固定 | 3 | ➕ |

---

## 5. 任务详情 Sheet

| # | 功能 | 现状 | 原生实现 | 阶段 | 备注 |
|---|---|---|---|---|---|
| 5.1 | 查看态头部：勾选/标题/星标/编辑/删除 | `TodoDetailPanel.vue:229-244` | 自定义 header | 3 | ✅ |
| 5.2 | 状态/优先级 Tag | 同上 `:246-253` | `Tag` | 3 | ✅ |
| 5.3 | 描述 `pre-wrap` | 同上 `:255-258` | `TextView`/多行文本 | 3 | ✅ |
| 5.4 | 开始/截止时间 | 同上 `:260-272` | 文本 | 3 | ✅ |
| 5.5 | 标签 chips | 同上 `:274-286` | `TagChip` | 4 | ✅ |
| 5.6 | 步骤列表勾选 | 同上 `:288-311` | `Checkbox` + service | 3 | ✅ |
| 5.7 | 附件列表点击打开 | 同上 `:313-335` | Button + `Opener` | 4 | ✅ |
| 5.8 | 编辑：标题必填 | 同上 `:10-12,402-406` | `Input` + validation | 3 | ✅ |
| 5.9 | 描述多行 | 同上 `:14-21` | `Textarea` | 3 | ✅ |
| 5.10 | 状态/组/优先级/日期/标签 | 同上 `:23-95` | Select/Combobox/DatePicker | 3 | ✅ |
| 5.11 | 步骤本地新增/编辑/删除 | 同上 `:97-182` | 本地 `Vec<StepDraft>` | 3 | ✅ |
| 5.12 | 附件本地选择/去重/50MB | 同上 `:184-214` | `FilePicker` + metadata | 4 | ✅ |
| 5.13 | 保存按钮 `hasChanges` | 同上 `:216-226` | 比较草稿 | 3 | ✅ |
| 5.14 | 串行保存主任务/步骤/附件 | 同上 `:569-669` | 服务调用；建议批量事务 | 3 | ⚠️ 行为优化 |
| 5.15 | 编辑后刷新列表/详情 | `useTodoList.ts:99-121` | 重新查询 + notify | 3 | ✅ |
| 5.16 | 删除任务 | `TodoDetailPanel.vue:899-915` | 确认 + service | 3 | ✅ |

---

## 6. 新建任务弹窗

| # | 功能 | 现状 | 原生实现 | 阶段 | 备注 |
|---|---|---|---|---|---|
| 6.1 | 桌面 550px 弹窗 / 移动全屏 | `CreateTodoDialog.vue:3-10` | `Dialog`；移动删除 | 3 | ✅ |
| 6.2 | 标题必填、Enter 提交 | 同上 `:24` | `Input` + `Submit` action | 3 | ✅ |
| 6.3 | 描述/组/开始/截止/优先级/标签 | 同上 `:20-101` | 同详情编辑 | 3 | ✅ |
| 6.4 | 子步骤动态列表 | 同上 `:104-120` | 本地草稿 | 3 | ✅ |
| 6.5 | 附件多选/50MB/去重/待上传 | 同上 `:122-137` | `FilePicker` | 4 | ✅ |
| 6.6 | 提交：create → steps → attachments | 同上 `:453-517` | service 串行；建议批量 | 3 | ⚠️ |
| 6.7 | 用当前筛选预填组/标签 | 同上 `:536-556` | `FilterState` 传入 | 3 | ✅ |
| 6.8 | 仅标题必填 | 同上 `:363-367` | 同 | 3 | ✅ |

---

## 7. 任务组 / 标签

| # | 功能 | 现状 | 原生实现 | 阶段 | 备注 |
|---|---|---|---|---|---|
| 7.1 | 组名称 1–20 | `GroupManageDialog.vue:146-151` | Input + validation | 4 | ✅ |
| 7.2 | 图标选择（emoji 12 类） | `IconPicker.vue` / `config/icons.ts` | 自定义 grid + 分类 | 4 | ⚠️ 字体 |
| 7.3 | 颜色选择（19 色系 × 8 阶 + 随机） | `ColorPicker.vue` / `config/colors.ts` | `ColorPicker` + 预设色板 | 4 | ✅ |
| 7.4 | 随机图标/颜色去重 | 同上 | 同逻辑 | 4 | ✅ |
| 7.5 | 编辑/删除组 | `GroupManageDialog.vue:206-267` | service + 确认 | 4 | ✅ |
| 7.6 | 标签名称 1–15、颜色 | `TagCreateDialog.vue:125-130` | 同 | 4 | ✅ |
| 7.7 | 标签编辑/删除 | 同上 `:203-229` | 同 | 4 | ✅ |
| 7.8 | `TagManageDialog`（死代码） | 未被引用 | 不实现 | — | ❌ |
| 7.9 | 组嵌套/父组选择 | 未实现 | 不实现（v2） | — | ❌ |

---

## 8. 设置

### 8.1 应用

| # | 功能 | 现状 | 原生实现 | 阶段 | 备注 |
|---|---|---|---|---|---|
| 8.1.1 | 主题 浅/深/系统 | `DesktopSettingsView.vue:7-14` | `ThemePreference` + `Theme::change`/`sync_system_appearance` | 2 | ✅ |
| 8.1.2 | 语言 4 种 | 同上 `:15-23` | `set_locale` + refresh | 2 | ✅ |
| 8.1.3 | 主题色 | 同上 `:24-27` | `Theme::update(primary)` | 2 | ⚠️ 需验证派生色 |
| 8.1.4 | 开发模式 | 同上 `:28-31` | 删除 | — | ❌ |
| 8.1.5 | 密度 宽松/舒适/紧凑 | 同上 `:32-38` | `Metrics` + `Density::Loose/Comfortable/Compact` | 2 | ✅ |
| 8.1.6 | 关闭行为 | 同上 `:39-45` | 持久化 + 关闭拦截 | 7 | ✅ |
| 8.1.7 | 开机启动 | 同上 `:46-53` | `auto-launch`/注册表 | 7 | ✅ |
| 8.1.8 | 字体 | 新增 | `Theme::font_family` 预设 | 2 | ✅ |
| 8.1.9 | 字体大小 | 新增 | `Theme::font_size`（12–18px） | 2 | ✅ |
| 8.1.10 | 圆角 | 新增 | `Theme::radius`/`radius_lg`（0–16px） | 2 | ✅ |

### 8.2 快捷键

| # | 功能 | 现状 | 原生实现 | 阶段 |
|---|---|---|---|---|
| 8.2.1 | 全局快捷键输入（blur 提交） | `DesktopSettingsView.vue:58-80` | Input + `global-hotkey` | 7 |
| 8.2.2 | 格式说明 | 同上 | 同文案 | 7 |
| 8.2.3 | 注册失败提示/回滚 | 后端返回错误 | Toast + 保留旧值 | 7 |

### 8.3 数据

| # | 功能 | 现状 | 原生实现 | 阶段 | 备注 |
|---|---|---|---|---|---|
| 8.3.1 | 数据路径显示/浏览/重置 | `DesktopSettingsView.vue:83-97` | `FilePicker` + SettingsService | 5 | ⚠️ 修复 D-01 |
| 8.3.2 | 迁移数据（进度） | 同上 `:218-287` | 后台任务 + Progress + AppEvent | 5 | ⚠️ 修复 D-02/03 |
| 8.3.3 | 导出 ZIP | 同上 `:99-103` | `prompt_for_new_path` + export service | 5 | ✅ |
| 8.3.4 | 导入 ZIP | 同上 `:104-107` | `prompt_for_paths` + import service | 5 | ✅ |
| 8.3.5 | 清空数据 | 同上 `:108-113` | 确认 + service（含附件） | 5 | ⚠️ D-12 |
| 8.3.6 | 迁移后重启 | `location.reload()` | `cx.restart()` | 5 | ✅ |

### 8.4 日志

| # | 功能 | 现状 | 原生实现 | 阶段 |
|---|---|---|---|---|
| 8.4.1 | 级别选择（即时生效） | `DesktopSettingsView.vue:121-130` | `reload::Layer` 真正生效 | 5 |
| 8.4.2 | 目录选择（需重启） | 同上 `:133-142` | 配置 + 提示重启 | 5 |
| 8.4.3 | 滚动策略/压缩/保留天数 | 同上 `:145-166` | 同 | 5 |
| 8.4.4 | 日志文件列表/刷新 | 同上 `:168-181` | 同 | 5 |
| 8.4.5 | 手动压缩 | 同上 `:184-189` | 同 | 5 |

### 8.5 关于

| # | 功能 | 现状 | 原生实现 | 阶段 |
|---|---|---|---|---|
| 8.5.1 | Logo/版本/描述/技术栈 | `DesktopSettingsView.vue:194-215` | 同；技术栈改为 GPUI/gpui-kit/SQLite | 5 |
| 8.5.2 | 版本号 | `getVersion()` | `env!("CARGO_PKG_VERSION")` | 5 |

---

## 9. 统计

| # | 功能 | 现状 | 原生实现 | 阶段 | 备注 |
|---|---|---|---|---|---|
| 9.1 | 视图模式 仪表盘/汇报 | `DesktopStatsView.vue:6` | `ToggleGroup` | 6 | ✅ |
| 9.2 | 时间范围 日/周/月/自定义 | 同上 `:7,50-66` | `Select` + `DatePicker` | 6 | ✅ |
| 9.3 | 组多选/标签多选 | 同上 `:8-49` | `Combobox.multiple` | 6 | ✅ |
| 9.4 | 5 张 KPI 卡 | 同上 `:73-109` | 自定义卡片 | 6 | ✅ |
| 9.5 | 按状态明细折叠 | 同上 `:116-174` | `Accordion` | 6 | ✅ |
| 9.6 | 完成趋势柱状图 | 同上 `:177-212`（手写 DIV） | `BarChart` | 6 | ✅ 视觉升级 |
| 9.7 | 组完成度 Progress | 同上 `:215-240` | `Progress` | 6 | ✅ |
| 9.8 | 标签使用 chips | 同上 `:243-255` | `Tag` | 6 | ✅ |
| 9.9 | 汇报文本生成 | 同上 `:554-662` | core `report::generate` | 6 | ✅ |
| 9.10 | 复制报告 | 同上 `:292-294,665-672` | `cx.write_to_clipboard` | 6 | ✅ |
| 9.11 | 显示时间/标签开关 | 同上 `:261-263` | `Switch` | 6 | ✅ |
| 9.12 | 状态多选 | 同上 `:264-291` | `Combobox.multiple` | 6 | ✅ |
| 9.13 | 日期分桶 | `stats_repo.rs:117-196` | core 复用；D-06 改为本地时区 | 6 | ⚠️ 行为变更 |
| 9.14 | 统计明细组名 | 现状字段错（`task.group`） | 用 `group_info` 或组映射 | 6 | ⚠️ 修复 D-17 |

---

## 10. i18n / 主题 / 字体

| # | 功能 | 现状 | 原生实现 | 阶段 | 备注 |
|---|---|---|---|---|---|
| 10.1 | 4 语言、22 命名空间 | `locales/*.ts` | `locales/ui.yml` + `rust-i18n` | 2 | ✅ |
| 10.2 | 默认 zh-CN、回退 | `locales/index.ts` | `fallback = "zh-CN"` | 2 | ✅ |
| 10.3 | 插值 `{title}` 等 | 多处 | `t!(..., title = ...)` | 2 | ✅ |
| 10.4 | 组件内置文案 | Element Plus locale | `extend!(gpui_component)` | 2 | ✅ |
| 10.5 | 主题浅/深/系统 | `stores/ui.ts:32-51` | Theme + `observe_window_appearance` | 2 | ✅ |
| 10.6 | 主题色 | `--el-color-primary` | Theme token | 2 | ⚠️ |
| 10.7 | 紧凑模式 | `data-density` | `Metrics` | 2 | ✅ |
| 10.8 | 中文/日文字体 | CSS 字体栈 | 系统字体 + 内置 Noto Sans SC | 2 | ✅ |
| 10.9 | emoji 图标 | 系统 emoji | 系统 emoji；Linux 提示/内置 | 4 | ⚠️ |

---

## 11. 数据与命令

### 11.1 命令域映射

| 域 | 现有命令（55） | 核心服务 | 原生调用 |
|---|---|---|---|
| Todo | `get_todos/get_todo/create_todo/update_todo/delete_todo/update_todo_status` | `TodoService` | 列表/详情/新建/编辑 |
| Group | `get_task_groups/create_task_group/update_task_group/delete_task_group` | `GroupService` | 侧边栏/组弹窗 |
| Tag | `get_tags/create_tag/update_tag/delete_tag` | `TagService` | 侧边栏/标签弹窗 |
| Step | `get_todo_steps/create_step/toggle_step/update_step/delete_step` | `StepService` | 详情/新建 |
| Attachment | `get_attachments/upload_attachment/delete_attachment/open_attachment/download_attachment` | `AttachmentService` | 详情/新建 |
| Stats | `get_stats/get_stats_by_date/get_stats_with_details` | `StatsService` | 统计页 |
| DataPath | `get_data_path/check_directory_empty/set_data_path/reset_data_path/migrate_data` | `SettingsService`/`MigrationService` | 设置-数据 |
| DataManager | `export_all_data/import_data/export_data_as_csv/import_data_from_csv/clear_all_data` | `ExportService` | 设置-数据 |
| App | `set/get_global_shortcut,toggle/show/hide_window,set/get_close_behavior,set/get/toggle_auto_launch` | `PlatformService` | 设置/托盘 |
| Log | `get_log_config,set_log_level/directory/rolling/compress/retention_days,get_log_files,compress_logs` | `LoggingService` | 设置-日志 |

> 55 个命令的完整签名与 SQL 调用见 [旧项目代码盘点 §3](./research/rtodo-inventory.md#3-全部-55-个命令)。

### 11.2 数据兼容清单

| # | 项目 | 验收 |
|---|---|---|
| 11.1 | 打开 v0.1.5 `rtodo.db` | 行数/内容一致 |
| 11.2 | 打开 UUID/TEXT status 旧 schema | 迁移成功、备份存在 |
| 11.3 | 附件目录复制/迁移 | 文件数与 DB 记录数一致 |
| 11.4 | 旧 ZIP 导出包导入 | 7 表 + 附件一致 |
| 11.5 | 新导出包在旧版导入（如保留） | 格式兼容 |
| 11.6 | `config.json` 旧字段 | 读取成功，缺失字段默认 |
| 11.7 | 旧 `log-config.toml` | 只读回退，不崩溃 |
| 11.8 | 旧 `data_path` 无效 | 回退默认 + 提示，不空库 |

---

## 12. 平台能力

| # | 功能 | 现状 | 原生实现 | 阶段 | 备注 |
|---|---|---|---|---|---|
| 12.1 | 托盘显示/聚焦 | `main.rs:189-224` | `tray-icon` 左键/双击 | 7 | 中风险 |
| 12.2 | 托盘菜单 显示/开机启动/退出 | `main.rs:175-185` | `muda` Menu + CheckMenuItem | 7 | 中风险 |
| 12.3 | 托盘勾选同步 | `app_commands.rs:263-272` | `CheckMenuItem::set_checked` | 7 | ✅ |
| 12.4 | 全局快捷键切换窗口 | `main.rs:104-121` | `global-hotkey` + `ToggleWindow` | 7 | 中风险 |
| 12.5 | 开机启动注册表/auto-launch | `app_commands.rs:191-237` | 同 | 7 | ✅ |
| 12.6 | 关闭到托盘 | `main.rs:364-390` | `on_window_should_close` + 平台隐藏 | 7 | 中风险 |
| 12.7 | 打开附件 | `attachment_commands.rs:182` | `opener`/`open_with_system` | 4 | ✅ |
| 12.8 | 文件/目录选择 | `plugin-dialog` | GPUI `prompt_for_paths` | 4/5 | ✅ |
| 12.9 | 系统通知 | 无 | `Notification.system()` | 7 | ➕ |
| 12.10 | 自动更新 | 无 | 不做 | — | ❌ |

---

## 13. 验收打勾表（Phase 3–6）

> 实施时逐项打勾；任何 ⚠️ 项需在 ADR 中记录差异。

- [ ] Home 列表/卡片、虚拟滚动、空态
- [ ] 搜索/筛选/重置/筛选计数
- [ ] 新建任务（含步骤/附件）
- [ ] 详情查看/编辑/删除
- [ ] 状态/星标/步骤勾选
- [ ] 组/标签管理
- [ ] 附件上传/打开/删除
- [ ] 设置 5 页
- [ ] 数据路径/迁移/导入导出
- [ ] 日志配置
- [ ] 统计仪表盘/汇报
- [ ] 主题/语言/密度
- [ ] 托盘/快捷键/开机启动/关闭到托盘
- [ ] 旧库/旧 ZIP/config 兼容
