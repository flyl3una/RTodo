//! 应用自带资源。
//!
//! 目前只有侧边栏/标题栏使用的应用图标。图标在编译期嵌入二进制，
//! 不依赖运行时的文件路径，因此打包后也不会丢。
//!
//! 用法：启动时用 [`RtodoAssets`] 替代 `gpui_kit::assets::AllAssets`
//! 注册资源源，之后 `img(APP_ICON_PATH)` 即可显示应用 logo。

use std::borrow::Cow;

use gpui_kit::assets::AllAssets;
use gpui_kit::{AssetSource, Result, SharedString};

/// 应用图标在资源系统中的路径。
pub const APP_ICON_PATH: &str = "rtodo/app-icon.png";

/// 应用图标原始字节（128×128 PNG，编译期嵌入）。
const APP_ICON_BYTES: &[u8] = include_bytes!("../assets/app-icon.png");

/// 在 gpui-kit 默认资源（Lucide 图标集）之上追加 RTodo 自己的资源。
#[derive(Clone, Copy, Debug, Default)]
pub struct RtodoAssets;

impl AssetSource for RtodoAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == APP_ICON_PATH {
            return Ok(Some(Cow::Borrowed(APP_ICON_BYTES)));
        }
        // 其余资源（icons/*.svg 等）交给 gpui-kit 的默认资源源。
        AssetSource::load(&AllAssets, path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut names = AssetSource::list(&AllAssets, path)?;
        if APP_ICON_PATH.starts_with(path) {
            names.push(SharedString::from(APP_ICON_PATH));
        }
        Ok(names)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serves_app_icon() {
        let bytes = AssetSource::load(&RtodoAssets, APP_ICON_PATH)
            .expect("加载图标不应报错")
            .expect("应能找到图标");
        assert!(!bytes.is_empty());
        // PNG 魔数，确认嵌入的确实是一张有效的 PNG。
        assert_eq!(
            &bytes[..8],
            &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]
        );
    }

    #[test]
    fn delegates_default_icon_svg() {
        // 任意一个 gpui-kit 内置 SVG 都应仍然可用。
        let path = AssetSource::list(&RtodoAssets, "icons/")
            .expect("列举资源不应报错")
            .into_iter()
            .find(|name| name.ends_with(".svg"))
            .expect("应存在内置 SVG 图标");
        let bytes = AssetSource::load(&RtodoAssets, &path)
            .expect("加载内置图标不应报错")
            .expect("应能找到内置图标");
        assert!(!bytes.is_empty());
    }

    #[test]
    fn unknown_path_reports_error() {
        // gpui-kit 的默认资源源（rust_embed）对未知路径返回错误，
        // 而不是 Ok(None)；这里保持一致，便于及早发现写错的资源名。
        assert!(AssetSource::load(&RtodoAssets, "does/not/exist.png").is_err());
    }
}
