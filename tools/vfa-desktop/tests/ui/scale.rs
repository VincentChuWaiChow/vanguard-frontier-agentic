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
//! agents and providers views, at windows at least 25 rems tall, at scale
//! factors 1.0, 1.5 and 2.0. The scale factor changes only device-pixel
//! rounding here; the sweep would also catch layout code that mixes device
//! and logical pixels.
//!
//! Text widths are the test platform's (0.6 em a character), not a real
//! font's. The native `reflow` scenario (tests/native_smoke.rs) judges the
//! same controls with real fonts, through tests/support/reachability.rs.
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
//! Beside the critical controls, the box of the sidebar's product name
//! (`brand-name`) must stay inside the sidebar: in one test at the default
//! and doubled text size, and in every case of the sweep.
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

use gpui_kit::component::theme::Theme;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AnyWindowHandle, Bounds, Entity, Pixels, SharedString, Size, TestAppContext, Window, px, size,
};
use vfa_desktop::app::DesktopApp;
use vfa_desktop::catalog::Collection;

use super::catalog::{loaded, text_of};
use super::context::{checkout, look, open};
use crate::reachability::{
    self, Control, EDGE, Home, Intrinsic, Kind, LONG_NAME, button_widths, control, critical,
    describe, inside, name_not_stacked, name_outside_sidebar, region, unusable,
};

/// A window wide enough that no control is constrained, for intrinsic widths.
const UNCONSTRAINED: (f32, f32) = (3840., 2400.);

/// [`reachability::reach`] in this window, from a freshly drawn frame.
fn reach(
    cx: &mut TestAppContext,
    handle: AnyWindowHandle,
    control: &Control,
    intrinsic: &Intrinsic,
) -> Result<(), String> {
    look(cx, handle, |window, cx| {
        reachability::reach(window, cx, control, intrinsic).map(|_| ())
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
    let widths = look(cx, handle, |window, _| button_widths(window, loaded));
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

/// The sidebar is a fixed-width rail. The box of its product name must stay
/// inside it at the default and the doubled text size, and at doubled text the
/// name is below the mark with one word above the other (owner decision,
/// 2026-12-22). This is the test platform's synthetic text, which is wider
/// than a real font's: the name does not fit beside the mark even at the
/// default size, and at doubled text each word is wider than the row and is
/// cut. So only boxes are judged here; whether each word is whole, and the
/// drawn frame, are judged by the native `reflow` scenario with real fonts.
#[gpui_kit::test]
fn the_sidebar_name_stays_inside_the_sidebar_at_default_and_doubled_text(cx: &mut TestAppContext) {
    let (handle, _) = open(cx, None);
    assert_eq!(
        look(cx, handle, |window, _| name_outside_sidebar(window)),
        None
    );
    reflow_to_200_percent(cx, handle);
    assert_eq!(
        look(cx, handle, |window, _| name_outside_sidebar(window)),
        None
    );
    cx.simulate_window_resize(handle, size(px(1280.), px(800.)));
    double_text_size(cx, handle);
    assert_eq!(
        look(cx, handle, |window, _| name_outside_sidebar(window)),
        None
    );
    assert_eq!(look(cx, handle, |window, _| name_not_stacked(window)), None);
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

/// The sweep's scale factors: 1.0, the Windows reference host's 1.5, and 2.0.
const SWEEP_SCALES: [f32; 3] = [1.0, 1.5, 2.0];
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

/// Over a grid of scale factors, logical window sizes and rem sizes, in the
/// agents view with a selection and in the providers view (its filter note
/// adds a line), every critical control is reachable and usable. At every
/// scale factor the grid must include a side-by-side layout that overflows
/// `context-main` and a wrapped path row, so both paths are exercised.
#[gpui_kit::test]
fn every_critical_control_stays_reachable_across_window_and_text_sizes(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (handle, view) = loaded(cx, checkout(temp.path(), LONG_NAME));
    let mut counts = Vec::new();
    let mut missed = Vec::new();
    for scale in SWEEP_SCALES {
        assert_scale(cx, handle, scale);
        let (mut cases, mut overflowed, mut wrapped) = (0, 0, 0);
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
                        assert_eq!(
                            look(cx, handle, |window, _| window.scale_factor()),
                            scale,
                            "the case is laid out at the sweep's scale factor"
                        );
                        let facts = seen(cx, handle);
                        overflowed += usize::from(facts.side_by_side_overflow);
                        wrapped += usize::from(facts.path_row_wrapped);
                        // The sidebar's name is no critical control, but
                        // its box must stay in the sidebar in every case.
                        missed.extend(
                            look(cx, handle, |window, _| name_outside_sidebar(window)).map(
                                |miss| {
                                    format!(
                                        "scale {scale}, {width}x{height}, rem {rem_px}, {}: {miss}",
                                        collection.key()
                                    )
                                },
                            ),
                        );
                        missed.extend(unreachable(cx, handle, true, &widths).into_iter().map(
                            |miss| {
                                format!(
                                    "scale {scale}, {width}x{height}, rem {rem_px}, {}: {miss}",
                                    collection.key()
                                )
                            },
                        ));
                    }
                }
            }
        }
        counts.push((scale, cases, overflowed, wrapped));
    }
    assert!(
        missed.is_empty(),
        "over (scale, cases, overflowed, wrapped) {counts:?}, unreachable: {missed:#?}"
    );
    for (scale, cases, overflowed, wrapped) in &counts {
        assert_eq!(*cases, 120, "the sweep's case count at scale {scale}");
        assert!(
            *overflowed > 0,
            "no case overflowed the side-by-side surface at scale {scale}"
        );
        assert!(
            *wrapped > 0,
            "no case wrapped the path row at scale {scale}"
        );
    }
    let total: i32 = counts.iter().map(|(_, cases, ..)| cases).sum();
    assert_eq!(total, 360, "the sweep's case count over every scale factor");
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
