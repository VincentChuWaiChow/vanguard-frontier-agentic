//! Task 5.4: the checkout's validation runs only through trust and a saved
//! record. Every test starts the installed Node and npm with real package
//! scripts in a temporary checkout; nothing is mocked. The checks are the
//! numbered ones in `.kiro/specs/gpui-desktop/evals/task-5.4.md`.
#![cfg(any(unix, windows))]

use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use rusqlite::Connection;
use tempfile::TempDir;
use vfa_engine::engine::contracts::{
    AuditPersistenceStatus, EngineError, ReportOutcome, ShutdownChoice,
};
use vfa_engine::engine::evidence::{EvidenceController, EvidenceState};
use vfa_engine::engine::execution_manifest::{DeclaredEffect, InventoryChange};
use vfa_engine::engine::helper_runtime::{HelperSearch, HelperSettings};
use vfa_engine::engine::profile::{ProfileOwner, ProfilePaths};
use vfa_engine::engine::runtime::{EngineClient, EngineHost};
use vfa_engine::engine::session::{SessionError, SourceSession};
use vfa_engine::engine::trust::{TrustLedger, TrustPrompt, TrustReason, TrustRefusal};
use vfa_engine::engine::validation::{
    gate_definitions, NotLost, NotThisStep, RunState, StartRefusal, StartedStep, StepResult,
    StepState, ValidationError, ValidationPlan, ValidationRun, ValidationTarget, FULL_VALIDATION,
};
use vfa_engine::persistence::operations::{OperationJournal, OperationStatus};
use vfa_engine::subprocess::bounded::StopReason;

const SESSION: &str = "27adc352-b625-4c43-9cc6-75b78b8a6159";
const AT: &str = "2026-12-26T10:00:00Z";

/// Appends its first argument to a file beside the checkout and exits with its
/// second one. The file is outside the checkout, so a run changes nothing that
/// the trust check lists.
const MARK: &str = r#"import fs from "node:fs";
fs.appendFileSync("../ran.log", process.argv[2] + "\n");
process.exit(Number(process.argv[3] ?? 0));
"#;

/// Marks that it runs and then stays until it is stopped.
const SLOW: &str = r#"import fs from "node:fs";
fs.appendFileSync("../ran.log", "slow\n");
setInterval(() => {}, 1000);
"#;

const GATES: &str = r#"
[[gate]]
name = "first"
command = "npm"
args = ["run", "validate:first"]

[[gate]]
name = "second"
command = "npm"
args = ["run", "validate:second"]
depends_on = ["first"]

[[gate]]
name = "bad"
command = "npm"
args = ["run", "validate:bad"]

[[gate]]
name = "after-bad"
command = "npm"
args = ["run", "validate:second"]
depends_on = ["bad"]

[[gate]]
name = "slow"
command = "npm"
args = ["run", "validate:slow"]

[[gate]]
name = "after-slow"
command = "npm"
args = ["run", "validate:second"]
depends_on = ["slow"]

[[gate]]
name = "limited"
command = "npm"
args = ["run", "validate:slow"]
timeout_secs = 2

[[gate]]
name = "odd"
command = "cargo"
args = ["test"]

[[gate]]
name = "needs-odd"
command = "npm"
args = ["run", "validate:first"]
depends_on = ["odd"]

[[gate]]
name = "prefixed"
command = "npm"
args = ["run", "validate:first", "--prefix", "elsewhere"]

[[gate]]
name = "other-runner"
command = "yarn"
args = ["run", "validate:first"]

[[gate]]
name = "typo"
command = "npm"
args = ["run", "validate:absent"]
depends_on = ["first"]

[[gate]]
name = "number"
command = "npm"
args = ["run", "number-script"]

[[gate]]
name = "option"
command = "npm"
args = ["run", "--silent"]
"#;

fn write(file: &Path, text: &str) {
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

/// A checkout with real package scripts, its session and its trust.
struct Checkout {
    temp: TempDir,
    root: PathBuf,
    session: SourceSession,
    ledger: TrustLedger,
    search: HelperSearch,
}

impl Checkout {
    /// `validate` is the text of the full pipeline's script.
    fn new(validate: &str) -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("checkout");
        let package = serde_json::json!({
            "name": "@raishin/vanguard-frontier-agentic",
            "scripts": {
                "validate": validate,
                "validate:first": "node scripts/mark.mjs first",
                "validate:second": "node scripts/mark.mjs second",
                "validate:bad": "node scripts/mark.mjs bad 3",
                "validate:slow": "node scripts/slow.mjs",
                "number-script": 1,
            },
        });
        for (file, text) in [
            ("package.json", package.to_string().as_str()),
            ("package-lock.json", "{}"),
            ("scripts/mark.mjs", MARK),
            ("scripts/slow.mjs", SLOW),
            ("catalog/agents.json", "[]"),
        ] {
            write(&root.join(file), text);
        }
        let mut session = SourceSession::new();
        session.select(&root).unwrap();
        Self {
            temp,
            root,
            session,
            ledger: TrustLedger::new(),
            search: HelperSearch::from_process_path(),
        }
    }

    fn with_gates(validate: &str) -> Self {
        let checkout = Self::new(validate);
        write(&checkout.root.join("gates.toml"), GATES);
        checkout
    }

    fn plan(&self, target: ValidationTarget) -> Result<ValidationPlan, ValidationError> {
        ValidationPlan::observe(&self.session, target)
    }

    fn run(&self, target: ValidationTarget) -> ValidationRun {
        ValidationRun::new(self.plan(target).unwrap())
    }

    fn gate(&self, name: &str) -> ValidationRun {
        self.run(ValidationTarget::Gate(name.into()))
    }

    /// What the scripts wrote, in the order they ran.
    fn ran(&self) -> String {
        std::fs::read_to_string(self.temp.path().join("ran.log")).unwrap_or_default()
    }

    fn review(&mut self, run: &ValidationRun) -> Result<(), StartRefusal> {
        let settings = HelperSettings::default();
        run.review(&self.session, &mut self.ledger, &self.search, &settings)
    }

    /// The trust question of the next step.
    fn question(&mut self, run: &ValidationRun) -> TrustPrompt {
        match self.review(run) {
            Err(StartRefusal::Trust(TrustRefusal::TrustRequired(prompt))) => *prompt,
            other => panic!("expected a trust question, got {other:?}"),
        }
    }

    fn approve(&mut self, run: &ValidationRun) {
        let prompt = self.question(run);
        self.ledger.approve(&self.session, prompt).unwrap();
    }

    fn start(
        &mut self,
        run: &mut ValidationRun,
        client: &EngineClient,
    ) -> Result<StartedStep, StartRefusal> {
        run.start(
            &mut self.session,
            &mut self.ledger,
            client,
            &self.search,
            &HelperSettings::default(),
            std::env::vars_os(),
        )
    }

    /// Approve, start and finish the next step.
    async fn step(&mut self, run: &mut ValidationRun, client: &EngineClient) -> StepResult {
        until_ready(client).await;
        self.approve(run);
        let started = self.start(run, client).unwrap();
        let outcome = within(started.ticket.wait()).await.unwrap();
        run.finish(&mut self.session, &outcome).unwrap()
    }

    /// Check 12: no operation is left, so another checkout can be selected.
    fn assert_free(&mut self) {
        let other = self.other();
        self.session.select(&other).expect("no operation is left");
    }

    /// A second checkout that could be selected.
    fn other(&self) -> PathBuf {
        let other = self.temp.path().join("other");
        write(
            &other.join("package.json"),
            "{\"name\": \"@raishin/vanguard-frontier-agentic\"}",
        );
        write(&other.join("catalog/agents.json"), "[]");
        other
    }
}

/// A host with a journal in a private profile, and a reader on that journal.
struct Recorded {
    _temp: TempDir,
    db: Connection,
    host: EngineHost,
    client: EngineClient,
}

fn recorded() -> Recorded {
    let temp = tempfile::tempdir().unwrap();
    let paths = ProfilePaths::resolve(Some(&temp.path().join("profile"))).unwrap();
    let owner = Arc::new(ProfileOwner::acquire(paths.clone()).unwrap());
    let journal = OperationJournal::open(owner).unwrap();
    let db = Connection::open(paths.journal()).unwrap();
    let mut controller = EvidenceController::new(journal, SESSION).unwrap();
    while !controller.recover_step(AT).unwrap() {}
    let (host, client) = EngineHost::start_with_evidence(controller).unwrap();
    Recorded {
        _temp: temp,
        db,
        host,
        client,
    }
}

impl Recorded {
    /// The statuses that the journal holds for one operation, in order.
    fn statuses(&self, operation: &str) -> Vec<String> {
        let mut query = self
            .db
            .prepare(
                "SELECT status FROM operation_events WHERE operation_id = ?1 ORDER BY sequence",
            )
            .unwrap();
        let rows = query.query_map([operation], |row| row.get(0)).unwrap();
        rows.map(Result::unwrap).collect()
    }

    fn operations(&self) -> i64 {
        let count = "SELECT COUNT(DISTINCT operation_id) FROM operation_events";
        self.db.query_row(count, [], |row| row.get(0)).unwrap()
    }
}

/// A hang fails instead of stalling. npm takes a moment to start.
async fn within<T>(future: impl Future<Output = T>) -> T {
    tokio::time::timeout(Duration::from_secs(120), future)
        .await
        .expect("a bounded event")
}

async fn until_ready(client: &EngineClient) {
    let mut feed = client.evidence_changes();
    within(async {
        while feed.next().await.expect("the journal is open") != EvidenceState::Ready {}
    })
    .await;
}

async fn until_ran(checkout: &Checkout, text: &str) {
    within(async {
        while !checkout.ran().contains(text) {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await;
}

fn exit_code(result: &StepResult) -> Option<i32> {
    result.facts.as_ref().and_then(|facts| facts.exit_code)
}

fn waited_for(state: &StepState) -> Option<&str> {
    match state {
        StepState::NotStarted { waited_for } => Some(waited_for),
        _ => None,
    }
}

// Checks 1, 2 and 12.
#[tokio::test]
async fn the_full_run_is_one_launch_of_the_validate_script() {
    let recorded = recorded();
    let mut checkout = Checkout::new("npm run validate:first && npm run validate:second");
    let mut run = checkout.run(ValidationTarget::Full);
    assert_eq!(run.plan().steps().len(), 1);
    assert_eq!(run.next_step().unwrap().gate, FULL_VALIDATION);
    assert_eq!(run.state(), RunState::Unfinished);

    let result = checkout.step(&mut run, &recorded.client).await;
    assert_eq!(result.status, OperationStatus::Succeeded, "{result:?}");
    assert_eq!(exit_code(&result), Some(0));
    assert_eq!(checkout.ran(), "first\nsecond\n");
    assert_eq!(run.state(), RunState::Succeeded);
    assert!(run.next_step().is_none());

    until_ready(&recorded.client).await;
    let request = result.request.unwrap();
    assert_eq!(
        recorded.client.audit(request),
        Ok(AuditPersistenceStatus::Durable)
    );
    let operation = result.operation.unwrap().to_string();
    assert_eq!(recorded.statuses(&operation), ["RUNNING", "SUCCEEDED"]);
    assert_eq!(recorded.operations(), 1, "one launch, one record");
    checkout.assert_free();
    recorded.host.join().unwrap();
}

// Checks 1 and 3.
#[tokio::test]
async fn the_full_run_stops_at_the_first_failure_as_npm_does() {
    let recorded = recorded();
    let pipeline = "npm run validate:first && npm run validate:bad && npm run validate:second";
    let mut checkout = Checkout::new(pipeline);
    let mut run = checkout.run(ValidationTarget::Full);

    let result = checkout.step(&mut run, &recorded.client).await;
    assert_eq!(result.status, OperationStatus::Failed, "{result:?}");
    assert_eq!(
        exit_code(&result),
        Some(3),
        "npm passes the script's code on"
    );
    assert_eq!(checkout.ran(), "first\nbad\n");
    assert_eq!(run.state(), RunState::Failed);

    until_ready(&recorded.client).await;
    let operation = result.operation.unwrap().to_string();
    assert_eq!(recorded.statuses(&operation), ["RUNNING", "FAILED"]);
    checkout.assert_free();
    recorded.host.join().unwrap();
}

// Checks 2 and 4.
#[tokio::test]
async fn a_gate_runs_after_its_prerequisite_each_under_its_own_record() {
    let recorded = recorded();
    let mut checkout = Checkout::with_gates("exit 9");
    let names: Vec<String> = gate_definitions(&checkout.session)
        .unwrap()
        .into_iter()
        .map(|gate| gate.name)
        .collect();
    assert_eq!(names[..2], ["first", "second"]);

    let mut run = checkout.gate("second");
    let gates: Vec<&str> = run.plan().steps().iter().map(|step| &*step.gate).collect();
    assert_eq!(gates, ["first", "second"]);
    assert_eq!(run.plan().steps()[1].dependencies, ["first"]);
    assert_eq!(run.plan().steps()[0].timeout, Duration::from_secs(300));

    let first = checkout.step(&mut run, &recorded.client).await;
    assert_eq!(first.status, OperationStatus::Succeeded, "{first:?}");
    assert_eq!(checkout.ran(), "first\n");
    assert_eq!(
        run.state(),
        RunState::Unfinished,
        "one of two is no success"
    );
    let second = checkout.step(&mut run, &recorded.client).await;
    assert_eq!(second.status, OperationStatus::Succeeded, "{second:?}");
    assert_eq!(checkout.ran(), "first\nsecond\n");
    assert_eq!(run.state(), RunState::Succeeded);
    // The second start released the first step, and says what it read.
    assert_eq!(
        run.take_released(),
        vec![(first.request.unwrap(), AuditPersistenceStatus::Durable)]
    );
    assert_eq!(run.take_released(), Vec::new(), "handed over once");

    until_ready(&recorded.client).await;
    assert_ne!(first.operation, second.operation);
    for result in [&first, &second] {
        let operation = result.operation.unwrap().to_string();
        assert_eq!(recorded.statuses(&operation), ["RUNNING", "SUCCEEDED"]);
    }
    checkout.assert_free();
    recorded.host.join().unwrap();
}

// Checks 3 and 4.
#[tokio::test]
async fn a_failed_prerequisite_starts_nothing_after_it() {
    let recorded = recorded();
    let mut checkout = Checkout::with_gates("exit 9");
    let mut run = checkout.gate("after-bad");

    let bad = checkout.step(&mut run, &recorded.client).await;
    assert_eq!(bad.status, OperationStatus::Failed, "{bad:?}");
    assert_eq!(exit_code(&bad), Some(3));
    assert_eq!(run.state(), RunState::Failed);
    assert_eq!(waited_for(&run.states()[1]), Some("bad"));
    assert!(run.next_step().is_none());
    until_ready(&recorded.client).await;
    let refused = checkout.start(&mut run, &recorded.client);
    assert!(
        matches!(refused, Err(StartRefusal::Finished)),
        "{:?}",
        refused.err()
    );
    assert_eq!(checkout.ran(), "bad\n");
    assert_eq!(recorded.operations(), 1);
    checkout.assert_free();
    recorded.host.join().unwrap();
}

// Check 5.
#[test]
fn a_gate_that_cannot_be_run_is_refused_by_name() {
    let checkout = Checkout::with_gates("exit 9");
    let plan = |name: &str| checkout.plan(ValidationTarget::Gate(name.into()));
    assert!(matches!(plan("absent"), Err(ValidationError::UnknownGate(name)) if name == "absent"));
    for (asked, named) in [
        ("odd", "odd"),
        ("needs-odd", "odd"),
        ("prefixed", "prefixed"),
        ("other-runner", "other-runner"),
    ] {
        match plan(asked) {
            Err(ValidationError::Unsupported { gate, .. }) => assert_eq!(gate, named),
            other => panic!("{asked}: {other:?}"),
        }
    }
    let text = plan("odd").unwrap_err().to_string();
    assert!(text.contains("`cargo test`"), "{text}");
    // A script that the package does not have, or that is no script name, is
    // found before the gates before it are asked for.
    for (asked, absent) in [
        ("typo", "validate:absent"),
        ("option", "--silent"),
        ("number", "number-script"),
    ] {
        match plan(asked) {
            Err(ValidationError::NoScript { gate, script }) => {
                assert_eq!((gate.as_str(), script.as_str()), (asked, absent));
            }
            other => panic!("{asked}: {other:?}"),
        }
    }

    let gates = checkout.root.join("gates.toml");
    let cycle = "[[gate]]\nname = \"a\"\ncommand = \"npm\"\ndepends_on = [\"b\"]\n\
                 [[gate]]\nname = \"b\"\ncommand = \"npm\"\ndepends_on = [\"a\"]\n";
    for unusable in [cycle, "[[gate]\nname = "] {
        write(&gates, unusable);
        assert!(matches!(plan("a"), Err(ValidationError::Definitions(_))));
    }
    // A name from the file cannot bring a line or a direction of its own.
    let forged = "[[gate]]\nname = \"a\"\ncommand = \"npm\"\ndepends_on = [\"b\\nOK\\u202E\"]\n";
    write(&gates, forged);
    let text = plan("a").unwrap_err().to_string();
    assert!(text.contains("OK"), "{text}");
    assert!(!text.contains(['\n', '\u{202e}']), "{text:?}");
    // Nor can the name of a gate that would run, which is shown with results.
    let forged = "[[gate]]\nname = \"a\\nSUCCEEDED\\u202E\"\ncommand = \"npm\"\n\
                  args = [\"run\", \"validate:first\"]\n";
    write(&gates, forged);
    let asked = checkout.plan(ValidationTarget::Gate("a\nSUCCEEDED\u{202e}".into()));
    let text = match asked {
        Err(error @ ValidationError::Definitions(_)) => error.to_string(),
        other => panic!("{other:?}"),
    };
    assert!(!text.contains(['\n', '\u{202e}']), "{text:?}");
    // A package.json that is no regular file is refused and never waited for.
    #[cfg(unix)]
    {
        let package = checkout.root.join("package.json");
        let kept = std::fs::read(&package).unwrap();
        std::fs::remove_file(&package).unwrap();
        let made = std::process::Command::new("mkfifo").arg(&package).status();
        assert!(made.unwrap().success());
        let full = checkout.plan(ValidationTarget::Full);
        assert!(
            matches!(full, Err(ValidationError::Definitions(_))),
            "{full:?}"
        );
        std::fs::remove_file(&package).unwrap();
        std::fs::write(&package, kept).unwrap();
    }
    // Without gates.toml the gates are the package's own validate scripts.
    std::fs::remove_file(&gates).unwrap();
    let names: Vec<String> = gate_definitions(&checkout.session)
        .unwrap()
        .into_iter()
        .map(|gate| gate.name)
        .collect();
    assert_eq!(
        names,
        [
            "validate:bad",
            "validate:first",
            "validate:second",
            "validate:slow"
        ]
    );
    assert_eq!(plan("validate:first").unwrap().steps().len(), 1);
    write(&checkout.root.join("package.json"), "{\"scripts\": ");
    assert!(matches!(
        gate_definitions(&checkout.session),
        Err(ValidationError::Definitions(_))
    ));
    assert!(matches!(
        ValidationPlan::observe(&SourceSession::new(), ValidationTarget::Full),
        Err(ValidationError::NoSource)
    ));
}

// Checks 6 and 12.
#[tokio::test]
async fn nothing_starts_without_an_approval() {
    let recorded = recorded();
    let mut checkout = Checkout::new("npm run validate:first");
    let mut run = checkout.gate("validate:first");

    let prompt = checkout.question(&run);
    for effect in [
        DeclaredEffect::MayWriteCheckout,
        DeclaredEffect::MayUseNetwork,
    ] {
        assert!(prompt.effects().contains(&effect), "{effect} is disclosed");
    }
    assert_eq!(*prompt.reason(), TrustReason::NotTrusted);
    drop(prompt);

    let refused = checkout.start(&mut run, &recorded.client);
    assert!(
        matches!(
            refused,
            Err(StartRefusal::Trust(TrustRefusal::TrustRequired(_)))
        ),
        "{:?}",
        refused.err()
    );
    assert_eq!(checkout.ran(), "");
    assert_eq!(recorded.operations(), 0);
    assert_eq!(run.state(), RunState::Unfinished);
    // The refusal changed nothing: the same step still runs once it is trusted.
    let result = checkout.step(&mut run, &recorded.client).await;
    assert_eq!(result.status, OperationStatus::Succeeded, "{result:?}");
    // And that approval was for one launch.
    let mut again = checkout.gate("validate:first");
    until_ready(&recorded.client).await;
    let refused = checkout.start(&mut again, &recorded.client);
    assert!(
        matches!(refused, Err(StartRefusal::Trust(_))),
        "{:?}",
        refused.err()
    );
    assert_eq!(checkout.ran(), "first\n");
    checkout.assert_free();
    recorded.host.join().unwrap();
}

// Check 7.
#[tokio::test]
async fn a_script_that_changed_after_the_approval_does_not_start() {
    let recorded = recorded();
    let mut checkout = Checkout::new("npm run validate:first");
    let mut run = checkout.gate("validate:first");
    checkout.approve(&run);
    write(
        &checkout.root.join("scripts/mark.mjs"),
        "process.exit(0);\n",
    );

    let Err(StartRefusal::Trust(TrustRefusal::TrustRequired(prompt))) =
        checkout.start(&mut run, &recorded.client)
    else {
        panic!("a changed script was started");
    };
    let changed = InventoryChange::Changed("scripts/mark.mjs".into());
    assert_eq!(*prompt.reason(), TrustReason::Changed(vec![changed]));
    assert_eq!(checkout.ran(), "");
    assert_eq!(recorded.operations(), 0);
    checkout.assert_free();
    recorded.host.join().unwrap();
}

// Check 8.
#[tokio::test]
async fn a_missing_node_is_refused_with_its_correction() {
    let recorded = recorded();
    let mut checkout = Checkout::new("npm run validate:first");
    let empty = checkout.temp.path().join("empty");
    std::fs::create_dir(&empty).unwrap();
    checkout.search = HelperSearch::new(Some(empty.into_os_string()));
    let mut run = checkout.gate("validate:first");

    for refusal in [
        checkout.review(&run).unwrap_err(),
        checkout.start(&mut run, &recorded.client).err().unwrap(),
    ] {
        assert!(
            matches!(refusal, StartRefusal::Trust(TrustRefusal::Unestablished(_))),
            "{refusal:?}"
        );
        let text = refusal.to_string();
        assert!(text.contains("Node") && text.contains("PATH"), "{text}");
    }
    assert_eq!(checkout.ran(), "");
    checkout.assert_free();
    recorded.host.join().unwrap();
}

// Check 9.
#[tokio::test]
async fn a_start_that_cannot_be_recorded_does_not_use_the_approval_up() {
    let (plain, unrecorded) = EngineHost::start().unwrap();
    let mut checkout = Checkout::new("npm run validate:first");
    let mut run = checkout.gate("validate:first");
    checkout.approve(&run);

    let refused = checkout.start(&mut run, &unrecorded);
    assert!(
        matches!(refused, Err(StartRefusal::Evidence(_))),
        "{:?}",
        refused.err()
    );
    plain.join().unwrap();
    assert_eq!(checkout.ran(), "");

    // The approval is still there for a host that can record.
    let recorded = recorded();
    until_ready(&recorded.client).await;
    let started = checkout.start(&mut run, &recorded.client).unwrap();
    let outcome = within(started.ticket.wait()).await.unwrap();
    let result = run.finish(&mut checkout.session, &outcome).unwrap();
    assert_eq!(result.status, OperationStatus::Succeeded, "{result:?}");
    assert_eq!(result.operation, Some(started.operation));
    assert_eq!(checkout.ran(), "first\n");

    // While that end is being saved, or right after, a next start is refused
    // or admitted, and never without a trust question.
    let mut next = checkout.gate("validate:first");
    let refused = checkout.start(&mut next, &recorded.client);
    assert!(
        matches!(
            refused,
            Err(StartRefusal::Evidence(_) | StartRefusal::Trust(_))
        ),
        "{:?}",
        refused.err()
    );
    checkout.assert_free();
    recorded.host.join().unwrap();
}

// Check 10.
#[tokio::test]
async fn a_start_that_the_journal_cannot_save_runs_nothing() {
    let recorded = recorded();
    let mut checkout = Checkout::with_gates("exit 9");
    let mut run = checkout.gate("second");
    until_ready(&recorded.client).await;
    checkout.approve(&run);

    recorded.db.execute_batch("BEGIN IMMEDIATE;").unwrap();
    let started = checkout.start(&mut run, &recorded.client).unwrap();
    let request = started.ticket.id();
    let outcome = within(started.ticket.wait()).await.unwrap();
    recorded.db.execute_batch("ROLLBACK;").unwrap();
    assert!(within(started.output.streams()).await.is_none());

    let result = run.finish(&mut checkout.session, &outcome).unwrap();
    assert_eq!(result.status, OperationStatus::Failed, "{result:?}");
    assert!(result.facts.is_none());
    let reason = result.reason.as_deref().unwrap();
    assert!(reason.contains("database is locked"), "{reason}");
    assert_eq!(
        recorded.client.audit(request),
        Ok(AuditPersistenceStatus::NotRecorded)
    );
    assert_eq!(checkout.ran(), "", "nothing ran without a saved start");
    assert_eq!(run.state(), RunState::Failed);
    assert_eq!(waited_for(&run.states()[1]), Some("first"));
    assert_eq!(recorded.operations(), 0);
    checkout.assert_free();
    recorded.host.join().unwrap();
}

// Checks 11 and 12.
#[tokio::test]
async fn a_cancelled_gate_is_no_success_and_starts_nothing_after_it() {
    let recorded = recorded();
    let mut checkout = Checkout::with_gates("exit 9");
    let mut run = checkout.gate("after-slow");
    until_ready(&recorded.client).await;
    checkout.approve(&run);
    let started = checkout.start(&mut run, &recorded.client).unwrap();
    assert!(matches!(run.states()[0], StepState::Running { .. }));
    assert!(run.next_step().is_none(), "one step at a time");
    assert!(matches!(
        checkout.start(&mut run, &recorded.client),
        Err(StartRefusal::Active)
    ));
    assert!(matches!(run.abandon("no"), Err(StartRefusal::Active)));

    until_ran(&checkout, "slow\n").await;
    recorded.client.cancel(started.ticket.id()).unwrap();
    let outcome = within(started.ticket.wait()).await.unwrap();
    let result = run.finish(&mut checkout.session, &outcome).unwrap();
    // A stop counts as a cancel only with a verified cleanup, which Unix cannot
    // give before task 2.2.
    let expected = if cfg!(windows) {
        OperationStatus::Cancelled
    } else {
        OperationStatus::Failed
    };
    assert_eq!(result.status, expected, "{result:?}");
    assert!(result.cancellation_requested);
    let facts = result.facts.as_ref().unwrap();
    assert_eq!(facts.stop_reason, Some(StopReason::Requested));
    assert_eq!(facts.descendant_cleanup_verified, cfg!(windows));
    assert_eq!(run.state(), RunState::Failed);
    assert_eq!(waited_for(&run.states()[1]), Some("slow"));
    assert_eq!(checkout.ran(), "slow\n");
    checkout.assert_free();
    recorded.host.join().unwrap();
}

// Check 11.
#[tokio::test]
async fn a_gate_that_runs_into_its_time_limit_is_no_success() {
    let recorded = recorded();
    let mut checkout = Checkout::with_gates("exit 9");
    let mut run = checkout.gate("limited");
    assert_eq!(run.plan().steps()[0].timeout, Duration::from_secs(2));

    let result = checkout.step(&mut run, &recorded.client).await;
    let expected = if cfg!(windows) {
        OperationStatus::TimedOut
    } else {
        OperationStatus::Failed
    };
    assert_eq!(result.status, expected, "{result:?}");
    assert!(!result.cancellation_requested);
    let facts = result.facts.as_ref().unwrap();
    assert_eq!(facts.stop_reason, Some(StopReason::Timeout));
    assert_eq!(run.state(), RunState::Failed);
    checkout.assert_free();
    recorded.host.join().unwrap();
}

// Checks 12 and 13.
#[tokio::test]
async fn a_result_of_another_request_and_a_lost_answer_never_succeed() {
    let recorded = recorded();
    let mut checkout = Checkout::with_gates("exit 9");

    // An outcome to offer to the wrong step.
    let mut done = checkout.gate("first");
    until_ready(&recorded.client).await;
    checkout.approve(&done);
    let started = checkout.start(&mut done, &recorded.client).unwrap();
    let other: Arc<ReportOutcome> = within(started.ticket.wait()).await.unwrap();
    assert_eq!(
        done.finish(&mut checkout.session, &other).unwrap().status,
        OperationStatus::Succeeded
    );
    assert_eq!(
        done.finish(&mut checkout.session, &other).unwrap_err(),
        NotThisStep
    );
    assert_eq!(
        done.lost(&mut checkout.session).unwrap_err(),
        NotLost::NoRunningStep
    );
    assert_eq!(done.state(), RunState::Succeeded);

    let mut run = checkout.gate("after-slow");
    until_ready(&recorded.client).await;
    checkout.approve(&run);
    let started = checkout.start(&mut run, &recorded.client).unwrap();
    assert_eq!(
        run.finish(&mut checkout.session, &other).unwrap_err(),
        NotThisStep
    );
    assert!(matches!(run.states()[0], StepState::Running { .. }));
    assert_eq!(run.state(), RunState::Unfinished);

    // While the host runs, the step may still be running: it is not lost,
    // and its checkout stays held.
    until_ran(&checkout, "slow").await;
    assert_eq!(
        run.lost(&mut checkout.session).unwrap_err(),
        NotLost::StillRunning
    );
    assert!(matches!(run.states()[0], StepState::Running { .. }));
    let other_checkout = checkout.other();
    assert!(matches!(
        checkout.session.select(&other_checkout),
        Err(SessionError::Busy)
    ));

    // The host ends. What it saw of the step is what the step gets, and a
    // step that was stopped is no success.
    within(
        recorded
            .host
            .request_shutdown(ShutdownChoice::Cancel)
            .wait(),
    )
    .await
    .unwrap();
    let result = run.lost(&mut checkout.session).unwrap();
    assert_ne!(result.status, OperationStatus::Succeeded, "{result:?}");
    // The process was seen to end, so this is its end and not a guess.
    assert_ne!(result.status, OperationStatus::Interrupted, "{result:?}");
    assert!(result.facts.is_some(), "{result:?}");
    assert_eq!(result.operation, Some(started.operation));
    assert_eq!(run.state(), RunState::Failed);
    assert_eq!(waited_for(&run.states()[1]), Some("slow"));
    checkout.assert_free();

    // A step that is given up is a failure with its reason.
    let mut given_up = ValidationRun::new(run.plan().clone());
    given_up
        .abandon("the trust question was dismissed")
        .unwrap();
    assert_eq!(given_up.state(), RunState::Failed);
    let StepState::Ended(result) = &given_up.states()[0] else {
        panic!("{:?}", given_up.states()[0]);
    };
    assert_eq!(
        (result.status, result.operation),
        (OperationStatus::Failed, None)
    );
    assert_eq!(
        result.reason.as_deref(),
        Some("the trust question was dismissed")
    );
    assert!(matches!(
        given_up.abandon("again"),
        Err(StartRefusal::Finished)
    ));

    recorded.client.cancel(started.ticket.id()).unwrap();
    within(started.ticket.wait()).await.unwrap();
    recorded.host.join().unwrap();
}

// A plan is for the checkout that was selected when it was made.
#[tokio::test]
async fn a_plan_for_another_checkout_starts_nothing() {
    let recorded = recorded();
    let mut checkout = Checkout::new("npm run validate:first");
    let mut run = checkout.gate("validate:first");
    checkout.approve(&run);
    checkout.assert_free();

    assert!(matches!(
        checkout.review(&run),
        Err(StartRefusal::StaleContext)
    ));
    until_ready(&recorded.client).await;
    assert!(matches!(
        checkout.start(&mut run, &recorded.client),
        Err(StartRefusal::StaleContext)
    ));
    assert_eq!(checkout.ran(), "");
    recorded.host.join().unwrap();
}

// Decision D-10: a step runs only what its gate names when it starts.
#[tokio::test]
async fn definitions_that_changed_after_the_plan_start_nothing() {
    let recorded = recorded();
    let mut checkout = Checkout::with_gates("exit 9");
    let gates = checkout.root.join("gates.toml");
    let mut run = checkout.gate("second");
    assert_eq!(
        checkout.step(&mut run, &recorded.client).await.gate,
        "first"
    );
    until_ready(&recorded.client).await;
    checkout.approve(&run);

    for changed in [
        // The gate now names another script, has another limit, or is gone.
        GATES.replace("validate:second\"]", "validate:first\"]"),
        GATES.replace("name = \"second\"", "name = \"second\"\ntimeout_secs = 7"),
        GATES.replace("name = \"second\"", "name = \"renamed\""),
        "[[gate]\nname = ".into(),
    ] {
        assert_ne!(changed, GATES);
        write(&gates, &changed);
        let refusals = [
            checkout.review(&run).unwrap_err(),
            checkout.start(&mut run, &recorded.client).err().unwrap(),
        ];
        for refusal in refusals {
            assert!(
                matches!(
                    refusal,
                    StartRefusal::PlanChanged | StartRefusal::Definitions(_)
                ),
                "{refusal:?}"
            );
        }
    }
    assert_eq!(checkout.ran(), "first\n");
    assert!(matches!(run.states()[1], StepState::Waiting));

    // The same definitions again: the approval was not used up.
    write(&gates, GATES);
    let started = checkout.start(&mut run, &recorded.client).unwrap();
    let outcome = within(started.ticket.wait()).await.unwrap();
    let result = run.finish(&mut checkout.session, &outcome).unwrap();
    assert_eq!(result.status, OperationStatus::Succeeded, "{result:?}");
    assert_eq!(run.state(), RunState::Succeeded);
    checkout.assert_free();
    recorded.host.join().unwrap();
}

// Decision D-11: the host keeps few requests. A start that it cannot take is
// refused before the approval is used, and ended steps give their place back.
#[tokio::test]
async fn a_host_without_room_keeps_the_approval_and_released_steps_make_room() {
    let recorded = recorded();
    let mut checkout = Checkout::with_gates("exit 9");

    // Within one run, a start releases the steps that ended before it.
    let mut two = checkout.gate("second");
    let first = checkout.step(&mut two, &recorded.client).await;
    let first = first.request.unwrap();
    assert!(recorded.client.audit(first).is_ok());
    checkout.step(&mut two, &recorded.client).await;
    assert!(matches!(
        recorded.client.audit(first),
        Err(EngineError::UnknownRequest(_))
    ));

    // Runs that nobody releases fill the host.
    let mut kept = vec![two];
    let refused = loop {
        let mut run = checkout.gate("first");
        until_ready(&recorded.client).await;
        checkout.approve(&run);
        match checkout.start(&mut run, &recorded.client) {
            Ok(started) => {
                let outcome = within(started.ticket.wait()).await.unwrap();
                run.finish(&mut checkout.session, &outcome).unwrap();
                kept.push(run);
                assert!(kept.len() < 100, "the host never refused");
            }
            Err(refusal) => break (run, refusal),
        }
    };
    let (mut run, refusal) = refused;
    assert!(
        matches!(refusal, StartRefusal::Engine(EngineError::Busy)),
        "{refusal:?}"
    );
    let ran = checkout.ran();
    // Nothing ran, nothing is held, and the approval is still there.
    assert!(matches!(run.states()[0], StepState::Waiting));
    checkout.review(&run).expect("the approval was not used up");

    for ended in &kept {
        ended.release_saved();
    }
    let started = checkout.start(&mut run, &recorded.client).unwrap();
    let outcome = within(started.ticket.wait()).await.unwrap();
    let result = run.finish(&mut checkout.session, &outcome).unwrap();
    assert_eq!(result.status, OperationStatus::Succeeded, "{result:?}");
    assert_eq!(checkout.ran(), format!("{ran}first\n"));
    checkout.assert_free();
    recorded.host.join().unwrap();
}

// Decision D-11: a step whose end is not saved keeps its place, so its audit
// can still be asked.
#[tokio::test]
async fn a_step_whose_end_is_not_saved_is_not_released() {
    let recorded = recorded();
    let mut checkout = Checkout::with_gates("exit 9");
    let mut run = checkout.gate("slow");
    until_ready(&recorded.client).await;
    checkout.approve(&run);
    let started = checkout.start(&mut run, &recorded.client).unwrap();
    let request = started.ticket.id();
    // The script runs, so its start is saved, and it does not end by itself.
    until_ran(&checkout, "slow").await;

    // The end cannot be saved while another writer holds the file.
    recorded.db.execute_batch("BEGIN IMMEDIATE;").unwrap();
    recorded.client.cancel(request).unwrap();
    let outcome = within(started.ticket.wait()).await.unwrap();
    let result = run.finish(&mut checkout.session, &outcome).unwrap();
    assert_ne!(result.status, OperationStatus::Succeeded, "{result:?}");
    let mut feed = recorded.client.evidence_changes();
    within(async { while !matches!(feed.next().await, Some(EvidenceState::Unsaved { .. })) {} })
        .await;
    assert_eq!(run.release_saved(), Vec::new(), "nothing is released");
    assert_eq!(
        recorded.client.audit(request),
        Ok(AuditPersistenceStatus::Failed)
    );

    recorded.db.execute_batch("ROLLBACK;").unwrap();
    assert!(recorded.client.retry_evidence());
    until_ready(&recorded.client).await;
    assert_eq!(
        recorded.client.audit(request),
        Ok(AuditPersistenceStatus::Durable)
    );
    // The release says what it read, which nobody can ask afterwards.
    assert_eq!(
        run.release_saved(),
        vec![(request, AuditPersistenceStatus::Durable)]
    );
    assert!(matches!(
        recorded.client.audit(request),
        Err(EngineError::UnknownRequest(_))
    ));
    assert_eq!(run.release_saved(), Vec::new(), "released once");
    checkout.assert_free();
    recorded.host.join().unwrap();
}

// Decision D-12: an answer that was released unread leaves a step that nobody
// saw end. It is given up, never counted as a success, and frees the checkout.
#[tokio::test]
async fn a_step_whose_answer_was_released_unread_is_interrupted() {
    let recorded = recorded();
    let mut checkout = Checkout::with_gates("exit 9");
    let mut run = checkout.gate("second");
    until_ready(&recorded.client).await;
    checkout.approve(&run);
    let started = checkout.start(&mut run, &recorded.client).unwrap();
    let request = started.ticket.id();
    within(started.ticket.wait()).await.unwrap();
    until_ready(&recorded.client).await;
    recorded.client.release(request).unwrap();

    let result = run.lost(&mut checkout.session).unwrap();
    assert_eq!(result.status, OperationStatus::Interrupted, "{result:?}");
    assert_eq!(result.operation, Some(started.operation));
    assert!(result.facts.is_none() && result.reason.is_some());
    assert_eq!(run.state(), RunState::Failed);
    assert_eq!(waited_for(&run.states()[1]), Some("first"));
    assert_eq!(checkout.ran(), "first\n");
    assert_eq!(
        run.lost(&mut checkout.session).unwrap_err(),
        NotLost::NoRunningStep
    );
    checkout.assert_free();
    recorded.host.join().unwrap();
}
