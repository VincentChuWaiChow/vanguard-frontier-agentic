//! How the validation screen is drawn. Standard Kit controls with stable IDs
//! and accessible names (design D4, R13.1-R13.3): every state is text, and a
//! color only repeats what the text says.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::theme::ActiveTheme as _;
use gpui_kit::component::{Disableable as _, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, Render, Role, ScrollEvent, SharedString, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Window, div, rems,
};
use vfa_engine::engine::validation::ValidationTarget;

use super::tail::TAIL_LINES;
use super::text::{Question, gate_about, record_text, run_text, step_window};
use super::{
    CANCEL, CHECK, DISTRUST, FACTS, Jobs, Listing, MORE, OUTPUT, Phase, QUESTION, RETRY, REVIEW,
    RUN, TARGETS, TRUST,
};

/// The output pane's height: some sixteen lines at the default text size.
const OUTPUT_HEIGHT: f32 = 16.;
/// The gate list's width, as the catalog's list: 300 px at 16 px.
const TARGETS_WIDTH: f32 = 18.75;
/// The most height the gate list takes before it scrolls.
const TARGETS_HEIGHT: f32 = 30.;
/// The narrowest run pane beside the gate list; narrower, it wraps below.
const RUN_MIN_WIDTH: f32 = 20.;
/// The most height the facts of a trust question take before they scroll, so
/// the two answers stay in view below them.
const QUESTION_HEIGHT: f32 = 14.;

/// One line of plain text that assistive technology reads as written.
fn said(id: impl Into<SharedString>, text: impl Into<SharedString>, role: Role) -> AnyElement {
    let text: SharedString = text.into();
    div()
        .id(id.into())
        .role(role)
        .aria_value(text.clone())
        .aria_label(text.clone())
        .text_sm()
        // Long paths and reasons wrap; they never widen the surface.
        .min_w_0()
        .child(text)
        .test_support()
        .into_any_element()
}

fn heading(id: &'static str, text: &'static str) -> AnyElement {
    div()
        .id(id)
        .role(Role::Heading)
        .aria_label(text)
        .font_weight(FontWeight::SEMIBOLD)
        .child(text)
        .test_support()
        .into_any_element()
}

impl Jobs {
    fn targets(&self, cx: &mut Context<Self>) -> AnyElement {
        let muted = cx.theme().muted_foreground;
        let locked = self.is_working() || self.running_operation().is_some();
        let handles = self.target_focus.clone();
        let mut order = 0;
        // `None` is the full validation, `Some` a listed gate by its place:
        // no frame copies a name that the checkout made long.
        let mut choice =
            |id: SharedString, label: String, listed: Option<usize>, cx: &mut Context<Self>| {
                let button = Button::new(id)
                    .label(label)
                    .small()
                    .disabled(locked)
                    .on_click(cx.listener(move |jobs, _, _, cx| match listed {
                        Some(index) => jobs.choose_listed(index, cx),
                        None => jobs.choose(ValidationTarget::Full, cx),
                    }));
                // Its own handle, so the focus stays when the list is read again
                // and the list can scroll to the button that has it.
                let button = match handles.get(order) {
                    Some(handle) => self.in_view.around(handle, button.track_focus(handle)),
                    None => div().child(button),
                };
                order += 1;
                self.targets_drawn.set(order);
                button
            };
        let mut list = div()
            .id("jobs-targets")
            .test_support()
            .role(Role::Group)
            .aria_label("What to validate")
            .w(rems(TARGETS_WIDTH))
            .flex_none()
            .max_h(rems(TARGETS_HEIGHT))
            .track_scroll(&self.targets_scroll)
            .overflow_y_scroll()
            .on_scroll(cx.listener(|jobs, _: &ScrollEvent, _, cx| {
                jobs.wheel(TARGETS, cx);
            }))
            .flex()
            .flex_col()
            .items_start()
            .gap_1()
            .child(heading("jobs-targets-title", "What to validate"))
            .test_support();
        match &self.listing {
            Listing::NotLoaded | Listing::Loading => {
                list = list.child(said(
                    "jobs-listing",
                    "Reading the gate definitions…",
                    Role::Status,
                ));
            }
            Listing::Failed(reason) => {
                list = list
                    .child(said(
                        "jobs-listing",
                        format!("The gate definitions cannot be read: {reason}"),
                        Role::Alert,
                    ))
                    .child(choice(
                        "jobs-target-full".into(),
                        Self::target_name(&ValidationTarget::Full),
                        None,
                        cx,
                    ));
            }
            Listing::Loaded(gates) => {
                list = list
                    .child(said(
                        "jobs-listing",
                        match self.unlisted {
                            0 => format!("{} gates are defined in this checkout.", gates.len()),
                            more => format!(
                                "{} gates are defined in this checkout. The first {} are listed.",
                                gates.len() + more,
                                gates.len()
                            ),
                        },
                        Role::Label,
                    ))
                    .child(choice(
                        "jobs-target-full".into(),
                        Self::target_name(&ValidationTarget::Full),
                        None,
                        cx,
                    ));
                for (index, gate) in gates.iter().enumerate() {
                    let about = gate_about(&gate.description, &gate.dependencies);
                    list = list.child(
                        div()
                            .flex()
                            .flex_col()
                            .items_start()
                            .child(choice(
                                format!("jobs-target-gate-{index}").into(),
                                Self::gate_label(&gate.name),
                                Some(index),
                                cx,
                            ))
                            .child(div().text_sm().text_color(muted).min_w_0().child(about)),
                    );
                }
            }
        }
        list.into_any_element()
    }

    fn question(&self, question: &Question, cx: &mut Context<Self>) -> AnyElement {
        let waiting = self.is_working();
        let ring = cx.theme().ring;
        let (part, parts) = (self.question_part, question.parts());
        let lines = question.lines(part);
        // Everything can be read before the answer, one part after another.
        let more = (parts > 1).then(|| {
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(said(
                    "jobs-question-part",
                    format!("Part {} of {parts} is shown.", part + 1),
                    Role::Status,
                ))
                .child(
                    self.seen(
                        MORE,
                        Button::new("jobs-question-more")
                            .track_focus(self.held(MORE))
                            .label(format!("Show part {} of {parts}", (part + 1) % parts + 1))
                            .small()
                            .on_click(cx.listener(|jobs, _, _, cx| jobs.next_part(cx))),
                    ),
                )
        });
        div()
            .id("jobs-question")
            .role(Role::Group)
            .aria_label(question.title.clone())
            .flex()
            .flex_col()
            .items_start()
            .gap_1()
            .p_2()
            .border_1()
            .border_color(cx.theme().border)
            .child(said(
                "jobs-question-title",
                question.title.clone(),
                Role::Heading,
            ))
            .child(
                self.seen(
                    QUESTION,
                    div()
                        .id("jobs-question-facts")
                        .test_support()
                        .track_focus(self.held(QUESTION))
                        .role(Role::Region)
                        .aria_label("What this step runs. Scrolls.")
                        .w_full()
                        .max_h(rems(QUESTION_HEIGHT))
                        .border_1()
                        .border_color(gpui_kit::transparent_black())
                        .focus(move |style| style.border_color(ring))
                        .track_scroll(&self.question_scroll)
                        .overflow_y_scroll()
                        .on_scroll(cx.listener(|jobs, _: &ScrollEvent, _, cx| {
                            jobs.wheel(FACTS, cx);
                        }))
                        .on_key_down(cx.listener(|jobs, event: &KeyDownEvent, _, cx| {
                            let _ = Self::scroll_key(
                                &jobs.question_scroll.clone(),
                                &event.keystroke.key,
                                cx,
                            );
                        }))
                        .flex()
                        .flex_col()
                        .gap_1()
                        .children(lines.into_iter().enumerate().map(|(index, line)| {
                            said(format!("jobs-question-{index}"), line, Role::Label)
                        })),
                )
                .w_full(),
            )
            .children(more)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap_2()
                    .child(
                        self.seen(
                            TRUST,
                            Button::new("jobs-trust")
                                .track_focus(self.held(TRUST))
                                .label("Trust this step")
                                .primary()
                                .small()
                                .border_1()
                                .disabled(waiting)
                                .on_click(cx.listener(|jobs, _, _, cx| jobs.trust(cx))),
                        ),
                    )
                    .child(
                        self.seen(
                            DISTRUST,
                            Button::new("jobs-distrust")
                                .track_focus(self.held(DISTRUST))
                                .label("Do not trust")
                                .small()
                                .disabled(waiting)
                                .on_click(cx.listener(|jobs, _, _, cx| jobs.distrust(cx))),
                        ),
                    ),
            )
            .test_support()
            .into_any_element()
    }

    /// The one action the run waits for, with the reason when there is none.
    fn action(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let waiting = self.is_working();
        let gate = self.next_gate().unwrap_or_default().to_string();
        let review = |cx: &mut Context<Self>| {
            self.seen(
                REVIEW,
                Button::new("jobs-review")
                    .track_focus(self.held(REVIEW))
                    .label("Review again")
                    .small()
                    .disabled(waiting)
                    .on_click(cx.listener(|jobs, _, _, cx| jobs.review(cx))),
            )
        };
        Some(match &self.phase {
            Phase::Idle | Phase::Done => return None,
            Phase::Question(question) => self.question(question, cx),
            Phase::Trusted => {
                let ready = self.recording().ready;
                let note = if ready {
                    format!("{gate} is trusted. Nothing runs until you choose Run.")
                } else {
                    format!("{gate} is trusted, and nothing can be recorded now, so Run is off.")
                };
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap_1()
                    .child(said("jobs-trusted", note, Role::Status))
                    .child(
                        self.seen(
                            RUN,
                            Button::new("jobs-run")
                                .track_focus(self.held(RUN))
                                .label(format!("Run {gate}"))
                                .primary()
                                .small()
                                .border_1()
                                .disabled(waiting || !ready)
                                .on_click(cx.listener(|jobs, _, _, cx| jobs.run(cx))),
                        ),
                    )
                    .into_any_element()
            }
            Phase::Refused(reason) => div()
                .flex()
                .flex_col()
                .items_start()
                .gap_1()
                .child(said("jobs-refusal", reason.clone(), Role::Alert))
                .when_some(self.next_gate(), |block, _| block.child(review(cx)))
                .into_any_element(),
            Phase::Running {
                operation,
                cancel,
                unanswered,
                ..
            } => {
                let gate = self.tail_gate.clone().unwrap_or_default();
                let mut block = div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap_1()
                    .child(said(
                        "jobs-running",
                        format!("RUNNING {gate}, operation {operation}."),
                        Role::Status,
                    ))
                    .child(
                        self.seen(
                            CANCEL,
                            Button::new("jobs-cancel")
                                .track_focus(self.held(CANCEL))
                                .label("Cancel")
                                .small()
                                .on_click(cx.listener(|jobs, _, _, cx| jobs.cancel(cx))),
                        ),
                    );
                if let Some(cancel) = cancel {
                    block = block.child(said("jobs-cancel-note", cancel.clone(), Role::Status));
                }
                if *unanswered {
                    block = block
                        .child(said(
                            "jobs-unanswered",
                            Self::unanswered_text(),
                            Role::Alert,
                        ))
                        .child(
                            self.seen(
                                CHECK,
                                Button::new("jobs-check")
                                    .track_focus(self.held(CHECK))
                                    .label("Check again")
                                    .small()
                                    .disabled(waiting)
                                    .on_click(cx.listener(|jobs, _, _, cx| jobs.check(cx))),
                            ),
                        );
                }
                block.into_any_element()
            }
        })
    }

    fn run_block(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let target = self.target()?;
        let (run_words, _) = run_text(self.run_state()?);
        let muted = cx.theme().muted_foreground;
        let mut block = div()
            .id("jobs-run-block")
            .role(Role::Group)
            .aria_label("The run")
            .flex()
            .flex_col()
            .items_start()
            .gap_1()
            .child(heading("jobs-run-title", "The run"))
            .child(said(
                "jobs-run-state",
                format!("{}. {run_words}.", Self::target_name(target)),
                Role::Status,
            ))
            .test_support();
        // A gate can have any number of prerequisites: the rows around the
        // step that is next are drawn, and the rest is counted.
        let steps = self.steps();
        let current = steps
            .iter()
            .position(|step| !step.text.succeeded)
            .unwrap_or(steps.len().saturating_sub(1));
        let window = step_window(steps.len(), current);
        if window.len() < steps.len() {
            block = block.child(said(
                "jobs-steps-shown",
                format!(
                    "Steps {} to {} of {} are shown.",
                    window.start + 1,
                    window.end,
                    steps.len()
                ),
                Role::Label,
            ));
        }
        for (index, step) in steps.iter().enumerate().take(window.end).skip(window.start) {
            let mut text = format!("Step {}, {}: {}.", index + 1, step.gate, step.text.word);
            for detail in &step.text.details {
                text.push(' ');
                text.push_str(detail);
            }
            block = block.child(said(format!("jobs-step-{index}"), text, Role::Label));
            if step.request.is_some() && step.text.word != "RUNNING" {
                block = block.child(div().text_color(muted).child(said(
                    format!("jobs-step-{index}-record"),
                    record_text(&step.record),
                    Role::Label,
                )));
            }
        }
        Some(block.into_any_element())
    }

    fn output(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let gate = self.tail_gate.as_ref()?;
        let theme = cx.theme();
        let (border, muted, ring) = (theme.border, theme.muted_foreground, theme.ring);
        let mut note = match (self.tail.len(), self.tail.forgotten()) {
            (0, _) => "No output line was delivered so far.".to_string(),
            (shown, 0) => format!("Showing {shown} delivered lines."),
            (shown, forgotten) => format!(
                "Showing the last {shown} delivered lines. {forgotten} earlier lines are not \
                 shown; at most {TAIL_LINES} are kept, the newest of each stream."
            ),
        };
        let dropped = self
            .steps()
            .iter()
            .find(|step| step.gate == *gate)
            .map_or(0, |step| step.text.dropped);
        if dropped > 0 {
            note.push_str(&format!(
                " {dropped} lines were dropped because they came too fast; the last lines can \
                 be among them."
            ));
        }
        if self.tail.newer() > 0 {
            note.push_str(&format!(
                " {} newer lines wait below; go to the end to see them.",
                self.tail.newer()
            ));
        }
        Some(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(said(
                    "jobs-output-title",
                    format!("Output of {gate}"),
                    Role::Heading,
                ))
                .child(said(
                    "jobs-output-secrets",
                    "The engine replaces the secrets whose form it knows. Others can remain, so \
                     read the output before you share it.",
                    Role::Label,
                ))
                .child(said("jobs-output-note", note, Role::Status))
                .child(
                    self.seen(
                        OUTPUT,
                        div()
                            .id("jobs-output")
                            .test_support()
                            .track_focus(self.held(OUTPUT))
                            .role(Role::Region)
                            .aria_label("Output lines. Scrolls.")
                            .h(rems(OUTPUT_HEIGHT))
                            .flex_none()
                            .min_w_0()
                            .p_1()
                            .border_1()
                            .border_color(border)
                            .focus(move |style| style.border_color(ring))
                            .track_scroll(&self.output_scroll)
                            .overflow_y_scroll()
                            .on_key_down(cx.listener(|jobs, event: &KeyDownEvent, _, cx| {
                                jobs.output_key(&event.keystroke.key, cx)
                            }))
                            .on_scroll(
                                cx.listener(|jobs, _: &ScrollEvent, _, cx| jobs.output_wheel(cx)),
                            )
                            .text_xs()
                            .children(self.tail.lines().enumerate().map(|(index, line)| {
                                let mark = if line.truncated { " [cut short]" } else { "" };
                                div()
                                    .id(SharedString::from(format!("jobs-line-{index}")))
                                    .role(Role::Label)
                                    .aria_value(format!(
                                        "{}: {}{mark}",
                                        line.stream.word(),
                                        line.text
                                    ))
                                    .flex()
                                    .flex_row()
                                    .gap_2()
                                    .child(
                                        div()
                                            .flex_none()
                                            .text_color(muted)
                                            .child(line.stream.word()),
                                    )
                                    .child(div().min_w_0().child(format!("{}{mark}", line.text)))
                                    .test_support()
                            })),
                    ),
                )
                .into_any_element(),
        )
    }
}

impl Render for Jobs {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.drawn.set(0);
        self.targets_drawn.set(0);
        let surface = self.draw(window, cx);
        // A control that had the focus is not drawn in this frame, and with
        // it the place Tab continues from is gone: the pane takes the focus,
        // so the next Tab reaches the next action. A control that is still
        // drawn keeps it, whatever changed around it (R13.1).
        let drawn = self.drawn.get();
        let gone = self
            .controls
            .iter()
            .enumerate()
            .any(|(control, handle)| drawn & (1 << control) == 0 && handle.is_focused(window));
        let nowhere = std::mem::take(&mut self.refocus) && window.focused(cx).is_none();
        // A gate that is not listed any more: the list still has its first
        // button, unless another checkout's list is being read.
        let targets = self.targets_drawn.get();
        let unlisted = self
            .target_focus
            .iter()
            .skip(targets)
            .any(|handle| handle.is_focused(window));
        if unlisted && targets > 0 {
            window.focus(&self.target_focus[0], cx);
        } else if gone || nowhere || unlisted {
            window.focus(&self.pane_focus, cx);
        }
        if targets > 0 {
            self.target_focus.truncate(targets);
        }
        surface
    }
}

impl Jobs {
    fn draw(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if std::mem::take(&mut self.output_to_end) && self.output_follows {
            self.output_scroll.scroll_to_bottom();
        }
        // The list scrolls to the target button that took the focus. The
        // title and the count come before the buttons.
        let focused = self
            .target_focus
            .iter()
            .position(|handle| handle.is_focused(window));
        if focused != self.target_seen {
            self.target_seen = focused;
            if let Some(index) = focused {
                self.targets_scroll.scroll_to_item(index + 2);
            }
        }
        let ring = cx.theme().ring;
        let recording = self.recording();
        let mut surface = div()
            .id("jobs-surface")
            .role(Role::Region)
            .aria_label("Validation")
            .child(self.wheel_watch())
            .flex()
            .flex_col()
            .gap_3()
            .min_w_0()
            .child(said(
                "jobs-recording",
                recording.text.clone(),
                if recording.ready {
                    Role::Status
                } else {
                    Role::Alert
                },
            ))
            .test_support();
        if recording.retry {
            surface = surface.child(
                div().flex().flex_row().child(
                    self.seen(
                        RETRY,
                        Button::new("jobs-retry-records")
                            .track_focus(self.held(RETRY))
                            .label("Try again")
                            .small()
                            .on_click(cx.listener(|jobs, _, _, cx| jobs.retry_records(cx))),
                    ),
                ),
            );
        }
        if self.context.is_none() {
            // There is no run pane here: its focus is on the surface.
            return surface
                .track_focus(&self.pane_focus)
                .child(said(
                    "jobs-no-checkout",
                    "Load a checkout first. Its gates are listed here.",
                    Role::Label,
                ))
                .into_any_element();
        }
        if self.is_working() {
            surface = surface.child(said("jobs-working", "Working…", Role::Status));
        }
        // The gates beside the run, as the catalog puts its list beside the
        // details: a long list scrolls by itself and never pushes the next
        // action out of view. In a narrow window the run wraps below it.
        surface
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_start()
                    .gap_3()
                    .child(self.targets(cx))
                    .child(
                        div()
                            .id("jobs-run-pane")
                            .test_support()
                            .track_focus(&self.pane_focus)
                            .role(Role::Region)
                            .aria_label("The run and its next action")
                            .border_1()
                            .border_color(gpui_kit::transparent_black())
                            .focus(move |style| style.border_color(ring))
                            .flex_1()
                            .min_w(rems(RUN_MIN_WIDTH))
                            .flex()
                            .flex_col()
                            .gap_3()
                            .children(self.run_block(cx))
                            .children(self.action(cx))
                            .children(self.output(cx)),
                    ),
            )
            .into_any_element()
    }
}
