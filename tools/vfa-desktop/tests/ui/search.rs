//! Task 6.3: query, filters, stable selection and freshness through Kit's
//! in-process harness, over real engine loads and refreshes of temporary
//! copies of the engine's compatibility fixture. Headless, not native
//! rendering/AT evidence.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use gpui_kit::test::{TestAppContextExt as _, TestWindowExt};
use gpui_kit::{AnyWindowHandle, Entity, SharedString, TestAppContext};
use vfa_desktop::app::DesktopApp;
use vfa_desktop::catalog::search::{self, Engine, Outcome};
use vfa_desktop::catalog::{CatalogBrowser, Collection, freshness};
use vfa_engine::engine::catalog::{CatalogController, EntityId, SearchQuery};
use vfa_engine::engine::session::SourceSession;
use vfa_engine::engine::snapshot::CollectionKind;

use super::catalog::{click, edit_json, loaded, show, text_of};
use super::context::{checkout, disabled, look};

fn shown_ids(cx: &mut TestAppContext, view: &Entity<DesktopApp>) -> Vec<String> {
    cx.read(|cx| {
        view.read(cx)
            .browser()
            .rows()
            .iter()
            .map(|row| row.id.clone())
            .collect()
    })
}

fn selected(cx: &mut TestAppContext, view: &Entity<DesktopApp>) -> Option<String> {
    cx.read(|cx| view.read(cx).browser().selected().map(|s| s.id.clone()))
}

/// Type into the actual search field, one character at a time, then let
/// every search settle.
fn type_query(cx: &mut TestAppContext, handle: AnyWindowHandle, text: &str) {
    look(cx, handle, |window, cx| {
        window.click("catalog-search", cx);
        window.input(text, cx);
    });
    cx.run_until_parked();
}

/// What the engine itself returns for this checkout and query, from an
/// independent session: the oracle for R3.1, R3.2 and R3.5.
fn engine_ids(root: &Path, query: SearchQuery) -> Vec<String> {
    let mut session = SourceSession::new();
    session
        .select(&std::fs::canonicalize(root).unwrap())
        .expect("fixture loads");
    let mut controller = CatalogController::new();
    let request = controller.request(&session, query).unwrap();
    let response = request.execute();
    assert!(controller.accept(&session, response));
    controller
        .visible(&session)
        .unwrap()
        .entities()
        .iter()
        .map(|e| e.id.clone())
        .collect()
}

fn query(collection: CollectionKind, text: &str, provider: Option<&str>) -> SearchQuery {
    SearchQuery {
        collection,
        text: text.to_string(),
        provider: provider.map(str::to_string),
        harness: None,
    }
}

/// Choose the `steps`-th choice of a filter select with the keyboard.
async fn choose(
    cx: &mut TestAppContext,
    handle: AnyWindowHandle,
    select: &'static str,
    steps: usize,
) {
    look(cx, handle, |window, cx| {
        window.within(select).click("input", cx);
        for _ in 0..steps {
            window.press("down", cx);
        }
        window.press("enter", cx);
    });
    // Select commits through defer_in after the dispatch callback returns.
    cx.wait_for(handle, Duration::from_millis(200), |window, _| {
        window.find(select).expanded() == Some(false)
    })
    .await;
    cx.run_until_parked();
}

/// A fixture copy with a second aws agent on another harness, so provider and
/// harness filters intersect non-trivially.
fn rich_checkout(temp: &Path) -> PathBuf {
    let root = checkout(temp, "rich");
    edit_json(&root, "agents.json", |agents| {
        let mut extra = agents[1].clone();
        extra["id"] = "gamma-agent".into();
        extra["name"] = "Gamma Identity".into();
        extra["summary"] = "東京 storage review".into();
        extra["harnesses"] = serde_json::json!(["codex", "cursor"]);
        agents.as_array_mut().unwrap().push(extra);
    });
    root
}

#[gpui_kit::test]
fn typing_uses_the_engines_matching_and_ranking(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = rich_checkout(temp.path());
    let (handle, view) = loaded(cx, root.clone());
    // An empty query shows every agent, in the engine's order (R3.3).
    assert_eq!(
        shown_ids(cx, &view),
        engine_ids(&root, query(CollectionKind::Agents, "", None))
    );
    // These queries rank a later ID first, so ID order would fail them.
    let by_id = |mut ids: Vec<String>| {
        ids.sort_by_key(|id| id.to_lowercase());
        ids
    };
    for text in ["ga", "re"] {
        let ranked = engine_ids(&root, query(CollectionKind::Agents, text, None));
        assert_ne!(
            ranked,
            by_id(ranked.clone()),
            "{text} is ranked, not sorted"
        );
    }
    for text in ["identity", "storage", "a", "ga", "re"] {
        click(cx, handle, "clear-filters");
        cx.run_until_parked();
        type_query(cx, handle, text);
        let expected = engine_ids(&root, query(CollectionKind::Agents, text, None));
        assert!(!expected.is_empty(), "{text} matches in the fixture");
        assert_eq!(shown_ids(cx, &view), expected, "query {text}");
        assert_eq!(cx.read(|cx| view.read(cx).filters().text.clone()), text);
    }
}

#[gpui_kit::test]
async fn provider_and_harness_controls_intersect_with_the_query(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = rich_checkout(temp.path());
    let (handle, view) = loaded(cx, root.clone());
    // Choices come from the active data (R2.6).
    let options = cx.read(|cx| view.read(cx).filter_options().clone());
    assert_eq!(options.providers, ["aws", "azure"]);
    assert_eq!(options.harnesses, ["codex", "cursor"]);

    choose(cx, handle, "filter-provider", 1).await;
    let filters = cx.read(|cx| view.read(cx).filters().clone());
    assert_eq!(filters.provider.as_deref(), Some("aws"));
    let aws = engine_ids(&root, query(CollectionKind::Agents, "", Some("aws")));
    assert_eq!(shown_ids(cx, &view), aws);
    assert!(!aws.contains(&"zeta-agent".to_string()));

    choose(cx, handle, "filter-harness", 2).await;
    let filters = cx.read(|cx| view.read(cx).filters().clone());
    assert_eq!(filters.harness.as_deref(), Some("cursor"));
    let mut both = query(CollectionKind::Agents, "", Some("aws"));
    both.harness = Some("cursor".into());
    assert_eq!(shown_ids(cx, &view), engine_ids(&root, both.clone()));
    assert_eq!(shown_ids(cx, &view), ["Beta-agent", "gamma-agent"]);

    // Query, provider and harness together: the intersection (R3.2).
    type_query(cx, handle, "gamma");
    both.text = "gamma".into();
    assert_eq!(shown_ids(cx, &view), engine_ids(&root, both));
    assert_eq!(shown_ids(cx, &view), ["gamma-agent"]);

    // Clearing restores every agent.
    click(cx, handle, "clear-filters");
    cx.run_until_parked();
    assert!(cx.read(|cx| view.read(cx).filters().is_empty()));
    assert_eq!(shown_ids(cx, &view).len(), 4);
}

#[gpui_kit::test]
fn no_match_keeps_the_query_editable_and_unicode_intact(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = rich_checkout(temp.path());
    let (handle, view) = loaded(cx, root);
    type_query(cx, handle, "café");
    assert_eq!(shown_ids(cx, &view), ["alpha-agent"]);
    assert_eq!(cx.read(|cx| view.read(cx).filters().text.clone()), "café");
    click(cx, handle, "clear-filters");
    cx.run_until_parked();
    type_query(cx, handle, "東京");
    assert_eq!(shown_ids(cx, &view), ["gamma-agent"]);
    type_query(cx, handle, "zzz");
    assert!(shown_ids(cx, &view).is_empty());
    assert_eq!(
        text_of(cx, handle, "collection-state"),
        "NO MATCH: no agents match \"東京zzz\". Change the search or clear the filters."
    );
    // Still editable: the field keeps focus and accepts more text (R3.4).
    look(cx, handle, |window, cx| {
        assert_eq!(window.find("catalog-search").focused(), Some(true));
        for _ in 0..3 {
            window.press("backspace", cx);
        }
    });
    cx.run_until_parked();
    assert_eq!(shown_ids(cx, &view), ["gamma-agent"]);
    assert_eq!(cx.read(|cx| view.read(cx).filters().text.clone()), "東京");
}

#[gpui_kit::test]
async fn other_collections_match_id_name_and_summary_in_id_order(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "others");
    edit_json(&root, "rules.json", |rules| {
        let mut extra = rules[0].clone();
        extra["id"] = "Alpha-rule".into();
        extra["name"] = "First".into();
        extra["summary"] = "Codex guidance".into();
        rules.as_array_mut().unwrap().push(extra);
    });
    let (handle, view) = loaded(cx, root.clone());
    show(cx, &view, Collection::Rules);
    type_query(cx, handle, "codex");
    let expected = engine_ids(&root, query(CollectionKind::Rules, "codex", None));
    assert_eq!(expected, ["Alpha-rule", "codex-rule"]);
    assert_eq!(shown_ids(cx, &view), expected);
    // A name-only match, and the MCP references and roles collections.
    click(cx, handle, "clear-filters");
    cx.run_until_parked();
    type_query(cx, handle, "first");
    assert_eq!(shown_ids(cx, &view), ["Alpha-rule"]);
    for (collection, kind, text, ids) in [
        (
            Collection::McpReferences,
            CollectionKind::McpReferences,
            "identity",
            &["identity-mcp"][..],
        ),
        (
            Collection::Roles,
            CollectionKind::Roles,
            "review",
            &["reviewer"][..],
        ),
    ] {
        click(cx, handle, "clear-filters");
        cx.run_until_parked();
        show(cx, &view, collection);
        type_query(cx, handle, text);
        assert_eq!(engine_ids(&root, query(kind, text, None)), ids);
        assert_eq!(shown_ids(cx, &view), ids, "{text}");
    }

    // Roles carry no provider or harness: a provider filter excludes them,
    // and the list says why instead of a bare no-match (D2).
    click(cx, handle, "clear-filters");
    cx.run_until_parked();
    show(cx, &view, Collection::Roles);
    assert_eq!(shown_ids(cx, &view), ["reviewer"]);
    choose(cx, handle, "filter-provider", 1).await;
    assert!(shown_ids(cx, &view).is_empty());
    assert!(text_of(cx, handle, "collection-state").contains("have no provider or harness"));

    // Providers are not searched; the controls say so and are disabled.
    show(cx, &view, Collection::Providers);
    assert_eq!(shown_ids(cx, &view), ["aws", "azure"]);
    assert!(text_of(cx, handle, "filter-note").starts_with("Providers are derived from agents"));
    assert!(disabled(cx, handle, "filter-provider"));
    assert!(disabled(cx, handle, "filter-harness"));
    assert!(disabled(cx, handle, "clear-filters"));
    let before = cx.read(|cx| view.read(cx).filters().clone());
    type_query(cx, handle, "zzz");
    assert_eq!(cx.read(|cx| view.read(cx).filters().clone()), before);
    assert_eq!(shown_ids(cx, &view), ["aws", "azure"]);
}

#[gpui_kit::test]
fn a_filter_that_removes_the_selection_clears_it(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = rich_checkout(temp.path());
    let (handle, view) = loaded(cx, root);
    click(cx, handle, "row-agents-Beta-agent");
    assert_eq!(selected(cx, &view).as_deref(), Some("Beta-agent"));
    // A query that keeps it keeps it.
    type_query(cx, handle, "beta");
    assert_eq!(selected(cx, &view).as_deref(), Some("Beta-agent"));
    // A query that removes it clears it; no other row takes its place (R3.6).
    type_query(cx, handle, "zzz");
    assert_eq!(selected(cx, &view), None);
    look(cx, handle, |window, cx| {
        for _ in 0..3 {
            window.press("backspace", cx);
        }
    });
    cx.run_until_parked();
    assert_eq!(selected(cx, &view), None);
    assert!(text_of(cx, handle, "entity-placeholder").starts_with("Select an entry"));

    // A filter that keeps other rows but drops the selection clears it too;
    // no row at the same index is substituted (R3.6).
    click(cx, handle, "clear-filters");
    cx.run_until_parked();
    click(cx, handle, "row-agents-Beta-agent");
    assert_eq!(selected(cx, &view).as_deref(), Some("Beta-agent"));
    type_query(cx, handle, "identity");
    assert_eq!(shown_ids(cx, &view), ["alpha-agent", "gamma-agent"]);
    assert_eq!(selected(cx, &view), None);
    assert!(text_of(cx, handle, "entity-placeholder").starts_with("Select an entry"));
}

#[gpui_kit::test]
fn keystrokes_publish_only_the_newest_query(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = rich_checkout(temp.path());
    let (handle, view) = loaded(cx, root.clone());
    // Every keystroke starts a search; none settles until all are typed.
    look(cx, handle, |window, cx| {
        window.click("catalog-search", cx);
        window.input("gamma", cx);
    });
    cx.run_until_parked();
    let expected = engine_ids(&root, query(CollectionKind::Agents, "gamma", None));
    // The shorter prefixes match more agents; only the full query's result shows.
    assert_ne!(
        expected,
        engine_ids(&root, query(CollectionKind::Agents, "g", None))
    );
    assert_eq!(shown_ids(cx, &view), expected);
    assert_eq!(cx.read(|cx| view.read(cx).filters().text.clone()), "gamma");
}

#[test]
fn an_older_result_is_rejected_and_never_shown() {
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "order");
    let engine = Mutex::new(Engine::default());
    let snapshot = {
        let mut guard = search::lock(&engine).unwrap();
        guard
            .session
            .select(&std::fs::canonicalize(&root).unwrap())
            .unwrap()
    };
    let older = search::request(
        &mut search::lock(&engine).unwrap(),
        query(CollectionKind::Agents, "zeta", None),
    )
    .unwrap();
    let newer = search::request(
        &mut search::lock(&engine).unwrap(),
        query(CollectionKind::Agents, "alpha", None),
    )
    .unwrap();
    // The newer result arrives first and is shown.
    let mut browser = CatalogBrowser::default();
    browser.sync(&snapshot);
    let Outcome::Published {
        snapshot: shown,
        sequence,
        query: asked,
        entities,
    } = search::complete(&engine, newer)
    else {
        panic!("the newest request is accepted");
    };
    assert_eq!(asked.collection, CollectionKind::Agents);
    assert!(browser.publish(&shown, sequence, asked.collection, &entities, None));
    assert_eq!(browser.rows()[0].id, "alpha-agent");
    // The older one arrives late: the engine rejects it.
    assert!(matches!(
        search::complete(&engine, older),
        Outcome::Rejected
    ));
    // Even a result that slipped past the engine is refused by sequence.
    let stale = [EntityId {
        collection: CollectionKind::Agents,
        id: "zeta-agent".into(),
    }];
    assert!(!browser.publish(&shown, sequence - 1, CollectionKind::Agents, &stale, None));
    assert_eq!(browser.rows()[0].id, "alpha-agent");
}

#[gpui_kit::test]
fn refresh_keeps_unchanged_data_and_publishes_changes(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "refresh");
    let (handle, view) = loaded(cx, root.clone());
    click(cx, handle, "row-agents-Beta-agent");
    let revision =
        |cx: &mut TestAppContext| cx.read(|cx| view.read(cx).state().loaded().unwrap().revision());
    let first = revision(cx);
    assert!(
        text_of(cx, handle, "catalog-freshness")
            .starts_with(&format!("Revision {first}, observed "))
    );
    assert!(text_of(cx, handle, "catalog-freshness").ends_with(": all catalog data current."));
    let summary = |cx: &mut TestAppContext| {
        cx.read(|cx| freshness::summary(view.read(cx).state().loaded().unwrap()))
    };
    let observed = cx
        .read(|cx| freshness::observed_utc(view.read(cx).state().loaded().unwrap().observed_at()));
    assert_eq!(text_of(cx, handle, "catalog-freshness"), summary(cx));
    assert!(summary(cx).contains(&format!("observed {observed}")));

    // Unchanged bytes keep the snapshot generation and the selection (R4.4).
    click(cx, handle, "refresh-catalog");
    cx.run_until_parked();
    assert_eq!(
        text_of(cx, handle, "refresh-note"),
        "Refreshed: no changes."
    );
    assert_eq!(revision(cx), first);
    assert_eq!(selected(cx, &view).as_deref(), Some("Beta-agent"));

    // A changed file publishes a new revision without a restart (R4.1, R4.5).
    edit_json(&root, "agents.json", |agents| {
        let mut extra = agents[0].clone();
        extra["id"] = "delta-agent".into();
        agents.as_array_mut().unwrap().push(extra);
    });
    click(cx, handle, "refresh-catalog");
    cx.run_until_parked();
    assert_eq!(
        text_of(cx, handle, "refresh-note"),
        "Refreshed: the catalog changed."
    );
    assert_ne!(revision(cx), first);
    assert_eq!(text_of(cx, handle, "catalog-freshness"), summary(cx));
    assert!(
        text_of(cx, handle, "catalog-freshness")
            .starts_with(&format!("Revision {}, observed ", revision(cx)))
    );
    assert!(shown_ids(cx, &view).contains(&"delta-agent".to_string()));
    assert_eq!(selected(cx, &view).as_deref(), Some("Beta-agent"));
    assert_eq!(
        text_of(cx, handle, "collection-agents"),
        "Agents: 4, CURRENT"
    );

    // Deleting the selected entity clears the selection (R3.6).
    edit_json(&root, "agents.json", |agents| {
        agents
            .as_array_mut()
            .unwrap()
            .retain(|agent| agent["id"] != "Beta-agent");
    });
    click(cx, handle, "refresh-catalog");
    cx.run_until_parked();
    assert_eq!(selected(cx, &view), None);
    assert!(!shown_ids(cx, &view).contains(&"Beta-agent".to_string()));
}

#[gpui_kit::test]
fn a_failed_refresh_keeps_last_good_data_as_stale(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "stale");
    let (handle, view) = loaded(cx, root.clone());
    show(cx, &view, Collection::Skills);
    click(cx, handle, "row-skills-identity-skill");

    // A file that breaks after a good load is STALE with its last good
    // records, never current-empty (R4.2, R4.3).
    std::fs::write(root.join("catalog/skills.json"), b"not json").unwrap();
    click(cx, handle, "refresh-catalog");
    cx.run_until_parked();
    assert_eq!(text_of(cx, handle, "collection-skills"), "Skills: 1, STALE");
    assert_eq!(shown_ids(cx, &view), ["identity-skill"]);
    let problems = text_of(cx, handle, "catalog-problems");
    assert!(problems.starts_with("Skills: STALE. "), "{problems}");
    assert!(problems.contains("skills.json"), "{problems}");
    assert!(
        text_of(cx, handle, "catalog-freshness").ends_with(": not all catalog data is current.")
    );
    // A per-file failure is not announced as a plain change (spec-2).
    assert_eq!(
        text_of(cx, handle, "refresh-note"),
        "Refreshed, but not all catalog data is current: see the problems listed."
    );
    // A no-match over stale data says the shown records are stale.
    type_query(cx, handle, "zzz");
    assert!(
        text_of(cx, handle, "collection-state").ends_with("The shown skills are STALE."),
        "{}",
        text_of(cx, handle, "collection-state")
    );
    click(cx, handle, "clear-filters");
    cx.run_until_parked();
    assert_eq!(
        text_of(cx, handle, "collection-agents"),
        "Agents: 3, CURRENT"
    );

    // A removed file is the same: retained and stale.
    std::fs::remove_file(root.join("catalog/rules.json")).unwrap();
    // The issue text holds a long unbroken path; Refresh must stay in view.
    look(cx, handle, |window, _| {
        assert!(window.find("refresh-catalog").visible());
    });
    click(cx, handle, "refresh-catalog");
    cx.run_until_parked();
    assert_eq!(text_of(cx, handle, "collection-rules"), "Rules: 1, STALE");

    // The whole checkout gone: the refresh fails and the data is kept stale.
    std::fs::rename(&root, temp.path().join("moved")).unwrap();
    click(cx, handle, "refresh-catalog");
    cx.run_until_parked();
    assert!(text_of(cx, handle, "refresh-note").starts_with("Refresh failed: "));
    assert!(
        text_of(cx, handle, "refresh-note")
            .ends_with("The last loaded data is kept and marked STALE.")
    );
    assert_eq!(text_of(cx, handle, "collection-agents"), "Agents: 3, STALE");
    // One line per collection; the same failure is not repeated as a
    // misleading parse error of the checkout folder.
    let problems = text_of(cx, handle, "catalog-problems");
    assert!(problems.starts_with("Agents: STALE. "), "{problems}");
    assert!(!problems.contains("Load error"), "{problems}");
    let snapshot = cx.read(|cx| view.read(cx).state().loaded().cloned().unwrap());
    assert!(!snapshot.is_current_data());
    // A Preview could not be confirmed from this data (R4.6).
    assert!(!freshness::confirmation_allowed(&snapshot, true));
}

#[gpui_kit::test]
async fn a_chosen_filter_the_data_drops_is_cleared_with_a_notice(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = rich_checkout(temp.path());
    let (handle, view) = loaded(cx, root.clone());
    choose(cx, handle, "filter-provider", 2).await;
    assert_eq!(
        cx.read(|cx| view.read(cx).filters().provider.clone())
            .as_deref(),
        Some("azure")
    );
    assert_eq!(shown_ids(cx, &view), ["zeta-agent"]);
    edit_json(&root, "agents.json", |agents| {
        agents
            .as_array_mut()
            .unwrap()
            .retain(|agent| agent["provider"] != "azure");
    });
    click(cx, handle, "refresh-catalog");
    cx.run_until_parked();
    assert_eq!(cx.read(|cx| view.read(cx).filters().provider.clone()), None);
    assert_eq!(
        text_of(cx, handle, "checkout-notice"),
        "Provider filter azure was cleared: this data has no such provider."
    );
    assert_eq!(shown_ids(cx, &view).len(), 3);
    let shown = look(cx, handle, |window, _| {
        window
            .find("filter-provider")
            .value()
            .map(SharedString::from)
    });
    assert_ne!(shown.as_deref(), Some("Provider: azure"));

    // The notice is about that refresh; the next one clears it (spec-7).
    click(cx, handle, "refresh-catalog");
    cx.run_until_parked();
    look(cx, handle, |window, _| {
        let notice = window
            .try_find("checkout-notice")
            .and_then(|notice| notice.label().map(|text| text.to_string()));
        assert!(notice.is_none_or(|text| !text.contains("azure")));
    });

    // The same holds for a harness the data no longer offers.
    choose(cx, handle, "filter-harness", 2).await;
    assert_eq!(
        cx.read(|cx| view.read(cx).filters().harness.clone())
            .as_deref(),
        Some("cursor")
    );
    edit_json(&root, "agents.json", |agents| {
        for agent in agents.as_array_mut().unwrap() {
            agent["harnesses"] = serde_json::json!(["codex"]);
        }
    });
    click(cx, handle, "refresh-catalog");
    cx.run_until_parked();
    assert_eq!(cx.read(|cx| view.read(cx).filters().harness.clone()), None);
    assert_eq!(
        text_of(cx, handle, "checkout-notice"),
        "Harness filter cursor was cleared: this data has no such harness."
    );
    assert_eq!(shown_ids(cx, &view).len(), 3);
}

#[test]
fn confirmation_needs_current_data_and_a_current_selection() {
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "gate");
    let mut session = SourceSession::new();
    let snapshot = session
        .select(&std::fs::canonicalize(&root).unwrap())
        .unwrap();
    assert!(snapshot.is_current_data());
    assert!(freshness::confirmation_allowed(&snapshot, true));
    assert!(!freshness::confirmation_allowed(&snapshot, false));
}

#[test]
fn an_empty_result_of_another_collection_is_refused() {
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "kinds");
    let engine = Mutex::new(Engine::default());
    let snapshot = search::lock(&engine)
        .unwrap()
        .session
        .select(&std::fs::canonicalize(&root).unwrap())
        .unwrap();
    let mut browser = CatalogBrowser::default();
    browser.sync(&snapshot);
    assert_eq!(browser.collection(), Collection::Agents);
    // An empty Skills result names no entity, so only the request's own
    // collection can tell it apart from an empty Agents result.
    let request = search::request(
        &mut search::lock(&engine).unwrap(),
        query(CollectionKind::Skills, "zzz", None),
    )
    .unwrap();
    let Outcome::Published {
        snapshot: shown,
        sequence,
        query: asked,
        entities,
    } = search::complete(&engine, request)
    else {
        panic!("the newest request is accepted");
    };
    assert!(entities.is_empty());
    assert!(!browser.publish(&shown, sequence, asked.collection, &entities, None));
    assert!(browser.is_pending() && browser.rows().is_empty());
}

#[gpui_kit::test]
fn a_search_held_during_a_failed_load_runs_after_it(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "held");
    let (handle, view) = loaded(cx, root);
    let missing = temp.path().join("missing");
    // Switch collection while a load that will fail is running.
    view.update(cx, |app, cx| {
        app.load(missing, cx);
        app.show_collection(Collection::Skills, cx);
    });
    cx.run_until_parked();
    assert!(cx.read(|cx| view.read(cx).state().loaded().is_some()));
    assert_eq!(shown_ids(cx, &view), ["identity-skill"]);
    assert!(!cx.read(|cx| view.read(cx).browser().is_pending()));
    assert!(!text_of(cx, handle, "entity-list-region").is_empty());
}

#[gpui_kit::test]
fn the_searching_state_shows_until_the_result_arrives(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "pending");
    let (handle, view) = loaded(cx, root);
    view.update(cx, |app, cx| app.show_collection(Collection::Skills, cx));
    assert_eq!(
        text_of(cx, handle, "collection-state"),
        "Searching skills\u{2026}"
    );
    cx.run_until_parked();
    assert_eq!(shown_ids(cx, &view), ["identity-skill"]);
}

#[gpui_kit::test]
fn selections_survive_refresh_and_never_return_after_leaving(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "views");
    let (handle, view) = loaded(cx, root);
    // A provider selection survives an unchanged refresh (spec-4).
    show(cx, &view, Collection::Providers);
    click(cx, handle, "row-providers-aws");
    assert_eq!(selected(cx, &view).as_deref(), Some("aws"));
    click(cx, handle, "refresh-catalog");
    cx.run_until_parked();
    assert_eq!(selected(cx, &view).as_deref(), Some("aws"));

    // An agent selection left behind does not come back (spec-5).
    show(cx, &view, Collection::Agents);
    click(cx, handle, "row-agents-Beta-agent");
    assert_eq!(selected(cx, &view).as_deref(), Some("Beta-agent"));
    show(cx, &view, Collection::Providers);
    // The engine drops it as soon as Providers is shown, not only on return.
    assert_eq!(cx.read(|cx| view.read(cx).engine_selection()), None);
    show(cx, &view, Collection::Agents);
    assert_eq!(selected(cx, &view), None);
    assert_eq!(cx.read(|cx| view.read(cx).engine_selection()), None);
    click(cx, handle, "refresh-catalog");
    cx.run_until_parked();
    assert_eq!(selected(cx, &view), None);
}

#[gpui_kit::test]
fn joiners_in_a_query_are_echoed_intact(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "joiners");
    let (handle, view) = loaded(cx, root);
    // ZWNJ and ZWJ shape Persian, Indic scripts and emoji; they are not
    // disguising characters, so the no-match text keeps them.
    type_query(cx, handle, "zz\u{200C}z\u{200D}z");
    assert!(shown_ids(cx, &view).is_empty());
    let state = text_of(cx, handle, "collection-state");
    assert!(state.contains("\"zz\u{200C}z\u{200D}z\""), "{state:?}");
    assert!(!state.contains("\\u{200"), "{state:?}");
}

#[gpui_kit::test]
async fn the_all_choice_clears_one_filter_from_the_keyboard(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = rich_checkout(temp.path());
    let (handle, view) = loaded(cx, root);
    type_query(cx, handle, "a");
    choose(cx, handle, "filter-provider", 1).await;
    choose(cx, handle, "filter-harness", 2).await;
    let filters = cx.read(|cx| view.read(cx).filters().clone());
    assert_eq!(filters.provider.as_deref(), Some("aws"));
    assert_eq!(filters.harness.as_deref(), Some("cursor"));
    // Back up to "All providers": only the provider filter clears (ui-2).
    look(cx, handle, |window, cx| {
        window.within("filter-provider").click("input", cx);
        window.press("up", cx);
        window.press("enter", cx);
    });
    cx.wait_for(handle, Duration::from_millis(200), |window, _| {
        window.find("filter-provider").expanded() == Some(false)
    })
    .await;
    cx.run_until_parked();
    let filters = cx.read(|cx| view.read(cx).filters().clone());
    assert_eq!(filters.provider, None);
    assert_eq!(filters.harness.as_deref(), Some("cursor"));
    assert_eq!(filters.text, "a");
}

#[gpui_kit::test]
fn with_no_agents_the_filter_choices_say_why_they_are_empty(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "noagents");
    std::fs::write(root.join("catalog/agents.json"), b"[]").unwrap();
    let (handle, view) = loaded(cx, root);
    assert!(cx.read(|cx| view.read(cx).filter_options().providers.is_empty()));
    assert!(disabled(cx, handle, "filter-provider"));
    assert!(disabled(cx, handle, "filter-harness"));
    assert!(
        text_of(cx, handle, "filter-note")
            .starts_with("Provider and harness choices come from agents")
    );
}

#[gpui_kit::test]
fn an_optional_file_that_fails_is_named_not_just_counted(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "optional");
    std::fs::write(root.join("catalog/model-registry.json"), b"not json").unwrap();
    let (handle, view) = loaded(cx, root);
    let snapshot = cx.read(|cx| view.read(cx).state().loaded().cloned().unwrap());
    assert!(!snapshot.is_current_data());
    // Every collection is current; only the optional file failed (spec-3).
    assert!(
        text_of(cx, handle, "catalog-freshness").ends_with(": not all catalog data is current.")
    );
    let problems = text_of(cx, handle, "catalog-problems");
    assert!(problems.starts_with("Load error: "), "{problems}");
    assert!(problems.contains("model-registry.json"), "{problems}");
}

#[gpui_kit::test]
fn rows_from_the_previous_search_are_marked_while_updating(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = rich_checkout(temp.path());
    let (handle, view) = loaded(cx, root);
    assert_eq!(shown_ids(cx, &view).len(), 4);
    look(cx, handle, |window, cx| {
        window.click("catalog-search", cx);
        window.input("gamma", cx);
    });
    // Not parked: the search is pending and the old rows are still shown.
    assert!(cx.read(|cx| view.read(cx).browser().is_pending()));
    assert_eq!(shown_ids(cx, &view).len(), 4);
    assert_eq!(
        text_of(cx, handle, "list-updating"),
        "Updating agents: the rows shown are from the previous search."
    );
    assert!(
        text_of(cx, handle, "entity-list-region").contains("from the previous search, updating")
    );
    cx.run_until_parked();
    assert_eq!(shown_ids(cx, &view), ["gamma-agent"]);
    look(cx, handle, |window, _| {
        assert!(window.try_find("list-updating").is_none())
    });
}

// Staged interleavings. `TestAppContext::dispatcher`, `TestDispatcher::tick`
// and `BackgroundExecutor::tick` are doc-hidden or test-only gpui (gpui-pre
// 0.3.12) API, used on purpose: `tick(true)` runs one queued background task
// and never a foreground one, so a search worker can finish while the UI task
// that applies its result stays queued. Foreground tasks of one executor run
// in the order they were queued (gpui-pre-scheduler test_scheduler.rs
// step_filtered and schedule_local), so a result queued before a refresh is
// applied before the refresh finishes, whatever the seed. Every loop that
// ticks the scheduler is bounded.
const STEP_BOUND: usize = 200;

/// Run queued background work only, until none is left.
fn drain_background(cx: &mut TestAppContext) {
    for _ in 0..STEP_BOUND {
        if !cx.dispatcher.tick(true) {
            let (_, background) = cx.dispatcher.scheduler().pending_task_counts();
            assert_eq!(background, 0, "no background work is left");
            return;
        }
    }
    panic!("background work did not drain within {STEP_BOUND} steps");
}

fn pending(cx: &mut TestAppContext, view: &Entity<DesktopApp>) -> bool {
    cx.read(|cx| view.read(cx).browser().is_pending())
}

/// Show Skills and let only its search worker run: the engine has accepted
/// the result, and the UI task that would show it is still queued.
fn stage_skills_result(cx: &mut TestAppContext, view: &Entity<DesktopApp>) {
    view.update(cx, |app, cx| app.show_collection(Collection::Skills, cx));
    drain_background(cx);
    assert!(pending(cx, view), "the result is held, not yet applied");
    assert!(shown_ids(cx, view).is_empty(), "switching cleared the rows");
}

/// Step the scheduler one task at a time while `busy` holds, asserting that
/// the held search result is not shown meanwhile. Returns the steps taken.
fn step_while_busy(
    cx: &mut TestAppContext,
    view: &Entity<DesktopApp>,
    busy: impl Fn(&DesktopApp) -> bool,
) -> usize {
    let held = shown_ids(cx, view);
    for step in 0..STEP_BOUND {
        if !cx.read(|cx| busy(view.read(cx))) {
            return step;
        }
        assert!(
            pending(cx, view),
            "step {step}: a result was applied while the engine was busy"
        );
        assert_eq!(shown_ids(cx, view), held, "step {step}");
        assert!(cx.executor().tick(), "step {step}: the work stopped early");
    }
    panic!("the engine stayed busy for {STEP_BOUND} steps");
}

#[gpui_kit::test]
fn a_staged_search_result_is_shown_when_nothing_holds_the_engine(cx: &mut TestAppContext) {
    // Positive control for the two tests below: the staged result is a
    // published one, and stepping applies it.
    let temp = tempfile::tempdir().unwrap();
    let root = rich_checkout(temp.path());
    let (_, view) = loaded(cx, root.clone());
    stage_skills_result(cx, &view);
    let skills = engine_ids(&root, query(CollectionKind::Skills, "", None));
    assert_eq!(skills, ["identity-skill"]);
    for step in 0..STEP_BOUND {
        if !pending(cx, &view) {
            break;
        }
        assert!(cx.executor().tick(), "step {step}: nothing applied it");
    }
    assert!(!pending(cx, &view));
    assert_eq!(shown_ids(cx, &view), skills);
}

#[gpui_kit::test]
fn a_search_result_finishing_during_a_refresh_is_not_shown(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = rich_checkout(temp.path());
    let (handle, view) = loaded(cx, root.clone());
    stage_skills_result(cx, &view);
    view.update(cx, |app, cx| app.refresh(cx));
    let steps = step_while_busy(cx, &view, DesktopApp::is_refreshing);
    assert!(
        steps > 0,
        "the refresh was still running when stepping began"
    );
    // The refresh searches again when it finishes; that result is shown.
    cx.run_until_parked();
    assert!(!pending(cx, &view));
    assert_eq!(
        shown_ids(cx, &view),
        engine_ids(&root, query(CollectionKind::Skills, "", None))
    );
    assert_eq!(
        text_of(cx, handle, "refresh-note"),
        "Refreshed: no changes."
    );
}

#[gpui_kit::test]
fn a_search_result_finishing_during_a_load_is_not_shown(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = rich_checkout(temp.path());
    let (_, view) = loaded(cx, root.clone());
    stage_skills_result(cx, &view);
    view.update(cx, |app, cx| app.load(root.clone(), cx));
    let steps = step_while_busy(cx, &view, |app| app.state().is_loading());
    assert!(steps > 0, "the load was still running when stepping began");
    cx.run_until_parked();
    assert!(!pending(cx, &view));
    // A new context starts over in its first view; it shows that view's
    // engine result.
    let kind = cx
        .read(|cx| view.read(cx).browser().collection().kind())
        .expect("a searched view");
    assert_eq!(
        shown_ids(cx, &view),
        engine_ids(&root, query(kind, "", None))
    );
}

#[gpui_kit::test]
fn a_search_result_for_changed_filters_is_not_shown(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = rich_checkout(temp.path());
    let (handle, view) = loaded(cx, root.clone());
    assert_eq!(shown_ids(cx, &view).len(), 4);
    let first = engine_ids(&root, query(CollectionKind::Agents, "g", None));
    let last = engine_ids(&root, query(CollectionKind::Agents, "gamma", None));
    assert_ne!(first, last, "the two queries give different rows");
    look(cx, handle, |window, cx| {
        window.click("catalog-search", cx);
        window.input("g", cx);
    });
    // The engine accepts "g"; the UI task that would show it is queued.
    drain_background(cx);
    assert!(pending(cx, &view));
    look(cx, handle, |window, cx| window.input("amma", cx));
    assert_eq!(cx.read(|cx| view.read(cx).filters().text.clone()), "gamma");
    // Pending clears only with the final query's rows; "g" never shows.
    for step in 0..STEP_BOUND {
        if !pending(cx, &view) {
            assert_eq!(shown_ids(cx, &view), last, "step {step}");
        }
        if !cx.executor().tick() {
            break;
        }
    }
    assert!(!pending(cx, &view));
    assert_eq!(shown_ids(cx, &view), last);
}

#[gpui_kit::test]
fn typing_during_a_refresh_never_shows_the_earlier_query(cx: &mut TestAppContext) {
    // A result applied during a refresh must also match the filters typed
    // since: with the refresh refusal gone, the query check still stops it.
    let temp = tempfile::tempdir().unwrap();
    let root = rich_checkout(temp.path());
    let (handle, view) = loaded(cx, root.clone());
    let last = engine_ids(&root, query(CollectionKind::Agents, "gamma", None));
    assert_ne!(
        engine_ids(&root, query(CollectionKind::Agents, "g", None)),
        last
    );
    look(cx, handle, |window, cx| {
        window.click("catalog-search", cx);
        window.input("g", cx);
    });
    drain_background(cx);
    view.update(cx, |app, cx| app.refresh(cx));
    // Typed while refreshing: the search waits for the refresh.
    look(cx, handle, |window, cx| window.input("amma", cx));
    step_while_busy(cx, &view, DesktopApp::is_refreshing);
    cx.run_until_parked();
    assert!(!pending(cx, &view));
    assert_eq!(shown_ids(cx, &view), last);
}

/// A search queued, then a refresh that changes the data queued, with no
/// drain between: which worker takes the engine lock first comes from the
/// scheduler's seeded RNG, so the iterations sample both orders. Seeds are
/// reproducible (`SEED`, `ITERATIONS`); this samples, it does not prove
/// every native interleaving.
#[gpui_kit::test(iterations = 16)]
fn a_search_racing_a_refresh_never_shows_stale_rows(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = rich_checkout(temp.path());
    let (handle, view) = loaded(cx, root.clone());
    let before = engine_ids(&root, query(CollectionKind::Agents, "gamma", None));
    edit_json(&root, "agents.json", |agents| {
        let mut extra = agents[0].clone();
        extra["id"] = "gamma-two".into();
        extra["name"] = "Gamma Two".into();
        agents.as_array_mut().unwrap().push(extra);
    });
    let after = engine_ids(&root, query(CollectionKind::Agents, "gamma", None));
    assert_ne!(before, after, "the refresh changes the result");
    look(cx, handle, |window, cx| {
        window.click("catalog-search", cx);
        window.input("gamma", cx);
    });
    view.update(cx, |app, cx| app.refresh(cx));
    for step in 0..STEP_BOUND {
        if !pending(cx, &view) {
            assert!(
                !cx.read(|cx| view.read(cx).is_refreshing()),
                "step {step}: applied during the refresh"
            );
            assert_eq!(shown_ids(cx, &view), after, "step {step}: stale rows");
        }
        if !cx.executor().tick() {
            break;
        }
    }
    cx.run_until_parked();
    assert!(!pending(cx, &view));
    assert_eq!(shown_ids(cx, &view), after);
    assert_eq!(
        text_of(cx, handle, "refresh-note"),
        "Refreshed: the catalog changed."
    );
}
