//! 主工作区：持有界面状态、数据后端与各页面的入口。

use crate::backend::{MockBackend, TodoBackend, TodoPatch};
use crate::constants::{
    BACKGROUND_TEMP_EXTENSION, BACKGROUND_TEMP_PREFIX, DEFAULT_ACCENT, DEFAULT_COLLECTION_ICON,
    DETAIL_BACKDROP_ALPHA, DETAIL_BACKDROP_COLOR, DETAIL_DEFAULT_WIDTH, DETAIL_MAX_WIDTH,
    DETAIL_MIN_WIDTH, GROUP_DIALOG_WIDTH, HOST_EVENT_POLL_INTERVAL, MAX_BACKGROUND_BLUR,
    MAX_FONT_SIZE, MAX_OPACITY, MIN_APP_OPACITY, MIN_FONT_SIZE, SETTINGS_PERSIST_DEBOUNCE,
    TAG_DIALOG_WIDTH,
};
use crate::db::DbWorker;
use crate::host::{AppHost, HostEvent, PersistedUi};
use crate::i18n::t;
use crate::state::{now, Page, Todo, TodoDraft, TodoStatus, UiState, ViewMode};
use crate::store::TodoStore;
use crate::theme;
use crate::views::collections::{CollectionForm, CollectionKind};
use crate::views::widgets::app_button;
use crate::views::{create_dialog::CreateForm, detail::DetailForm};
use gpui_kit::assets::IconName;
use gpui_kit::base::FocusTrapElement as _;
use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::color_picker::{ColorPickerEvent, ColorPickerState};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::select::{SelectEvent, SelectState};
use gpui_kit::component::slider::{SliderEvent, SliderState};
use gpui_kit::component::{
    h_flex, label::Label, v_flex, ActiveTheme as _, Icon, IndexPath, Sizable as _, StyledExt as _,
    WindowExt,
};
use gpui_kit::prelude::*;
use gpui_kit::{
    div, img, px, AnyElement, Context, DragMoveEvent, Entity, FocusHandle, MouseButton, ObjectFit,
    PathPromptOptions, Render, SharedString, Subscription, Window,
};
use std::collections::HashSet;
use std::rc::Rc;

/// 应用主视图。
pub struct Workspace {
    /// 界面状态。
    pub(crate) state: UiState,
    /// 界面数据缓存，渲染路径只读这里。
    pub(crate) store: TodoStore,
    /// 数据库写线程。
    pub(crate) db: DbWorker,
    /// 平台/持久化宿主。
    pub(crate) host: Option<Rc<dyn AppHost>>,
    /// 最近一次已保存的设置快照。
    last_persisted: Option<PersistedUi>,
    /// 是否有待落盘的设置。
    persist_pending: bool,
    /// 宿主事件循环是否已启动。
    host_loop_started: bool,
    /// 顶部搜索框状态。
    pub(crate) search_input: Entity<InputState>,
    /// 外观设置中的字号输入框。
    pub(crate) font_size_input: Entity<InputState>,
    /// 外观设置中的自定义主题色选择器。
    pub(crate) theme_color_picker: Entity<ColorPickerState>,
    /// 外观设置中的背景色选择器。
    pub(crate) background_color_picker: Entity<ColorPickerState>,
    /// 外观设置中的前景色选择器。
    pub(crate) surface_color_picker: Entity<ColorPickerState>,
    /// 背景图片透明度。
    pub(crate) background_opacity_slider: Entity<SliderState>,
    /// 应用整体透明度。
    pub(crate) app_opacity_slider: Entity<SliderState>,
    /// 背景图片模糊度。
    pub(crate) background_blur_slider: Entity<SliderState>,
    /// 处理后的背景图片缓存路径。
    background_render_image: Option<std::path::PathBuf>,
    /// 背景图片处理代数，用于丢弃过期的后台结果。
    background_generation: u64,
    /// 筛选：状态下拉。
    pub(crate) filter_status_select: Entity<SelectState<SearchableVec<String>>>,
    /// 筛选：优先级下拉。
    pub(crate) filter_priority_select: Entity<SelectState<SearchableVec<String>>>,
    /// 筛选：任务组下拉。
    pub(crate) filter_group_select: Entity<SelectState<SearchableVec<String>>>,
    /// 筛选：标签下拉。
    pub(crate) filter_tag_select: Entity<SelectState<SearchableVec<String>>>,
    /// 设置页：字体下拉（可搜索，列出系统全部字体）。
    pub(crate) font_select: Entity<SelectState<SearchableVec<String>>>,
    /// 字体下拉的选项列表（用于把当前字体族映射回索引）。
    font_items: Vec<String>,
    /// 当前选中的任务。
    pub(crate) selected_id: Option<i64>,
    /// 展开子步骤的任务集合。
    pub(crate) expanded_steps: HashSet<i64>,
    /// 详情抽屉的表单实体。
    pub(crate) detail: Option<Entity<DetailForm>>,
    /// 详情抽屉宽度。
    pub(crate) detail_width: f32,
    /// 拖动详情抽屉左边缘时的起点（鼠标 x、初始宽度）。
    pub(crate) detail_drag_origin: Option<(f32, f32)>,
    /// 拖动侧边栏右边缘时的起点（鼠标 x、初始宽度）。
    pub(crate) sidebar_drag_origin: Option<(f32, f32)>,
    /// 详情抽屉的焦点句柄，用于聚焦与焦点陷阱。
    detail_focus: FocusHandle,
    /// 新建任务的表单实体。
    pub(crate) create: Option<Entity<CreateForm>>,
    /// 筛选栏是否展开。
    pub(crate) filter_open: bool,
    /// 等待二次确认删除的任务。
    pub(crate) pending_delete: Option<i64>,
    _search_subscription: Subscription,
    _font_size_subscription: Subscription,
    _font_subscription: Subscription,
    _theme_color_subscription: Subscription,
    _filter_subscriptions: Vec<Subscription>,
    _background_subscriptions: Vec<Subscription>,
}

impl Workspace {
    /// 创建工作区（内存示例后端），并订阅搜索框变化。
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::with_backend(Box::new(MockBackend::new()), window, cx)
    }

    /// 使用指定后端创建工作区。
    ///
    /// 该构造函数供应用入口注入 SQLite 后端；UI 组件只依赖
    /// [`TodoBackend`] trait，不感知具体存储。
    pub fn with_backend(
        backend: Box<dyn TodoBackend + Send>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let store = TodoStore::load(backend.as_ref());
        let db = DbWorker::start(backend);
        crate::i18n::set_locale("zh-CN");
        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(t("common.searchPlaceholder")));
        let search_subscription =
            cx.subscribe(&search_input, |this, entity, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    let value = entity.read(cx).value().to_string();
                    if this.state.search != value {
                        this.state.search = value;
                        cx.notify();
                    }
                }
            });
        let font_size_input = cx.new(|cx| {
            InputState::new(window, cx).default_value(UiState::default().font_size.to_string())
        });
        let font_size_subscription =
            cx.subscribe(&font_size_input, |this, entity, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    let raw = entity.read(cx).value().to_string();
                    if let Ok(size) = raw.trim().parse::<u16>() {
                        let size = size.clamp(MIN_FONT_SIZE, MAX_FONT_SIZE);
                        if this.state.font_size != size {
                            this.state.font_size = size;
                            theme::apply_state(cx, &this.state, None);
                            cx.notify();
                        }
                    }
                }
            });
        let default_color = UiState::default().theme_color;
        let theme_color_picker = cx.new(|cx| {
            let mut state = ColorPickerState::new(window, cx);
            state.set_value(theme::color(default_color), window, cx);
            state
        });
        let theme_color_subscription = cx.subscribe_in(
            &theme_color_picker,
            window,
            |this, _, event: &ColorPickerEvent, window, cx| {
                if let ColorPickerEvent::Change(Some(value)) = event {
                    let value = theme::to_u32(*value);
                    if this.state.theme_color != value {
                        this.state.theme_color = value;
                        theme::apply_state(cx, &this.state, Some(window));
                        cx.notify();
                    }
                }
            },
        );

        let fallback_background = UiState::default()
            .background_color
            .unwrap_or_else(|| theme::to_u32(cx.theme().background));
        let background_color_picker = cx.new(|cx| {
            let mut state = ColorPickerState::new(window, cx);
            state.set_value(theme::color(fallback_background), window, cx);
            state
        });
        let background_opacity_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(f32::from(MAX_OPACITY))
                .step(1.0)
                .default_value(f32::from(crate::constants::DEFAULT_OPACITY))
        });
        let app_opacity_slider = cx.new(|_| {
            SliderState::new()
                .min(f32::from(MIN_APP_OPACITY))
                .max(f32::from(MAX_OPACITY))
                .step(1.0)
                .default_value(f32::from(crate::constants::DEFAULT_OPACITY))
        });
        let surface_color_picker = cx.new(|cx| {
            let mut state = ColorPickerState::new(window, cx);
            state.set_value(theme::color(theme::to_u32(cx.theme().popover)), window, cx);
            state
        });
        let background_blur_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(f32::from(MAX_BACKGROUND_BLUR))
                .step(1.0)
                .default_value(0.0)
        });
        let mut background_subscriptions = Vec::new();
        background_subscriptions.push(cx.subscribe(
            &background_color_picker,
            |this, _, event: &ColorPickerEvent, cx| {
                if let ColorPickerEvent::Change(Some(value)) = event {
                    this.state.background_color = Some(theme::to_u32(*value));
                    cx.notify();
                }
            },
        ));
        background_subscriptions.push(cx.subscribe_in(
            &surface_color_picker,
            window,
            |this, _, event: &ColorPickerEvent, window, cx| {
                if let ColorPickerEvent::Change(Some(value)) = event {
                    this.state.surface_color = Some(theme::to_u32(*value));
                    theme::apply_state(cx, &this.state, Some(window));
                    cx.notify();
                }
            },
        ));
        background_subscriptions.push(cx.subscribe_in(
            &app_opacity_slider,
            window,
            |this, _, event: &SliderEvent, window, cx| {
                if let SliderEvent::Change(value) = event {
                    this.state.app_opacity = value
                        .end()
                        .round()
                        .clamp(f32::from(MIN_APP_OPACITY), f32::from(MAX_OPACITY))
                        as u8;
                    theme::apply_state(cx, &this.state, Some(window));
                    cx.notify();
                }
            },
        ));
        background_subscriptions.push(cx.subscribe(
            &background_opacity_slider,
            |this, _, event: &SliderEvent, cx| {
                if let SliderEvent::Change(value) = event {
                    this.state.background_opacity =
                        value.end().round().clamp(0.0, f32::from(MAX_OPACITY)) as u8;
                    cx.notify();
                }
            },
        ));
        background_subscriptions.push(cx.subscribe(
            &background_blur_slider,
            |this, _, event: &SliderEvent, cx| match event {
                SliderEvent::Change(value) => {
                    this.state.background_blur = value
                        .end()
                        .round()
                        .clamp(0.0, f32::from(MAX_BACKGROUND_BLUR))
                        as u8;
                    cx.notify();
                }
                SliderEvent::Release(value) => {
                    this.state.background_blur = value
                        .end()
                        .round()
                        .clamp(0.0, f32::from(MAX_BACKGROUND_BLUR))
                        as u8;
                    this.rebuild_background_image(cx);
                    cx.notify();
                }
            },
        ));

        let groups = store.groups().to_vec();
        let tags = store.tags().to_vec();
        let filter_status_select = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(crate::views::filters::status_items()),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });
        let filter_priority_select = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(crate::views::filters::priority_items()),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });
        let filter_group_select = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(crate::views::filters::group_items(&groups)),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });
        let filter_tag_select = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(crate::views::filters::tag_items(&tags)),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });
        // 设置页字体下拉：列出系统安装的全部字体，并支持搜索。
        let font_items = crate::views::fonts::items(cx.text_system().all_font_names());
        let font_select = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(font_items.clone()),
                Some(crate::views::fonts::selected_index(
                    &font_items,
                    crate::constants::DEFAULT_FONT_FAMILY,
                )),
                window,
                cx,
            )
            // 开启搜索框：系统字体通常有几百个，需要按名称过滤。
            .searchable(true)
        });
        let font_subscription = cx.subscribe_in(
            &font_select,
            window,
            |this, _, event: &SelectEvent<SearchableVec<String>>, window, cx| {
                if let SelectEvent::Confirm(Some(value)) = event {
                    let family = crate::views::fonts::family_from(value);
                    this.set_font_family(family, window, cx);
                }
            },
        );
        let mut filter_subscriptions = Vec::new();
        filter_subscriptions.push(cx.subscribe(
            &filter_status_select,
            |this, _, event: &SelectEvent<SearchableVec<String>>, cx| {
                if let SelectEvent::Confirm(Some(value)) = event {
                    this.state.filter.status = crate::views::filters::status_from(value);
                    cx.notify();
                }
            },
        ));
        filter_subscriptions.push(cx.subscribe(
            &filter_priority_select,
            |this, _, event: &SelectEvent<SearchableVec<String>>, cx| {
                if let SelectEvent::Confirm(Some(value)) = event {
                    this.state.filter.priority = crate::views::filters::priority_from(value);
                    cx.notify();
                }
            },
        ));
        filter_subscriptions.push(cx.subscribe(
            &filter_group_select,
            |this, _, event: &SelectEvent<SearchableVec<String>>, cx| {
                if let SelectEvent::Confirm(Some(value)) = event {
                    let groups = this.store.groups();
                    this.state.filter.group_id = crate::views::filters::group_from(value, groups);
                    cx.notify();
                }
            },
        ));
        filter_subscriptions.push(cx.subscribe(
            &filter_tag_select,
            |this, _, event: &SelectEvent<SearchableVec<String>>, cx| {
                if let SelectEvent::Confirm(Some(value)) = event {
                    let tags = this.store.tags();
                    this.state.filter.tag_ids = crate::views::filters::tag_from(value, tags);
                    cx.notify();
                }
            },
        ));

        let workspace = Self {
            state: UiState::default(),
            store,
            db,
            host: None,
            last_persisted: None,
            persist_pending: false,
            host_loop_started: false,
            search_input,
            font_size_input,
            theme_color_picker,
            background_color_picker,
            surface_color_picker,
            background_opacity_slider,
            app_opacity_slider,
            background_blur_slider,
            background_render_image: None,
            background_generation: 0,
            filter_status_select,
            filter_priority_select,
            filter_group_select,
            filter_tag_select,
            font_select,
            font_items,
            _font_subscription: font_subscription,
            selected_id: None,
            expanded_steps: HashSet::new(),
            detail: None,
            detail_width: DETAIL_DEFAULT_WIDTH,
            detail_drag_origin: None,
            sidebar_drag_origin: None,
            detail_focus: cx.focus_handle(),
            create: None,
            filter_open: false,
            pending_delete: None,
            _search_subscription: search_subscription,
            _font_size_subscription: font_size_subscription,
            _theme_color_subscription: theme_color_subscription,
            _filter_subscriptions: filter_subscriptions,
            _background_subscriptions: background_subscriptions,
        };
        theme::apply_state(cx, &workspace.state, Some(window));
        window.set_background_appearance(background_appearance_for(
            workspace.state.background_material,
        ));
        workspace
    }

    /// 注入应用宿主（平台事件与设置持久化）。
    pub fn with_host(
        mut self,
        host: Rc<dyn AppHost>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        if let Some(ui) = host.initial_ui() {
            ui.apply_to(&mut self.state);
        }
        crate::i18n::set_locale(&self.state.language);
        self.last_persisted = Some(PersistedUi::from_state(&self.state));
        // 持久化的字体在构造之后才应用到状态，这里把下拉选中项同步过去。
        self.sync_font_select(window, cx);
        self.host = Some(host);
        if let Some(host) = &self.host {
            host.set_log_level(&self.state.log_level);
        }
        theme::apply_state(cx, &self.state, Some(window));
        if self.state.background_image.is_some() {
            self.rebuild_background_image(cx);
        }
        self
    }

    /// 设置初始页面（供示例或后续恢复上次会话使用）。
    pub fn with_start_page(mut self, page: Page) -> Self {
        self.state.page = page;
        self
    }

    /// 拖动侧边栏：按鼠标位置更新菜单宽度。
    fn drag_sidebar_to(&mut self, event: &gpui_kit::MouseMoveEvent, cx: &mut Context<Self>) {
        if event.pressed_button != Some(MouseButton::Left) {
            return;
        }
        let Some((origin_x, origin_width)) = self.sidebar_drag_origin else {
            return;
        };
        let delta = f32::from(event.position.x) - origin_x;
        let width = (origin_width + delta).clamp(
            crate::constants::SIDEBAR_MIN_WIDTH,
            crate::constants::SIDEBAR_MAX_WIDTH,
        );
        self.state.sidebar_width = Some(width.round() as u16);
        cx.notify();
    }

    /// 把当前字体族同步到字体下拉的选中项。
    pub(crate) fn sync_font_select(&self, window: &mut Window, cx: &mut Context<Self>) {
        let index = crate::views::fonts::selected_index(&self.font_items, &self.state.font_family);
        self.font_select.update(cx, |state, cx| {
            state.set_selected_index(Some(index), window, cx);
        });
    }

    /// 当前页面下可见的任务（已应用搜索与筛选，已排序）。
    pub(crate) fn visible_todos(&self) -> Vec<&Todo> {
        self.store.visible(
            self.state.page,
            &self.state.search,
            &self.state.filter,
            now(),
        )
    }

    /// 某个页面上的任务数量（不受搜索与筛选影响）。
    pub(crate) fn count_for(&self, page: Page) -> usize {
        self.store.count_for(page, now())
    }

    /// 提交一个数据库写操作，并在完成后把结果应用到界面缓存。
    fn write<T, F, A>(&mut self, cx: &mut Context<Self>, operation: F, apply: A)
    where
        T: Send + 'static,
        F: FnOnce(&mut dyn TodoBackend) -> T + Send + 'static,
        A: FnOnce(&mut Self, &mut Context<Self>, T) + 'static,
    {
        let receiver = self.db.submit(operation);
        cx.spawn(async move |this, cx| {
            let Ok(value) = receiver.await else {
                return;
            };
            let _ = this.update(cx, |workspace, cx| {
                apply(workspace, cx, value);
                cx.notify();
            });
        })
        .detach();
    }

    /// 把写操作返回的任务合并进缓存，并同步打开的详情表单。
    fn apply_todo(&mut self, cx: &mut Context<Self>, todo: Option<Todo>) {
        if let Some(todo) = todo {
            self.apply_optimistic(cx, todo);
        }
    }

    /// 乐观更新缓存与详情表单，保证连续点击基于最新状态计算。
    fn apply_optimistic(&mut self, cx: &mut Context<Self>, todo: Todo) {
        if let Some(form) = self.detail.clone() {
            if self.selected_id == Some(todo.id) {
                let snapshot = todo.clone();
                form.update(cx, |form, cx| form.sync_children(&snapshot, cx));
            }
        }
        self.store.upsert_todo(todo);
        cx.notify();
    }

    /// 启动平台事件轮询。
    fn start_host_loop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.host_loop_started {
            return;
        }
        let Some(host) = self.host.clone() else {
            return;
        };
        self.host_loop_started = true;
        attach_host_window(&host, window);

        // 窗口关闭时先落盘；开启“关闭到托盘”则隐藏窗口而不是退出。
        let weak = cx.entity().downgrade();
        window.on_window_should_close(cx, move |window, cx| {
            weak.update(cx, |workspace, _cx| {
                workspace.flush_settings();
                if workspace.state.close_to_tray {
                    let hidden = workspace
                        .host
                        .as_ref()
                        .is_some_and(|host| host.hide_window());
                    if !hidden {
                        window.minimize_window();
                    }
                    false
                } else {
                    true
                }
            })
            .unwrap_or(true)
        });

        cx.spawn_in(window, async move |this, cx| loop {
            cx.background_executor()
                .timer(HOST_EVENT_POLL_INTERVAL)
                .await;
            let Some(event) = host.poll_event() else {
                continue;
            };
            let updated = this.update_in(cx, |workspace, window, cx| {
                workspace.handle_host_event(event, window, cx);
            });
            if updated.is_err() {
                break;
            }
        })
        .detach();
    }

    /// 处理平台事件。
    fn handle_host_event(&mut self, event: HostEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            HostEvent::ShowWindow => {
                let shown = self.host.as_ref().is_some_and(|host| host.show_window());
                if !shown {
                    window.activate_window();
                }
            }
            HostEvent::Quit => {
                self.flush_settings();
                cx.quit();
            }
            HostEvent::ToggleWindow => {
                let toggled = self.host.as_ref().is_some_and(|host| host.toggle_window());
                if !toggled {
                    if window.is_window_active() {
                        window.minimize_window();
                    } else {
                        window.activate_window();
                    }
                }
            }
            HostEvent::ToggleAutolaunch(enabled) => {
                let applied = self
                    .host
                    .as_ref()
                    .is_some_and(|host| host.set_autolaunch(enabled).is_ok());
                if applied {
                    self.state.auto_launch = enabled;
                    self.save_if_dirty(cx);
                }
                cx.notify();
            }
            HostEvent::AutolaunchChanged(enabled) => {
                self.state.auto_launch = enabled;
                cx.notify();
            }
        }
    }

    /// 立即把待保存的设置写入磁盘。
    fn flush_settings(&mut self) {
        let Some(host) = self.host.clone() else {
            return;
        };
        let snapshot = PersistedUi::from_state(&self.state);
        if self.last_persisted.as_ref() != Some(&snapshot) {
            host.save_ui(&snapshot);
            self.last_persisted = Some(snapshot);
        }
        self.persist_pending = false;
    }

    /// 设置变化后，延迟落盘避免拖动滑块时频繁写文件。
    fn save_if_dirty(&mut self, cx: &mut Context<Self>) {
        if self.host.is_none() {
            return;
        }
        let snapshot = PersistedUi::from_state(&self.state);
        if self.last_persisted.as_ref() == Some(&snapshot) || self.persist_pending {
            return;
        }
        self.persist_pending = true;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(SETTINGS_PERSIST_DEBOUNCE)
                .await;
            let _ = this.update(cx, |workspace, cx| {
                workspace.flush_settings();
                cx.notify();
            });
        })
        .detach();
    }

    /// 打开新建任务对话框。
    pub(crate) fn open_create(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let workspace = cx.entity().downgrade();
        let groups = self.store.groups().to_vec();
        let tags = self.store.tags().to_vec();
        // 根据当前页面/筛选条件预填任务组、标签与优先级。
        let defaults = crate::state::CreateDefaults::from_state(&self.state);
        let form = cx.new(|cx| CreateForm::new(workspace, groups, tags, defaults, window, cx));
        self.create = Some(form.clone());

        let form_for_dialog = form.clone();
        window.open_dialog(cx, move |dialog, _window, _cx| {
            let form = form_for_dialog.clone();
            dialog
                .title(t("todo.createTodo"))
                .w(px(560.0))
                .content(move |content, window, _cx| {
                    let _ = window;
                    content.child(form.clone())
                })
        });
    }

    /// 打开任务详情 Sheet。
    pub(crate) fn open_detail(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(todo) = self.store.todo(id).cloned() else {
            return;
        };
        let workspace = cx.entity().downgrade();
        let groups = self.store.groups().to_vec();
        let tags = self.store.tags().to_vec();
        let form = cx.new(|cx| DetailForm::new(workspace, todo, groups, tags, window, cx));
        self.detail = Some(form);
        self.selected_id = Some(id);
        window.focus(&self.detail_focus, cx);
        cx.notify();
    }

    /// 关闭任务详情面板。
    pub(crate) fn close_detail(&mut self, cx: &mut Context<Self>) {
        self.detail = None;
        self.selected_id = None;
        cx.notify();
    }

    /// 点击列表中的任务：抽屉已打开时只折叠抽屉，不切换任务。
    pub(crate) fn todo_clicked(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        if self.detail.is_some() {
            self.close_detail(cx);
        } else {
            self.open_detail(id, window, cx);
        }
    }

    /// 读取任务快照，供详情表单同步步骤与附件。
    pub(crate) fn todo_snapshot(&self, id: i64) -> Option<Todo> {
        self.store.todo(id).cloned()
    }

    /// 新建任务成功后清理表单引用。
    pub(crate) fn finish_create(&mut self, cx: &mut Context<Self>) {
        self.create = None;
        cx.notify();
    }

    /// 将任务标记为完成 / 未完成。
    pub(crate) fn toggle_done(&mut self, id: i64, cx: &mut Context<Self>) {
        let Some(todo) = self.store.todo(id) else {
            return;
        };
        let next = if todo.status.is_done() {
            TodoStatus::Todo
        } else {
            TodoStatus::Done
        };
        self.pending_delete = None;
        self.set_status(id, next, cx);
    }

    /// 设置任务状态。
    pub(crate) fn set_status(&mut self, id: i64, status: TodoStatus, cx: &mut Context<Self>) {
        let Some(old) = self.store.todo(id).cloned() else {
            return;
        };
        let mut optimistic = old.clone();
        optimistic.status = status;
        optimistic.completed_at = status.is_done().then_some(now());
        self.apply_optimistic(cx, optimistic);
        self.write(
            cx,
            move |backend| backend.set_status(id, status),
            move |workspace, cx, todo| match todo {
                Some(todo) => workspace.apply_todo(cx, Some(todo)),
                None => workspace.apply_optimistic(cx, old),
            },
        );
    }

    /// 切换星标。
    pub(crate) fn toggle_star(&mut self, id: i64, cx: &mut Context<Self>) {
        let Some(old) = self.store.todo(id).cloned() else {
            return;
        };
        let starred = !old.starred;
        let mut optimistic = old.clone();
        optimistic.starred = starred;
        self.apply_optimistic(cx, optimistic);
        self.write(
            cx,
            move |backend| backend.set_starred(id, starred),
            move |workspace, cx, todo| match todo {
                Some(todo) => workspace.apply_todo(cx, Some(todo)),
                None => workspace.apply_optimistic(cx, old),
            },
        );
    }

    /// 删除任务（第一次调用只进入待确认状态）。
    pub(crate) fn request_delete(&mut self, id: i64, cx: &mut Context<Self>) {
        if self.pending_delete == Some(id) {
            self.delete_todo(id, cx);
        } else {
            self.pending_delete = Some(id);
            cx.notify();
        }
    }

    /// 直接删除任务，用于详情 Sheet 的确认删除。
    pub(crate) fn delete_todo(&mut self, id: i64, cx: &mut Context<Self>) {
        self.pending_delete = None;
        if self.selected_id == Some(id) {
            self.selected_id = None;
        }
        self.write(
            cx,
            move |backend| backend.delete_todo(id),
            move |workspace, _, removed| {
                if removed {
                    workspace.store.remove_todo(id);
                }
            },
        );
    }

    /// 保存详情表单提交的任务，只提交真正变化的字段。
    pub(crate) fn save_todo(&mut self, todo: Todo, cx: &mut Context<Self>) {
        let id = todo.id;
        let Some(old) = self.store.todo(id) else {
            return;
        };
        let patch = TodoPatch::between(old, &todo);
        if patch.is_empty() {
            self.selected_id = Some(id);
            cx.notify();
            return;
        }
        self.selected_id = Some(id);
        self.write(
            cx,
            move |backend| backend.update_todo(patch),
            |workspace, cx, todo| workspace.apply_todo(cx, todo),
        );
    }

    /// 切换子步骤。
    pub(crate) fn toggle_step(&mut self, todo_id: i64, step_id: i64, cx: &mut Context<Self>) {
        self.write(
            cx,
            move |backend| backend.toggle_step(todo_id, step_id),
            |workspace, cx, todo| workspace.apply_todo(cx, todo),
        );
    }

    /// 添加子步骤。
    pub(crate) fn add_step(&mut self, todo_id: i64, title: &str, cx: &mut Context<Self>) {
        let title = title.to_string();
        self.write(
            cx,
            move |backend| backend.add_step(todo_id, &title),
            |workspace, cx, todo| workspace.apply_todo(cx, todo),
        );
    }

    /// 删除子步骤。
    pub(crate) fn delete_step(&mut self, todo_id: i64, step_id: i64, cx: &mut Context<Self>) {
        self.write(
            cx,
            move |backend| backend.delete_step(todo_id, step_id),
            |workspace, cx, todo| workspace.apply_todo(cx, todo),
        );
    }

    /// 删除附件。
    pub(crate) fn delete_attachment(
        &mut self,
        todo_id: i64,
        attachment_id: i64,
        cx: &mut Context<Self>,
    ) {
        self.write(
            cx,
            move |backend| backend.delete_attachment(todo_id, attachment_id),
            |workspace, cx, todo| workspace.apply_todo(cx, todo),
        );
    }

    /// 从真实文件上传附件。
    pub(crate) fn upload_attachment(
        &mut self,
        todo_id: i64,
        path: &std::path::Path,
        cx: &mut Context<Self>,
    ) {
        let path = path.to_path_buf();
        self.write(
            cx,
            move |backend| backend.upload_attachment(todo_id, &path),
            |workspace, cx, todo| workspace.apply_todo(cx, todo),
        );
    }

    /// 新建任务组。
    pub(crate) fn open_group_create(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_collection(
            CollectionKind::Group,
            None,
            String::new(),
            DEFAULT_COLLECTION_ICON,
            DEFAULT_ACCENT,
            window,
            cx,
        );
    }

    /// 编辑任务组。
    pub(crate) fn open_group_edit(
        &mut self,
        group: crate::state::Group,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_collection(
            CollectionKind::Group,
            Some(group.id),
            group.name,
            if group.icon.is_empty() {
                DEFAULT_COLLECTION_ICON
            } else {
                &group.icon
            },
            group.color,
            window,
            cx,
        );
    }

    /// 新建标签。
    pub(crate) fn open_tag_create(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_collection(
            CollectionKind::Tag,
            None,
            String::new(),
            DEFAULT_COLLECTION_ICON,
            DEFAULT_ACCENT,
            window,
            cx,
        );
    }

    /// 编辑标签。
    pub(crate) fn open_tag_edit(
        &mut self,
        tag: crate::state::Tag,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_collection(
            CollectionKind::Tag,
            Some(tag.id),
            tag.name,
            DEFAULT_COLLECTION_ICON,
            tag.color,
            window,
            cx,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn open_collection(
        &mut self,
        kind: CollectionKind,
        id: Option<i64>,
        name: String,
        icon: &str,
        color: u32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let workspace = cx.entity().downgrade();
        let form = cx.new(|cx| {
            CollectionForm::new(
                workspace,
                kind,
                id,
                name,
                icon.to_string(),
                color,
                window,
                cx,
            )
        });
        let title = match (kind, id) {
            (CollectionKind::Group, None) => t("group.title").to_string(),
            (CollectionKind::Group, Some(_)) => {
                format!("{} {}", t("common.edit"), t("group.title"))
            }
            (CollectionKind::Tag, None) => t("tag.title").to_string(),
            (CollectionKind::Tag, Some(_)) => {
                format!("{} {}", t("common.edit"), t("tag.title"))
            }
        };
        let width = if kind == CollectionKind::Group {
            GROUP_DIALOG_WIDTH
        } else {
            TAG_DIALOG_WIDTH
        };
        window.open_dialog(cx, move |dialog, _, _| {
            let form = form.clone();
            dialog
                .title(SharedString::from(title.clone()))
                .w(px(width))
                .content(move |content, _, _| content.child(form.clone()))
        });
    }

    /// 新建任务组。
    pub(crate) fn create_group(
        &mut self,
        name: &str,
        icon: &str,
        color: u32,
        cx: &mut Context<Self>,
    ) {
        let name = name.to_string();
        let icon = icon.to_string();
        self.write(
            cx,
            move |backend| backend.create_group(&name, &icon, color),
            |workspace, _, group| {
                if let Some(group) = group {
                    workspace.store.upsert_group(group);
                }
            },
        );
    }

    /// 更新任务组。
    pub(crate) fn update_group(
        &mut self,
        id: i64,
        name: &str,
        icon: &str,
        color: u32,
        cx: &mut Context<Self>,
    ) {
        let name = name.to_string();
        let icon = icon.to_string();
        self.write(
            cx,
            move |backend| backend.update_group(id, &name, &icon, color),
            |workspace, _, group| {
                if let Some(group) = group {
                    workspace.store.upsert_group(group);
                }
            },
        );
    }

    /// 删除任务组。
    pub(crate) fn delete_group(&mut self, id: i64, cx: &mut Context<Self>) {
        self.write(
            cx,
            move |backend| backend.delete_group(id),
            move |workspace, cx, removed| {
                if removed {
                    workspace.store.remove_group(id);
                    if workspace.state.page == Page::Group(id) {
                        workspace.state.page = Page::AllTodos;
                    }
                    cx.notify();
                }
            },
        );
    }

    /// 新建标签。
    pub(crate) fn create_tag(&mut self, name: &str, color: u32, cx: &mut Context<Self>) {
        let name = name.to_string();
        self.write(
            cx,
            move |backend| backend.create_tag(&name, color),
            |workspace, _, tag| {
                if let Some(tag) = tag {
                    workspace.store.upsert_tag(tag);
                }
            },
        );
    }

    /// 更新标签。
    pub(crate) fn update_tag(&mut self, id: i64, name: &str, color: u32, cx: &mut Context<Self>) {
        let name = name.to_string();
        self.write(
            cx,
            move |backend| backend.update_tag(id, &name, color),
            |workspace, _, tag| {
                if let Some(tag) = tag {
                    workspace.store.upsert_tag(tag);
                }
            },
        );
    }

    /// 删除标签。
    pub(crate) fn delete_tag(&mut self, id: i64, cx: &mut Context<Self>) {
        self.write(
            cx,
            move |backend| backend.delete_tag(id),
            move |workspace, cx, removed| {
                if removed {
                    workspace.store.remove_tag(id);
                    if workspace.state.page == Page::Tag(id) {
                        workspace.state.page = Page::AllTodos;
                    }
                    cx.notify();
                }
            },
        );
    }

    /// 新建任务（由对话框调用）。
    pub(crate) fn create_todo(&mut self, draft: TodoDraft, cx: &mut Context<Self>) {
        self.create = None;
        self.write(
            cx,
            move |backend| backend.create_todo(draft),
            |workspace, cx, todo| {
                if let Some(todo) = todo {
                    workspace.selected_id = Some(todo.id);
                    workspace.store.upsert_todo(todo);
                }
                cx.notify();
            },
        );
    }

    /// 切换侧边栏折叠状态。
    pub(crate) fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.state.sidebar_collapsed = !self.state.sidebar_collapsed;
        cx.notify();
    }

    /// 切换页面。
    pub(crate) fn go_to(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        self.state.page = page;
        self.pending_delete = None;

        // 任务组/标签页只按归属过滤、不叠加其他筛选条件，
        // 因此切入时清空筛选栏，避免下拉框显示的条件与列表结果不一致。
        if matches!(page, Page::Group(_) | Page::Tag(_)) && !self.state.filter.is_empty() {
            self.state.filter.reset();
            self.reset_filter_selects(window, cx);
        }

        cx.notify();
    }

    /// 切换列表 / 卡片视图。
    pub(crate) fn set_view_mode(&mut self, mode: ViewMode, cx: &mut Context<Self>) {
        self.state.view_mode = mode;
        cx.notify();
    }

    /// 重置筛选下拉框到“全部”。
    pub(crate) fn reset_filter_selects(&self, window: &mut Window, cx: &mut Context<Self>) {
        for entity in [
            &self.filter_status_select,
            &self.filter_priority_select,
            &self.filter_group_select,
            &self.filter_tag_select,
        ] {
            entity.update(cx, |state, cx| {
                state.set_selected_index(Some(IndexPath::new(0)), window, cx);
            });
        }
    }

    /// 在浅色 → 深色 → 跟随系统之间循环切换主题。
    pub(crate) fn cycle_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.theme = match self.state.theme {
            crate::state::ThemePreference::Light => crate::state::ThemePreference::Dark,
            crate::state::ThemePreference::Dark => crate::state::ThemePreference::System,
            crate::state::ThemePreference::System => crate::state::ThemePreference::Light,
        };
        theme::apply_state(cx, &self.state, Some(window));
        cx.notify();
    }

    /// 设置主题偏好（设置页使用）。
    pub(crate) fn set_theme(
        &mut self,
        preference: crate::state::ThemePreference,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.theme = preference;
        theme::apply_state(cx, &self.state, Some(window));
        cx.notify();
    }

    /// 设置主题色。
    pub(crate) fn set_theme_color(
        &mut self,
        value: u32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.theme_color = value;
        self.theme_color_picker.update(cx, |state, cx| {
            state.set_value(theme::color(value), window, cx);
        });
        theme::apply_state(cx, &self.state, Some(window));
        cx.notify();
    }

    /// 选择背景图片。
    pub(crate) fn pick_background_image(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(SharedString::from(
                crate::constants::PROMPT_SELECT_BACKGROUND,
            )),
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = receiver.await else {
                return;
            };
            if let Some(path) = paths.into_iter().next() {
                let _ = this.update_in(cx, |this, _window, cx| {
                    this.set_background_image(Some(path), cx);
                });
            }
        })
        .detach();
    }

    /// 设置或清除背景图片。
    pub(crate) fn set_background_image(
        &mut self,
        path: Option<std::path::PathBuf>,
        cx: &mut Context<Self>,
    ) {
        self.state.background_image = path.map(|path| path.to_string_lossy().to_string());
        self.rebuild_background_image(cx);
        cx.notify();
    }

    /// 设置背景材质。
    pub(crate) fn set_background_material(
        &mut self,
        material: crate::state::BackgroundMaterial,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.background_material = material;
        window.set_background_appearance(background_appearance_for(material));
        // 材质只改变窗口背景效果与表面透明度，不重新解码/模糊背景图。
        // 之前这里会按材质 extra_blur 额外叠一次离屏模糊，切换材质时
        // 触发一次大图重算并整窗重建，表现为明显卡顿。
        theme::apply_state(cx, &self.state, Some(window));
        cx.notify();
    }

    /// 重新生成模糊后的背景图片缓存。
    ///
    /// 解码与模糊在后台线程完成，避免拖动模糊滑块时阻塞渲染线程。
    fn rebuild_background_image(&mut self, cx: &mut Context<Self>) {
        use std::hash::{Hash, Hasher};

        self.background_generation = self.background_generation.wrapping_add(1);
        let generation = self.background_generation;
        let Some(path) = self.state.background_image.clone() else {
            self.background_render_image = None;
            return;
        };
        // 模糊只由用户拖动滑块决定。材质不再额外叠加模糊：那会让切换材质
        // 重新解码并模糊整张大图，同时使缓存 key 随材质变化而失效。
        let blur = self.state.background_blur.min(MAX_BACKGROUND_BLUR);
        let mut hasher = std::hash::DefaultHasher::new();
        path.hash(&mut hasher);
        blur.hash(&mut hasher);
        let key = hasher.finish();
        let out = std::env::temp_dir().join(format!(
            "{BACKGROUND_TEMP_PREFIX}{key:016x}.{BACKGROUND_TEMP_EXTENSION}"
        ));
        if out.exists() {
            self.background_render_image = Some(out);
            return;
        }

        self.background_render_image = None;
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let image = image::open(&path).ok()?.to_rgba8();
                    let image = if blur > 0 {
                        image::imageops::blur(&image, f32::from(blur))
                    } else {
                        image
                    };
                    image.save(&out).ok()?;
                    Some(out)
                })
                .await;
            let _ = this.update(cx, |workspace, cx| {
                if workspace.background_generation == generation {
                    workspace.background_render_image = result;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// 设置界面密度并立即重绘。
    pub(crate) fn set_density(
        &mut self,
        density: crate::state::Density,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.density = density;
        theme::apply_state(cx, &self.state, Some(window));
        cx.notify();
    }

    /// 设置界面字体族。
    pub(crate) fn set_font_family(
        &mut self,
        family: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.font_family = family;
        theme::apply_state(cx, &self.state, Some(window));
        cx.notify();
    }

    /// 设置基础圆角。
    pub(crate) fn set_corner_radius(
        &mut self,
        radius: u16,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.corner_radius = radius;
        theme::apply_state(cx, &self.state, Some(window));
        cx.notify();
    }

    /// 推送一条成功通知。
    pub(crate) fn notify_success(
        &mut self,
        message: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.push_notification(Notification::success(message), cx);
    }

    /// 页面主体。
    fn render_body(&self, cx: &mut Context<Self>) -> AnyElement {
        match self.state.page {
            Page::Settings => self.render_settings(cx),
            Page::Stats => self.render_stats(cx),
            _ => v_flex()
                .flex_1()
                .min_h_0()
                .w_full()
                .child(self.render_header(cx))
                .child(self.render_todo_content(cx))
                .into_any_element(),
        }
    }
}

/// 拖动详情抽屉左边缘时的拖拽数据。
#[derive(Clone)]
struct DetailResize;

impl Render for DetailResize {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// 将 GPUI 窗口的原生句柄交给宿主，供托盘/关闭到托盘使用。
#[cfg(target_os = "windows")]
fn attach_host_window(host: &Rc<dyn AppHost>, window: &Window) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    if let Ok(handle) = HasWindowHandle::window_handle(window) {
        if let RawWindowHandle::Win32(win32) = handle.as_raw() {
            host.attach_window(win32.hwnd.get());
        }
    }
}

/// 非 Windows 平台暂不暴露原生句柄，宿主使用 GPUI 回退方法。
#[cfg(not(target_os = "windows"))]
fn attach_host_window(_host: &Rc<dyn AppHost>, _window: &Window) {}

/// 背景材质对应的窗口背景效果。
///
/// Windows 上刻意不使用任何窗口级 backdrop（`Blurred` / `MicaBackdrop`）：
///
/// 1. `Blurred` 会走 `SetWindowCompositionAttribute` 的 acrylic
///    （`ACCENT_ENABLE_ACRYLICBLURBEHIND`），这是已知的拖窗/重绘卡顿来源；
///    Win11 上则改挂 DWM 系统 backdrop，整窗合成开销同样明显。
/// 2. 两种 backdrop 都会填充窗口的非客户区边框（`WS_THICKFRAME` 那圈
///    `border_offset`），在窗口左右（以及上下）画出两条浅灰色色带——
///    这就是选中亚克力后左右出现灰块的原因。
///
/// 因此 Windows 统一用 `Transparent`：由界面自己的 alpha 表达材质
/// （`root_alpha` / `sidebar_alpha` / `surface_alpha` / `tint`），
/// 既没有合成开销，也没有 DWM 绘制的边框色带。
/// macOS 的 `Blurred` 是系统 vibrancy，代价低且不会产生灰带。
fn background_appearance_for(
    material: crate::state::BackgroundMaterial,
) -> gpui_kit::WindowBackgroundAppearance {
    use crate::state::BackgroundMaterial;
    use gpui_kit::WindowBackgroundAppearance;
    match material {
        BackgroundMaterial::Solid => WindowBackgroundAppearance::Transparent,
        BackgroundMaterial::Acrylic | BackgroundMaterial::LiquidGlass => {
            #[cfg(target_os = "macos")]
            {
                WindowBackgroundAppearance::Blurred
            }
            #[cfg(not(target_os = "macos"))]
            {
                WindowBackgroundAppearance::Transparent
            }
        }
    }
}

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.start_host_loop(window, cx);
        self.save_if_dirty(cx);
        let detail = self.detail.clone();
        let background = self
            .state
            .background_color
            .map(theme::color)
            .unwrap_or(cx.theme().background);
        let app_alpha = (f32::from(self.state.app_opacity) / f32::from(MAX_OPACITY))
            .clamp(f32::from(MIN_APP_OPACITY) / f32::from(MAX_OPACITY), 1.0);
        let root_alpha = app_alpha * self.state.background_material.root_alpha();
        // 自绘窗口：内容延伸到窗口边缘，需要自己画一圈边框，并让四个圆角
        // 与 `window_radius` 一致。
        //
        // 注意不能把 `border_1()` 加在根容器上：GPUI 的边框画在元素边界，
        // 会被随后绘制的子元素背景（侧边栏、内容区）整片盖住，于是顶边
        // 只在没有子元素覆盖的地方露出来。这里改为内容之后叠加一层
        // absolute 覆盖层，保证四条边始终完整可见。
        let window_radii = gpui_kit::component::window_corner_radii(window, cx);
        let border = cx.theme().window_border;
        let mut root = div()
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .w_full()
            .rounded_tl(window_radii.top_left)
            .rounded_tr(window_radii.top_right)
            .rounded_bl(window_radii.bottom_left)
            .rounded_br(window_radii.bottom_right)
            .overflow_hidden()
            .bg(background.opacity(root_alpha))
            .text_color(cx.theme().foreground)
            // 侧边栏拖动：在根节点上跟踪鼠标移动，指针离开手柄后仍能收到事件。
            .on_mouse_move(
                cx.listener(|this, event: &gpui_kit::MouseMoveEvent, _, cx| {
                    this.drag_sidebar_to(event, cx);
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.sidebar_drag_origin.take().is_some() {
                        cx.notify();
                    }
                }),
            );

        if let Some(path) = self.background_render_image.clone() {
            let opacity =
                (f32::from(self.state.background_opacity) / f32::from(MAX_OPACITY)) * root_alpha;
            root = root.child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .child(
                        img(path)
                            .object_fit(ObjectFit::Cover)
                            .w_full()
                            .h_full()
                            .opacity(opacity),
                    ),
            );
            let tint = self.state.background_material.tint_alpha();
            if tint > 0.0 {
                root = root.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .bg(background.opacity(tint)),
                );
            }
        }

        // Windows/macOS 隐藏原生标题栏后由我们自绘；Linux 的标题栏由窗口
        // 装饰协议（window_decorations）决定，`appears_transparent` 不生效，
        // 再做一条就会出现双标题栏，因此直接交给平台。
        #[cfg(any(target_os = "windows", target_os = "macos"))]
        {
            root = root.child(crate::views::title_bar::render_title_bar(cx));
        }

        // 内容区：侧边栏 + 主体，独立于标题栏，抽屉与遮罩只覆盖内容区。
        // 主体必须 flex_1 + min_w(0) 来占满“窗口宽度 − 侧边栏”，
        // 不能再写 w_full()——那是 100% 父宽，会和侧边栏一起横向溢出，
        // 在窗口右缘留下一块被裁切出来的浅色带。
        let mut content = div()
            .relative()
            .flex()
            .flex_row()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .w_full()
            .child(self.render_sidebar(cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(0.0))
                    .min_h_0()
                    .child(self.render_body(cx)),
            );

        if let Some(form) = detail {
            let drawer = self.render_detail_drawer(&form, cx);
            content = content
                .child(
                    div()
                        .id("detail-backdrop")
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .occlude()
                        .bg(theme::color(DETAIL_BACKDROP_COLOR).opacity(DETAIL_BACKDROP_ALPHA))
                        .on_click(cx.listener(|this, _, _, cx| this.close_detail(cx))),
                )
                .child(drawer);
        }

        root.child(content)
            // 边框覆盖层：最后绘制，画在全部内容之上，四条边都不会被子元素盖住。
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .rounded_tl(window_radii.top_left)
                    .rounded_tr(window_radii.top_right)
                    .rounded_bl(window_radii.bottom_left)
                    .rounded_br(window_radii.bottom_right)
                    .border_1()
                    .border_color(border),
            )
    }
}

impl Workspace {
    /// 浮动的任务详情抽屉，左边缘可拖动调整宽度。
    fn render_detail_drawer(
        &self,
        form: &Entity<DetailForm>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let width = self.detail_width;
        div()
            .id("detail-drawer")
            .absolute()
            .top_0()
            .right_0()
            .bottom_0()
            .w(px(width))
            .flex()
            .flex_col()
            .bg(cx.theme().background)
            .border_l_1()
            .border_color(cx.theme().border)
            .occlude()
            .on_click(|_, _, cx| cx.stop_propagation())
            .focus_trap("detail-drawer-trap", &self.detail_focus)
            .shadow_xl()
            .child(
                h_flex()
                    .h(px(60.0))
                    .flex_shrink_0()
                    .px_4()
                    .items_center()
                    .justify_between()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                Icon::new(IconName::PanelRight)
                                    .size(px(16.0))
                                    .text_color(cx.theme().muted_foreground),
                            )
                            .child(
                                v_flex()
                                    .gap(px(1.0))
                                    .child(
                                        div()
                                            .text_lg()
                                            .font_bold()
                                            .child(Label::new(t("todo.todoDetail"))),
                                    )
                                    .child(
                                        div().text_xs().child(
                                            Label::new(t("common.edit"))
                                                .text_color(cx.theme().muted_foreground),
                                        ),
                                    ),
                            ),
                    )
                    .child(
                        app_button(cx, "detail-close")
                            .small()
                            .ghost()
                            .icon(IconName::X)
                            .on_click(cx.listener(|this, _, _, cx| this.close_detail(cx))),
                    ),
            )
            .child(div().flex_1().min_h_0().child(form.clone()))
            .child(
                div()
                    .id("detail-resize-handle")
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(px(-3.0))
                    .w(px(6.0))
                    .cursor_col_resize()
                    .hover(move |this| this.bg(theme::accent().opacity(0.35)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, event: &gpui_kit::MouseDownEvent, _, _| {
                            this.detail_drag_origin =
                                Some((f32::from(event.position.x), this.detail_width));
                        }),
                    )
                    .on_mouse_up_out(
                        MouseButton::Left,
                        cx.listener(|this, _, _, _| this.detail_drag_origin = None),
                    )
                    .on_drag(DetailResize, |drag, _, _, cx| {
                        cx.stop_propagation();
                        cx.new(|_| drag.clone())
                    })
                    .on_drag_move(cx.listener(
                        |this, event: &DragMoveEvent<DetailResize>, _, cx| {
                            if let Some((origin_x, origin_width)) = this.detail_drag_origin {
                                let delta = f32::from(event.event.position.x) - origin_x;
                                this.detail_width = (origin_width - delta)
                                    .clamp(DETAIL_MIN_WIDTH, DETAIL_MAX_WIDTH);
                                cx.notify();
                            }
                        },
                    )),
            )
            .into_any_element()
    }
}
