//! Task 6.9 groundwork: the shell under Kit's Light and Dark themes, through
//! Kit's in-process harness. Token arithmetic and test-platform layout:
//! headless, not Windows pixels, native rendering or AT evidence.
//!
//! `gpui_kit::init` starts in Light and only `vfa_desktop::init`, which `run`
//! calls, follows the OS, so every other headless test draws Light whatever the
//! host shows. It also installs the application's Light colors: a test that
//! starts from `gpui_kit::init` draws Kit's stock Light unless it calls
//! `vfa_desktop::apply_light_contrast` itself.

use gpui_kit::base::Root;
use gpui_kit::base::test_support::snapshots;
use gpui_kit::component::theme::{Theme, ThemeColor, ThemeMode, ThemeRegistry};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{AnyWindowHandle, Bounds, Hsla, Pixels, Point, Rgba, TestAppContext, WindowOptions};
use vfa_desktop::app::open_desktop;

use super::catalog::{click, loaded, text_of};
use super::context::{checkout, disabled, label, look, open};

const MODES: [ThemeMode; 2] = [ThemeMode::Light, ThemeMode::Dark];
/// WCAG 2.x success criterion 1.4.3, text below the large-text sizes.
const TEXT: f32 = 4.5;
/// WCAG 2.x success criterion 1.4.11, the focus indicator.
const RING: f32 = 3.0;

fn mode(cx: &mut TestAppContext) -> ThemeMode {
    cx.read(|cx| Theme::global(cx).mode)
}

fn change(cx: &mut TestAppContext, mode: ThemeMode) {
    cx.update(|cx| Theme::change(mode, None, cx));
}

/// WCAG 2.x relative luminance of an opaque color.
fn luminance(color: Rgba) -> f32 {
    let linear = |channel: f32| {
        if channel <= 0.04045 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
}

/// WCAG 2.x contrast of `ink` on `surface`, both composited over `backdrop`,
/// the opaque window background.
fn contrast(ink: Hsla, surface: Hsla, backdrop: Hsla) -> f32 {
    let surface = Rgba::from(backdrop).blend(surface.into());
    let ink = surface.blend(ink.into());
    let (one, two) = (luminance(ink), luminance(surface));
    (one.max(two) + 0.05) / (one.min(two) + 0.05)
}

/// One foreground and background the shell paints together.
struct Pair {
    name: &'static str,
    /// The `src/app.rs` lines that paint it, for whoever reads a failure.
    painted_at: &'static str,
    bound: f32,
    ink: Hsla,
    surface: Hsla,
}

/// The pairs the shell paints, copied by hand from `src/app.rs`: a new or
/// changed color there is not picked up here by itself.
///
/// Not listed: the 3 px band at half opacity that Kit draws around a focused
/// control. It is below 3:1 in both modes, so no control may have it as its
/// only focus indicator: the two buttons without a visible border carry a
/// border that takes the ring color on focus (owner decision, 2026-12-22).
fn pairs(theme: &Theme) -> Vec<Pair> {
    let pair = |name, painted_at, bound, ink, surface| Pair {
        name,
        painted_at,
        bound,
        ink,
        surface,
    };
    // The tab hover color, by the same rule as `catalog_surface`.
    let tab_hover = if theme.mode.is_dark() {
        theme.accent.opacity(0.5)
    } else {
        theme.accent
    };
    vec![
        pair(
            "foreground on background",
            "app.rs:1701-1702",
            TEXT,
            theme.foreground,
            theme.background,
        ),
        pair(
            "foreground on secondary",
            "app.rs:932, :953-963",
            TEXT,
            theme.foreground,
            theme.secondary,
        ),
        pair(
            "muted_foreground on secondary",
            "app.rs:939 on :932",
            TEXT,
            theme.muted_foreground,
            theme.secondary,
        ),
        pair(
            "muted_foreground on background",
            "app.rs:1078, :1122, :1178, :1431, :1535, :1640, :1670, :1677",
            TEXT,
            theme.muted_foreground,
            theme.background,
        ),
        pair(
            "accent_foreground on accent",
            "app.rs:1581, :1805-1806",
            TEXT,
            theme.accent_foreground,
            theme.accent,
        ),
        pair(
            "accent_foreground on secondary",
            "app.rs:1581 hovered by :1579",
            TEXT,
            theme.accent_foreground,
            theme.secondary,
        ),
        pair(
            "secondary_foreground on secondary_active",
            "app.rs:1309-1310",
            TEXT,
            theme.secondary_foreground,
            theme.secondary_active,
        ),
        pair(
            "secondary_foreground on background",
            "app.rs:1309",
            TEXT,
            theme.secondary_foreground,
            theme.background,
        ),
        pair(
            "accent_foreground on tab hover",
            "app.rs:1273-1277, :1311",
            TEXT,
            theme.accent_foreground,
            tab_hover,
        ),
        pair(
            "ring on background",
            "app.rs:1312, :1464, :1622, :1418 (Clear filters)",
            RING,
            theme.ring,
            theme.background,
        ),
        pair(
            "ring on secondary",
            "app.rs:977 (Kit's Input) on :932; :998 (Choose folder, outer side)",
            RING,
            theme.ring,
            theme.secondary,
        ),
        pair(
            "ring on button_primary",
            "app.rs:998 (Choose folder, inner side)",
            RING,
            theme.ring,
            theme.button_primary,
        ),
        pair(
            "ring on secondary_active",
            "app.rs:1312 on :1310 (a focused, selected tab)",
            RING,
            theme.ring,
            theme.secondary_active,
        ),
        pair(
            "ring on tab hover",
            "app.rs:1312 on :1311 (a focused tab under the pointer)",
            RING,
            theme.ring,
            tab_hover,
        ),
    ]
}

/// One line per observed element of the last frame: its path, role, label,
/// value, selected, disabled, focused and visible state, and its bounds,
/// sorted so that two frames compare whatever order the harness lists them in.
/// Elements the shell does not mark for observation (the "Checkout" caption is
/// one) are not in this list, and neither are colors or the other recorded
/// facts (checked, expanded, description, placeholder).
fn observable(cx: &mut TestAppContext, handle: AnyWindowHandle) -> Vec<String> {
    let mut lines: Vec<String> = look(cx, handle, |window, _| {
        snapshots(window)
            .iter()
            .map(|s| {
                format!(
                    "{:?}: role {:?}, label {:?}, value {:?}, selected {:?}, disabled {:?}, \
                     focused {:?}, visible {}, bounds {:?}",
                    s.path(),
                    s.role(),
                    s.label(),
                    s.value(),
                    s.selected(),
                    s.disabled(),
                    s.focused(),
                    s.visible(),
                    s.bounds()
                )
            })
            .collect()
    });
    lines.sort();
    lines
}

/// The loaded shell with `alpha-agent` selected, as the catalog and search
/// tests see it in Light.
fn assert_loaded_shell(cx: &mut TestAppContext, handle: AnyWindowHandle) {
    let mode = mode(cx);
    assert_eq!(label(cx, handle, "checkout-status"), "Status: CURRENT");
    for (id, expected) in [
        ("collection-agents", "Agents: 3, CURRENT"),
        ("row-agents-alpha-agent", "Alpha IAM (alpha-agent)"),
        ("row-agents-Beta-agent", "Beta (Beta-agent)"),
        ("row-agents-zeta-agent", "Zeta (zeta-agent)"),
        ("entity-title", "Alpha IAM"),
        ("detail-id", "ID: alpha-agent"),
        ("detail-provider", "Provider: aws"),
        ("detail-summary", "Summary: Identity review café"),
    ] {
        assert_eq!(text_of(cx, handle, id), expected, "{id} in {mode:?}");
    }
    for control in ["refresh-catalog", "catalog-search"] {
        assert!(!disabled(cx, handle, control), "{control} in {mode:?}");
    }
    look(cx, handle, |window, _| {
        assert_eq!(
            window.find("row-agents-alpha-agent").selected(),
            Some(true),
            "the selected row in {mode:?}"
        );
        let viewport: Bounds<Pixels> = Bounds::new(Point::default(), window.viewport_size());
        for id in [
            "refresh-catalog",
            "catalog-search",
            "row-agents-alpha-agent",
            "entity-title",
        ] {
            let found = window.find(id);
            let bounds = found.bounds();
            assert!(
                found.visible() && !bounds.is_empty() && bounds.is_contained_within(&viewport),
                "{id} is in view in {mode:?}: {bounds:?} in {viewport:?}"
            );
        }
    });
}

#[gpui_kit::test]
fn every_ui_test_starts_in_light(cx: &mut TestAppContext) {
    open(cx, None);
    assert_eq!(mode(cx), ThemeMode::Light);
}

/// The mode after a change to Dark and the opening of the shell's window.
/// GPUI runs a window's appearance observers once just after it opens,
/// through the same `Window::appearance_changed` a live OS change reaches; the
/// test platform always reports Light. A changed OS value itself cannot be
/// simulated here: GPUI keeps its test window private to its own crate.
///
/// The handler added here runs as the window's Root is created, after any
/// handler the application registered and before GPUI reports the appearance.
/// So a sync made once at creation ends Dark; only something subscribed to
/// the window's appearance ends in the platform's mode.
fn mode_after_opening(cx: &mut TestAppContext) -> ThemeMode {
    change(cx, ThemeMode::Dark);
    cx.update(|cx| {
        cx.observe_new::<Root>(|_, _, cx| Theme::change(ThemeMode::Dark, None, cx))
            .detach();
    });
    cx.update(|cx| open_desktop(cx, WindowOptions::default(), None))
        .expect("the shell opens on the test platform");
    cx.run_until_parked();
    mode(cx)
}

#[gpui_kit::test]
fn the_application_init_follows_a_reported_window_appearance(cx: &mut TestAppContext) {
    cx.update(vfa_desktop::init);
    assert_eq!(mode(cx), ThemeMode::Light, "the platform's mode at startup");
    assert_eq!(
        mode_after_opening(cx),
        ThemeMode::Light,
        "the theme takes the mode the window reports"
    );
}

/// The control: Kit alone observes no appearance, so the test above passes
/// because of the application's subscription to the window's appearance.
#[gpui_kit::test]
fn kits_init_alone_does_not_follow_the_window_appearance(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    assert_eq!(mode_after_opening(cx), ThemeMode::Dark);
}

#[gpui_kit::test]
fn changing_the_mode_applies_its_colors(cx: &mut TestAppContext) {
    open(cx, None);
    for wanted in MODES {
        change(cx, wanted);
        assert_eq!(mode(cx), wanted);
        let background = cx.read(|cx| Theme::global(cx).background);
        assert_eq!(background.a, 1., "an opaque {wanted:?} background");
        let luminance = luminance(background.into());
        let applied = match wanted {
            ThemeMode::Light => luminance > 0.8,
            ThemeMode::Dark => luminance < 0.2,
        };
        assert!(
            applied,
            "the {wanted:?} background has relative luminance {luminance:.3}"
        );
    }
}

#[gpui_kit::test]
fn the_loaded_shell_is_the_same_and_operable_in_dark(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (handle, view) = loaded(cx, checkout(temp.path(), "dark"));
    click(cx, handle, "row-agents-alpha-agent");
    assert_eq!(mode(cx), ThemeMode::Light);
    assert_loaded_shell(cx, handle);
    let light = observable(cx, handle);

    change(cx, ThemeMode::Dark);
    cx.run_until_parked();
    assert_eq!(mode(cx), ThemeMode::Dark);
    assert_loaded_shell(cx, handle);
    // Same elements, text, states and positions: only colors may differ.
    assert_eq!(observable(cx, handle), light, "Dark (left), Light (right)");

    // Found is not enough: Refresh and search still do their work.
    click(cx, handle, "refresh-catalog");
    cx.run_until_parked();
    assert_eq!(
        text_of(cx, handle, "refresh-note"),
        "Refreshed: no changes."
    );
    look(cx, handle, |window, cx| {
        window.click("catalog-search", cx);
        window.input("zeta", cx);
    });
    cx.run_until_parked();
    let shown = cx.read(|cx| {
        view.read(cx)
            .browser()
            .rows()
            .iter()
            .map(|row| row.id.clone())
            .collect::<Vec<_>>()
    });
    assert_eq!(shown, ["zeta-agent"]);
    click(cx, handle, "row-agents-zeta-agent");
    assert_eq!(text_of(cx, handle, "entity-title"), "Zeta");
    assert_eq!(mode(cx), ThemeMode::Dark, "the mode held throughout");
}

/// The colors of the application's theme, in the mode it is in.
fn colors(cx: &mut TestAppContext) -> ThemeColor {
    cx.read(|cx| Theme::global(cx).colors)
}

/// The names of the colors that differ between two sets, sorted. Compared as
/// the 8-bit RGBA values they serialize to.
fn differing(one: ThemeColor, two: ThemeColor) -> Vec<String> {
    let fields = |colors| match serde_json::to_value(colors) {
        Ok(serde_json::Value::Object(fields)) => fields,
        other => panic!("theme colors are a map of named colors: {other:?}"),
    };
    let (one, two) = (fields(one), fields(two));
    assert_eq!(one.len(), two.len());
    let mut names: Vec<String> = one
        .iter()
        .filter(|(name, color)| two.get(*name) != Some(color))
        .map(|(name, _)| name.clone())
        .collect();
    names.sort();
    names
}

/// What `apply_light_contrast` changes, against Kit's stock themes: two Light
/// colors and the two Light colors Kit derives from muted text, and nothing in
/// Dark. It still holds after a change of mode and back, which reloads the
/// theme, and after a change to Kit's theme registry, which puts back every
/// theme it knows by name.
#[gpui_kit::test]
fn the_light_contrast_override_changes_only_ring_and_muted_text_in_light(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    change(cx, ThemeMode::Dark);
    let stock_dark = colors(cx);
    change(cx, ThemeMode::Light);
    let stock_light = colors(cx);

    cx.update(vfa_desktop::apply_light_contrast);
    assert_eq!(mode(cx), ThemeMode::Light, "the mode is left as it was");
    let grey = |channel: u8| {
        let channel = f32::from(channel) / 255.;
        Hsla::from(Rgba {
            r: channel,
            g: channel,
            b: channel,
            a: 1.,
        })
    };
    for visit in [
        "just after the override",
        "after Dark and back",
        "after a registry change",
    ] {
        let light = colors(cx);
        assert_eq!(light.ring, grey(0x73), "ring, {visit}");
        assert_eq!(light.muted_foreground, grey(0x65), "muted text, {visit}");
        assert_eq!(
            differing(light, stock_light),
            [
                // The two derived ones fall back to muted text: Kit's Light
                // theme does not set the table one, and writes the
                // description-list one under a key its schema does not read.
                // The shell paints neither.
                "description_list_label_foreground",
                "muted_foreground",
                "ring",
                "table_foot_foreground",
            ],
            "the Light colors that differ from Kit's, {visit}"
        );
        change(cx, ThemeMode::Dark);
        assert_eq!(
            differing(colors(cx), stock_dark),
            [""; 0],
            "Dark is Kit's own, {visit}"
        );
        change(cx, ThemeMode::Light);
        if visit == "after Dark and back" {
            // Any write access counts as a change to the registry's observer.
            cx.update(|cx| {
                ThemeRegistry::global_mut(cx);
            });
            cx.run_until_parked();
        }
    }
}

/// Every listed pair meets its bound under the application's own theme, with
/// no exception, also after a change to Dark and back.
#[gpui_kit::test]
fn token_contrast_meets_wcag(cx: &mut TestAppContext) {
    cx.update(vfa_desktop::init);
    let mut failures = Vec::new();
    for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Light] {
        change(cx, mode);
        let (backdrop, pairs) = cx.read(|cx| {
            let theme = Theme::global(cx);
            (theme.background, pairs(theme))
        });
        for pair in pairs {
            let ratio = contrast(pair.ink, pair.surface, backdrop);
            let (name, bound) = (pair.name, pair.bound);
            println!("{mode:?} {name}: {ratio:.2}:1, bound {bound}:1");
            if ratio < bound {
                failures.push(format!(
                    "{mode:?} {name}: {ratio:.2}:1 is below {bound}:1 ({})",
                    pair.painted_at
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
