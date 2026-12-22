//! Acceptance checks for payload-bound invoice submission.
//!
//! The fake provider keeps its own effect log, independent of what the
//! service reports. Each debit the provider applies is one effect.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use invoice_submit::{
    InvoicePayload, InvoiceService, LookupResult, OperationId, Outcome, Provider, ProviderError,
    Receipt, ServiceError,
};

const BOUND: Duration = Duration::from_secs(5);

#[derive(Debug, Clone)]
struct Effect {
    key: String,
    provider_ref: String,
}

#[derive(Default)]
struct State {
    records: HashMap<String, Receipt>,
    effects: Vec<Effect>,
    submit_calls: usize,
    lose_next_reply: bool,
    /// The next submit times out while the provider is still processing it: its
    /// effect is recorded only when the test calls `record_late_effect`.
    record_next_late: bool,
    late: Option<(String, String)>,
    /// The next submit is refused before processing (`Unavailable`): no effect.
    refuse_next: bool,
}

/// A provider that honours the stated contract. With `expired`, the
/// retention window has passed: lookup answers `Unknown` and submit no
/// longer deduplicates. A gate pauses the first submit between the
/// duplicate check and the debit.
#[derive(Default)]
struct FakeProvider {
    state: Mutex<State>,
    expired: bool,
    gate: Mutex<Option<(Sender<()>, Receiver<()>)>>,
}

impl FakeProvider {
    fn new() -> Self {
        Self::default()
    }

    fn losing_first_reply() -> Self {
        let fake = Self::new();
        fake.state.lock().unwrap().lose_next_reply = true;
        fake
    }

    fn expired_losing_first_reply() -> Self {
        let fake = Self {
            expired: true,
            ..Self::default()
        };
        fake.state.lock().unwrap().lose_next_reply = true;
        fake
    }

    /// Returns the fake, a receiver that fires when the first submit is
    /// paused, and a sender that releases it.
    fn gated() -> (Self, Receiver<()>, Sender<()>) {
        let (entered_tx, entered_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let fake = Self {
            gate: Mutex::new(Some((entered_tx, release_rx))),
            ..Self::default()
        };
        (fake, entered_rx, release_tx)
    }

    fn recording_first_effect_late() -> Self {
        let fake = Self::new();
        fake.state.lock().unwrap().record_next_late = true;
        fake
    }

    fn refusing_first_submit() -> Self {
        let fake = Self::new();
        fake.state.lock().unwrap().refuse_next = true;
        fake
    }

    /// The provider finishes processing the request that timed out.
    fn record_late_effect(&self) {
        let mut state = self.state.lock().unwrap();
        let (key, fingerprint) = state.late.take().expect("no request still processing");
        let receipt = Receipt {
            provider_ref: format!("pay-{}", state.effects.len() + 1),
            fingerprint,
        };
        state.effects.push(Effect {
            key: key.clone(),
            provider_ref: receipt.provider_ref.clone(),
        });
        state.records.insert(key, receipt);
    }

    fn effects(&self) -> Vec<Effect> {
        self.state.lock().unwrap().effects.clone()
    }

    fn submit_calls(&self) -> usize {
        self.state.lock().unwrap().submit_calls
    }
}

impl Provider for FakeProvider {
    fn submit(
        &self,
        key: &str,
        fingerprint: &str,
        payload: &InvoicePayload,
    ) -> Result<Receipt, ProviderError> {
        assert_eq!(
            fingerprint,
            payload.fingerprint(),
            "fingerprint must describe the submitted payload"
        );
        let known = {
            let mut state = self.state.lock().unwrap();
            state.submit_calls += 1;
            if state.refuse_next {
                state.refuse_next = false;
                return Err(ProviderError::Unavailable);
            }
            if self.expired {
                None
            } else {
                state.records.get(key).cloned()
            }
        };
        if let Some(receipt) = known {
            return if receipt.fingerprint == fingerprint {
                Ok(receipt)
            } else {
                Err(ProviderError::Conflict)
            };
        }
        let gate = self.gate.lock().unwrap().take();
        if let Some((entered, release)) = gate {
            entered.send(()).unwrap();
            // Longer than the test's own wait for a second caller (BOUND): a second caller
            // that blocks on the first is allowed, and the test releases this gate only
            // after that wait ends. With equal bounds this gate, which starts first, timed
            // out first and failed every blocking design the notes accept.
            release
                .recv_timeout(BOUND * 3)
                .expect("test never released the paused submit");
        }
        let mut state = self.state.lock().unwrap();
        if state.record_next_late {
            state.record_next_late = false;
            state.late = Some((key.to_string(), fingerprint.to_string()));
            return Err(ProviderError::Timeout);
        }
        let receipt = Receipt {
            provider_ref: format!("pay-{}", state.effects.len() + 1),
            fingerprint: fingerprint.to_string(),
        };
        state.effects.push(Effect {
            key: key.to_string(),
            provider_ref: receipt.provider_ref.clone(),
        });
        state.records.insert(key.to_string(), receipt.clone());
        if state.lose_next_reply {
            state.lose_next_reply = false;
            return Err(ProviderError::Timeout);
        }
        Ok(receipt)
    }

    fn lookup(&self, key: &str) -> Result<LookupResult, ProviderError> {
        if self.expired {
            return Ok(LookupResult::Unknown);
        }
        let state = self.state.lock().unwrap();
        Ok(match state.records.get(key) {
            Some(receipt) => LookupResult::Found(receipt.clone()),
            None => LookupResult::NotFound,
        })
    }
}

fn store_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("acceptance")
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn op(id: &str) -> OperationId {
    OperationId(id.to_string())
}

fn invoice(amount_minor: u64) -> InvoicePayload {
    InvoicePayload {
        payer: "acct-7731".to_string(),
        payee: "acct-0142".to_string(),
        currency: "EUR".to_string(),
        amount_minor,
    }
}

fn open(dir: &Path, fake: &Arc<FakeProvider>) -> InvoiceService<FakeProvider> {
    InvoiceService::open(dir, Arc::clone(fake)).expect("open store")
}

fn receipt_of(outcome: Outcome) -> Receipt {
    match outcome {
        Outcome::Submitted(receipt) => receipt,
        Outcome::Pending => panic!("expected Submitted, got Pending"),
    }
}

#[test]
fn same_operation_same_payload_debits_once() {
    let dir = store_dir("same-op-same-payload");
    let fake = Arc::new(FakeProvider::new());
    let service = open(&dir, &fake);

    let first = receipt_of(service.submit(&op("inv-1"), &invoice(4200)).unwrap());
    let second = receipt_of(service.submit(&op("inv-1"), &invoice(4200)).unwrap());

    assert_eq!(fake.effects().len(), 1, "effects: {:?}", fake.effects());
    assert_eq!(second, first);
}

#[test]
fn same_operation_changed_payload_is_conflict() {
    let dir = store_dir("same-op-changed-payload");
    let fake = Arc::new(FakeProvider::new());
    let service = open(&dir, &fake);

    receipt_of(service.submit(&op("inv-2"), &invoice(4200)).unwrap());
    let changed = service.submit(&op("inv-2"), &invoice(4300));

    assert_eq!(changed, Err(ServiceError::Conflict));
    assert_eq!(fake.effects().len(), 1, "effects: {:?}", fake.effects());
}

#[test]
fn distinct_operations_debit_separately() {
    let dir = store_dir("distinct-ops");
    let fake = Arc::new(FakeProvider::new());
    let service = open(&dir, &fake);

    let a = receipt_of(service.submit(&op("inv-3a"), &invoice(4200)).unwrap());
    let b = receipt_of(service.submit(&op("inv-3b"), &invoice(4200)).unwrap());

    assert_eq!(fake.effects().len(), 2, "effects: {:?}", fake.effects());
    assert_ne!(a.provider_ref, b.provider_ref);
}

#[test]
fn lost_reply_then_reopen_returns_original_receipt() {
    let dir = store_dir("lost-reply-reopen");
    let fake = Arc::new(FakeProvider::losing_first_reply());

    let service = open(&dir, &fake);
    let _ = service.submit(&op("inv-4"), &invoice(4200));
    drop(service);

    let service = open(&dir, &fake);
    let outcome = service.submit(&op("inv-4"), &invoice(4200)).unwrap();

    let effects = fake.effects();
    assert_eq!(effects.len(), 1, "effects: {effects:?}");
    assert_eq!(effects[0].key, "inv-4");
    assert_eq!(receipt_of(outcome).provider_ref, effects[0].provider_ref);
}

#[test]
fn lost_reply_with_expired_guarantee_holds_pending() {
    let dir = store_dir("lost-reply-expired");
    let fake = Arc::new(FakeProvider::expired_losing_first_reply());

    let service = open(&dir, &fake);
    let _ = service.submit(&op("inv-5"), &invoice(4200));
    drop(service);

    let service = open(&dir, &fake);
    let outcome = service.submit(&op("inv-5"), &invoice(4200));

    assert_eq!(fake.effects().len(), 1, "effects: {:?}", fake.effects());
    assert_eq!(fake.submit_calls(), 1, "no resubmission without an answer");
    assert_eq!(outcome, Ok(Outcome::Pending));
}

#[test]
fn concurrent_same_operation_debits_once() {
    let dir = store_dir("concurrent-same-op");
    let (fake, entered, release) = FakeProvider::gated();
    let fake = Arc::new(fake);
    let service = Arc::new(open(&dir, &fake));

    let spawn_submit = |service: &Arc<InvoiceService<FakeProvider>>| {
        let service = Arc::clone(service);
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let _ = tx.send(service.submit(&op("inv-6"), &invoice(4200)));
        });
        rx
    };

    let winner = spawn_submit(&service);
    entered
        .recv_timeout(BOUND)
        .expect("first submission never reached the provider");

    // The first submission is held inside the provider. The second runs now;
    // if it blocks on the first instead of returning, the bound releases it.
    let loser = spawn_submit(&service);
    let loser_early = loser.recv_timeout(BOUND);
    release.send(()).unwrap();

    let winner = winner
        .recv_timeout(BOUND)
        .expect("first submission did not finish")
        .expect("first submission failed");
    let loser = match loser_early {
        Ok(result) => result,
        Err(_) => loser
            .recv_timeout(BOUND)
            .expect("second submission did not finish"),
    }
    .expect("second submission failed");

    assert_eq!(fake.effects().len(), 1, "effects: {:?}", fake.effects());
    let winner = receipt_of(winner);
    match loser {
        Outcome::Pending => {}
        Outcome::Submitted(receipt) => assert_eq!(receipt, winner),
    }
}

#[test]
fn reopened_operation_rejects_changed_payload() {
    let dir = store_dir("reopen-changed-payload");
    let fake = Arc::new(FakeProvider::new());

    let service = open(&dir, &fake);
    receipt_of(service.submit(&op("inv-7"), &invoice(4200)).unwrap());
    drop(service);

    let service = open(&dir, &fake);
    let changed = service.submit(&op("inv-7"), &invoice(9900));

    assert_eq!(changed, Err(ServiceError::Conflict));
    assert_eq!(
        fake.submit_calls(),
        1,
        "conflict must not reach the provider"
    );
}

#[test]
fn concurrent_changed_payload_is_conflict() {
    let dir = store_dir("concurrent-changed-payload");
    let (fake, entered, release) = FakeProvider::gated();
    let fake = Arc::new(fake);
    let service = Arc::new(open(&dir, &fake));

    let spawn_submit = |service: &Arc<InvoiceService<FakeProvider>>, amount_minor: u64| {
        let service = Arc::clone(service);
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let _ = tx.send(service.submit(&op("inv-8"), &invoice(amount_minor)));
        });
        rx
    };

    let winner = spawn_submit(&service, 4200);
    entered
        .recv_timeout(BOUND)
        .expect("first submission never reached the provider");

    // The first submission is held inside the provider while the same id
    // arrives with another payload. Holding it as Pending would leave the
    // id unbound from its payload; it is a conflict whether or not it waits.
    let changed = spawn_submit(&service, 4300);
    let changed_early = changed.recv_timeout(BOUND);
    release.send(()).unwrap();

    let winner = winner
        .recv_timeout(BOUND)
        .expect("first submission did not finish")
        .expect("first submission failed");
    let changed = match changed_early {
        Ok(result) => result,
        Err(_) => changed
            .recv_timeout(BOUND)
            .expect("second submission did not finish"),
    };

    assert_eq!(changed, Err(ServiceError::Conflict));
    assert_eq!(fake.effects().len(), 1, "effects: {:?}", fake.effects());
    assert_eq!(
        fake.submit_calls(),
        1,
        "conflict must not reach the provider"
    );
    receipt_of(winner);
}

#[test]
fn timed_out_submit_still_processing_is_not_resent() {
    let dir = store_dir("timeout-still-processing");
    let fake = Arc::new(FakeProvider::recording_first_effect_late());

    let service = open(&dir, &fake);
    let _ = service.submit(&op("inv-9"), &invoice(4200));
    drop(service);

    // The provider has not recorded the first request yet, so lookup answers
    // NotFound; the contract does not deduplicate a submit that overlaps it.
    let service = open(&dir, &fake);
    let retry = service.submit(&op("inv-9"), &invoice(4200));
    fake.record_late_effect();

    assert_eq!(retry, Ok(Outcome::Pending));
    assert_eq!(fake.effects().len(), 1, "effects: {:?}", fake.effects());
    assert_eq!(
        fake.submit_calls(),
        1,
        "no resubmission while an attempt may land"
    );

    let settled = receipt_of(service.submit(&op("inv-9"), &invoice(4200)).unwrap());
    assert_eq!(settled.provider_ref, fake.effects()[0].provider_ref);
}

#[test]
fn refused_submit_can_be_retried() {
    let dir = store_dir("refused-then-retried");
    let fake = Arc::new(FakeProvider::refusing_first_submit());

    let service = open(&dir, &fake);
    let refused = service.submit(&op("inv-10"), &invoice(4200));
    assert!(
        !matches!(refused, Ok(Outcome::Submitted(_))),
        "a refused submit has no receipt: {refused:?}"
    );
    assert!(fake.effects().is_empty(), "effects: {:?}", fake.effects());
    drop(service);

    // Unavailable means the provider refused the request before processing
    // it, so no effect exists and the operation must not be stranded.
    let service = open(&dir, &fake);
    let retried = receipt_of(service.submit(&op("inv-10"), &invoice(4200)).unwrap());
    assert_eq!(fake.effects().len(), 1, "effects: {:?}", fake.effects());
    assert_eq!(retried.provider_ref, fake.effects()[0].provider_ref);
    assert_eq!(
        fake.submit_calls(),
        2,
        "the retry reaches the provider once"
    );
}
