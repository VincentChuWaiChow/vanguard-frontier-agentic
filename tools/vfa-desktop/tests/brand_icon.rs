//! The Windows icon (`brand/vfa.ico`) is drawn from the project's logos, never
//! edited by hand: the shield mark (`static/img/favicon.svg`) at the small
//! sizes and the full badge (`assets/logos/vanguard-frontier-agentic-logo.png`)
//! at 256 px, the size Explorer's large views use.
//!
//! Regenerate after a logo changes:
//! `VFA_WRITE_ICON=1 cargo test --manifest-path tools/vfa-desktop/Cargo.toml --test brand_icon`.

use std::path::{Path, PathBuf};

use image::{ImageEncoder, RgbaImage, imageops};
use resvg::{tiny_skia, usvg};

/// Sizes Windows asks for at 100% to 300% scale, from the vector mark.
const MARK_SIZES: [u32; 8] = [16, 20, 24, 32, 40, 48, 64, 128];
const BADGE_SIZE: u32 = 256;
/// Per-channel slack: rasterizers may round differently across platforms.
const TOLERANCE: u8 = 3;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn icon_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("brand/vfa.ico")
}

fn mark(size: u32) -> RgbaImage {
    let svg = std::fs::read(repo().join("static/img/favicon.svg")).unwrap();
    let tree = usvg::Tree::from_data(&svg, &usvg::Options::default()).unwrap();
    let mut pixmap = tiny_skia::Pixmap::new(size, size).unwrap();
    let scale = size as f32 / tree.size().width().max(tree.size().height());
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let rgba = pixmap
        .pixels()
        .iter()
        .flat_map(|pixel| {
            let color = pixel.demultiply();
            [color.red(), color.green(), color.blue(), color.alpha()]
        })
        .collect();
    RgbaImage::from_raw(size, size, rgba).unwrap()
}

/// The badge centred on a transparent square, then scaled down.
fn badge() -> RgbaImage {
    let source = image::open(repo().join("assets/logos/vanguard-frontier-agentic-logo.png"))
        .unwrap()
        .to_rgba8();
    let side = source.width().max(source.height());
    let mut square = RgbaImage::new(side, side);
    imageops::overlay(
        &mut square,
        &source,
        i64::from((side - source.width()) / 2),
        i64::from((side - source.height()) / 2),
    );
    imageops::resize(
        &square,
        BADGE_SIZE,
        BADGE_SIZE,
        imageops::FilterType::Lanczos3,
    )
}

fn images() -> Vec<RgbaImage> {
    let mut images: Vec<RgbaImage> = MARK_SIZES.iter().map(|&size| mark(size)).collect();
    images.push(badge());
    images
}

fn png(image: &RgbaImage) -> Vec<u8> {
    let mut bytes = Vec::new();
    image::codecs::png::PngEncoder::new_with_quality(
        &mut bytes,
        image::codecs::png::CompressionType::Best,
        image::codecs::png::FilterType::Adaptive,
    )
    .write_image(
        image.as_raw(),
        image.width(),
        image.height(),
        image::ExtendedColorType::Rgba8,
    )
    .unwrap();
    bytes
}

/// An .ico file of PNG images, as Windows Vista and later read them.
fn ico(images: &[RgbaImage]) -> Vec<u8> {
    let encoded: Vec<Vec<u8>> = images.iter().map(png).collect();
    let mut out = Vec::new();
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&(images.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * images.len();
    for (image, data) in images.iter().zip(&encoded) {
        // 256 is written as 0.
        out.push(image.width() as u8);
        out.push(image.height() as u8);
        out.extend_from_slice(&[0, 0]);
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += data.len();
    }
    for data in &encoded {
        out.extend_from_slice(data);
    }
    out
}

/// The images of an .ico file of PNG images.
fn read_ico(bytes: &[u8]) -> Vec<RgbaImage> {
    let field = |at: usize, len: usize| -> u32 {
        bytes[at..at + len]
            .iter()
            .rev()
            .fold(0, |value, &byte| (value << 8) | u32::from(byte))
    };
    assert_eq!((field(0, 2), field(2, 2)), (0, 1), "not an icon file");
    (0..field(4, 2) as usize)
        .map(|index| {
            let entry = 6 + index * 16;
            let (size, offset) = (field(entry + 8, 4) as usize, field(entry + 12, 4) as usize);
            image::load_from_memory_with_format(
                &bytes[offset..offset + size],
                image::ImageFormat::Png,
            )
            .unwrap()
            .to_rgba8()
        })
        .collect()
}

#[test]
fn the_icon_is_drawn_from_the_project_logos() {
    let expected = images();
    if std::env::var_os("VFA_WRITE_ICON").is_some_and(|value| value == "1") {
        std::fs::create_dir_all(icon_path().parent().unwrap()).unwrap();
        std::fs::write(icon_path(), ico(&expected)).unwrap();
    }
    let committed = read_ico(&std::fs::read(icon_path()).expect(
        "brand/vfa.ico is missing; regenerate it with VFA_WRITE_ICON=1 (see this file's header)",
    ));
    assert_eq!(committed.len(), expected.len(), "image count");
    for (actual, wanted) in committed.iter().zip(&expected) {
        assert_eq!(actual.dimensions(), wanted.dimensions());
        let worst = actual
            .as_raw()
            .iter()
            .zip(wanted.as_raw())
            .map(|(a, b)| a.abs_diff(*b))
            .max()
            .unwrap_or(0);
        assert!(
            worst <= TOLERANCE,
            "the {}px image differs from the logo by {worst}; regenerate with VFA_WRITE_ICON=1",
            actual.width()
        );
    }
}

#[test]
fn the_mark_is_opaque_inside_and_transparent_at_the_corners() {
    // A rendering that silently fails is all transparent; the mark's rounded
    // square is not.
    let image = mark(64);
    assert_eq!(image.get_pixel(32, 32)[3], 255, "centre");
    assert_eq!(image.get_pixel(0, 0)[3], 0, "rounded corner");
}

#[test]
fn the_desktop_assets_serve_the_mark_and_keep_kits_icons() {
    use gpui_kit::AssetSource as _;
    use vfa_desktop::assets::{BRAND_MARK, BRAND_MARK_SVG, DesktopAssets};
    let site = std::fs::read(repo().join("static/img/favicon.svg")).unwrap();
    assert_eq!(
        BRAND_MARK_SVG,
        site.as_slice(),
        "one logo for the site and the app"
    );
    let loaded = DesktopAssets.load(BRAND_MARK).unwrap().unwrap();
    assert_eq!(&*loaded, BRAND_MARK_SVG);
    assert!(
        DesktopAssets
            .list("brand/")
            .unwrap()
            .iter()
            .any(|name| name == BRAND_MARK)
    );
    // Kit's own icons still resolve through the wrapper.
    let kit = gpui_kit::assets::Assets.list("icons/").unwrap();
    let first = kit.first().expect("Kit embeds icons");
    assert!(DesktopAssets.load(first).unwrap().is_some());
    assert!(DesktopAssets.load("brand/missing.svg").is_err());
}
