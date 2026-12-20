//! Owner accessibility remediation on task 6.3: what assistive technology
//! can reach, through Kit's in-process harness. GPUI builds a native
//! AccessKit node only for an element with an id AND a role, while Kit's
//! headless snapshot reads a label either way, so a label alone proves
//! nothing native. These tests assert the roles, states and focus that
//! produce native nodes; they are not native AT or keyboard evidence (R13.7).

use gpui_kit::base::test_support::snapshots;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{AnyWindowHandle, Role, SharedString, TestAppContext};
use vfa_desktop::catalog::Collection;

use super::catalog::{click, loaded, show, text_of};
use super::context::{checkout, look, open};

/// Every painted element that names itself to AT but has no role, so GPUI
/// would leave it out of the native tree.
fn unexposed(cx: &mut TestAppContext, handle: AnyWindowHandle) -> Vec<String> {
    look(cx, handle, |window, _| {
        snapshots(window)
            .into_iter()
            .filter(|snapshot| snapshot.visible())
            .filter(|snapshot| snapshot.label().is_some() || snapshot.value().is_some())
            .filter(|snapshot| {
                matches!(
                    snapshot.role(),
                    None | Some(Role::Unknown | Role::GenericContainer)
                )
            })
            .map(|snapshot| format!("{:?}", snapshot.path().last()))
            .collect()
    })
}

fn role(cx: &mut TestAppContext, handle: AnyWindowHandle, id: &'static str) -> Option<Role> {
    look(cx, handle, |window, _| window.find(id).role())
}

#[gpui_kit::test]
fn every_named_element_has_a_native_role_in_each_state(cx: &mut TestAppContext) {
    // No checkout: the notice, the path and the status.
    let (handle, _) = open(cx, None);
    assert_eq!(unexposed(cx, handle), Vec::<String>::new(), "launch");
    assert_eq!(role(cx, handle, "checkout-status"), Some(Role::Status));
    assert_eq!(role(cx, handle, "checkout-notice"), Some(Role::Status));
    assert_eq!(role(cx, handle, "checkout-path"), Some(Role::Label));

    // Loaded, with a selection: freshness, tabs, list and details.
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "a11y");
    let (handle, view) = loaded(cx, root.clone());
    click(cx, handle, "row-agents-alpha-agent");
    assert_eq!(unexposed(cx, handle), Vec::<String>::new(), "loaded");
    assert_eq!(role(cx, handle, "catalog-freshness"), Some(Role::Status));
    assert_eq!(role(cx, handle, "context-identity"), Some(Role::Label));
    assert_eq!(role(cx, handle, "entity-details"), Some(Role::Region));
    assert_eq!(role(cx, handle, "entity-title"), Some(Role::Heading));
    assert_eq!(role(cx, handle, "detail-id"), Some(Role::Label));
    assert_eq!(text_of(cx, handle, "detail-id"), "ID: alpha-agent");
    assert_eq!(role(cx, handle, "surface-nav"), Some(Role::Navigation));

    // Providers: the note on why search and filters do not apply.
    show(cx, &view, Collection::Providers);
    assert_eq!(unexposed(cx, handle), Vec::<String>::new(), "providers");
    assert_eq!(role(cx, handle, "filter-note"), Some(Role::Label));

    // An empty state, a failed file and the refresh outcome.
    show(cx, &view, Collection::Agents);
    std::fs::write(root.join("catalog/skills.json"), b"not json").unwrap();
    click(cx, handle, "refresh-catalog");
    cx.run_until_parked();
    look(cx, handle, |window, cx| {
        window.click("catalog-search", cx);
        window.input("東京", cx);
    });
    cx.run_until_parked();
    assert!(cx.read(|cx| view.read(cx).browser().rows().is_empty()));
    assert_eq!(unexposed(cx, handle), Vec::<String>::new(), "problems");
    assert_eq!(role(cx, handle, "catalog-problems"), Some(Role::Alert));
    assert_eq!(role(cx, handle, "refresh-note"), Some(Role::Status));
    assert_eq!(role(cx, handle, "collection-state"), Some(Role::Status));
    assert_eq!(role(cx, handle, "entity-placeholder"), Some(Role::Label));
}

#[gpui_kit::test]
fn an_unavailable_checkout_is_an_alert(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (handle, _) = open(cx, Some(temp.path().join("missing")));
    assert!(text_of(cx, handle, "checkout-notice").starts_with("UNAVAILABLE: "));
    assert_eq!(role(cx, handle, "checkout-notice"), Some(Role::Alert));
    assert_eq!(unexposed(cx, handle), Vec::<String>::new());
}

#[gpui_kit::test]
fn collection_tabs_are_tabs_with_one_selected(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (handle, view) = loaded(cx, checkout(temp.path(), "tabs"));
    assert_eq!(role(cx, handle, "collection-tabs"), Some(Role::TabList));
    assert_eq!(text_of(cx, handle, "collection-tabs"), "Collections");
    let states = |cx: &mut TestAppContext| {
        look(cx, handle, |window, _| {
            Collection::ALL.map(|collection| {
                let tab = window.find(SharedString::from(format!(
                    "collection-{}",
                    collection.key()
                )));
                assert_eq!(tab.role(), Some(Role::Tab), "{}", collection.key());
                tab.selected()
            })
        })
    };
    assert_eq!(
        states(cx),
        [
            Some(true),
            Some(false),
            Some(false),
            Some(false),
            Some(false),
            Some(false)
        ]
    );
    // The keyboard reaches a tab and activates it; the selected state and
    // the shown collection move together.
    look(cx, handle, |window, cx| {
        window.click("collection-agents", cx);
        assert_eq!(window.find("collection-agents").focused(), Some(true));
        window.press("tab", cx);
        assert_eq!(window.find("collection-skills").focused(), Some(true));
        window.press("enter", cx);
    });
    cx.run_until_parked();
    assert_eq!(
        cx.read(|cx| view.read(cx).browser().collection()),
        Collection::Skills
    );
    assert_eq!(
        states(cx),
        [
            Some(false),
            Some(true),
            Some(false),
            Some(false),
            Some(false),
            Some(false)
        ]
    );
}

#[gpui_kit::test]
fn focus_stays_on_the_path_field_through_a_keyboard_load(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "focus");
    let (handle, view) = open(cx, None);
    look(cx, handle, |window, cx| {
        assert_eq!(window.find("checkout-path-input").focused(), Some(true));
        window.input(&root.display().to_string(), cx);
        window.press("enter", cx);
    });
    // Loading disables the field; it keeps the focus it had.
    look(cx, handle, |window, cx| {
        assert!(view.read(cx).state().is_loading());
        assert_eq!(window.find("checkout-path-input").focused(), Some(true));
    });
    cx.run_until_parked();
    assert!(cx.read(|cx| view.read(cx).state().loaded().is_some()));
    look(cx, handle, |window, _| {
        assert_eq!(window.find("checkout-path-input").focused(), Some(true));
    });

    // A failed load also leaves focus where the user typed.
    look(cx, handle, |window, cx| {
        for _ in 0..root.display().to_string().chars().count() {
            window.press("backspace", cx);
        }
        window.input(&temp.path().join("missing").display().to_string(), cx);
        window.press("enter", cx);
    });
    cx.run_until_parked();
    assert!(text_of(cx, handle, "checkout-notice").starts_with("UNAVAILABLE: "));
    look(cx, handle, |window, _| {
        assert_eq!(window.find("checkout-path-input").focused(), Some(true));
    });
}

#[gpui_kit::test]
fn focus_stays_on_load_path_through_a_pointer_load(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "button");
    let (handle, view) = open(cx, None);
    look(cx, handle, |window, cx| {
        window.input(&root.display().to_string(), cx);
        window.press("tab", cx);
        assert_eq!(window.find("load-checkout").focused(), Some(true));
        window.press("enter", cx);
    });
    cx.run_until_parked();
    assert!(cx.read(|cx| view.read(cx).state().loaded().is_some()));
    look(cx, handle, |window, cx| {
        assert_eq!(window.find("load-checkout").focused(), Some(true));
        // Tab order continues from where the user was.
        window.press("tab", cx);
        assert_eq!(window.find("choose-checkout").focused(), Some(true));
    });
}

#[gpui_kit::test]
fn the_sidebar_shows_the_project_mark(cx: &mut TestAppContext) {
    let (handle, _) = open(cx, None);
    look(cx, handle, |window, _| {
        let brand = window.find("brand");
        assert!(brand.visible());
        // Decorative: the window title names the application to AT.
        assert_eq!(brand.role(), None);
        assert!(
            window
                .find("surface-nav")
                .bounds()
                .contains(&brand.bounds().origin)
        );
    });
}
