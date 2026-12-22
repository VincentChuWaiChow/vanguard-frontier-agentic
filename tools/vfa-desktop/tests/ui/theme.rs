//! Task 6.9 groundwork: the shell under Kit's Light and Dark themes, through
//! Kit's in-process harness. Token arithmetic and test-platform layout:
//! headless, not Windows pixels, native rendering or AT evidence.
//!
//! `gpui_kit::init` starts in Light and only `vfa_desktop::init`, which `run`
//! calls, follows the OS, so every other headless test draws Light whatever the
//! host shows.

use gpui_kit::base::Root;
use gpui_kit::base::test_support::snapshots;
use gpui_kit::component::theme::{Theme, ThemeMode};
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
/// How far a recorded ratio may drift before the record must be revisited.
const DRIFT: f32 = 0.05;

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
            "app.rs:1696-1697",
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
            "app.rs:1075, :1119, :1175, :1426, :1530, :1635, :1665, :1672",
            TEXT,
            theme.muted_foreground,
            theme.background,
        ),
        pair(
            "accent_foreground on accent",
            "app.rs:1576, :1744-1745",
            TEXT,
            theme.accent_foreground,
            theme.accent,
        ),
        pair(
            "accent_foreground on secondary",
            "app.rs:1576 hovered by :1574",
            TEXT,
            theme.accent_foreground,
            theme.secondary,
        ),
        pair(
            "secondary_foreground on secondary_active",
            "app.rs:1306-1307",
            TEXT,
            theme.secondary_foreground,
            theme.secondary_active,
        ),
        pair(
            "secondary_foreground on background",
            "app.rs:1306",
            TEXT,
            theme.secondary_foreground,
            theme.background,
        ),
        pair(
            "accent_foreground on tab hover",
            "app.rs:1270-1274, :1308",
            TEXT,
            theme.accent_foreground,
            tab_hover,
        ),
        pair(
            "ring on background",
            "app.rs:1309, :1459, :1617",
            RING,
            theme.ring,
            theme.background,
        ),
        pair(
            "ring on secondary",
            "app.rs:977 (Kit's Input) on :932",
            RING,
            theme.ring,
            theme.secondary,
        ),
    ]
}

/// A pair measured below its bound.
struct BelowBound {
    mode: ThemeMode,
    pair: &'static str,
    /// The `src/app.rs` line that paints it.
    painted_at: &'static str,
    ratio: f32,
}

/// Recorded findings awaiting an owner decision, NOT accepted exceptions.
/// This table may only shrink: fix the color and remove the entry. Never add
/// one to go green, and never lower a bound. `MOST_KNOWN_BELOW_BOUND` holds
/// that: lower it with each entry removed, and never raise it.
const KNOWN_BELOW_BOUND: &[BelowBound] = &[
    BelowBound {
        mode: ThemeMode::Light,
        pair: "muted_foreground on secondary",
        painted_at: "app.rs:939 (the \"Checkout\" caption)",
        ratio: 3.76,
    },
    BelowBound {
        mode: ThemeMode::Light,
        pair: "ring on background",
        painted_at: "app.rs:1309, :1459, :1617",
        ratio: 2.52,
    },
    BelowBound {
        mode: ThemeMode::Light,
        pair: "ring on secondary",
        painted_at: "app.rs:977 (Kit's Input in the context bar)",
        ratio: 2.00,
    },
];

/// The most entries `KNOWN_BELOW_BOUND` may hold.
const MOST_KNOWN_BELOW_BOUND: usize = 3;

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

/// A ratchet. Every pair meets its bound except the recorded findings, and
/// each of those is still below its bound at the recorded ratio: worse,
/// better, fixed or new all fail.
#[gpui_kit::test]
fn token_contrast_meets_wcag_except_the_recorded_findings(cx: &mut TestAppContext) {
    open(cx, None);
    let mut failures = Vec::new();
    let mut matched = 0;
    for mode in MODES {
        change(cx, mode);
        let (backdrop, pairs) = cx.read(|cx| {
            let theme = Theme::global(cx);
            (theme.background, pairs(theme))
        });
        for pair in pairs {
            let ratio = contrast(pair.ink, pair.surface, backdrop);
            let (name, bound) = (pair.name, pair.bound);
            println!("{mode:?} {name}: {ratio:.2}:1, bound {bound}:1");
            let known = KNOWN_BELOW_BOUND
                .iter()
                .find(|known| known.mode == mode && known.pair == name);
            match known {
                None if ratio < bound => failures.push(format!(
                    "{mode:?} {name}: {ratio:.2}:1 is below {bound}:1 ({})",
                    pair.painted_at
                )),
                None => {}
                Some(known) => {
                    matched += 1;
                    if ratio >= bound {
                        failures.push(format!(
                            "{mode:?} {name}: {ratio:.2}:1 now meets {bound}:1; remove its \
                             KNOWN_BELOW_BOUND entry ({})",
                            known.painted_at
                        ));
                    } else if (ratio - known.ratio).abs() > DRIFT {
                        failures.push(format!(
                            "{mode:?} {name}: {ratio:.2}:1, recorded as {:.2}:1 ({})",
                            known.ratio, known.painted_at
                        ));
                    }
                }
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
    assert!(
        KNOWN_BELOW_BOUND.len() <= MOST_KNOWN_BELOW_BOUND,
        "KNOWN_BELOW_BOUND may only shrink: {} entries, at most {MOST_KNOWN_BELOW_BOUND}",
        KNOWN_BELOW_BOUND.len()
    );
    assert_eq!(
        matched,
        KNOWN_BELOW_BOUND.len(),
        "every KNOWN_BELOW_BOUND entry names one measured pair"
    );
}
