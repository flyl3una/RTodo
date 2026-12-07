# RTodo 原生重构文档

本目录是 **Tauri + Vue 3 → GPUI + gpui-kit** 重构方案的审阅材料。当前只包含方案，不包含实现代码。

## 阅读顺序

1. **[GPUI_MIGRATION_PLAN.md](./GPUI_MIGRATION_PLAN.md)** — 主方案：目标、现状、目标架构、UI 设计、路线图、测试、风险、成本、待决策。
2. **[IMPLEMENTATION_STATUS.md](./IMPLEMENTATION_STATUS.md)** — **当前实现与自测结果**、剩余工作。
3. **[GPUI_FEATURE_MATRIX.md](./GPUI_FEATURE_MATRIX.md)** — 逐屏/逐功能映射与验收清单。
4. **[GPUI_DECISIONS.md](./GPUI_DECISIONS.md)** — 16 条 ADR（部分已确认）+ 已确认/默认决策清单。
5. **[research/gpui-kit-2026-12.md](./research/gpui-kit-2026-12.md)** — gpui-kit 0.12 平台要求、组件、API、能力缺口、Phase 0 验证清单。
6. **[research/rtodo-inventory.md](./research/rtodo-inventory.md)** — 旧项目前后端盘点、55 个命令、复用分级、缺陷清单。

## 一句话结论

后端约 5,000+ 行可直接复用；UI 需要重写约 8,000–10,000 行 Rust；1 人约 10–13 周（含全部缺陷修复）。最大风险是 GPUI 0.x 的托盘/全局快捷键/窗口隐藏能力，以及现有数据路径/迁移缺陷。建议先做 1–2 天 Phase 0 技术验证，再进入核心抽取。

## 审阅时请重点看

- 主方案 **§11 需要你拍板的决策**（对应 `GPUI_DECISIONS.md` 的 D1–D10）。
- 功能矩阵中所有标 **⚠️** 的项（行为变化/缺陷修复）。
- `research/rtodo-inventory.md` **§2.5 现有缺陷**，决定哪些本期修。
- `research/gpui-kit-2026-12.md` **§12 Phase 0 验证清单**（本机首次编译曾遇 rustc ICE，需先排除）。

## 当前状态

- [x] 现状盘点
- [x] gpui-kit 技术调研
- [x] 目标架构与路线图
- [x] 功能映射矩阵
- [x] ADR 草案
- [x] 用户决策：放弃移动端、Windows 首发、保留托盘/快捷键、本期全修缺陷、不迁移主题/语言
- [x] Phase 0 编译/窗口验证
- [x] Phase 1 核心抽取 + 27 个测试
- [x] Phase 1.5 核心缺陷修复
- [x] Phase 2 UI 外壳 / 主题 / 中文界面 MVP
- [x] Phase 3 任务列表/详情/新建/筛选 MVP
- [x] UI 美化：系统标题栏、shadcn 中性色板、字体/字号/圆角/三档密度
- [ ] i18n 接线、设置/附件/统计/平台事件完整接线
- [ ] Phase 4–8 完整交付

详细结果见 [IMPLEMENTATION_STATUS.md](./IMPLEMENTATION_STATUS.md)。

## 已确认决策（2026-12-03）

1. 放弃移动端，只做桌面自适应。
2. Windows 10/11 首发，macOS 15+/Linux 随后。
3. 保留托盘与全局快捷键；Linux 接受“最小化”降级。
4. 本期修复全部 18 项已知缺陷（D-01…D-18）。
5. 不导出主题/语言；只保证 DB、附件、ZIP 导出包等笔记数据兼容。
