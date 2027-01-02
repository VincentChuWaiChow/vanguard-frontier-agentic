//! Native shell, checkout picker, bootstrap probe and report bridge; the full
//! application/runtime lifecycle follows later. The engine host that drives
//! automatic refresh is owned by its own OS thread from before the event loop
//! until after it returns, never by a GPUI callback.

pub mod app;
pub mod assets;
pub mod catalog;
pub mod checkout_picker;
pub mod engine_bridge;
pub mod engine_start;
mod in_view;
pub mod jobs;

use std::ffi::OsString;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc;
use std::thread::{self, JoinHandle};

use gpui_kit::base::Root;
use gpui_kit::component::button::Button;
use gpui_kit::component::theme::Theme;
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _,
    QuitMode, Render, Styled as _, Window, WindowOptions, div,
};
use vfa_engine::engine::contracts::ShutdownChoice;
use vfa_engine::engine::runtime::EngineClient;

use crate::engine_start::{EngineStart, profile_from_arguments, start_engine};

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

/// Darkens two colors of Kit's Light theme that miss their WCAG 2.x contrast
/// bound where the shell paints them (owner decision, 2026-12-22): the focus
/// ring (1.70:1 on a selected tab, 3:1 needed) and muted text (3.76:1 in the
/// context bar, 4.5:1 needed). `tests/ui/theme.rs` measures the result. Dark is
/// Kit's own.
///
/// Call it after `gpui_kit::init`; [`init`] does. It edits the Light theme Kit
/// loads on every change of mode, not the live colors, which that load
/// replaces.
pub fn apply_light_contrast(cx: &mut App) {
    Theme::update(cx, |theme| {
        // Kit's registry holds the same theme: `make_mut` copies it first.
        let light = Rc::make_mut(&mut theme.light_theme);
        // The registry puts a theme it knows by name back when it reloads.
        light.name = "Vanguard Light".into();
        // Hex, not Kit's color names: a name is read from a rounded lightness.
        light.colors.ring = Some("#737373".into());
        light.colors.muted_foreground = Some("#656565".into());
    });
    // `update` does not load the theme of an unchanged mode; `change` does.
    let mode = Theme::global(cx).mode;
    Theme::change(mode, None, cx);
}

/// The application-wide initialisation [`run`] performs before it opens its
/// window. Call it once, in place of `gpui_kit::init`.
///
/// Kit's own init forces Light. The default appearance follows the OS (design
/// D4), so this takes the mode from the OS now, and again whenever GPUI reports
/// a window's appearance: once just after a window opens, then on each live OS
/// change. Any mode chosen otherwise is replaced at that point; an operator
/// override does not exist yet and will have to be honoured here.
pub fn init(cx: &mut App) {
    gpui_kit::init(cx);
    apply_light_contrast(cx);
    Theme::sync_system_appearance(None, cx);
    // Neither Kit nor its Root observes the appearance, and the sync above is
    // one-shot. Kit mounts a Root in every window it opens.
    cx.observe_new::<Root>(|_, window, _| {
        if let Some(window) = window {
            window
                .observe_window_appearance(|window, cx| {
                    Theme::sync_system_appearance(Some(window), cx);
                })
                .detach();
        }
    })
    .detach();
}

/// Kit mounts its Root around this content. Returning another Root would nest it.
pub fn open_bootstrap(
    cx: &mut App,
    options: WindowOptions,
) -> Result<(AnyWindowHandle, Entity<BootstrapView>), String> {
    gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| BootstrapView::default()))
        .map_err(|error| format!("Cannot open the native desktop window: {error:#}"))
}

/// The engine host, started and joined on its own OS thread: `EngineHost`
/// starts outside every GPUI callback and its blocking join never runs on
/// the UI thread. That thread also opens the private profile and its journal
/// (design D8), so the window opens after the owner lock is decided.
struct OwnedHost {
    finish: mpsc::Sender<()>,
    owner: JoinHandle<Result<(), String>>,
}

impl OwnedHost {
    /// The client, and why the host records nothing, if it does not.
    /// `profile` names the profile directory; `None` is the per-user one.
    fn start(profile: Option<PathBuf>) -> Result<(Self, EngineClient, Option<String>), String> {
        let (ready, started) = mpsc::sync_channel(1);
        let (finish, finished) = mpsc::channel::<()>();
        let owner = thread::Builder::new()
            .name("vfa-engine-host".into())
            .spawn(move || {
                let EngineStart {
                    host,
                    client,
                    unrecorded,
                } = match start_engine(profile.as_deref()) {
                    Ok(started) => started,
                    Err(error) => {
                        let _ = ready.send(Err(error));
                        return Ok(());
                    }
                };
                // A lost foreground (no client taken, or no finish signal)
                // cancels; the normal path waits, as the quit hook asked.
                if ready.send(Ok((client, unrecorded))).is_err() || finished.recv().is_err() {
                    host.request_shutdown(ShutdownChoice::Cancel);
                }
                host.join().map_err(|error| error.to_string())
            })
            .map_err(|error| format!("cannot start the engine host thread: {error}"))?;
        match started.recv() {
            Ok(Ok((client, unrecorded))) => Ok((Self { finish, owner }, client, unrecorded)),
            Ok(Err(error)) => {
                let _ = owner.join();
                Err(error)
            }
            Err(_) => Err(match owner.join() {
                Ok(Err(error)) => error,
                _ => "the engine host thread stopped during startup".to_string(),
            }),
        }
    }

    /// After the event loop returned: the host stops (Wait) and its thread
    /// is joined here, off every GPUI callback. A host that did not stop
    /// cleanly (a source-watch or evidence cleanup failure) is an error.
    fn finish(self) -> Result<(), String> {
        let _ = self.finish.send(());
        self.owner
            .join()
            .map_err(|_| "the engine host thread panicked".to_string())?
            .map_err(|error| format!("The engine did not stop cleanly: {error}"))
    }
}

/// Run the Desktop. `arguments` are the command line after the program's name.
pub fn run(arguments: impl IntoIterator<Item = OsString>) -> Result<(), String> {
    use std::cell::RefCell;
    // First: a command line that is not understood starts nothing and opens
    // no profile.
    let profile = profile_from_arguments(arguments)?;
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
    // Before the event loop, outside every callback. A failed start leaves
    // the Desktop usable with Refresh only, and says why.
    let (host, engine) = match OwnedHost::start(profile) {
        Ok((host, client, unrecorded)) => (Some(host), Ok((client, unrecorded))),
        Err(error) => (None, Err(error)),
    };
    let error = Rc::new(RefCell::new(None));
    let observed = error.clone();
    gpui_kit::application()
        .with_assets(assets::DesktopAssets)
        // GPUI's default is Explicit on macOS, where closing the window would leave the
        // process running with no window; every other platform already quits here.
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx| {
            init(cx);
            // No saved-source store exists yet, so the picker opens unselected (R1.1).
            let options = WindowOptions {
                titlebar: Some(gpui_kit::TitlebarOptions {
                    title: Some("Vanguard Frontier Agentic".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };
            // The host's owner asks it to stop (Wait) when the application
            // quits. Under LastWindowClosed the view is released before the
            // quit observers run, so the view's own quit hook does not fire.
            // GPUI polls this for at most 200 ms; on Windows and Linux the
            // owner's join after run() returns is what proves the stop.
            if let Ok((client, _)) = &engine {
                let client = client.clone();
                cx.on_app_quit(move |_| {
                    let ticket = client.request_shutdown(ShutdownChoice::Wait);
                    async move {
                        let _ = ticket.wait().await;
                    }
                })
                .detach();
            }
            if let Err(failure) = app::open_desktop_recording(cx, options, None, engine) {
                // GPUI's reason ("cannot open windows while headless") does not say what to do.
                // Added to every failure on this path; tested for the headless one only.
                #[cfg(windows)]
                let failure = format!(
                    "{failure}. The Desktop needs an interactive Windows desktop session with a \
                     working display."
                );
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
    // macOS never gets here (run() does not return after quit): there only
    // the quit hook's bounded wait observes the host's shutdown.
    let stopped = host.map_or(Ok(()), OwnedHost::finish);
    match error.take() {
        Some(failure) => Err(failure),
        None => stopped,
    }
}
