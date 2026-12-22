//! The Desktop's asset source: the project's brand mark, then Kit's assets.

use std::borrow::Cow;

use gpui_kit::{AssetSource, Result, SharedString};

/// Asset path of the project's shield mark.
pub const BRAND_MARK: &str = "brand/vfa-mark.svg";

/// The docs site's mark (`static/img/favicon.svg`), embedded as it is, so the
/// site and the Desktop show one logo.
pub const BRAND_MARK_SVG: &[u8] = include_bytes!("../../../static/img/favicon.svg");

/// Kit's embedded assets, plus the brand mark.
pub struct DesktopAssets;

impl AssetSource for DesktopAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == BRAND_MARK {
            return Ok(Some(Cow::Borrowed(BRAND_MARK_SVG)));
        }
        gpui_kit::assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut names = gpui_kit::assets::Assets.list(path)?;
        if BRAND_MARK.starts_with(path) {
            names.push(BRAND_MARK.into());
        }
        Ok(names)
    }
}
