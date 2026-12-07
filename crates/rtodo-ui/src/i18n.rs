//! 极简 i18n 层。
//!
//! 当前只提供中文回退文案，键名与 `assets/locales/ui.yml` 完全一致。
//! 后续接入 `rust-i18n` 时，只需把 [`t`] 替换为 `rust_i18n::t!` 并把
//! [`set_locale`] 转发给 `rust_i18n::set_locale`，调用方无需改动。

use std::sync::Mutex;

/// 当前语言。
static LOCALE: Mutex<String> = Mutex::new(String::new());

/// 设置当前语言（目前仅记录，文案仍返回中文回退）。
pub fn set_locale(locale: &str) {
    let mapped = match locale {
        "en-US" | "en" => "en",
        "ja-JP" | "ja" => "ja",
        "zh-TW" => "zh-TW",
        _ => "zh-CN",
    };
    rust_i18n::set_locale(mapped);
    if let Ok(mut current) = LOCALE.lock() {
        *current = locale.to_string();
    }
}

/// 读取当前语言，未设置时返回 `zh-CN`。
pub fn locale() -> String {
    LOCALE
        .lock()
        .map(|value| {
            if value.is_empty() {
                "zh-CN".to_string()
            } else {
                value.clone()
            }
        })
        .unwrap_or_else(|_| "zh-CN".to_string())
}

/// 根据键名返回当前语言文案；缺失时回退到内置中文表。
pub fn t(key: &str) -> String {
    let translated = rust_i18n::t!(key).to_string();
    if translated == key {
        fallback(key).to_string()
    } else {
        translated
    }
}

/// 内置中文回退表。
fn fallback(key: &str) -> &'static str {
    match key {
        // 通用
        "common.confirm" => "确定",
        "common.cancel" => "取消",
        "common.delete" => "删除",
        "common.save" => "保存",
        "common.create" => "创建",
        "common.edit" => "编辑",
        "common.loading" => "加载中...",
        "common.search" => "搜索",
        "common.searchPlaceholder" => "搜索...",
        "common.placeholder" => "请输入...",
        "common.add" => "添加",
        "common.remove" => "移除",
        "common.select" => "选择",
        "common.clear" => "清除",
        "common.reset" => "重置",
        "common.change" => "修改",
        "common.all" => "全部",
        "common.none" => "无",
        "common.yes" => "是",
        "common.no" => "否",
        "common.close" => "关闭",
        "common.submit" => "提交",
        "common.back" => "返回",
        "common.copy" => "复制",
        "common.more" => "更多",
        "common.actions" => "操作",
        "common.status" => "状态",
        "common.priority" => "优先级",
        "common.title" => "标题",
        "common.description" => "描述",
        "common.name" => "名称",
        "common.color" => "颜色",
        "common.icon" => "图标",
        "common.group" => "分组",
        "common.tag" => "标签",
        "common.tags" => "标签",
        "common.createdAt" => "创建时间",
        "common.updatedAt" => "更新时间",
        "common.to" => "至",

        // 导航
        "nav.allTodos" => "所有任务",
        "nav.todo" => "待办",
        "nav.today" => "今天",
        "nav.upcoming" => "即将到来",
        "nav.completed" => "已完成",
        "nav.trash" => "回收站",
        "nav.quickAccess" => "快速访问",
        "nav.important" => "重要",
        "nav.urgent" => "紧急",
        "nav.overdue" => "逾期",

        // 任务
        "todo.title" => "任务",
        "todo.createTodo" => "新建任务",
        "todo.editTodo" => "编辑任务",
        "todo.deleteTodo" => "删除任务",
        "todo.todoDetail" => "任务详情",
        "todo.todoList" => "任务列表",
        "todo.todoTitle" => "任务标题",
        "todo.todoDescription" => "任务描述",
        "todo.addTodo" => "添加任务",
        "todo.updateTodo" => "更新任务",
        "todo.deleteSuccess" => "任务删除成功",
        "todo.createSuccess" => "任务创建成功",
        "todo.updateSuccess" => "任务更新成功",
        "todo.deleteConfirm" => "确定要删除任务 \"{title}\" 吗？",
        "todo.confirmDelete" => "确定删除",
        "todo.startDate" => "开始时间",
        "todo.dueDate" => "截止时间",
        "todo.time" => "时间",
        "todo.start" => "开始",
        "todo.due" => "截止",
        "todo.selectGroup" => "选择任务组（可选）",
        "todo.selectStartDate" => "选择开始时间（可选）",
        "todo.selectDueDate" => "选择截止时间（可选）",
        "todo.selectTags" => "选择标签（可选）",
        "todo.titlePlaceholder" => "请输入任务标题",
        "todo.descriptionPlaceholder" => "请输入任务描述（可选）",
        "todo.titleRequired" => "请输入任务标题",
        "todo.createFailed" => "创建失败",
        "todo.statusUpdateFailed" => "状态更新失败",
        "todo.priorityUpdateFailed" => "优先级更新失败",
        "todo.noTodosHint" => "暂无任务，点击上方新建任务开始使用",
        "todo.noDueDate" => "无截止日期",
        "todo.overdue" => "已逾期",
        "todo.deleteFailed" => "删除失败",

        // 状态
        "status.todo" => "待办",
        "status.inProgress" => "进行中",
        "status.done" => "已完成",

        // 优先级
        "priority.normal" => "普通",
        "priority.important" => "重要",
        "priority.urgent" => "紧急",

        // 标签
        "tag.title" => "标签",
        "tag.tags" => "标签",
        "tag.createTag" => "新建标签",
        "tag.editTag" => "编辑标签",
        "tag.deleteTag" => "删除标签",
        "tag.manageTags" => "管理标签",
        "tag.tagName" => "标签名称",
        "tag.selectColor" => "选择颜色",
        "tag.randomColor" => "随机颜色",
        "tag.customColor" => "自定义颜色",
        "tag.tagCreated" => "标签创建成功",
        "tag.tagUpdated" => "标签更新成功",
        "tag.tagDeleted" => "标签删除成功",
        "tag.deleteConfirm" => "确定要删除标签 \"{name}\" 吗？",
        "tag.deleteTagTitle" => "删除标签",
        "tag.noTags" => "暂无标签",
        "tag.tagNamePlaceholder" => "请输入标签名称",
        "tag.tagNameRequired" => "请输入标签名称",
        "tag.tagNameLengthRule" => "长度在 1 到 15 个字符",
        "tag.operationFailed" => "操作失败",
        "tag.deleteSuccess" => "删除成功",
        "tag.deleteFailed" => "删除失败",

        // 任务组
        "group.title" => "任务组",
        "group.createGroup" => "新建任务组",
        "group.editGroup" => "编辑任务组",
        "group.deleteGroup" => "删除任务组",
        "group.manageGroups" => "管理任务组",
        "group.groupName" => "任务组名称",
        "group.selectIcon" => "选择图标",
        "group.selectColor" => "选择颜色",
        "group.randomIcon" => "随机图标",
        "group.randomColor" => "随机颜色",
        "group.groupCreated" => "任务组创建成功",
        "group.groupUpdated" => "任务组更新成功",
        "group.groupDeleted" => "任务组删除成功",
        "group.deleteConfirm" => "删除任务组不会删除其中的任务，确定要删除吗？",
        "group.deleteGroupTitle" => "删除任务组",
        "group.noGroups" => "暂无任务组",
        "group.groupNamePlaceholder" => "请输入任务组名称",
        "group.groupNameRequired" => "请输入任务组名称",
        "group.groupNameLengthRule" => "长度在 1 到 20 个字符",
        "group.operationFailed" => "操作失败",
        "group.deleteSuccess" => "删除成功",
        "group.deleteFailed" => "删除失败",

        // 步骤
        "step.title" => "执行步骤",
        "step.steps" => "子步骤",
        "step.step" => "步骤",
        "step.addStep" => "添加步骤",
        "step.editStep" => "编辑步骤",
        "step.deleteStep" => "删除步骤",
        "step.deleteConfirm" => "确定要删除这个步骤吗？",
        "step.stepTitle" => "步骤标题",
        "step.stepCreated" => "步骤添加成功",
        "step.stepUpdated" => "步骤更新成功",
        "step.stepDeleted" => "步骤删除成功",
        "step.noSteps" => "暂无执行步骤",
        "step.stepPlaceholder" => "请输入步骤标题",
        "step.stepStatusUpdateFailed" => "步骤状态更新失败",
        "step.addStepFailed" => "添加步骤失败",
        "step.updateStepFailed" => "更新步骤失败",
        "step.deleteStepFailed" => "删除步骤失败",

        // 统计
        "stats.title" => "统计",
        "stats.total" => "总计",
        "stats.completed" => "已完成",
        "stats.inProgress" => "进行中",
        "stats.todo" => "待办",
        "stats.completionRate" => "完成率",
        "stats.overdue" => "逾期",
        "stats.thisWeek" => "本周",
        "stats.thisMonth" => "本月",
        "stats.taskDetails" => "任务详情",
        "stats.todoTasks" => "待办任务",
        "stats.inProgressTasks" => "进行中",
        "stats.completedTasks" => "已完成",
        "stats.noTodoTasks" => "暂无待办任务",
        "stats.noInProgressTasks" => "暂无进行中任务",
        "stats.noCompletedTasks" => "暂无已完成任务",
        "stats.completedAt" => "完成于",
        "stats.completionTrend" => "完成趋势",
        "stats.created" => "已创建",
        "stats.groupDistribution" => "任务组分布",
        "stats.tagUsage" => "标签使用",
        "stats.byDay" => "按天",
        "stats.byWeek" => "按周",
        "stats.byMonth" => "按月",
        "stats.week" => "周",
        "stats.day" => "日",
        "stats.month" => "月",
        "stats.dashboard" => "仪表盘",
        "stats.report" => "汇报",
        "stats.viewModeDashboard" => "仪表盘",
        "stats.viewModeReport" => "汇报模式",
        "stats.customRange" => "自定义",
        "stats.custom" => "自定义",
        "stats.startDate" => "开始日期",
        "stats.endDate" => "结束日期",
        "stats.apply" => "应用",
        "stats.allTasks" => "所有任务",
        "stats.incompleteTasks" => "未完成任务",
        "stats.noTasks" => "暂无任务",
        "stats.showTimeAndTags" => "显示时间和标签",
        "stats.selectGroups" => "选择任务组",
        "stats.selectTags" => "选择标签",
        "stats.selectStatuses" => "选择状态",
        "stats.dateRange" => "时间范围",

        // 附件
        "attachment.title" => "附件",
        "attachment.attachments" => "附件",
        "attachment.upload" => "上传附件",
        "attachment.download" => "下载附件",
        "attachment.delete" => "删除附件",
        "attachment.deleteAttachment" => "删除附件",
        "attachment.noAttachments" => "暂无附件",
        "attachment.uploadSuccess" => "附件上传成功",
        "attachment.uploadFailed" => "附件上传失败",
        "attachment.deleteSuccess" => "附件删除成功",
        "attachment.deleteFailed" => "附件删除失败",
        "attachment.deleteConfirm" => "确定要删除附件 \"{name}\" 吗？",
        "attachment.openFailed" => "无法打开附件",
        "attachment.selectFiles" => "选择文件",
        "attachment.saveAs" => "另存为",
        "attachment.pendingUpload" => "待上传",

        // 视图
        "view.list" => "列表",
        "view.card" => "卡片",

        // 筛选
        "filter.title" => "筛选",
        "filter.allStatus" => "全部状态",
        "filter.allPriority" => "全部优先级",
        "filter.allGroups" => "全部任务组",
        "filter.selectTags" => "选择标签",
        "filter.startDate" => "开始日期",
        "filter.startDateAfter" => "开始日期之后",
        "filter.endDate" => "结束日期",
        "filter.endDateBefore" => "结束日期之前",
        "filter.reset" => "重置",

        // 设置
        "settings.title" => "设置",
        "settings.app" => "应用",
        "settings.appearance" => "外观",
        "settings.theme" => "主题",
        "settings.themeLight" => "浅色",
        "settings.themeDark" => "深色",
        "settings.themeAuto" => "跟随系统",
        "settings.fontFamily" => "字体",
        "settings.fontSystem" => "系统默认",
        "settings.fontSize" => "字体大小",
        "settings.cornerRadius" => "圆角",
        "settings.language" => "语言",
        "settings.themeColor" => "主题色",
        "settings.backgroundColor" => "背景色",
        "settings.surfaceColor" => "前景色",
        "settings.backgroundImage" => "背景图片",
        "settings.imageOpacity" => "背景图片透明度",
        "settings.appOpacity" => "应用透明度",
        "settings.imageBlur" => "模糊度",
        "settings.backgroundMaterial" => "背景材质",
        "settings.materialSolid" => "实心",
        "settings.materialAcrylic" => "亚克力",
        "settings.materialLiquidGlass" => "液态玻璃",
        "settings.chooseImage" => "选择图片",
        "settings.clearImage" => "清除图片",
        "settings.developerMode" => "开发模式",
        "settings.densityMode" => "展示模式",
        "settings.densityLoose" => "宽松",
        "settings.densityComfortable" => "舒适",
        "settings.densityCompact" => "紧凑",
        "settings.closeBehavior" => "关闭行为",
        "settings.closeDirect" => "直接关闭",
        "settings.closeMinimizeToTray" => "最小化到托盘",
        "settings.autoLaunch" => "开机启动",
        "settings.shortcuts" => "快捷键",
        "settings.globalShortcut" => "全局快捷键（唤起/隐藏窗口）",
        "settings.shortcutPlaceholder" => "例如: CmdOrCtrl+Shift+T",
        "settings.shortcutHint" => "快捷键格式说明：",
        "settings.shortcutCmdOrCtrl" => "Mac 上为 Command，Windows/Linux 上为 Ctrl",
        "settings.shortcutShift" => "Shift 键",
        "settings.shortcutAlt" => "Alt 键（Mac 上为 Option）",
        "settings.shortcutKey" => "字母或数字键",
        "settings.shortcutExample" => "示例：",
        "settings.dataManagement" => "数据管理",
        "settings.dataPath" => "数据路径",
        "settings.changeDataPath" => "修改数据路径",
        "settings.migratingData" => "正在迁移数据",
        "settings.newPath" => "新路径",
        "settings.resetDataPath" => "重置数据路径",
        "settings.migrateDataConfirm" => "同时迁移现有数据",
        "settings.deleteOriginalData" => "迁移后删除原始数据",
        "settings.keepOriginalData" => "保留原始数据",
        "settings.exportData" => "导出数据",
        "settings.exportAllData" => "导出所有数据",
        "settings.importData" => "导入数据",
        "settings.clearData" => "清空数据",
        "settings.clearAllData" => "清空所有数据",
        "settings.about" => "关于",
        "settings.appName" => "RTodo",
        "settings.appVersion" => "版本 {version}",
        "settings.appDescription" => "基于 GPUI 的跨平台待办事项管理应用",
        "settings.logging" => "日志",
        "settings.logLevel" => "日志级别",
        "settings.logDirectory" => "日志目录",
        "settings.defaultLogPath" => "默认路径",
        "settings.logRolling" => "回滚策略",
        "settings.rollingDaily" => "按天",
        "settings.rollingHourly" => "按小时",
        "settings.rollingMinutely" => "按分钟",
        "settings.rollingNever" => "不回滚",
        "settings.logCompress" => "自动压缩",
        "settings.logRetention" => "保留天数",
        "settings.days" => "天",
        "settings.logFiles" => "日志文件",
        "settings.refreshLogFiles" => "刷新列表",
        "settings.manualCompress" => "手动压缩",
        "settings.compressNow" => "立即压缩",
        "settings.selectLogDirectory" => "选择日志目录",
        "settings.changeLogDirectory" => "修改日志目录",

        // 提示
        "messages.success" => "操作成功",
        "messages.error" => "操作失败",
        "messages.confirmDelete" => "确定要删除吗？",
        "messages.dataExported" => "数据导出成功",

        // 日期
        "date.today" => "今天",
        "date.tomorrow" => "明天",
        "date.yesterday" => "昨天",
        "date.week" => "周",
        "date.month" => "月",
        "date.year" => "年",
        "date.hour" => "时",
        "date.minute" => "分",
        "date.second" => "秒",
        "date.sunday" => "日",
        "date.monday" => "一",
        "date.tuesday" => "二",
        "date.wednesday" => "三",
        "date.thursday" => "四",
        "date.friday" => "五",
        "date.saturday" => "六",
        "date.day" => "日",

        // 语言
        "languages.zh-CN" => "简体中文",
        "languages.zh-TW" => "繁體中文",
        "languages.en-US" => "English",
        "languages.ja-JP" => "日本語",

        _ => "未翻译",
    }
}

/// 带占位符的文案替换，占位符写作 `{name}`。
pub fn tf(key: &str, args: &[(&str, &str)]) -> String {
    let mut result = t(key);
    for (name, value) in args {
        result = result.replace(&format!("{{{name}}}"), value);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switches_between_locales() {
        set_locale("zh-CN");
        assert_eq!(t("common.save"), "保存");
        set_locale("en-US");
        assert_eq!(t("common.save"), "Save");
        set_locale("ja-JP");
        assert_eq!(t("common.save"), "保存");
        set_locale("zh-CN");
    }
}
