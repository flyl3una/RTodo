//! RTodo 主题与密度度量。
//!
//! 主题色统一为 `#409EFF`。gpui-kit 的 `Theme::change` 只接受浅色/深色，
//! “跟随系统”通过 `Theme::sync_system_appearance` 映射。

use crate::state::{Density, Priority, ThemePreference, TodoStatus, UiState};
use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::{px, rgb, App, Hsla, Pixels, Window};

/// RTodo 主色。
pub const PRIMARY: u32 = 0x409EFF;

/// 深色文本。
pub const TEXT_PRIMARY: u32 = 0x303133;

/// 次要文本。
pub const TEXT_SECONDARY: u32 = 0x909399;

/// 边框颜色。
pub const BORDER: u32 = 0xDCDFE6;

/// 成功色。
pub const SUCCESS: u32 = 0x67C23A;

/// 警告色。
pub const WARNING: u32 = 0xE6A23C;

/// 危险色。
pub const DANGER: u32 = 0xF56C6C;

/// 信息色。
pub const INFO: u32 = 0x909399;

/// 扩展紫色。
pub const PURPLE: u32 = 0x8E44AD;

/// 元信息文字色：明显浅于正文，用于卡片底部的到期时间、任务组、标签。
pub const META_TEXT: u32 = 0x8E9198;

/// 元信息危险色：浅红，用于逾期限时与紧急标记。
pub const DANGER_SOFT: u32 = 0xE79A9A;

/// 元信息警告色：浅橙，用于重要标记。
pub const WARNING_SOFT: u32 = 0xE0B27A;

/// 元信息标签底色（浅）。
pub const META_CHIP_BG: u32 = 0xF4F4F5;

/// 深色模式元信息文字色。
pub const META_TEXT_DARK: u32 = 0x8C9098;

/// 深色模式元信息危险色。
pub const DANGER_SOFT_DARK: u32 = 0xC98888;

/// 深色模式元信息警告色。
pub const WARNING_SOFT_DARK: u32 = 0xC29A6E;

/// 深色模式元信息标签底色。
pub const META_CHIP_BG_DARK: u32 = 0x27272A;

/// 元信息文字色（按模式）。
pub fn meta_text_color(dark: bool) -> u32 {
    if dark {
        META_TEXT_DARK
    } else {
        META_TEXT
    }
}

/// 元信息危险色（按模式）。
pub fn meta_danger_color(dark: bool) -> u32 {
    if dark {
        DANGER_SOFT_DARK
    } else {
        DANGER_SOFT
    }
}

/// 元信息警告色（按模式）。
pub fn meta_warning_color(dark: bool) -> u32 {
    if dark {
        WARNING_SOFT_DARK
    } else {
        WARNING_SOFT
    }
}

/// 元信息标签底色（按模式）。
pub fn meta_chip_bg(dark: bool) -> u32 {
    if dark {
        META_CHIP_BG_DARK
    } else {
        META_CHIP_BG
    }
}

/// 是否为深色模式。
pub fn is_dark(app: &App) -> bool {
    matches!(Theme::global(app).mode, ThemeMode::Dark)
}

/// 主题色悬停高亮量。
const HOVER_LIGHTEN_AMOUNT: f32 = 0.18;
/// 主题色按下加深量。
const ACTIVE_DARKEN_AMOUNT: f32 = 0.12;
/// 宽松密度缩放。
const LOOSE_SCALE: f32 = 1.08;
/// 舒适密度缩放。
const COMFORTABLE_SCALE: f32 = 1.0;
/// 紧凑密度缩放。
const COMPACT_SCALE: f32 = 0.88;
/// 大圆角相对基础圆角的增量。
const RADIUS_LARGE_EXTRA: f32 = 4.0;
/// RGB 通道最大值。
const CHANNEL_MAX: f32 = 255.0;
/// 亮度权重：红。
const LUMA_RED: u32 = 299;
/// 亮度权重：绿。
const LUMA_GREEN: u32 = 587;
/// 亮度权重：蓝。
const LUMA_BLUE: u32 = 114;
/// 亮度归一化分母。
const LUMA_SCALE: u32 = 1000;
/// 深色阈值。
const DARK_THRESHOLD: u32 = 128;

/// 将 `0xRRGGBB` 转为 `Hsla`。
pub fn color(value: u32) -> Hsla {
    Hsla::from(rgb(value))
}

/// `Hsla` → `0xRRGGBB`，用于持久化与比较。
pub fn to_u32(color: Hsla) -> u32 {
    let rgba = color.to_rgb();
    let channel = |value: f32| (value.clamp(0.0, 1.0) * CHANNEL_MAX).round() as u32;
    (channel(rgba.r) << 16) | (channel(rgba.g) << 8) | channel(rgba.b)
}

/// 主色。
pub fn accent() -> Hsla {
    color(PRIMARY)
}

/// 按优先级返回颜色。
pub fn priority_color(priority: Priority) -> Hsla {
    match priority {
        Priority::Normal => color(INFO),
        Priority::Important => color(WARNING),
        Priority::Urgent => color(DANGER),
    }
}

/// 按状态返回颜色。
pub fn status_color(status: TodoStatus) -> Hsla {
    match status {
        TodoStatus::Todo => color(INFO),
        TodoStatus::InProgress => color(PRIMARY),
        TodoStatus::Done => color(SUCCESS),
    }
}

/// 按密度计算的一组尺寸。
#[derive(Clone, Copy, Debug)]
pub struct Metrics {
    /// 列表行高度。
    pub row_height: Pixels,
    /// 行内边距。
    pub row_padding_y: Pixels,
    /// 内容区边距。
    pub content_padding: Pixels,
    /// 卡片间距。
    pub card_gap: Pixels,
    /// 小字号。
    pub font_small: Pixels,
    /// 正文字号。
    pub font_normal: Pixels,
    /// 标题字号。
    pub font_title: Pixels,
    /// 统计卡片高度。
    pub stat_card_height: Pixels,
}

impl Metrics {
    /// 根据密度返回度量。
    pub fn for_density(density: Density) -> Self {
        match density {
            Density::Loose => Self {
                row_height: px(80.0),
                row_padding_y: px(14.0),
                content_padding: px(28.0),
                card_gap: px(18.0),
                font_small: px(12.0),
                font_normal: px(15.0),
                font_title: px(20.0),
                stat_card_height: px(112.0),
            },
            Density::Comfortable => Self {
                row_height: px(64.0),
                row_padding_y: px(10.0),
                content_padding: px(24.0),
                card_gap: px(16.0),
                font_small: px(12.0),
                font_normal: px(14.0),
                font_title: px(18.0),
                stat_card_height: px(96.0),
            },
            Density::Compact => Self {
                row_height: px(40.0),
                row_padding_y: px(4.0),
                content_padding: px(12.0),
                card_gap: px(8.0),
                font_small: px(10.0),
                font_normal: px(12.0),
                font_title: px(15.0),
                stat_card_height: px(70.0),
            },
        }
    }
}

/// 应用完整的界面外观（主题、字体、字号、圆角、密度）。
pub fn apply_state(cx: &mut App, state: &UiState, mut window: Option<&mut Window>) {
    match state.theme {
        ThemePreference::Light => Theme::change(ThemeMode::Light, window.as_deref_mut(), cx),
        ThemePreference::Dark => Theme::change(ThemeMode::Dark, window.as_deref_mut(), cx),
        ThemePreference::System => Theme::sync_system_appearance(window.as_deref_mut(), cx),
    }

    let primary = color(state.theme_color);
    let hover = lighten(state.theme_color, HOVER_LIGHTEN_AMOUNT);
    let active = darken(state.theme_color, ACTIVE_DARKEN_AMOUNT);
    let radius = f32::from(state.corner_radius);
    let font_size = f32::from(state.font_size);
    // 密度通过 rem 基准缩放整棵界面：宽松更大、紧凑更小。
    let density_scale = match state.density {
        Density::Loose => LOOSE_SCALE,
        Density::Comfortable => COMFORTABLE_SCALE,
        Density::Compact => COMPACT_SCALE,
    };
    let effective_font_size = font_size * density_scale;
    let font_family = state.font_family.clone();

    Theme::update(cx, |theme| {
        // shadcn 风格的中性色板：低饱和背景、细边框、克制的强调色。
        let dark = matches!(theme.mode, ThemeMode::Dark);
        let palette = if dark {
            Palette {
                background: 0x09090B,
                foreground: 0xFAFAFA,
                muted: 0x18181B,
                muted_foreground: 0xA1A1AA,
                border: 0x27272A,
                sidebar: 0x0C0C0E,
                sidebar_foreground: 0xD4D4D8,
                sidebar_border: 0x27272A,
                sidebar_accent: 0x27272A,
                sidebar_accent_foreground: 0xFAFAFA,
                secondary: 0x27272A,
                hover: 0x27272A,
                active: 0x172554,
                popover: 0x18181B,
            }
        } else {
            Palette {
                background: 0xFFFFFF,
                foreground: 0x09090B,
                muted: 0xF4F4F5,
                muted_foreground: 0x71717A,
                border: 0xE4E4E7,
                sidebar: 0xFAFAFA,
                sidebar_foreground: 0x3F3F46,
                sidebar_border: 0xE4E4E7,
                sidebar_accent: 0xF4F4F5,
                sidebar_accent_foreground: 0x18181B,
                secondary: 0xF4F4F5,
                hover: 0xF4F4F5,
                active: 0xEFF6FF,
                popover: 0xFFFFFF,
            }
        };

        theme.colors.foreground = color(palette.foreground);
        theme.colors.border = color(palette.border);
        theme.colors.muted = color(palette.muted);
        theme.colors.muted_foreground = color(palette.muted_foreground);
        theme.colors.list_hover = color(palette.hover);
        theme.colors.list_active = color(palette.active);
        theme.colors.list_active_border = primary;
        theme.colors.sidebar = color(palette.sidebar);
        theme.colors.sidebar_foreground = color(palette.sidebar_foreground);
        theme.colors.sidebar_border = color(palette.sidebar_border);
        theme.colors.sidebar_accent = color(palette.sidebar_accent);
        theme.colors.sidebar_accent_foreground = color(palette.sidebar_accent_foreground);
        theme.colors.secondary_foreground = color(palette.foreground);
        theme.colors.secondary_hover = color(palette.hover);
        theme.colors.secondary_active = color(palette.active);
        theme.colors.input = color(palette.border);
        theme.colors.popover_foreground = color(palette.foreground);
        theme.colors.accent = color(palette.active);
        theme.colors.accent_foreground = color(palette.sidebar_accent_foreground);

        // 前景色 + 应用透明度 + 材质：卡片、抽屉与内容区使用同一表面色。
        let material_alpha = state.background_material.surface_alpha();
        let alpha =
            (f32::from(state.app_opacity) / crate::constants::PERCENT_SCALE) * material_alpha;
        let surface = state
            .surface_color
            .map(color)
            .unwrap_or_else(|| color(palette.background));
        let popover = state
            .surface_color
            .map(color)
            .unwrap_or_else(|| color(palette.popover));
        theme.colors.background = surface.opacity(alpha);
        theme.colors.list = surface.opacity(alpha);
        theme.colors.popover = popover.opacity(alpha);
        theme.colors.secondary = color(palette.secondary).opacity(alpha);

        theme.colors.primary = primary;
        theme.colors.primary_hover = hover;
        theme.colors.primary_active = active;
        theme.colors.primary_foreground = color(0xFFFFFF);
        theme.colors.ring = primary;
        theme.colors.button_primary = primary;
        theme.colors.button_primary_hover = hover;
        theme.colors.button_primary_active = active;
        theme.colors.button_primary_foreground = color(0xFFFFFF);
        theme.colors.progress_bar = primary;
        theme.colors.caret = primary;

        // 自定义标题栏与窗口边框：跟随界面主题，而不是 gpui-kit 的默认灰。
        // 标题栏与侧边栏同色同透明度，使顶部条与左侧栏连成一体。
        let sidebar_alpha = state.background_material.sidebar_alpha() * alpha;
        // 侧边栏同样纳入「背景色 / 前景色」设置：优先用背景色，
        // 其次前景色，都没设置时才回落到主题默认的侧边栏色。
        let sidebar_base = state
            .background_color
            .or(state.surface_color)
            .map(color)
            .unwrap_or_else(|| color(palette.sidebar));
        // 标题栏与侧边栏同源，避免只设置背景色时顶部与左侧出现色差。
        theme.colors.title_bar = sidebar_base.opacity(sidebar_alpha);
        theme.colors.sidebar = sidebar_base;
        theme.colors.sidebar_border = color(palette.sidebar_border);
        theme.colors.title_bar_border = color(palette.border);
        theme.colors.window_border = color(palette.border);

        theme.radius = px(radius);
        theme.radius_lg = px(radius + RADIUS_LARGE_EXTRA);
        // 窗口圆角跟随用户设置的圆角，用于自绘窗口边框。
        theme.window_radius = px(radius);
        theme.font_size = px(effective_font_size);
        if !font_family.is_empty() {
            theme.font_family = font_family.into();
        }
        theme.shadow = true;
        theme.focus_ring = true;
    });

    if let Some(window) = window {
        window.set_rem_size(px(effective_font_size));
    }
}

/// 当前模式下的中性色板。
struct Palette {
    background: u32,
    foreground: u32,
    muted: u32,
    muted_foreground: u32,
    border: u32,
    sidebar: u32,
    sidebar_foreground: u32,
    sidebar_border: u32,
    sidebar_accent: u32,
    sidebar_accent_foreground: u32,
    secondary: u32,
    hover: u32,
    active: u32,
    popover: u32,
}

/// 将颜色向白色混合。
pub fn lighten(value: u32, amount: f32) -> Hsla {
    let blend = |channel: u32| -> u32 {
        let channel = channel as f32;
        (channel + (CHANNEL_MAX - channel) * amount).round() as u32
    };
    color(blend_channel(value, blend))
}

/// 将颜色向黑色混合。
pub fn darken(value: u32, amount: f32) -> Hsla {
    let blend = |channel: u32| -> u32 {
        let channel = channel as f32;
        (channel * (1.0 - amount)).round() as u32
    };
    color(blend_channel(value, blend))
}

fn blend_channel(value: u32, blend: impl Fn(u32) -> u32) -> u32 {
    let r = blend((value >> 16) & 0xFF);
    let g = blend((value >> 8) & 0xFF);
    let b = blend(value & 0xFF);
    (r << 16) | (g << 8) | b
}

/// 主题色是否偏深，用于选择前景色。
pub fn is_dark_color(value: u32) -> bool {
    let r = (value >> 16) & 0xFF;
    let g = (value >> 8) & 0xFF;
    let b = value & 0xFF;
    (r * LUMA_RED + g * LUMA_GREEN + b * LUMA_BLUE) / LUMA_SCALE < DARK_THRESHOLD
}

/// 根据背景色返回可读的前景色。
pub fn foreground_for(value: u32) -> Hsla {
    if is_dark_color(value) {
        color(0xFFFFFF)
    } else {
        color(TEXT_PRIMARY)
    }
}
