//! R13.6: critical controls stay reachable and usable at 200% text and UI
//! scale in a 1280x800 window, through Kit's in-process harness. Headless,
//! not native rendering, DPI or AT evidence (R13.7).
//!
//! GPUI lays out in logical pixels, so the scale factor alone moves nothing.
//! 200% is reached two ways:
//!
//! - UI scale: at scale 2.0 a 1280x800 physical window is 640x400 logical,
//!   so the reflow cases resize the test window to 640x400 logical at 2.0.
//! - Text scale: the theme's font size doubled (16 to 32 px), which Kit's
//!   Root applies as the window's rem size, in a 1280x800 logical window.
//!
//! A sweep then covers a grid of logical window sizes and rem sizes, in the
//! agents and providers views, at windows at least 25 rems tall.
//!
//! Assertions use element IDs and the window's own layout facts, never pixel
//! literals for control positions.
//!
//! Reachable: visible and wholly inside its region, the context bar (no
//! scroll container) or `context-main` (an `overflow_y_scroll` container),
//! directly or after wheel-scrolling `context-main`; never by horizontal
//! scrolling. Usable, by kind (`Kind`):
//!
//! - fields and selects at least `MIN_FIELD_WIDTH` wide;
//! - buttons and tabs at their intrinsic width: the width each has in a
//!   window wide enough for every control, at the same text size;
//! - the list and the details pane at least `MIN_PANE` in each dimension;
//! - list rows at least `MIN_PANE` wide, and a click selects one;
//! - status text wholly inside its region.
//!
//! Critical controls, by element ID in `src/app.rs`:
//!
//! - Context bar: `checkout-path-input`, `load-checkout`, `choose-checkout`
//!   and `checkout-status`.
//! - Main area: `checkout-notice` when one is shown; with a loaded catalog
//!   `refresh-catalog`, `catalog-search`, `filter-provider`,
//!   `filter-harness`, `clear-filters`, every collection tab
//!   (`collection-<key>` for each `Collection::ALL`), the list
//!   (`entity-list-region`) and the details pane (`entity-details`). The
//!   operability walk also reaches `refresh-note`, `list-updating`, a list
//!   row and `entity-title`.

use std::collections::HashMap;

use gpui_kit::component::theme::Theme;
use gpui_kit::test::{TestEventExt as _, TestWindowExt};
use gpui_kit::{
    AnyWindowHandle, App, Bounds, Entity, InputEvent as _, Pixels, ScrollDelta, ScrollEvent,
    SharedString, Size, TestAppContext, Window, point, px, size,
};
use vfa_desktop::app::DesktopApp;
use vfa_desktop::catalog::Collection;

use super::catalog::{loaded, text_of};
use super::context::{checkout, look, open};

/// Bound for every scroll loop: far more wheel steps than the content needs.
const SCROLL_BOUND: usize = 60;
/// One wheel step, in logical pixels.
const WHEEL_STEP: f32 = 40.;
/// Layout arithmetic is f32; an edge flush with the viewport may round past it.
const EDGE: f32 = 0.5;
/// A field or select narrower than this shows too little of its value.
const MIN_FIELD_WIDTH: f32 = 120.;
/// The list, the details pane and a list row are at least this wide; the
/// list and the details pane at least `MIN_PANE_HEIGHT` tall.
const MIN_PANE: f32 = 160.;
const MIN_PANE_HEIGHT: f32 = 96.;
/// A window wide enough that no control is constrained, for intrinsic widths.
const UNCONSTRAINED: (f32, f32) = (3840., 2400.);
/// A folder name long enough to overflow the context bar at every size
/// tested, short enough for Windows' 260-character path limit.
const LONG_NAME: &str = "a checkout folder whose name keeps going and going so that \
                         its path is wider than the context bar at 200 percent 東京";

/// Where a control lives, which decides the region it must fit in.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Home {
    /// The context bar above the surfaces; it has no scroll container.
    Bar,
    /// `context-main`, the vertical scroll container beside the navigation.
    Main,
}

/// What usable means for a control.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Field,
    Button,
    Pane,
    Row,
    Text,
}

#[derive(Clone, Debug)]
struct Control {
    id: SharedString,
    home: Home,
    kind: Kind,
}

fn control(id: impl Into<SharedString>, home: Home, kind: Kind) -> Control {
    Control {
        id: id.into(),
        home,
        kind,
    }
}

fn critical(loaded: bool) -> Vec<Control> {
    let mut controls = vec![
        control("checkout-path-input", Home::Bar, Kind::Field),
        control("load-checkout", Home::Bar, Kind::Button),
        control("choose-checkout", Home::Bar, Kind::Button),
        control("checkout-status", Home::Bar, Kind::Text),
    ];
    if !loaded {
        controls.push(control("checkout-notice", Home::Main, Kind::Text));
        return controls;
    }
    controls.extend([
        control("refresh-catalog", Home::Main, Kind::Button),
        control("catalog-search", Home::Main, Kind::Field),
        control("filter-provider", Home::Main, Kind::Field),
        control("filter-harness", Home::Main, Kind::Field),
        control("clear-filters", Home::Main, Kind::Button),
    ]);
    controls.extend(
        Collection::ALL
            .iter()
            .map(|c| control(format!("collection-{}", c.key()), Home::Main, Kind::Button)),
    );
    controls.push(control("entity-list-region", Home::Main, Kind::Pane));
    controls.push(control("entity-details", Home::Main, Kind::Pane));
    controls
}

/// Each button's width in an unconstrained window at the current text size.
type Intrinsic = HashMap<SharedString, Pixels>;

/// Elements of `context-main` whose left edge is its content edge; the
/// gutter between that edge and the region's left edge is `context-main`'s
/// own padding, over no nested scroll container.
const CONTENT_EDGE: [&str; 2] = ["checkout-notice", "context-identity"];

fn contains(outer: Bounds<Pixels>, inner: Bounds<Pixels>) -> bool {
    let edge = px(EDGE);
    inner.size.width > px(0.)
        && inner.size.height > px(0.)
        && inner.origin.x >= outer.origin.x - edge
        && inner.origin.y >= outer.origin.y - edge
        && inner.origin.x + inner.size.width <= outer.origin.x + outer.size.width + edge
        && inner.origin.y + inner.size.height <= outer.origin.y + outer.size.height + edge
}

/// The region a control must fit in, from the window's own layout: the bar
/// spans the viewport above the navigation; the main area spans the
/// viewport right of and below the navigation's edges.
fn region(window: &Window, home: Home) -> Bounds<Pixels> {
    let viewport = window.viewport_size();
    let nav = window.find("surface-nav").bounds();
    match home {
        Home::Bar => Bounds::new(point(px(0.), px(0.)), size(viewport.width, nav.origin.y)),
        Home::Main => {
            let left = nav.origin.x + nav.size.width;
            Bounds::new(
                point(left, nav.origin.y),
                size(viewport.width - left, viewport.height - nav.origin.y),
            )
        }
    }
}

/// Visible and wholly inside its region in the last completed frame.
fn inside(window: &Window, control: &Control) -> bool {
    let target = window.find(control.id.clone());
    target.visible() && contains(region(window, control.home), target.bounds())
}

/// Why a control in view is not usable, by its kind; `None` when it is.
fn unusable(window: &Window, control: &Control, intrinsic: &Intrinsic) -> Option<String> {
    let bounds = window.find(control.id.clone()).bounds().size;
    match control.kind {
        Kind::Field if bounds.width < px(MIN_FIELD_WIDTH) => Some(format!(
            "a field narrower than {MIN_FIELD_WIDTH} px: {:?}",
            bounds.width
        )),
        Kind::Button => match intrinsic.get(&control.id) {
            None => Some("no intrinsic width was measured".into()),
            Some(&width) if (bounds.width - width).abs() > px(EDGE) => Some(format!(
                "a button squeezed from its intrinsic width {width:?} to {:?}",
                bounds.width
            )),
            Some(_) => None,
        },
        Kind::Pane if bounds.width < px(MIN_PANE) || bounds.height < px(MIN_PANE_HEIGHT) => Some(
            format!("a pane smaller than {MIN_PANE}x{MIN_PANE_HEIGHT} px: {bounds:?}"),
        ),
        Kind::Row if bounds.width < px(MIN_PANE) => Some(format!(
            "a row narrower than {MIN_PANE} px: {:?}",
            bounds.width
        )),
        _ => None,
    }
}

fn describe(window: &Window, control: &Control) -> String {
    let target = window.find(control.id.clone());
    format!(
        "{}: bounds {:?}, visible {}, region {:?}, viewport {:?}, rem {:?}",
        control.id,
        target.bounds(),
        target.visible(),
        region(window, control.home),
        window.viewport_size(),
        window.rem_size()
    )
}

/// One wheel step over `context-main`'s left padding, the gutter between
/// the region's edge and the content's edge, so the wheel reaches
/// `context-main` and no nested scroll container (the list, the details).
/// A real pointer move and wheel event through GPUI's dispatch, as Kit's
/// `scroll` helper sends them, aimed at a position instead of an element.
fn wheel_main(window: &mut Window, delta: f32, cx: &mut App) -> Result<(), String> {
    let main = region(window, Home::Main);
    let Some(content) = CONTENT_EDGE
        .iter()
        .find_map(|id| window.try_find(SharedString::from(*id)))
    else {
        return Err("no content edge in context-main".into());
    };
    let gutter = content.bounds().origin.x - main.origin.x;
    if gutter <= px(1.) {
        return Err(format!("context-main has no left padding: {gutter:?}"));
    }
    let position = point(
        main.origin.x + gutter / 2.,
        main.origin.y + main.size.height / 2.,
    );
    window.pointer_move(position, None, cx);
    window.dispatch_event(
        ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(delta))),
            modifiers: window.modifiers(),
            ..Default::default()
        }
        .to_platform_input(),
        cx,
    );
    window.render_frame(cx);
    Ok(())
}

/// Brings a control wholly into view, wheel-scrolling `context-main` for a
/// main-area control, then checks it is usable. `Err` names the control,
/// its bounds and its region.
fn reach(
    cx: &mut TestAppContext,
    handle: AnyWindowHandle,
    control: &Control,
    intrinsic: &Intrinsic,
) -> Result<(), String> {
    look(cx, handle, |window, cx| {
        for _ in 0..SCROLL_BOUND {
            window.render_frame(cx);
            if inside(window, control) {
                return match unusable(window, control, intrinsic) {
                    None => Ok(()),
                    Some(why) => Err(format!("in view but {why}: {}", describe(window, control))),
                };
            }
            if control.home == Home::Bar {
                return Err(format!(
                    "a context-bar control has no scroll container: {}",
                    describe(window, control)
                ));
            }
            let main = region(window, Home::Main);
            let target = window.find(control.id.clone()).bounds();
            let edge = px(EDGE);
            if target.origin.x < main.origin.x - edge
                || target.origin.x + target.size.width > main.origin.x + main.size.width + edge
            {
                return Err(format!(
                    "outside horizontally, and context-main scrolls only vertically: {}",
                    describe(window, control)
                ));
            }
            // Wheel down (negative y) moves content up, toward a control
            // below: by the distance that brings it into view, at least one
            // step.
            let below = target.origin.y + target.size.height - (main.origin.y + main.size.height);
            let delta = if below > px(0.) {
                -(below / px(1.)).max(WHEEL_STEP)
            } else {
                ((main.origin.y - target.origin.y) / px(1.)).max(WHEEL_STEP)
            };
            wheel_main(window, delta, cx)
                .map_err(|why| format!("{why}: {}", describe(window, control)))?;
            if window.find(control.id.clone()).bounds().origin == target.origin {
                return Err(format!(
                    "scrolling context-main did not move it: {}",
                    describe(window, control)
                ));
            }
        }
        Err(format!(
            "not reachable within {SCROLL_BOUND} wheel steps: {}",
            describe(window, control)
        ))
    })
}

fn assert_scale(cx: &mut TestAppContext, handle: AnyWindowHandle, scale: f32) {
    cx.simulate_window_scale_factor_change(handle, scale);
    let actual = look(cx, handle, |window, _| window.scale_factor());
    assert_eq!(actual, scale, "the window reports the simulated scale");
}

fn viewport(cx: &mut TestAppContext, handle: AnyWindowHandle) -> Size<Pixels> {
    look(cx, handle, |window, _| window.viewport_size())
}

fn assert_viewport(cx: &mut TestAppContext, handle: AnyWindowHandle, width: f32, height: f32) {
    assert_eq!(
        viewport(cx, handle),
        size(px(width), px(height)),
        "the logical viewport"
    );
}

fn rem(cx: &mut TestAppContext, handle: AnyWindowHandle) -> Pixels {
    look(cx, handle, |window, _| window.rem_size())
}

/// Each button's width in an unconstrained window at the current text size;
/// the window is resized back to its viewport afterwards.
fn intrinsic(cx: &mut TestAppContext, handle: AnyWindowHandle, loaded: bool) -> Intrinsic {
    let before = viewport(cx, handle);
    cx.simulate_window_resize(handle, size(px(UNCONSTRAINED.0), px(UNCONSTRAINED.1)));
    assert_viewport(cx, handle, UNCONSTRAINED.0, UNCONSTRAINED.1);
    let widths = look(cx, handle, |window, _| {
        critical(loaded)
            .into_iter()
            .filter(|c| c.kind == Kind::Button)
            .map(|c| {
                let width = window.find(c.id.clone()).bounds().size.width;
                assert!(width > px(0.), "{} has a width when unconstrained", c.id);
                (c.id, width)
            })
            .collect()
    });
    cx.simulate_window_resize(handle, before);
    assert_eq!(viewport(cx, handle), before, "the viewport is restored");
    widths
}

/// Every critical control is inside its region and usable, or in
/// `context-main` and brought there by scrolling it; one entry per control
/// that is not. Controls already in view are checked in one frame; only the
/// rest are scrolled to, one by one.
fn unreachable(
    cx: &mut TestAppContext,
    handle: AnyWindowHandle,
    loaded: bool,
    intrinsic: &Intrinsic,
) -> Vec<String> {
    let out_of_view: Vec<Control> = look(cx, handle, |window, _| {
        critical(loaded)
            .into_iter()
            .filter(|control| !inside(window, control))
            .collect()
    });
    let mut missed: Vec<String> = look(cx, handle, |window, _| {
        critical(loaded)
            .iter()
            .filter(|control| inside(window, control))
            .filter_map(|control| {
                unusable(window, control, intrinsic)
                    .map(|why| format!("in view but {why}: {}", describe(window, control)))
            })
            .collect()
    });
    missed.extend(
        out_of_view
            .iter()
            .filter_map(|control| reach(cx, handle, control, intrinsic).err()),
    );
    missed
}

fn reflow_to_200_percent(cx: &mut TestAppContext, handle: AnyWindowHandle) {
    // The test window starts at 2.0, so 1.0 is set and checked first.
    assert_scale(cx, handle, 1.0);
    assert_scale(cx, handle, 2.0);
    cx.simulate_window_resize(handle, size(px(640.), px(400.)));
    assert_viewport(cx, handle, 640., 400.);
    assert_eq!(look(cx, handle, |window, _| window.scale_factor()), 2.0);
}

/// Doubles the theme's font size, which Kit's Root applies as the window's
/// rem size, and checks the rem really changed.
fn double_text_size(cx: &mut TestAppContext, handle: AnyWindowHandle) {
    let before = rem(cx, handle);
    assert_eq!(before, px(16.), "Kit's default rem");
    cx.update(|cx| {
        Theme::global_mut(cx).font_size = before * 2.;
        cx.refresh_windows();
    });
    assert_eq!(
        rem(cx, handle),
        px(32.),
        "the window's rem follows the theme"
    );
}

fn filter_text(cx: &mut TestAppContext, view: &Entity<DesktopApp>) -> String {
    cx.read(|cx| view.read(cx).filters().text.clone())
}

/// The same horizontal layout, up to device-pixel rounding at scale 2.0.
fn same_within_rounding(one: Bounds<Pixels>, two: Bounds<Pixels>) -> bool {
    let close = |a: Pixels, b: Pixels| (a - b).abs() <= px(EDGE);
    close(one.origin.x, two.origin.x) && close(one.size.width, two.size.width)
}

/// The list and the details fill the main area's height down to its bottom
/// padding: in a window tall enough for them, the side-by-side surface and
/// its panes grow into the free height, leaving no empty band below.
fn assert_panes_fill(window: &Window) {
    let main = region(window, Home::Main);
    let content = window.find("context-identity").bounds();
    let padding = content.origin.x - main.origin.x;
    let bottom = main.origin.y + main.size.height - padding;
    for id in ["entity-list-region", "entity-details"] {
        let pane = window.find(id).bounds();
        assert!(
            (pane.origin.y + pane.size.height - bottom).abs() <= px(EDGE),
            "{id} ends at the main area's bottom padding {bottom:?}: {pane:?}"
        );
    }
}

/// At 1280x800 logical every critical control is inside its region and
/// usable with no scrolling, at scale 1.0 and 2.0, and the list and details
/// fill the main area's height. GPUI lays out in logical pixels, so this is
/// not 200% evidence by itself: it checks that the scale factor is applied
/// (the window reports it) and leaves the horizontal logical layout
/// unchanged; vertical positions differ only by GPUI's device-pixel rounding
/// of text lines.
#[gpui_kit::test]
fn the_1280x800_layout_fits_whole_at_scale_1_and_2(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (empty, _) = open(cx, None);
    let (full, _) = loaded(cx, checkout(temp.path(), LONG_NAME));
    for (handle, is_loaded) in [(empty, false), (full, true)] {
        let widths = intrinsic(cx, handle, is_loaded);
        let mut layouts = Vec::new();
        // The test window starts at 2.0, so 1.0 is set and checked first.
        for scale in [1.0, 2.0] {
            assert_scale(cx, handle, scale);
            assert_viewport(cx, handle, 1280., 800.);
            layouts.push(look(cx, handle, |window, _| {
                let failing: Vec<String> = critical(is_loaded)
                    .iter()
                    .filter_map(|c| {
                        if !inside(window, c) {
                            Some(format!("outside: {}", describe(window, c)))
                        } else {
                            unusable(window, c, &widths)
                                .map(|why| format!("{why}: {}", describe(window, c)))
                        }
                    })
                    .collect();
                assert!(failing.is_empty(), "at scale {scale}: {failing:#?}");
                if is_loaded {
                    assert_panes_fill(window);
                }
                critical(is_loaded)
                    .iter()
                    .map(|c| window.find(c.id.clone()).bounds())
                    .collect::<Vec<_>>()
            }));
        }
        // At 2.0 GPUI rounds text line heights to device pixels, so
        // vertical positions drift by whole half pixels down the page;
        // horizontal layout is compared exactly, within rounding.
        let moved: Vec<String> = critical(is_loaded)
            .iter()
            .zip(layouts[0].iter().zip(&layouts[1]))
            .filter(|(_, (one, two))| !same_within_rounding(**one, **two))
            .map(|(c, (one, two))| format!("{}: {one:?} at 1.0, {two:?} at 2.0", c.id))
            .collect();
        assert!(
            moved.is_empty(),
            "the scale factor moved controls: {moved:#?}"
        );
    }
}

/// The picker without a checkout: every control reachable and usable, and
/// the path field takes typed text that Load path loads.
fn assert_picker_operable(
    cx: &mut TestAppContext,
    handle: AnyWindowHandle,
    view: &Entity<DesktopApp>,
    widths: &Intrinsic,
    root: &std::path::Path,
) {
    let missed = unreachable(cx, handle, false, widths);
    assert!(missed.is_empty(), "unreachable: {missed:#?}");
    look(cx, handle, |window, cx| {
        window.click("checkout-path-input", cx);
        window.input(&root.display().to_string(), cx);
        window.click("load-checkout", cx);
    });
    cx.run_until_parked();
    assert_eq!(
        super::context::loaded_root(cx, view),
        Some(std::fs::canonicalize(root).unwrap())
    );
}

#[gpui_kit::test]
fn without_a_checkout_the_picker_stays_reachable_and_operable_at_640x400(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "typed at 200%");
    let (handle, view) = open(cx, None);
    let widths = intrinsic(cx, handle, false);
    reflow_to_200_percent(cx, handle);
    assert_picker_operable(cx, handle, &view, &widths, &root);
}

#[gpui_kit::test]
fn without_a_checkout_the_picker_stays_reachable_and_operable_at_200_percent_text(
    cx: &mut TestAppContext,
) {
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "typed at 200% text");
    let (handle, view) = open(cx, None);
    double_text_size(cx, handle);
    assert_viewport(cx, handle, 1280., 800.);
    let widths = intrinsic(cx, handle, false);
    assert_picker_operable(cx, handle, &view, &widths, &root);
}

/// A loaded catalog under a long checkout path: every critical control
/// reachable and usable, then each one operated by pointer, in an order that
/// leaves every step's layout taller than the last. Every failure is
/// collected, so one run names every unreachable control.
fn assert_catalog_operable(
    cx: &mut TestAppContext,
    handle: AnyWindowHandle,
    view: &Entity<DesktopApp>,
    widths: &Intrinsic,
) {
    let mut missed = unreachable(cx, handle, true, widths);
    let main = |id: &str, kind: Kind| control(id.to_string(), Home::Main, kind);

    // Refresh: the click reaches the button and the refresh runs.
    let refresh = main("refresh-catalog", Kind::Button);
    match reach(cx, handle, &refresh, widths) {
        Ok(()) => {
            look(cx, handle, |window, cx| {
                window.click(refresh.id.clone(), cx)
            });
            assert!(
                cx.read(|cx| view.read(cx).is_refreshing()),
                "the click started a refresh"
            );
        }
        // Already recorded; refresh through the app so the later steps run
        // against the taller post-refresh layout all the same.
        Err(_) => view.update(cx, |app, cx| app.refresh(cx)),
    }
    cx.run_until_parked();
    assert!(!cx.read(|cx| view.read(cx).is_refreshing()));
    assert_eq!(
        text_of(cx, handle, "refresh-note"),
        "Refreshed: no changes."
    );
    if let Err(error) = reach(cx, handle, &main("refresh-note", Kind::Text), widths) {
        missed.push(format!("after refresh, {error}"));
    }

    // Search: typed text reaches the filter. While the search runs the
    // previous rows stay, marked as updating.
    let search = main("catalog-search", Kind::Field);
    match reach(cx, handle, &search, widths) {
        Ok(()) => {
            let field = look(cx, handle, |window, cx| {
                window.click(search.id.clone(), cx);
                window.input("beta", cx);
                window.render_frame(cx);
                format!("{:?}", window.find(search.id.clone()))
            });
            if cx.read(|cx| view.read(cx).browser().is_pending()) {
                if let Err(error) = reach(cx, handle, &main("list-updating", Kind::Text), widths) {
                    missed.push(format!("while searching, {error}"));
                }
            } else {
                missed.push("list-updating: not exercised, no search was pending".into());
            }
            cx.run_until_parked();
            if filter_text(cx, view) != "beta" {
                missed.push(format!(
                    "catalog-search: a click and typed text did not reach the filter \
                     (filter text {:?}); field {field}",
                    filter_text(cx, view)
                ));
            }
        }
        Err(error) => missed.push(format!("after refresh, {error}")),
    }

    // Clear filters, enabled by the text, clears it. It is disabled while
    // the filters are empty, so it is exercised only when the text arrived.
    let clear = main("clear-filters", Kind::Button);
    match reach(cx, handle, &clear, widths) {
        Ok(()) if filter_text(cx, view) == "beta" => {
            look(cx, handle, |window, cx| window.click(clear.id.clone(), cx));
            cx.run_until_parked();
            assert_eq!(filter_text(cx, view), "");
        }
        Ok(()) => missed.push("clear-filters: not exercised, the search text never arrived".into()),
        Err(error) => missed.push(format!("after search, {error}")),
    }

    // Each filter select opens from a pointer click.
    for select in ["filter-provider", "filter-harness"] {
        let id = main(select, Kind::Field);
        match reach(cx, handle, &id, widths) {
            Ok(()) => {
                let expanded = look(cx, handle, |window, cx| {
                    window.within(id.id.clone()).click("input", cx);
                    let expanded = window.find(id.id.clone()).expanded();
                    window.press("escape", cx);
                    expanded
                });
                assert_eq!(expanded, Some(true), "{select} opens");
                cx.run_until_parked();
            }
            Err(error) => missed.push(format!("after refresh, {error}")),
        }
    }

    // Every collection tab switches the shown collection; Agents last.
    for collection in Collection::ALL.iter().rev() {
        let id = main(&format!("collection-{}", collection.key()), Kind::Button);
        match reach(cx, handle, &id, widths) {
            Ok(()) => {
                look(cx, handle, |window, cx| window.click(id.id.clone(), cx));
                cx.run_until_parked();
                assert_eq!(
                    cx.read(|cx| view.read(cx).browser().collection()),
                    *collection
                );
            }
            Err(error) => missed.push(format!("after refresh, {error}")),
        }
    }

    // The list takes a pointer selection and the details pane shows it.
    let row = main("row-agents-Beta-agent", Kind::Row);
    let selected = |cx: &mut TestAppContext| {
        cx.read(|cx| view.read(cx).browser().selected().map(|s| s.id.clone()))
    };
    match reach(cx, handle, &row, widths) {
        Ok(()) => {
            look(cx, handle, |window, cx| window.click(row.id.clone(), cx));
            cx.run_until_parked();
            assert_eq!(selected(cx), Some("Beta-agent".to_string()));
        }
        Err(error) => missed.push(format!("list row, {error}")),
    }
    if selected(cx).is_some() {
        for c in [
            main("entity-details", Kind::Pane),
            main("entity-title", Kind::Text),
        ] {
            if let Err(error) = reach(cx, handle, &c, widths) {
                missed.push(format!("with a selection, {error}"));
            }
        }
        assert_eq!(text_of(cx, handle, "entity-title"), "Beta");
    } else {
        missed.push("entity-title: not exercised, no row could be selected".into());
    }
    assert!(missed.is_empty(), "unreachable: {missed:#?}");
}

#[gpui_kit::test]
fn a_loaded_catalog_stays_reachable_and_operable_at_640x400(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (handle, view) = loaded(cx, checkout(temp.path(), LONG_NAME));
    let widths = intrinsic(cx, handle, true);
    reflow_to_200_percent(cx, handle);
    assert_catalog_operable(cx, handle, &view, &widths);
}

#[gpui_kit::test]
fn a_loaded_catalog_stays_reachable_and_operable_at_200_percent_text(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (handle, view) = loaded(cx, checkout(temp.path(), LONG_NAME));
    double_text_size(cx, handle);
    assert_viewport(cx, handle, 1280., 800.);
    let widths = intrinsic(cx, handle, true);
    assert_catalog_operable(cx, handle, &view, &widths);
}

/// The sweep's logical window sizes and rem sizes. The grid includes
/// 830x480, 830x500 and 850x480, where the providers view's three-line
/// filter bar once clipped the side-by-side list and details.
const SWEEP_WIDTHS: [f32; 6] = [600., 700., 830., 850., 1024., 1280.];
const SWEEP_HEIGHTS: [f32; 6] = [400., 480., 500., 600., 640., 800.];
const SWEEP_REMS: [f32; 3] = [16., 24., 32.];
/// The sweep covers windows at least this many rems tall: 400 px at 16 px,
/// the 200% case of the default 800 px height. Below it the stacked list and
/// details (12 and 16 rems) cannot each be wholly in view.
const SWEEP_MIN_HEIGHT_REMS: f32 = 25.;

/// Sets the theme's font size, which Kit's Root applies as the window's
/// rem size, and checks the rem really changed.
fn set_rem(cx: &mut TestAppContext, handle: AnyWindowHandle, rem_px: f32) {
    cx.update(|cx| {
        Theme::global_mut(cx).font_size = px(rem_px);
        cx.refresh_windows();
    });
    assert_eq!(
        rem(cx, handle),
        px(rem_px),
        "the window's rem follows the theme"
    );
}

/// Layout facts of one sweep case, read before any scrolling.
#[derive(Default)]
struct Seen {
    /// The list and details side by side with the list out of view, so
    /// reaching it scrolled `context-main` past the side-by-side surface.
    side_by_side_overflow: bool,
    /// Load path sits below the path field: the path row wrapped.
    path_row_wrapped: bool,
}

fn seen(cx: &mut TestAppContext, handle: AnyWindowHandle) -> Seen {
    look(cx, handle, |window, _| {
        let bounds = |id: &str| window.find(SharedString::from(id.to_string())).bounds();
        let (list, details) = (bounds("entity-list-region"), bounds("entity-details"));
        let field = bounds("checkout-path-input");
        let list_control = control("entity-list-region", Home::Main, Kind::Pane);
        Seen {
            side_by_side_overflow: list.origin.y == details.origin.y
                && !inside(window, &list_control),
            path_row_wrapped: bounds("load-checkout").origin.y
                >= field.origin.y + field.size.height,
        }
    })
}

/// Over a grid of logical window sizes and rem sizes, in the agents view
/// with a selection and in the providers view (its filter note adds a
/// line), every critical control is reachable and usable. The grid must
/// include a side-by-side layout that overflows `context-main` and a
/// wrapped path row, so both paths are exercised.
#[gpui_kit::test]
fn every_critical_control_stays_reachable_across_window_and_text_sizes(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (handle, view) = loaded(cx, checkout(temp.path(), LONG_NAME));
    assert_scale(cx, handle, 1.0);
    let (mut cases, mut overflowed, mut wrapped) = (0, 0, 0);
    let mut missed = Vec::new();
    for rem_px in SWEEP_REMS {
        set_rem(cx, handle, rem_px);
        for collection in [Collection::Agents, Collection::Providers] {
            super::catalog::show(cx, &view, collection);
            if collection == Collection::Agents {
                view.update(cx, |app, cx| app.select_entity("Beta-agent", cx));
                cx.run_until_parked();
            }
            let widths = intrinsic(cx, handle, true);
            for height in SWEEP_HEIGHTS {
                if height < rem_px * SWEEP_MIN_HEIGHT_REMS {
                    continue;
                }
                for width in SWEEP_WIDTHS {
                    cases += 1;
                    cx.simulate_window_resize(handle, size(px(width), px(height)));
                    assert_viewport(cx, handle, width, height);
                    let facts = seen(cx, handle);
                    overflowed += usize::from(facts.side_by_side_overflow);
                    wrapped += usize::from(facts.path_row_wrapped);
                    missed.extend(
                        unreachable(cx, handle, true, &widths)
                            .into_iter()
                            .map(|miss| {
                                format!(
                                    "{width}x{height}, rem {rem_px}, {}: {miss}",
                                    collection.key()
                                )
                            }),
                    );
                }
            }
        }
    }
    assert!(
        missed.is_empty(),
        "over {cases} cases, unreachable: {missed:#?}"
    );
    assert_eq!(cases, 120, "the sweep's case count");
    assert!(
        overflowed > 0,
        "no case overflowed the side-by-side surface"
    );
    assert!(wrapped > 0, "no case wrapped the path row");
}

/// When the path field and its buttons do not fit on one line, Load path and
/// Choose folder wrap below the field: all three stay reachable and usable,
/// and the field takes typed text that Load path loads.
#[gpui_kit::test]
fn without_a_checkout_the_wrapped_path_row_stays_operable(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "typed in a wrapped row");
    let (handle, view) = open(cx, None);
    assert_scale(cx, handle, 1.0);
    set_rem(cx, handle, 32.);
    let widths = intrinsic(cx, handle, false);
    cx.simulate_window_resize(handle, size(px(600.), px(800.)));
    assert_viewport(cx, handle, 600., 800.);
    let (field, load, choose) = look(cx, handle, |window, _| {
        let bounds = |id: &str| window.find(SharedString::from(id.to_string())).bounds();
        (
            bounds("checkout-path-input"),
            bounds("load-checkout"),
            bounds("choose-checkout"),
        )
    });
    assert!(
        load.origin.y >= field.origin.y + field.size.height
            && choose.origin.y >= field.origin.y + field.size.height,
        "Load path and Choose folder wrap below the field: \
         field {field:?}, load {load:?}, choose {choose:?}"
    );
    assert_picker_operable(cx, handle, &view, &widths, &root);
}
