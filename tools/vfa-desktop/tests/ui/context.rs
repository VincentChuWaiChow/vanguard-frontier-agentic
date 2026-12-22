//! Task 6.1: the shell's checkout picker through Kit's in-process harness.
//! Real engine loading on real files; headless, not native rendering/AT evidence.

use std::path::{Path, PathBuf};

use gpui_kit::base::test_support::ElementSnapshot;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, Entity, TestAppContext, Window, WindowBounds,
    WindowOptions, px, size,
};
use vfa_desktop::app::{DesktopApp, open_desktop};
use vfa_desktop::checkout_picker::PickerState;
use vfa_engine::persistence::operations::OperationStatus;

fn copy_tree(source: &Path, target: &Path) {
    std::fs::create_dir_all(target).unwrap();
    for entry in std::fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let to = target.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &to);
        } else {
            std::fs::copy(entry.path(), to).unwrap();
        }
    }
}

/// A valid checkout under a path with spaces and non-ASCII text (R12.3).
pub(super) fn checkout(temp: &Path, name: &str) -> PathBuf {
    let root = temp.join(name);
    copy_tree(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../vfa-engine/tests/fixtures/compatibility/core/catalog"),
        &root.join("catalog"),
    );
    std::fs::write(
        root.join("package.json"),
        r#"{"name":"@raishin/vanguard-frontier-agentic"}"#,
    )
    .unwrap();
    root
}

pub(super) fn open(
    cx: &mut TestAppContext,
    saved: Option<PathBuf>,
) -> (AnyWindowHandle, Entity<DesktopApp>) {
    cx.update(gpui_kit::init);
    let opened = cx.update(|cx| {
        let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
        open_desktop(
            cx,
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            saved,
        )
        .expect("the shell opens on the test platform")
    });
    cx.run_until_parked();
    opened
}

pub(super) fn look<R>(
    cx: &mut TestAppContext,
    handle: AnyWindowHandle,
    f: impl FnOnce(&mut Window, &mut App) -> R,
) -> R {
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        f(window, cx)
    })
    .expect("test window remains live")
}

/// What AT reads as the element's name: its label, or for a static-text
/// (label role) node, its value.
pub(super) fn named(snapshot: &ElementSnapshot) -> String {
    snapshot
        .label()
        .or(snapshot.value())
        .expect("named element")
        .to_string()
}

pub(super) fn label(cx: &mut TestAppContext, handle: AnyWindowHandle, id: &'static str) -> String {
    look(cx, handle, |window, _| named(&window.find(id)))
}

pub(super) fn disabled(cx: &mut TestAppContext, handle: AnyWindowHandle, id: &'static str) -> bool {
    look(cx, handle, |window, _| {
        window.find(id).disabled() == Some(true)
    })
}

fn canonical(path: &Path) -> String {
    std::fs::canonicalize(path).unwrap().display().to_string()
}

pub(super) fn loaded_root(cx: &mut TestAppContext, view: &Entity<DesktopApp>) -> Option<PathBuf> {
    cx.read(|cx| {
        view.read(cx)
            .state()
            .loaded()
            .map(|s| s.context().source().root().to_path_buf())
    })
}

#[gpui_kit::test]
fn launch_without_a_saved_checkout_offers_selection_and_opens_nothing(cx: &mut TestAppContext) {
    let (handle, view) = open(cx, None);
    assert_eq!(
        label(cx, handle, "checkout-status"),
        "Status: NOT_CONFIGURED"
    );
    assert_eq!(
        label(cx, handle, "checkout-path"),
        "Checkout: none selected"
    );
    assert_eq!(
        label(cx, handle, "checkout-notice"),
        "No checkout selected. Choose a folder to load its catalog."
    );
    assert!(!disabled(cx, handle, "choose-checkout"));
    // No implicit dialog, source or trust: the launch folder is never loaded.
    assert!(!cx.did_prompt_for_paths());
    assert!(loaded_root(cx, &view).is_none());
}

#[gpui_kit::test]
fn keyboard_alone_types_a_path_and_loads_the_canonical_checkout(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "checkout Ω 東京 spaces");
    let (handle, view) = open(cx, None);
    look(cx, handle, |window, cx| {
        // The picker's path field holds focus at launch; nothing else is needed.
        assert_eq!(window.find("checkout-path-input").focused(), Some(true));
        window.input(&root.display().to_string(), cx);
        window.press("enter", cx);
    });
    cx.run_until_parked();
    assert_eq!(label(cx, handle, "checkout-status"), "Status: CURRENT");
    assert_eq!(
        label(cx, handle, "checkout-path"),
        format!("Checkout: {}", canonical(&root))
    );
    let counts = cx.read(|cx| {
        let state = view.read(cx).state().clone();
        let snapshot = state.loaded().expect("loaded").clone();
        snapshot
            .collection(vfa_engine::engine::snapshot::CollectionKind::Agents)
            .count
    });
    assert!(counts > 0, "the fixture has agents");
    assert_eq!(
        label(cx, handle, "collection-agents"),
        format!("Agents: {counts}, CURRENT")
    );
    // Tab order continues to the two picker actions.
    look(cx, handle, |window, cx| {
        window.press("tab", cx);
        assert_eq!(window.find("load-checkout").focused(), Some(true));
        window.press("tab", cx);
        assert_eq!(window.find("choose-checkout").focused(), Some(true));
        window.press("shift-tab", cx);
        assert_eq!(window.find("load-checkout").focused(), Some(true));
    });
}

#[gpui_kit::test]
fn pointer_alone_chooses_a_folder_through_the_native_dialog(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "picked checkout");
    let (handle, view) = open(cx, None);
    look(cx, handle, |window, cx| window.click("choose-checkout", cx));
    assert!(
        cx.did_prompt_for_paths(),
        "the explicit action opens the dialog"
    );
    let answer = root.clone();
    cx.simulate_path_prompt_response(move |options| {
        assert!(options.directories && !options.files && !options.multiple);
        Some(vec![answer])
    });
    cx.run_until_parked();
    assert_eq!(label(cx, handle, "checkout-status"), "Status: CURRENT");
    assert_eq!(
        loaded_root(cx, &view),
        Some(std::fs::canonicalize(&root).unwrap())
    );
}

#[gpui_kit::test]
fn a_saved_checkout_is_validated_and_a_missing_one_is_unavailable(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "saved");
    let (handle, _) = open(cx, Some(root.clone()));
    assert_eq!(label(cx, handle, "checkout-status"), "Status: CURRENT");

    let missing = temp.path().join("gone");
    let (handle, view) = open(cx, Some(missing));
    assert_eq!(label(cx, handle, "checkout-status"), "Status: UNAVAILABLE");
    let notice = label(cx, handle, "checkout-notice");
    assert!(notice.starts_with("UNAVAILABLE: "), "{notice}");
    assert!(notice.ends_with("Choose another folder or correct the path."));
    assert!(
        !disabled(cx, handle, "choose-checkout"),
        "corrective action"
    );
    assert!(loaded_root(cx, &view).is_none());
}

#[gpui_kit::test]
fn relative_paths_and_folders_without_markers_are_unavailable(cx: &mut TestAppContext) {
    let (handle, view) = open(cx, Some(PathBuf::from("catalog")));
    let notice = label(cx, handle, "checkout-notice");
    assert!(
        notice.contains("is not an absolute path")
            && notice.contains("launch folder is never used"),
        "{notice}"
    );
    assert!(loaded_root(cx, &view).is_none());

    let temp = tempfile::tempdir().unwrap();
    let (handle, view) = open(cx, Some(temp.path().to_path_buf()));
    assert_eq!(label(cx, handle, "checkout-status"), "Status: UNAVAILABLE");
    assert!(label(cx, handle, "checkout-notice").contains("package"));
    assert!(loaded_root(cx, &view).is_none());
}

#[gpui_kit::test]
fn switching_replaces_the_context_and_a_failed_switch_keeps_it(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let first = checkout(temp.path(), "first");
    let second = checkout(temp.path(), "second");
    let (handle, view) = open(cx, Some(first.clone()));
    let first_epoch = cx.read(|cx| view.read(cx).state().loaded().unwrap().context().epoch());
    view.update(cx, |app, cx| app.load(second.clone(), cx));
    cx.run_until_parked();
    let state = cx.read(|cx| view.read(cx).state().clone());
    let snapshot = state.loaded().unwrap();
    assert_eq!(
        snapshot.context().source().root(),
        std::fs::canonicalize(&second).unwrap()
    );
    assert!(
        snapshot.context().epoch() > first_epoch,
        "a new context epoch"
    );

    view.update(cx, |app, cx| app.load(temp.path().join("missing"), cx));
    cx.run_until_parked();
    assert_eq!(label(cx, handle, "checkout-status"), "Status: UNAVAILABLE");
    assert!(label(cx, handle, "checkout-notice").ends_with("stays loaded."));
    assert_eq!(
        loaded_root(cx, &view),
        Some(std::fs::canonicalize(&second).unwrap())
    );
}

#[gpui_kit::test]
fn one_load_at_a_time_so_a_late_choice_cannot_replace_the_context(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let first = checkout(temp.path(), "first");
    let late = checkout(temp.path(), "late");
    let (handle, view) = open(cx, None);
    // A dialog opened before a typed load must not land on top of it.
    look(cx, handle, |window, cx| window.click("choose-checkout", cx));
    view.update(cx, |app, cx| app.load(first.clone(), cx));
    assert!(
        disabled(cx, handle, "choose-checkout"),
        "locked while loading"
    );
    assert!(disabled(cx, handle, "load-checkout"));
    let answer = late.clone();
    cx.simulate_path_prompt_response(move |_| Some(vec![answer]));
    cx.run_until_parked();
    assert_eq!(
        loaded_root(cx, &view),
        Some(std::fs::canonicalize(&first).unwrap())
    );
    assert_eq!(
        label(cx, handle, "checkout-notice"),
        "A checkout is still loading. Wait for it to finish, then choose again."
    );
}

#[gpui_kit::test]
fn a_nonterminal_operation_locks_source_replacement(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let first = checkout(temp.path(), "first");
    let other = checkout(temp.path(), "other");
    let (handle, view) = open(cx, Some(first.clone()));
    let id = view.update(cx, |app, cx| app.register_operation(cx).unwrap());
    for control in ["choose-checkout", "load-checkout"] {
        assert!(disabled(cx, handle, control), "{control} is locked");
    }
    // Kit 0.9.1 does not expose a disabled flag on an Input's snapshot, so
    // prove the lock by effect: typed text does not reach the field.
    look(cx, handle, |window, cx| {
        window.click("checkout-path-input", cx);
        window.input("typed while locked", cx);
        assert_ne!(
            window.find("checkout-path-input").value(),
            Some("typed while locked")
        );
    });
    assert_eq!(
        label(cx, handle, "checkout-notice"),
        "Source changes are locked until every running operation finishes."
    );
    view.update(cx, |app, cx| app.load(other.clone(), cx));
    cx.run_until_parked();
    let held = Some(std::fs::canonicalize(&first).unwrap());
    assert_eq!(loaded_root(cx, &view), held);

    for status in [OperationStatus::Running, OperationStatus::Cancelling] {
        view.update(cx, |app, cx| {
            app.transition_operation(id, status, cx).unwrap()
        });
        assert!(
            disabled(cx, handle, "choose-checkout"),
            "{status:?} stays locked"
        );
    }
    view.update(cx, |app, cx| {
        app.transition_operation(id, OperationStatus::Cancelled, cx)
            .unwrap()
    });
    assert!(!disabled(cx, handle, "choose-checkout"));
    view.update(cx, |app, cx| app.load(other.clone(), cx));
    cx.run_until_parked();
    assert_eq!(
        loaded_root(cx, &view),
        Some(std::fs::canonicalize(&other).unwrap())
    );
    assert!(matches!(
        cx.read(|cx| view.read(cx).state().clone()),
        PickerState::Loaded(_)
    ));
}
