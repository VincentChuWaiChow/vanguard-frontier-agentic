//! Brings a control that the keyboard moved to into view (R13.1, record
//! task-6.6 D-32). GPUI moves the focus into a scrolled-away part of a region
//! and leaves the region where it is, so Enter would press an unseen button.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::{
    App, Bounds, Div, FocusHandle, IntoElement, ParentElement as _, Pixels, ScrollHandle,
    Styled as _, Window, canvas, div, point, px,
};

/// Free space around the control, so its focus border is in view too.
const MARGIN: Pixels = px(8.);

#[derive(Default)]
struct Focus {
    /// What had the focus in the last frame.
    last: Option<FocusHandle>,
    /// It got the focus from the keyboard, and is not in view yet.
    wanted: bool,
}

/// The region that scrolls, and the focus inside it.
#[derive(Clone, Default)]
pub struct InView {
    region: ScrollHandle,
    focus: Rc<RefCell<Focus>>,
}

impl InView {
    pub fn region(&self) -> &ScrollHandle {
        &self.region
    }

    /// A frame is being built. Only a focus that moved counts, so the region
    /// can be scrolled away from it; and only by the keyboard, because what a
    /// pointer presses must not move from under it.
    pub fn frame(&self, window: &Window, cx: &App) {
        let now = window.focused(cx);
        let mut focus = self.focus.borrow_mut();
        if focus.last != now {
            focus.wanted = now.is_some() && window.last_input_was_keyboard();
            focus.last = now;
        }
    }

    /// `control`, whose focus is `handle`, comes into view when it gets it.
    pub fn around(&self, handle: &FocusHandle, control: impl IntoElement) -> Div {
        let (view, handle) = (self.clone(), handle.clone());
        div().relative().child(control).child(
            canvas(
                move |bounds, window, _| view.placed(&handle, bounds, window),
                |_, (), _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
    }

    fn placed(&self, handle: &FocusHandle, control: Bounds<Pixels>, window: &mut Window) {
        {
            let mut focus = self.focus.borrow_mut();
            if !focus.wanted || focus.last.as_ref() != Some(handle) {
                return;
            }
            focus.wanted = false;
        }
        let offset = self.region.offset();
        let region = self.region.bounds();
        let y = offset.y + correction((region.top(), region.bottom()), control);
        let y = y.clamp(-self.region.max_offset().y, px(0.));
        if y != offset.y {
            self.region.set_offset(point(offset.x, y));
            // This frame is laid out already.
            window.on_next_frame(|window, _| window.refresh());
        }
    }
}

/// How far the content moves, at the least, so that `control` is inside the
/// region; one that is higher than the region shows its top.
fn correction((top, bottom): (Pixels, Pixels), control: Bounds<Pixels>) -> Pixels {
    let above = top + MARGIN - control.top();
    let below = bottom - MARGIN - control.bottom();
    if above > px(0.) {
        above
    } else {
        below.min(px(0.)).max(above)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::size;

    #[test]
    fn a_control_moves_no_further_than_into_view() {
        let region = (px(100.), px(500.));
        let at = |top: f32, height: f32| {
            correction(
                region,
                Bounds::new(point(px(0.), px(top)), size(px(50.), px(height))),
            )
        };
        assert_eq!(at(200., 30.), px(0.), "in view");
        assert_eq!(at(480., 30.), px(-18.), "below");
        assert_eq!(at(60., 30.), px(48.), "above");
        assert_eq!(at(300., 900.), px(-192.), "too high for it: its top");
        assert_eq!(at(108., 900.), px(0.), "its top is there already");
    }
}
