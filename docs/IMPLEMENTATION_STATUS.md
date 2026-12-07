# 实施状态（2026-12-03）

本文件记录当前已实现的代码、自测结果与剩余工作。方案文档见
[`GPUI_MIGRATION_PLAN.md`](./GPUI_MIGRATION_PLAN.md)。

## 1. 已完成

### 1.1 工程骨架

- `rtodo-core`：无 GUI 的核心层（模型、DTO、SQLite、迁移、仓库、导入导出、配置、日志、服务）。
- `rtodo-platform`：托盘、全局快捷键、开机启动、Windows 窗口显隐。
- `rtodo-ui`：GPUI + gpui-kit 界面层（Home、侧边栏、顶栏、列表/卡片、详情 Sheet、新建弹窗、设置、统计）。
- `rtodo-app`：组合根，加载配置/日志 → 打开数据库 → 启动平台服务 → 注入 SQLite 后端 → 打开 GPUI 窗口。
- `assets/`：4 语言 428 键、图标、RTodo Light/Dark 主题、生成/校验脚本。
- `.github/workflows/ci.yml`、`scripts/self-test.ps1`、Inno Setup 脚本。

### 1.2 核心层缺陷修复

D-01…D-18 全部在 `rtodo-core` 中实现（详见 core 子任务报告与代码注释），包括：

- `data_path` 真正生效、迁移校验与安全切换、备份路径修复；
- 日期筛选括号、可清空字段补丁；
- 本地时区统计、批量关联加载；
- 非破坏 ZIP 导入、清空数据删除附件；
- 日志 reload、关闭行为持久化；
- 迁移 PRAGMA、旧标签映射、统计明细关联、死代码清理。

### 1.3 平台层

- Windows：`tray-icon` + `muda` 托盘菜单、`global-hotkey`、注册表开机启动、`ShowWindow` 显隐。
- 事件通过 `crossbeam-channel` 的 `PlatformEvent` 交给 UI。
- 5 个单元测试通过（快捷键解析、Windows 路径归一化）。

### 1.4 UI MVP

- 侧边栏：快速视图、任务组、标签、底部统计/设置、折叠。
- 顶栏：搜索、筛选面板、列表/卡片、新建。
- 任务列表/卡片、详情 Sheet 查看/编辑、步骤、附件展示。
- 新建任务弹窗。
- 设置 5 页（应用/快捷键/数据/日志/关于）的界面与本地状态。
- 统计页 KPI、趋势、组进度、标签、汇报文本。
- 主题/密度基础样式、中文界面。

### 1.5 数据接入

- `rtodo-app::CoreBackend` 将 `rtodo-core` 服务适配为 UI 的 `TodoBackend`：
  - 任务/组/标签读取、创建、更新、删除、状态、星标、步骤；
  - 附件删除与真实文件上传（`upload_attachment` → core 复制并写库）。
- `AppRuntime` 加载旧路径配置、日志、数据库，并支持
  `RTODO_CONFIG_DIR` / `RTODO_LOCAL_DATA_DIR` 覆盖，便于测试。

### 1.6 UI 美化与外观设置（2026-12-04）

- **移除自绘标题栏**：`Workspace` 不再渲染 `gpui-kit::TitleBar`，只保留系统标题栏，
  不再出现两套最大化/关闭按钮；demo 与 app 都使用系统窗口装饰。
- **shadcn 风格色板**：中性背景/前景/边框、低饱和 hover、`popover` 卡片、蓝色 brand primary；
  统一 `radius`/`radius_lg` 与字体 token。
- **布局对齐**：侧边栏 248/64、侧边栏与内容头部统一 60px 高、内容区 24px 边距、
  列表行使用主题圆角与 hover 背景，设置卡片使用 popover 背景。
- **外观设置**：
  - `字体`：SystemUIFont / Segoe UI / 微软雅黑 / Noto Sans SC / Inter / PingFang SC；
  - `字体大小`：12/13/14/15/16/18 px；
  - `圆角`：0/4/6/8/10/12/16 px；
  - `展示模式`：宽松 / 舒适 / 紧凑（`Density::Loose/Comfortable/Compact`）。
  上述设置会立即更新 `Theme` 并重绘界面。

### 1.7 UI 交互与组件统一（2026-12-04 第二轮）

- **设置页改用 Tabs**：使用 gpui-kit `TabBar` + `Tab`（segmented 变体）切换应用/快捷键/数据/日志/关于，移除左侧自绘导航。
- **按钮统一**：新增 `views::widgets::app_button` / `app_icon_button`，统一 30px 高、主题圆角、字号与 `line_height(1.0)`；所有文字按钮垂直居中，图标按钮 30×30。
- **字体与字号控件**：字体改为 `Button::dropdown_menu` 下拉选择（6 种字体）；字体大小改为 `NumberInput` 数字输入框（带步进）。
- **任务卡整卡点击**：列表行/卡片主体点击即打开详情 Sheet；勾选框、步骤区、操作按钮通过 `stop_propagation` 避免误触发。
- **Lucide 图标**：侧边栏、主题切换、折叠/展开、筛选、列表/卡片、新建、星标、编辑、删除、步骤箭头、附件、上传、空态等全部替换为 Lucide SVG；应用使用 `gpui_kit::assets::AllAssets` 确保完整图标集可用。
- **详情抽屉输入框高亮**：表单滚动区增加 `px_4`/`pt_4` 内边距，焦点环不再被 Sheet 边缘裁切。
- **附件上传**：详情页“上传附件”调用 `App::prompt_for_paths`，将真实文件通过 `TodoBackend::upload_attachment` 交给 core 复制并写库，刷新附件列表。
- **侧边栏折叠**：折叠后顶部显示 `PanelLeftOpen` 展开按钮；导航行、任务组、标签、主题切换在折叠态通过 `Tooltip` 悬浮显示名称。
- **文字垂直居中修正**：所有固定高度选项按钮的 `Label` 显式设置 `line_height` 等于按钮高度；`app_button` 使用 `line_height(px(30))`，避免中文/英文基线偏移。
- **密度真正生效**：`Density::Loose/Comfortable/Compact` 现在会缩放 rem 基准（1.08/1.0/0.92）并更新列表行高、内容边距；设置页内容边距也随密度变化（28/24/16px）。

### 1.8 第三轮 UI 修复与 gpui-fast（2026-12-04）

- **启用 gpui-fast**：根 `gpui-kit` 改为 `default-features = false`，只启用 `gpui-fast`/`component`/`assets`/`x11`，不再同时编译 `gpui-pre`；低刷新率场景减少无效重绘。
- **统计趋势图**：改用 gpui-kit `BarChart` 绘制“完成趋势”，容器固定 240px 高并 `w_full()`，不再因自绘柱状容器宽度为 0 而不显示。
- **按钮垂直居中**：任务组/标签/优先级/状态/筛选/统计范围/设置选项全部改为 gpui-kit `Button`（`chip_button`），由组件内部居中；移除对应自绘胶囊。
- **描述框可调高度**：新建与详情页的多行描述框底部增加拖拽手柄，可拖动调整 80–420px。
- **详情底部固定**：详情从 `Sheet` 改为工作区右侧内嵌面板，滚动区 `flex_1`，底部删除/保存按钮固定在面板底部，不再需要滚到底部。
- **详情可调宽度**：使用 gpui-kit `h_resizable` + `resizable_panel`，详情面板宽度可在 320–760px 之间拖动，默认 440px。
- **默认字号 15px**：`UiState::font_size` 默认值改为 15，字号输入框与主题同步。
- **默认窗口 800×600**：主窗口使用 `WindowBounds::centered(800×600)`，最小 680×480。
- **时间选择器**：新建/详情截止时间改用 gpui-kit `DatePicker`（分钟精度、可清空），点击弹出日历与时间选择。
- **组件统一**：空状态改用 gpui-kit `Empty`；选项、按钮、日期、开关、Tabs、NumberInput 均来自 gpui-kit。
- **隐藏已完成任务**：除“已完成”页面外，所有列表、卡片、计数默认过滤掉已完成任务。
- **新增待办任务入口**：侧边栏新增 `Page::Todo`（“待办”），展示全部未完成任务，使用 Lucide `ListTodo` 图标。
- **任务组/标签 CRUD**：侧边栏分组标题增加“+”新建按钮，每个分组/标签行增加编辑与删除按钮；新增 `CollectionForm` 对话框，后端 `TodoBackend` 增加 `create/update/delete_group` 与 `create/update/delete_tag`，并接入 `rtodo-core` 服务。
- **Windows 应用清单**：`gpui-fast` 使用 `windows-manifest-provided-by-host`，宿主必须自带 Common Controls v6 清单。新增 `crates/rtodo-app/build.rs`、`rtodo.rc`、`rtodo.manifest`，嵌入 Common Controls v6、PerMonitorV2 DPI 与长路径支持，修复启动时报“无法定位程序输入点 TaskDialogIndirect”的问题。
- **示例程序清单**：`rtodo-ui` 也新增 `build.rs`、`demo.rc`、`demo.manifest`，通过 `compile_for_examples` 只为示例目标嵌入清单，修复 `demo.exe` 同样的入口点错误。

### 1.9 列表语义、表单控件与浮动详情抽屉（2026-12-04 第四轮）

- **默认窗口**：改为 1000×760，最小 760×520。
- **所有任务**：展示全部任务；已完成任务保留显示，并对标题使用删除线。
- **待办任务**：只展示未完成任务。
- **已完成任务**：只展示已完成任务。
- **任务组选择**：新建/详情中的任务组由胶囊按钮改为下拉选择输入框（gpui-kit `Button::dropdown_menu`），支持“无任务组”。
- **标签选择**：改为单选，并使用 gpui-kit `Tag` 组件展示；选中项使用主色 Tag + 外框。
- **优先级选择**：改为 gpui-kit `RadioGroup` 横向单选。
- **任务组/标签弹窗增强**：参考旧版 RTodo，任务组支持名称、分类图标网格、分组颜色选择；标签支持名称与分组颜色选择；编辑模式提供二次确认删除。
- **详情浮动抽屉**：详情不再分割主内容，改为覆盖在内容上的浮动右侧抽屉，带半透明遮罩；抽屉左边缘可拖动调整 320–760px 宽度。
- **详情高度对齐**：抽屉头部高度统一为 60px，与主内容头部一致；底部操作区固定并增加底部内边距，拖到最大宽度时保存/删除按钮仍完整可见。

### 1.10 焦点、Select、颜色选择器与自适应布局（2026-12-04 第五轮）

- **详情抽屉焦点**：打开详情时聚焦抽屉并启用 gpui-kit `FocusTrapElement` 焦点陷阱；点击遮罩或列表其他区域折叠抽屉。
- **任务组 Select**：新建/详情的任务组改为 gpui-kit `Select`（带下拉箭头）实现，选项含“无任务组”，选中值在提交/保存时读取。
- **详情标签缩小**：详情中的 `Tag` 使用 `small()`，不再与按钮同高。
- **任务组/标签弹窗**：
  - 增加当前颜色预览（色块 + `#RRGGBB`）；
  - 增加 gpui-kit `ColorSelect` 自定义颜色选择器；
  - 图标与颜色都增加“随机”按钮；
  - 预设色块选中态加粗边框。
- **设置 Tabs**：改为 Underline Tabs（`TabBar::underline()`）。
- **设置主题色**：保留预设色圆点，新增 `ColorSelect` 自定义主题色与十六进制显示。
- **自适应宽度**：主内容区使用 `flex_1 + min_w(0)` 占满“窗口宽度 − 侧边栏”；头部搜索框改为可伸缩（120–280px）；统计卡片最小宽度降低；卡片视图卡片改为 `flex_1 + min_w(280) + max_w(440)`，随窗口宽度自动排列。

### 1.11 抽屉点击、随机按钮与下拉筛选（2026-12-04 第六轮）

- **详情抽屉点击修复**：遮罩不再使用 `occlude()` 抢占命中区域；抽屉本身使用 `occlude()` 并阻止点击冒泡。点击抽屉内部正常编辑/操作，点击遮罩或列表其他区域才关闭抽屉。
- **随机按钮统一**：任务组/标签弹窗的“随机图标”“随机颜色”改为默认按钮样式，并加 `RefreshCw` 图标。
- **图标网格紧凑**：图标按钮改为 32×32，间距从 8px 缩小到 4px。
- **筛选栏下拉化**：筛选栏改为 4 个 gpui-kit `Select` 下拉框（状态、优先级、分组、标签）+ 重置按钮，移除原先的胶囊筛选样式；选择后即时更新筛选条件。

### 1.12 圆角、滚动、抽屉点击与应用图标（2026-12-04 第七轮）

- **标签圆角**：新建/详情中的标签 `Tag` 统一使用 `rounded_full()`。
- **列表滚动修复**：主内容容器补齐 `flex + flex_col`，恢复任务列表/卡片区域的纵向滚动。
- **抽屉点击语义**：抽屉打开后点击其他任务只折叠抽屉，不再打开另一个任务详情；抽屉内部点击正常操作。
- **图标网格完整显示**：图标按钮改为 34×34、`p_0` 且行高与按钮一致；图标间距保持 4px，网格最大高度提升到 220px。
- **弹窗宽度收窄**：任务组弹窗 400px、标签弹窗 380px，与颜色表格宽度更接近。
- **默认窗口**：调整为 1076×760。
- **应用图标**：使用旧版 RTodo 的 `icon.png` / `icon.ico`：
  - `rtodo.rc` 嵌入 exe 图标；
  - 窗口 `WindowOptions.icon` 使用 `icon.png`；
  - 托盘图标替换为同一 `icon.png`。
- **设置页拆分**：新增“外观”Tab，与应用 Tab 分离；设置页现为：外观 / 应用 / 快捷键 / 数据管理 / 日志 / 关于。

### 1.13 星标、ButtonGroup、菜单高亮与控件尺寸（2026-12-04 第八轮）

- **重要任务星标**：列表不再显示“重要”文字标签；重要/星标任务的星标按钮显示为黄色 `Star` 图标，紧急任务仍显示红色“紧急”标签。
- **Header 对齐**：搜索框高度改为 30px，与筛选、视图切换、新建按钮保持同一水平线。
- **视图按钮组**：列表/卡片切换改为 gpui-kit `ButtonGroup`，两个按钮合并为一个分段控件。
- **侧边栏高亮**：当前菜单项使用主题色 14% 背景 + 主题色文字，任务组/标签同样高亮。
- **控件尺寸**：设置页主题色 `ColorSelect`、字体大小 `NumberInput` 改为默认尺寸并加宽；弹窗自定义颜色选择器同样放大。
- **默认圆角**：默认值改为 6px。
- **待办置顶**：侧边栏顺序改为“待办”在上、“所有任务”在下。
- **底部分割线**：统计/设置/跟随系统固定区上方增加 1px 分割线。

### 1.14 标签聚焦间距与背景外观（2026-12-04 第九轮）

- **标签聚焦间距**：新建/详情中的标签外层容器移除 1px 内边距，边框改为 1px，聚焦/选中框紧贴 Tag 内容。
- **背景色**：外观设置新增背景色选择器，未设置时跟随主题背景。
- **背景图片**：支持选择图片、清除图片；使用 `image` crate 在后台生成模糊缓存，支持透明 PNG。
- **透明度 / 模糊度**：外观设置新增两个 gpui-kit `Slider`：
  - 背景图片透明度 0–100%；
  - 图片模糊度 0–40px。
- **背景材质**：新增实心 / 亚克力 / 水滴（macOS 26 玻璃风格）三档：
  - 实心：不透明侧边栏与背景；
  - 亚克力：侧边栏 82% 透明 + 10% 色调遮罩 + 额外 8px 模糊；
  - 水滴：侧边栏 68% 透明 + 18% 色调遮罩 + 额外 16px 模糊。
- **实现位置**：`state::BackgroundMaterial`、`Workspace::rebuild_background_image`、`render` 中的背景图层与色调遮罩。

### 1.15 文本截断、全窗口背景与前景色（2026-12-04 第十轮）

- **任务内容截断**：列表/卡片中的标题与描述使用 `truncate()`，超长内容以省略号结束，完整内容在详情中查看。
- **背景图片覆盖侧边栏**：存在背景图片时侧边栏背景按材质再降低透明度，背景图片同时出现在左侧菜单与内容区域。
- **透明度拆分**：
  - 背景图片透明度：控制背景图片本身；
  - 应用透明度：控制应用表面色（卡片、抽屉、内容区）的透明度，透出下方背景图片。
- **透明处理使用主题色**：背景图片透明度不足时，底层显示背景色/主题色，而不是默认黑色。
- **前景色**：新增“前景色”设置，用于任务卡片、详情抽屉、设置页内容卡片等表面；`theme::apply_state` 将前景色 + 应用透明度应用到 `background` / `popover` / `list` / `secondary` 等 token。

### 1.16 滑块主题色、窗口透明与多语言（2026-12-04 第十一轮）

- **滑块主题色**：透明度/模糊度 Slider 的轨道、填充与滑块统一使用主题色。
- **窗口透明**：窗口启用 `WindowBackgroundAppearance::Transparent`；应用透明度作用到根背景、图片与应用表面 token，可看到窗口后的桌面。
- **应用透明度下限 50%**：Slider 最小值固定为 50%，状态与渲染双重 clamp，禁止全透明。
- **滑块长度固定**：Slider 使用 220px 固定宽度 + `flex_shrink_0`，百分比文本使用固定 48px 容器，拖动时轨道长度不再变化。
- **关于页**：更新为 SQLite 持久化说明，移除下方多余说明卡片。
- **紧凑模式**：rem 缩放 0.88，列表行高 40px、上下内边距 4px、内容边距 12px、列表间距 4px，与舒适模式差异更明显。
- **语言迁移**：语言选择从“外观”移到“应用”Tab。
- **多语言接线**：启用 `rust-i18n`，在 crate 根加载 `crates/rtodo-ui/locales/ui.yml`；`set_locale` 映射 `en-US→en`、`ja-JP→ja` 并立即重绘；保留中文 fallback 表，新增 i18n 切换测试。

### 1.17 图片透明度条件显示与材质强化（2026-12-04 第十二轮）

- **背景图片透明度条件显示**：设置项改名为“背景图片透明度”，且只有选择背景图片后才显示；模糊度同样仅在设置图片后显示。
- **材质改为液态玻璃**：`WaterDrop` 重命名为 `LiquidGlass`，文案改为“液态玻璃”。
- **材质效果强化**：
  - 实心：根背景/表面/侧边栏不透明。
  - 亚克力：额外 16px 模糊、侧边栏 72%、表面 86%、根背景 90%，窗口背景使用 `Blurred`。
  - 液态玻璃：额外 28px 模糊、侧边栏 55%、表面 72%、根背景 78%，窗口背景使用 `Blurred`。
- **窗口背景效果**：材质切换时调用 `Window::set_background_appearance`，亚克力/液态玻璃启用模糊窗口背景，效果更明显。
- **表面透明度**：材质透明度不再依赖背景图片，切换材质即可看到卡片/抽屉/内容区透明度差异。

### 1.18 数据通路去 RPC 化与性能优化（2026-12-04 第十三轮）

本版本已确认 UI 与数据层之间没有 RPC/IPC：所有调用都是同进程 Rust 方法调用。
本轮进一步消除“RPC 形状”的拉模型，改为内存缓存 + 增量更新：

- **`TodoStore` 内存缓存**（`crates/rtodo-ui/src/store.rs`）：启动时一次性加载分组、标签与任务；
  渲染路径只读缓存，不再每帧查库。
  - 侧边栏计数、头部逾期数、列表行内的分组/标签查找全部改为 O(1) 索引。
  - 修复每帧约 20+ 次全表查询、60~100 条 SQL 的问题。
- **增量写操作**（`TodoBackend`）：
  - 写方法返回完整实体（任务/分组/标签），Workspace 直接把结果合并进缓存。
  - 详情保存使用 `TodoPatch::between` 只提交真正变化的字段。
  - 标签关联改为差异增删，不再每次全删全插。
- **星标独立存列**：`todos.starred` 新增列并在启动迁移时从旧优先级回填，
  修复“取消星标会把紧急任务降级为普通”的问题。
- **写线程**（`crates/rtodo-ui/src/db.rs`）：所有写操作投递到 `rtodo-db` 独立线程串行执行，
  界面线程不等待磁盘 I/O；完成后通过 `oneshot` 回到界面线程更新缓存。
- **后台图片处理**：背景图解码与模糊在后台执行器完成，带代数校验丢弃过期结果，
  拖动模糊滑块不再阻塞渲染。
- **平台事件与设置直连**（`crates/rtodo-ui/src/host.rs`、`crates/rtodo-app/src/host.rs`）：
  - 托盘显示/退出、全局快捷键、开机启动事件由界面事件循环直接消费并调用 GPUI/平台方法。
  - 设置变化经 600ms 防抖后写入 `config.json`；语言、主题、外观、日志级别等启动时恢复。
  - 日志级别与全局快捷键修改立即生效，不再只停留在内存。

### 1.19 代码审查问题修复（2026-12-04 第十四轮）

- **连续点击丢失**：完成状态与星标改为乐观更新缓存后再提交写线程，连续快速点击基于最新状态计算；写失败时回滚。
- **退出前设置丢失**：新增 `flush_settings`，窗口关闭与托盘退出时先同步落盘；设置页防抖逻辑复用同一方法。
- **默认快捷键被误注册**：`save_ui` 不再写入顶层快捷键；仅用户显式修改快捷键时由 `set_hotkey` 持久化。
- **星标与“重要”页面**：“重要”页改为按 `starred` 过滤，与界面星标图标一致。
- **开机启动失败回滚**：`AppHost::set_autolaunch` 返回结果，失败时恢复开关与托盘勾选。
- **关闭到托盘**：注册 `window.on_window_should_close`，开启时隐藏窗口到托盘而不是退出；通过原生 HWND 控制显隐，托盘/快捷键显示时恢复窗口。
- **写线程健壮性**：单个写任务 panic 不再终止整个 `rtodo-db` 线程。

### 1.20 编码规范清理（2026-12-04 第十五轮）

- **禁止 unwrap**：四个 crate 与示例、构建脚本统一添加 `#![deny(clippy::unwrap_used)]`，当前源码 `unwrap()` 数量为 0。
- **生产代码去除 expect**：`main`、数据库写线程、示例程序、构建脚本改为显式匹配错误并记录日志/退出；测试代码保留 `expect` 作为断言失败机制。
- **统一常量**：
  - 新增 `rtodo-ui/src/constants.rs`，集中窗口尺寸、透明度/模糊阈值、轮询/防抖间隔、详情抽屉、侧边栏宽度、日志默认值、主题色预设等。
  - 为 `ThemePreference`、`Density`、`ViewMode`、`BackgroundMaterial`、`StatsRange` 增加 `as_code` / `from_code`，持久化编码不再散落字符串。
  - 核心层新增 `DEFAULT_FONT_FAMILY`、`DEFAULT_SHORTCUT`、`DEFAULT_OPACITY`、日志级别/滚动/保留天数等常量，并补充 `LogLevel` 编码常量。
  - 主题色预设、侧边栏宽度、备注高度、对话框宽度、统计天数、百分比换算等改为具名常量。
  - 旧库迁移中的状态文本与布尔文本改为常量；`status` 数值改用 `models::status`。

### 1.21 跨平台打包与 CI（2026-12-05 第十六轮）

- **本地打包脚本**：
  - `scripts/package-windows.ps1`：Windows 便携 ZIP + Inno Setup 安装包。
  - `scripts/package-linux.sh`：Linux `.deb` + `.tar.gz`（含 `install.sh`）。
  - `scripts/package-macos.sh`：macOS `.app` + `.dmg` + `.tar.gz`。
- **平台资源**：
  - `packaging/linux/rtodo.desktop`、`com.rtodo.app.metainfo.xml`、`install.sh`；
  - `packaging/macos/Info.plist.in`；
  - `packaging/windows/rtodo.iss` 改为版本/架构/输出目录参数化，支持 x64 与 arm64。
- **GitHub Actions**：
  - `ci.yml`：三平台格式、Clippy、测试、示例与主程序构建；
  - `package.yml`：Windows/Linux/macOS × x86_64/arm64 六种组合打包，push `main` 上传 artifact，
    push `v*` 自动校验版本并创建 GitHub Release、生成 `SHA256SUMS.txt`。
- **版本与产物名**：从 workspace `Cargo.toml` 读取版本，统一为
  `RTodo-<version>-<platform>-<arch>[.类型]`。

### 1.22 任务卡片布局（2026-12-07 第十七轮）

- **卡片左右分栏**：左侧为内容区，右侧固定操作按钮列（星标、编辑、完成/恢复）。
- **左侧上中下结构**：
  - 上：标题（单行截断）+ 子步骤进度折叠入口；
  - 中：描述（单行截断，空描述不占位）+ 子步骤进度条；
  - 下：截止时间、所属任务组、标签、重要（星标）、紧急/重要优先级标记。
- **元信息抽为 `render_meta`**：列表行与卡片共用同一套元信息渲染，避免两处排版漂移。
- **列表行对齐**：列表行也改为“左内容 + 右操作”，描述与元信息各自独立成行，不再与标题挤在一行。
- **重复标记消除**：星标已表示“重要”，优先级为重要时不再重复显示“重要”胶囊。
- **卡片尺寸常量化**：新增 `CARD_MIN_HEIGHT`、`CARD_MIN_WIDTH`、`CARD_MAX_WIDTH`。
- **紧凑模式**：卡片仍按 `stat_card_height` 降低最小高度。

## 2. 自测结果

工具链：`rustc 1.100.1 (stable)`，工作区 `rust-toolchain.toml` 使用 stable。

| 检查 | 命令 | 结果 |
|---|---|---|
| 格式 | `cargo +stable fmt --all --check` | **通过** |
| Clippy | `cargo +stable clippy --workspace --all-targets -- -D warnings` | **通过**（无 warning） |
| 核心测试 | `cargo +stable test -p rtodo-core` | **27 passed** |
| 平台测试 | `cargo +stable test -p rtodo-platform` | **5 passed** |
| 工作区测试 | `cargo +stable test --workspace` | **通过**（43 个测试） |
| UI demo 构建 | `cargo +stable build -p rtodo-ui --example demo` | **通过** |
| UI demo 运行 | `target\debug\examples\demo.exe` | 窗口进程运行 8s，无崩溃（已手动结束） |
| App 构建 | `cargo +stable build -p rtodo-app` | **通过** |
| App 启动冒烟 | 临时目录 + `RTODO_CONFIG_DIR`/`RTODO_LOCAL_DATA_DIR` | 运行 8s，窗口进程存活，无崩溃 |
| 视觉检查 | `demo.exe` 首页与统计页 | 侧边栏、头部、8 条任务列表、统计页布局已截图检查 |
| Windows 便携包 | `scripts\package-windows.ps1 -SkipInstaller` | **通过**，生成 `RTodo-0.2.0-windows-x86_64-portable.zip` |
| Linux/macOS 脚本 | `bash -n` | **通过**（本地无对应构建环境，待 CI 实际打包） |

> `scripts/self-test.ps1` 按顺序执行上述 fmt/clippy/core test/platform check/UI demo build/app build，当前输出 `ALL SELF-TESTS PASSED`。

### 2.1 已知未验证项

- 中文 IME（拼音候选/组合输入）未做人工输入测试。
- 托盘菜单点击、全局快捷键触发未做交互测试（只验证进程启动不崩溃）；关闭到托盘已验证会隐藏窗口且进程存活。
- 统计页、设置页的操作目前主要更新 UI 状态，尚未全部接到 core 服务。
- 主题 JSON 已生成，但 UI 仍使用 `theme.rs` 中的手动颜色；尚未加载
  `assets/themes/rtodo-*.json`。
- macOS/Linux 未编译/运行验证。
- Inno Setup 安装包未实际执行。

## 3. 剩余工作（按优先级）

1. **设置/数据/日志接线**：数据路径迁移、导入导出、日志压缩/保留策略仍待接到 `rtodo-core`；外观、语言、快捷键、开机启动、关闭行为已持久化。
2. **附件交互测试**：真实文件选择器已接通，需补多选、50MB 限制、上传失败回滚的交互测试。
3. **统计服务接入**：统计页目前基于内存缓存计算，后续可切到 `services::stats` 以支持大数据量聚合。
4. **UI headless 测试**：用 gpui-kit `test-support` 覆盖新建/编辑/筛选/设置流程。
5. **主题加载**：`ThemeRegistry` 加载 `assets/themes/*.json`，替换手动颜色。
6. **打包与跨平台**：运行 Inno Setup；macOS 15/Linux 编译与冒烟；CI 验证。
7. **旧数据夹具**：用真实 `rtodo.db`、旧 ZIP、附件目录做端到端导入回归。

## 4. 结论

当前已达到“**可启动、可构建、可读写旧数据库、核心缺陷已修复、UI MVP 可运行**”的阶段，
对应方案中的 Phase 0、Phase 1、Phase 1.5、Phase 2 与 Phase 3 的大部分。距离完整交付
（Phase 4–8）仍有上述剩余工作。
