//! 设置页：应用、快捷键、数据、日志、关于 5 个标签页。

use crate::constants::{
    DEFAULT_FONT_FAMILY, DEFAULT_SHORTCUT, FONT_FALLBACK_LABEL, LOG_LEVEL_PRESETS,
    LOG_ROLLING_PRESETS, MIN_LOG_RETENTION_DAYS, PERCENT_SUFFIX, SHORTCUT_PRESETS,
    SLIDER_TRACK_WIDTH, THEME_COLOR_PRESETS, UNIT_PX, VALUE_LABEL_WIDTH,
};
use crate::i18n::t;
use crate::state::{BackgroundMaterial, Density, SettingsTab, ThemePreference};
use crate::theme;
use crate::views::widgets::{app_button, caption, h_line, section_label};
use crate::views::Workspace;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::color_picker::ColorSelect;
use gpui_kit::component::input::NumberInput;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::slider::Slider;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::{
    h_flex, label::Label, v_flex, ActiveTheme as _, Sizable as _, StyledExt as _,
};
use gpui_kit::prelude::*;
use gpui_kit::{div, px, AnyElement, App, Context, Div, SharedString, Window};

impl Workspace {
    /// 渲染设置页。
    pub(crate) fn render_settings(&self, cx: &mut Context<Self>) -> AnyElement {
        let metrics = theme::Metrics::for_density(self.state.density);
        let selected = SettingsTab::ALL
            .iter()
            .position(|tab| *tab == self.state.settings_tab)
            .unwrap_or(0);

        let mut tabs = TabBar::new("settings-tabs")
            .underline()
            .selected_index(selected)
            .on_click(cx.listener(|this, index: &usize, _, cx| {
                if let Some(tab) = SettingsTab::ALL.get(*index) {
                    this.state.settings_tab = *tab;
                    cx.notify();
                }
            }));
        for tab in SettingsTab::ALL {
            tabs = tabs.child(Tab::new().label(t(tab.label_key())));
        }

        let content = match self.state.settings_tab {
            SettingsTab::Appearance => self.settings_appearance(cx),
            SettingsTab::App => self.settings_app(cx),
            SettingsTab::Shortcuts => self.settings_shortcuts(cx),
            SettingsTab::Data => self.settings_data(cx),
            SettingsTab::Logging => self.settings_logging(cx),
            SettingsTab::About => self.settings_about(cx),
        };

        v_flex()
            .flex_1()
            .min_h_0()
            .w_full()
            .child(settings_header(t("settings.title"), cx))
            .child(
                div()
                    .flex_shrink_0()
                    .px(px(24.0))
                    .pt_3()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .child(tabs),
            )
            .child(
                div()
                    .id("settings-scroll")
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_y_scroll()
                    .p(metrics.content_padding)
                    .child(content),
            )
            .into_any_element()
    }

    fn settings_appearance(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut theme_options = h_flex().gap_2();
        for (preference, key) in [
            (ThemePreference::Light, "settings.themeLight"),
            (ThemePreference::Dark, "settings.themeDark"),
            (ThemePreference::System, "settings.themeAuto"),
        ] {
            let active = self.state.theme == preference;
            theme_options = theme_options.child(choice_chip(
                cx,
                format!("theme-{key}"),
                t(key).to_string(),
                active,
                cx.listener(move |this, _, window, cx| this.set_theme(preference, window, cx)),
            ));
        }

        let mut density_options = h_flex().gap_2();
        for (density, key) in [
            (Density::Loose, "settings.densityLoose"),
            (Density::Comfortable, "settings.densityComfortable"),
            (Density::Compact, "settings.densityCompact"),
        ] {
            let active = self.state.density == density;
            density_options = density_options.child(choice_chip(
                cx,
                format!("density-{key}"),
                t(key).to_string(),
                active,
                cx.listener(move |this, _, window, cx| this.set_density(density, window, cx)),
            ));
        }

        let mut color_options = h_flex().gap_3().items_center();
        for value in THEME_COLOR_PRESETS {
            let active = self.state.theme_color == value;
            color_options = color_options.child(
                div()
                    .id(SharedString::from(format!("color-{value:06X}")))
                    .w(px(28.0))
                    .h(px(28.0))
                    .rounded_full()
                    .bg(theme::color(value))
                    .border_2()
                    .border_color(if active {
                        cx.theme().foreground
                    } else {
                        cx.theme().background
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.set_theme_color(value, window, cx)
                    })),
            );
        }
        color_options = color_options.child(
            h_flex()
                .gap_2()
                .items_center()
                .child(ColorSelect::new(&self.theme_color_picker).w(px(160.0)))
                .child(caption(SharedString::from(format!(
                    "#{:06X}",
                    self.state.theme_color
                )))),
        );

        let background_color = self
            .state
            .background_color
            .unwrap_or_else(|| theme::to_u32(cx.theme().background));
        let background_color_control = h_flex()
            .gap_2()
            .items_center()
            .child(ColorSelect::new(&self.background_color_picker).w(px(160.0)))
            .child(caption(SharedString::from(format!(
                "#{background_color:06X}"
            ))));
        let surface_color = self
            .state
            .surface_color
            .unwrap_or_else(|| theme::to_u32(cx.theme().popover));
        let surface_color_control = h_flex()
            .gap_2()
            .items_center()
            .child(ColorSelect::new(&self.surface_color_picker).w(px(160.0)))
            .child(caption(SharedString::from(format!("#{surface_color:06X}"))));
        let image_name = self
            .state
            .background_image
            .as_ref()
            .and_then(|path| {
                std::path::Path::new(path)
                    .file_name()
                    .map(|name| name.to_string_lossy().to_string())
            })
            .unwrap_or_else(|| NOT_SET_LABEL.to_string());
        let image_control = h_flex()
            .gap_2()
            .items_center()
            .flex_wrap()
            .child(
                app_button(cx, "background-image-pick")
                    .small()
                    .icon(IconName::Image)
                    .label(t("settings.chooseImage"))
                    .on_click(
                        cx.listener(|this, _, window, cx| this.pick_background_image(window, cx)),
                    ),
            )
            .child(caption(SharedString::from(image_name)))
            .when(self.state.background_image.is_some(), |this| {
                this.child(
                    app_button(cx, "background-image-clear")
                        .small()
                        .ghost()
                        .label(t("settings.clearImage"))
                        .on_click(
                            cx.listener(|this, _, _, cx| this.set_background_image(None, cx)),
                        ),
                )
            });
        let accent = theme::accent();
        let opacity_control = h_flex()
            .gap_2()
            .items_center()
            .child(
                Slider::new(&self.background_opacity_slider)
                    .w(px(SLIDER_TRACK_WIDTH))
                    .flex_shrink_0()
                    .bg(accent)
                    .text_color(accent),
            )
            .child(
                div()
                    .w(px(VALUE_LABEL_WIDTH))
                    .child(caption(SharedString::from(format!(
                        "{}{}",
                        self.state.background_opacity, PERCENT_SUFFIX
                    )))),
            );
        let app_opacity_control = h_flex()
            .gap_2()
            .items_center()
            .child(
                Slider::new(&self.app_opacity_slider)
                    .w(px(SLIDER_TRACK_WIDTH))
                    .flex_shrink_0()
                    .bg(accent)
                    .text_color(accent),
            )
            .child(
                div()
                    .w(px(VALUE_LABEL_WIDTH))
                    .child(caption(SharedString::from(format!(
                        "{}{}",
                        self.state.app_opacity, PERCENT_SUFFIX
                    )))),
            );
        let blur_control = h_flex()
            .gap_2()
            .items_center()
            .child(
                Slider::new(&self.background_blur_slider)
                    .w(px(SLIDER_TRACK_WIDTH))
                    .flex_shrink_0()
                    .bg(accent)
                    .text_color(accent),
            )
            .child(
                div()
                    .w(px(VALUE_LABEL_WIDTH))
                    .child(caption(SharedString::from(format!(
                        "{} {}",
                        self.state.background_blur, UNIT_PX
                    )))),
            );
        let mut material_options = h_flex().gap_2().flex_wrap();
        for material in [
            BackgroundMaterial::Solid,
            BackgroundMaterial::Acrylic,
            BackgroundMaterial::LiquidGlass,
        ] {
            let active = self.state.background_material == material;
            material_options = material_options.child(choice_chip(
                cx,
                format!("material-{}", material.label_key()),
                t(material.label_key()).to_string(),
                active,
                cx.listener(move |this, _, window, cx| {
                    this.set_background_material(material, window, cx)
                }),
            ));
        }

        let selected_font = FONT_OPTIONS
            .iter()
            .find(|(value, _)| *value == self.state.font_family)
            .map(|(_, label)| *label)
            .unwrap_or(FONT_FALLBACK_LABEL);
        let selected_font_value = self.state.font_family.clone();
        let weak = cx.entity().downgrade();
        let font_options = app_button(cx, "font-select")
            .small()
            .outline()
            .label(selected_font)
            .dropdown_menu(move |menu, _, _| {
                let mut menu = menu;
                for (value, label) in FONT_OPTIONS {
                    let weak = weak.clone();
                    menu = menu.item(
                        PopupMenuItem::new(label)
                            .checked(selected_font_value == value)
                            .on_click(move |_, window, cx| {
                                if let Some(workspace) = weak.upgrade() {
                                    workspace.update(cx, |this, cx| {
                                        this.set_font_family(value.to_string(), window, cx);
                                    });
                                }
                            }),
                    );
                }
                menu
            });

        let size_options = h_flex()
            .gap_2()
            .items_center()
            .child(
                NumberInput::new(&self.font_size_input)
                    .stepper(true)
                    .w(px(150.0)),
            )
            .child(caption(UNIT_PX));

        let mut radius_options = h_flex().gap_2().flex_wrap();
        for radius in [0_u16, 4, 6, 8, 10, 12, 16] {
            let active = self.state.corner_radius == radius;
            radius_options = radius_options.child(choice_chip(
                cx,
                format!("radius-{radius}"),
                format!("{radius}px"),
                active,
                cx.listener(move |this, _, window, cx| this.set_corner_radius(radius, window, cx)),
            ));
        }

        v_flex()
            .gap_4()
            .child(
                card(cx)
                    .child(section_label(t("settings.appearance")))
                    .child(row(cx, t("settings.theme"), None, theme_options))
                    .child(row(cx, t("settings.themeColor"), None, color_options))
                    .child(row(
                        cx,
                        t("settings.backgroundColor"),
                        None,
                        background_color_control,
                    ))
                    .child(row(
                        cx,
                        t("settings.surfaceColor"),
                        None,
                        surface_color_control,
                    ))
                    .child(row(cx, t("settings.backgroundImage"), None, image_control))
                    .when(self.state.background_image.is_some(), |this| {
                        this.child(row(cx, t("settings.imageOpacity"), None, opacity_control))
                            .child(row(cx, t("settings.imageBlur"), None, blur_control))
                    })
                    .child(row(cx, t("settings.appOpacity"), None, app_opacity_control))
                    .child(row(
                        cx,
                        t("settings.backgroundMaterial"),
                        None,
                        material_options,
                    ))
                    .child(row(cx, t("settings.fontFamily"), None, font_options))
                    .child(row(
                        cx,
                        t("settings.fontSize"),
                        Some(
                            caption(format!("{} {}", self.state.font_size, UNIT_PX))
                                .into_any_element(),
                        ),
                        size_options,
                    ))
                    .child(row(
                        cx,
                        t("settings.cornerRadius"),
                        Some(
                            caption(format!("{} {}", self.state.corner_radius, UNIT_PX))
                                .into_any_element(),
                        ),
                        radius_options,
                    ))
                    .child(row(cx, t("settings.densityMode"), None, density_options)),
            )
            .into_any_element()
    }

    fn settings_app(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut languages = h_flex().gap_2().flex_wrap();
        for (code, key) in [
            ("zh-CN", "languages.zh-CN"),
            ("zh-TW", "languages.zh-TW"),
            ("en-US", "languages.en-US"),
            ("ja-JP", "languages.ja-JP"),
        ] {
            let active = self.state.language == code;
            languages = languages.child(choice_chip(
                cx,
                format!("language-{code}"),
                t(key).to_string(),
                active,
                cx.listener(move |this, _, _, cx| {
                    this.state.language = code.to_string();
                    crate::i18n::set_locale(code);
                    cx.notify();
                }),
            ));
        }

        v_flex()
            .gap_4()
            .child(
                card(cx)
                    .child(section_label(t("settings.app")))
                    .child(row(
                        cx,
                        t("settings.autoLaunch"),
                        Some(caption(SharedString::from(AUTOLAUNCH_HINT)).into_any_element()),
                        Switch::new("switch-autolaunch")
                            .checked(self.state.auto_launch)
                            .on_change(cx.listener(|this, checked, _, cx| {
                                let enabled = *checked;
                                this.state.auto_launch = enabled;
                                if let Some(host) = &this.host {
                                    if host.set_autolaunch(enabled).is_err() {
                                        this.state.auto_launch = !enabled;
                                    }
                                }
                                cx.notify();
                            })),
                    ))
                    .child(row(
                        cx,
                        t("settings.closeBehavior"),
                        Some(
                            caption(if self.state.close_to_tray {
                                t("settings.closeMinimizeToTray")
                            } else {
                                t("settings.closeDirect")
                            })
                            .into_any_element(),
                        ),
                        Switch::new("switch-tray")
                            .checked(self.state.close_to_tray)
                            .on_change(cx.listener(|this, checked, _, cx| {
                                this.state.close_to_tray = *checked;
                                if let Some(host) = &this.host {
                                    host.set_close_to_tray(*checked);
                                }
                                cx.notify();
                            })),
                    ))
                    .child(row(
                        cx,
                        t("settings.developerMode"),
                        None,
                        Switch::new("switch-developer")
                            .checked(self.state.developer_mode)
                            .on_change(cx.listener(|this, checked, _, cx| {
                                this.state.developer_mode = *checked;
                                cx.notify();
                            })),
                    ))
                    .child(row(cx, t("settings.language"), None, languages)),
            )
            .into_any_element()
    }

    fn settings_shortcuts(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut presets = h_flex().gap_2().flex_wrap();
        for value in SHORTCUT_PRESETS {
            let active = self.state.global_shortcut == value;
            presets = presets.child(choice_chip(
                cx,
                format!("shortcut-{value}"),
                value.to_string(),
                active,
                cx.listener(move |this, _, _, cx| {
                    this.state.global_shortcut = value.to_string();
                    if let Some(host) = &this.host {
                        host.set_hotkey(Some(value));
                    }
                    cx.notify();
                }),
            ));
        }

        v_flex()
            .gap_4()
            .child(
                card(cx)
                    .child(section_label(t("settings.shortcuts")))
                    .child(field_text(t("settings.globalShortcut")))
                    .child(
                        div()
                            .px_3()
                            .py_2()
                            .rounded(cx.theme().radius)
                            .bg(cx.theme().muted)
                            .font_bold()
                            .text_sm()
                            .child(Label::new(self.state.global_shortcut.clone())),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(caption(format!(
                                "{} CmdOrCtrl / Shift / Alt / A-Z",
                                t("settings.shortcutHint")
                            )))
                            .child(
                                app_button(cx, "shortcut-reset")
                                    .small()
                                    .ghost()
                                    .label(t("common.reset"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.state.global_shortcut = DEFAULT_SHORTCUT.to_string();
                                        if let Some(host) = &this.host {
                                            host.set_hotkey(Some(DEFAULT_SHORTCUT));
                                        }
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            .child(
                card(cx)
                    .child(section_label(t("settings.shortcutExample")))
                    .child(presets),
            )
            .into_any_element()
    }

    fn settings_data(&self, cx: &mut Context<Self>) -> AnyElement {
        v_flex()
            .gap_4()
            .child(
                card(cx)
                    .child(section_label(t("settings.dataManagement")))
                    .child(row(
                        cx,
                        t("settings.dataPath"),
                        Some(caption(SharedString::from(DATA_PATH_PLACEHOLDER)).into_any_element()),
                        app_button(cx, "data-change")
                            .small()
                            .label(t("settings.changeDataPath"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.notify_success(
                                    SharedString::from(format!(
                                        "{}{}",
                                        t("settings.changeDataPath"),
                                        MVP_PLACEHOLDER_SUFFIX
                                    )),
                                    window,
                                    cx,
                                );
                            })),
                    ))
                    .child(h_line(cx))
                    .child(
                        h_flex()
                            .gap_2()
                            .flex_wrap()
                            .child(
                                app_button(cx, "data-export")
                                    .small()
                                    .label(t("settings.exportAllData"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.notify_success(t("messages.dataExported"), window, cx)
                                    })),
                            )
                            .child(
                                app_button(cx, "data-import")
                                    .small()
                                    .label(t("settings.importData"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.notify_success(
                                            SharedString::from(format!(
                                                "{}{}",
                                                t("settings.importData"),
                                                MVP_PLACEHOLDER_SUFFIX
                                            )),
                                            window,
                                            cx,
                                        )
                                    })),
                            )
                            .child(
                                app_button(cx, "data-clear")
                                    .small()
                                    .danger()
                                    .label(t("settings.clearAllData"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.notify_success(
                                            SharedString::from(CLEAR_DATA_PLACEHOLDER),
                                            window,
                                            cx,
                                        )
                                    })),
                            ),
                    ),
            )
            .child(
                card(cx)
                    .child(section_label(t("settings.migratingData")))
                    .child(caption(MIGRATION_PLACEHOLDER)),
            )
            .into_any_element()
    }

    fn settings_logging(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut levels = h_flex().gap_2();
        for value in LOG_LEVEL_PRESETS {
            let active = self.state.log_level == value;
            levels = levels.child(choice_chip(
                cx,
                format!("log-level-{value}"),
                value.to_string(),
                active,
                cx.listener(move |this, _, _, cx| {
                    this.state.log_level = value.to_string();
                    if let Some(host) = &this.host {
                        host.set_log_level(value);
                    }
                    cx.notify();
                }),
            ));
        }

        let mut rolling = h_flex().gap_2();
        for (value, key) in LOG_ROLLING_PRESETS {
            let active = self.state.log_rolling == value;
            rolling = rolling.child(choice_chip(
                cx,
                format!("log-roll-{value}"),
                t(key).to_string(),
                active,
                cx.listener(move |this, _, _, cx| {
                    this.state.log_rolling = value.to_string();
                    cx.notify();
                }),
            ));
        }

        v_flex()
            .gap_4()
            .child(
                card(cx)
                    .child(section_label(t("settings.logging")))
                    .child(row(cx, t("settings.logLevel"), None, levels))
                    .child(row(
                        cx,
                        t("settings.logDirectory"),
                        Some(caption(SharedString::from(LOG_DIR_PLACEHOLDER)).into_any_element()),
                        h_flex()
                            .gap_2()
                            .child(
                                app_button(cx, "log-dir")
                                    .small()
                                    .label(t("settings.changeLogDirectory"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.notify_success(
                                            SharedString::from(LOG_DIR_HINT),
                                            window,
                                            cx,
                                        )
                                    })),
                            )
                            .child(
                                app_button(cx, "log-compress")
                                    .small()
                                    .ghost()
                                    .label(t("settings.compressNow"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.notify_success(t("messages.success"), window, cx)
                                    })),
                            ),
                    ))
                    .child(row(cx, t("settings.logRolling"), None, rolling))
                    .child(row(
                        cx,
                        t("settings.logCompress"),
                        None,
                        Switch::new("switch-log-compress")
                            .checked(self.state.log_compress)
                            .on_change(cx.listener(|this, checked, _, cx| {
                                this.state.log_compress = *checked;
                                cx.notify();
                            })),
                    ))
                    .child(row(
                        cx,
                        t("settings.logRetention"),
                        None,
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                app_button(cx, "log-days-minus")
                                    .small()
                                    .label("−")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.state.log_retention_days = this
                                            .state
                                            .log_retention_days
                                            .saturating_sub(1)
                                            .max(MIN_LOG_RETENTION_DAYS);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div()
                                    .w(px(VALUE_LABEL_WIDTH))
                                    .text_center()
                                    .text_sm()
                                    .font_bold()
                                    .child(SharedString::from(format!(
                                        "{} {}",
                                        self.state.log_retention_days,
                                        t("settings.days")
                                    ))),
                            )
                            .child(app_button(cx, "log-days-plus").small().label("+").on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.state.log_retention_days =
                                        this.state.log_retention_days.saturating_add(1);
                                    cx.notify();
                                }),
                            )),
                    )),
            )
            .child(
                card(cx)
                    .child(section_label(t("settings.logFiles")))
                    .child(caption(LOG_FILE_PLACEHOLDER)),
            )
            .into_any_element()
    }

    fn settings_about(&self, cx: &mut Context<Self>) -> AnyElement {
        let _ = cx;
        v_flex()
            .gap_4()
            .child(
                card(cx)
                    .child(
                        h_flex()
                            .gap_3()
                            .items_center()
                            .child(
                                div()
                                    .w(px(VALUE_LABEL_WIDTH))
                                    .h(px(48.0))
                                    .rounded(px(12.0))
                                    .bg(theme::accent())
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_xl()
                                    .font_bold()
                                    .text_color(theme::color(0xFFFFFF))
                                    .child("R"),
                            )
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_lg()
                                            .font_bold()
                                            .child(SharedString::from(crate::constants::APP_NAME)),
                                    )
                                    .child(caption(ABOUT_SUBTITLE)),
                            ),
                    )
                    .child(h_line(cx))
                    .child(caption(ABOUT_DESCRIPTION))
                    .child(caption(format!(
                        "{}{}",
                        ABOUT_VERSION_PREFIX,
                        crate::constants::APP_VERSION
                    )))
                    .child(caption(ABOUT_STORAGE))
                    .child(caption(ABOUT_DEPENDENCIES)),
            )
            .into_any_element()
    }
}

const FONT_OPTIONS: [(&str, &str); 6] = [
    (DEFAULT_FONT_FAMILY, "系统默认"),
    ("Segoe UI", "Segoe UI"),
    ("Microsoft YaHei", "微软雅黑"),
    ("Noto Sans SC", "Noto Sans SC"),
    ("Inter", "Inter"),
    ("PingFang SC", "PingFang SC"),
];

/// 数据路径占位文本。
const DATA_PATH_PLACEHOLDER: &str = "/data/rtodo.db（尚未接入）";
/// MVP 占位提示后缀。
const MVP_PLACEHOLDER_SUFFIX: &str = "（MVP 占位）";
/// 清空数据占位提示。
const CLEAR_DATA_PLACEHOLDER: &str = "MVP 阶段不会清空示例数据";
/// 数据迁移占位提示。
const MIGRATION_PLACEHOLDER: &str = "数据库接入后将在此展示路径迁移、导入导出与备份进度。";
/// 日志目录占位路径。
const LOG_DIR_PLACEHOLDER: &str = "/logs";
/// 日志目录占位提示。
const LOG_DIR_HINT: &str = "日志目录将在接入平台层后可选";
/// 日志文件列表占位提示。
const LOG_FILE_PLACEHOLDER: &str = "MVP 阶段尚未接入日志文件列表。";
/// 开机启动说明。
const AUTOLAUNCH_HINT: &str = "登录系统后自动启动 RTodo";
/// 关于页副标题。
const ABOUT_SUBTITLE: &str = "GPUI + gpui-kit 原生实现";
/// 关于页描述。
const ABOUT_DESCRIPTION: &str = "基于 GPUI 的跨平台待办事项管理应用";
/// 关于页版本前缀。
const ABOUT_VERSION_PREFIX: &str = "版本 ";
/// 关于页存储说明。
const ABOUT_STORAGE: &str = "使用 SQLite（rtodo.db）持久化任务数据。";
/// 关于页依赖版本。
const ABOUT_DEPENDENCIES: &str = "组件：gpui-kit 0.12.0 / gpui-fast 0.1.20";
/// 未设置占位文本。
const NOT_SET_LABEL: &str = "未设置";

fn settings_header(title: String, cx: &App) -> AnyElement {
    h_flex()
        .h(px(60.0))
        .flex_shrink_0()
        .w_full()
        .px(px(24.0))
        .items_center()
        .justify_between()
        .border_b_1()
        .border_color(cx.theme().border)
        .child(
            div()
                .text_lg()
                .font_bold()
                .child(Label::new(SharedString::from(title))),
        )
        .into_any_element()
}

fn card(cx: &App) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .p_4()
        .rounded(cx.theme().radius_lg)
        .border_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().popover)
}

fn row(
    cx: &App,
    title: impl Into<SharedString>,
    hint: Option<AnyElement>,
    control: impl IntoElement,
) -> Div {
    let _ = cx;
    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_4()
        .child(
            v_flex()
                .gap_1()
                .child(div().text_sm().font_bold().child(Label::new(title)))
                .children(hint),
        )
        .child(control)
}

fn field_text(text: impl Into<SharedString>) -> Div {
    div().text_sm().child(Label::new(text))
}

fn choice_chip(
    cx: &App,
    id: String,
    label: String,
    active: bool,
    on_click: impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    crate::views::widgets::chip_button(cx, SharedString::from(id), label, active)
        .on_click(on_click)
        .into_any_element()
}
