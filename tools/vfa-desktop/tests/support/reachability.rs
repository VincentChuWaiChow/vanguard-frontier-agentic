//! What "reachable and usable" means for the shell's critical controls
//! (R13.6), shared by the headless `ui` target (tests/ui/scale.rs) and the
//! native `reflow` scenario (tests/native_smoke.rs), so both judge the same
//! controls with the same predicates. Reads the window's own layout facts and
//! scrolls through GPUI's dispatch; no OS input. tests/ui/scale.rs documents
//! the rules.

use std::collections::HashMap;

use gpui_kit::test::{TestEventExt as _, TestWindowExt as _};
use gpui_kit::{
    App, Bounds, InputEvent as _, Pixels, ScrollDelta, ScrollEvent, SharedString, Window, point,
    px, size,
};
use vfa_desktop::catalog::Collection;

/// Bound for every scroll loop: far more wheel steps than the content needs.
const SCROLL_BOUND: usize = 60;
/// One wheel step, in logical pixels.
const WHEEL_STEP: f32 = 40.;
/// Layout arithmetic is f32; an edge flush with the viewport may round past it.
pub(crate) const EDGE: f32 = 0.5;
/// A field or select narrower than this shows too little of its value.
const MIN_FIELD_WIDTH: f32 = 120.;
/// The list, the details pane and a list row are at least this wide; the
/// list and the details pane at least `MIN_PANE_HEIGHT` tall.
const MIN_PANE: f32 = 160.;
const MIN_PANE_HEIGHT: f32 = 96.;
/// A folder name long enough to overflow the context bar at every size
/// tested, short enough for Windows' 260-character path limit.
pub(crate) const LONG_NAME: &str = "a checkout folder whose name keeps going and going so that \
                         its path is wider than the context bar at 200 percent 東京";

/// Where a control lives, which decides the region it must fit in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Home {
    /// The context bar above the surfaces; it has no scroll container.
    Bar,
    /// `context-main`, the vertical scroll container beside the navigation.
    Main,
}

/// What usable means for a control.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Kind {
    Field,
    Button,
    Pane,
    Row,
    Text,
}

#[derive(Clone, Debug)]
pub(crate) struct Control {
    pub(crate) id: SharedString,
    pub(crate) home: Home,
    pub(crate) kind: Kind,
}

pub(crate) fn control(id: impl Into<SharedString>, home: Home, kind: Kind) -> Control {
    Control {
        id: id.into(),
        home,
        kind,
    }
}

pub(crate) fn critical(loaded: bool) -> Vec<Control> {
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
pub(crate) type Intrinsic = HashMap<SharedString, Pixels>;

/// Each button's width in the last completed frame: its intrinsic width when
/// the window is wide enough that no control is constrained.
pub(crate) fn button_widths(window: &Window, loaded: bool) -> Intrinsic {
    critical(loaded)
        .into_iter()
        .filter(|c| c.kind == Kind::Button)
        .map(|c| {
            let width = window.find(c.id.clone()).bounds().size.width;
            assert!(width > px(0.), "{} has a width when unconstrained", c.id);
            (c.id, width)
        })
        .collect()
}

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
pub(crate) fn region(window: &Window, home: Home) -> Bounds<Pixels> {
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

/// Why the sidebar's product name is not wholly inside the sidebar, if it is
/// not. The name is not a critical control; this guards against its text
/// painting over the main area at larger text. Only the box is judged here:
/// it keeps the text inside only while it clips, which the native `reflow`
/// scenario reads from the drawn frame and the headless tests do not.
pub(crate) fn name_outside_sidebar(window: &Window) -> Option<String> {
    let nav = window.find("surface-nav").bounds();
    let name = window.find("brand-name").bounds();
    (!contains(nav, name)).then(|| format!("brand-name {name:?} is not inside surface-nav {nav:?}"))
}

/// Why the sidebar's product name is not below the mark with its two words
/// one above the other from the same left edge, if it is not: the layout the
/// name takes where it fits neither beside the mark nor on one line. Boxes
/// only: whether a word fits its line is not judged here.
pub(crate) fn name_not_stacked(window: &Window) -> Option<String> {
    let bottom = |bounds: Bounds<Pixels>| bounds.origin.y + bounds.size.height;
    let edge = px(EDGE);
    let mark = window.find("brand-mark").bounds();
    let name = window.find("brand-name").bounds();
    let first = window.find("brand-name-first").bounds();
    let second = window.find("brand-name-second").bounds();
    let mut problems = Vec::new();
    if name.origin.y + edge < bottom(mark) {
        problems.push(format!(
            "brand-name {name:?} is not below brand-mark {mark:?}"
        ));
    }
    if (first.origin.x - second.origin.x).abs() > edge || second.origin.y + edge < bottom(first) {
        problems.push(format!(
            "brand-name-second {second:?} is not under brand-name-first {first:?}"
        ));
    }
    (!problems.is_empty()).then(|| problems.join("; "))
}

/// Visible and wholly inside its region in the last completed frame.
pub(crate) fn inside(window: &Window, control: &Control) -> bool {
    let target = window.find(control.id.clone());
    target.visible() && contains(region(window, control.home), target.bounds())
}

/// Why a control in view is not usable, by its kind; `None` when it is.
pub(crate) fn unusable(
    window: &Window,
    control: &Control,
    intrinsic: &Intrinsic,
) -> Option<String> {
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

pub(crate) fn describe(window: &Window, control: &Control) -> String {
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
/// main-area control, then checks it is usable. Returns the wheel steps it
/// took; `Err` names the control, its bounds and its region.
pub(crate) fn reach(
    window: &mut Window,
    cx: &mut App,
    control: &Control,
    intrinsic: &Intrinsic,
) -> Result<usize, String> {
    for steps in 0..SCROLL_BOUND {
        window.render_frame(cx);
        if inside(window, control) {
            return match unusable(window, control, intrinsic) {
                None => Ok(steps),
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
}
