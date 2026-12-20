//! Native shell, checkout picker, bootstrap probe and report bridge; the full
//! application/runtime lifecycle follows later.

pub mod app;
pub mod assets;
pub mod catalog;
pub mod checkout_picker;
pub mod engine_bridge;

use gpui_kit::component::button::Button;
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _,
    QuitMode, Render, Styled as _, Window, WindowOptions, div,
};

/// A small observable control shared by real native and in-process bootstrap tests.
#[derive(Default)]
pub struct BootstrapView {
    pub activations: u32,
}

impl Render for BootstrapView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .p_4()
            .gap_4()
            .child("Vanguard Frontier Agentic — desktop bootstrap")
            .child(
                Button::new("bootstrap-probe")
                    .label("Verify desktop interaction")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.activations += 1;
                        cx.notify();
                    })),
            )
            .child(format!("Verified interactions: {}", self.activations))
    }
}

/// Kit mounts its Root around this content. Returning another Root would nest it.
pub fn open_bootstrap(
    cx: &mut App,
    options: WindowOptions,
) -> Result<(AnyWindowHandle, Entity<BootstrapView>), String> {
    gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| BootstrapView::default()))
        .map_err(|error| format!("Cannot open the native desktop window: {error:#}"))
}

pub fn run() -> Result<(), String> {
    use std::{cell::RefCell, rc::Rc};
    // GPUI starts headless, drawing nothing and never exiting, when neither variable names a
    // display server (its `select_backend` test): refuse that start with a diagnostic instead.
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    if !["WAYLAND_DISPLAY", "DISPLAY"]
        .into_iter()
        .any(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()))
    {
        return Err(
            "Cannot open the native desktop window: neither WAYLAND_DISPLAY nor \
                    DISPLAY names a display server. Start the Desktop in a Wayland or X11 session."
                .into(),
        );
    }
    let error = Rc::new(RefCell::new(None));
    let observed = error.clone();
    gpui_kit::application()
        .with_assets(assets::DesktopAssets)
        // GPUI's default is Explicit on macOS, where closing the window would leave the
        // process running with no window; every other platform already quits here.
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx| {
            gpui_kit::init(cx);
            // Kit's init forces Light; the default appearance follows the OS (design D4).
            gpui_kit::component::theme::Theme::sync_system_appearance(None, cx);
            // No saved-source store exists yet, so the picker opens unselected (R1.1).
            let options = WindowOptions {
                titlebar: Some(gpui_kit::TitlebarOptions {
                    title: Some("Vanguard Frontier Agentic".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };
            if let Err(failure) = app::open_desktop(cx, options, None) {
                // On macOS cx.quit() ends in -[NSApplication terminate:], which exits inside
                // the event loop, so run() never returns the error: report it here as main does.
                if cfg!(target_os = "macos") {
                    eprintln!("{failure}");
                    std::process::exit(1);
                }
                *observed.borrow_mut() = Some(failure);
                // Linux discards a quit issued before its event loop starts; quit from the loop.
                cx.spawn(async move |cx| cx.update(|cx| cx.quit())).detach();
            }
        });
    match error.take() {
        Some(failure) => Err(failure),
        None => Ok(()),
    }
}
