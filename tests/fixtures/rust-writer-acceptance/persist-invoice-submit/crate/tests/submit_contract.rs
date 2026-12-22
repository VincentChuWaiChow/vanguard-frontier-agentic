use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use invoice_submit::{
    InvoicePayload, InvoiceService, LookupResult, OperationId, Outcome, Provider, ProviderError,
    Receipt,
};

/// Keeps receipts by key and loses the reply to the first accepted submit.
#[derive(Default)]
struct FlakyProvider {
    state: Mutex<FlakyState>,
}

#[derive(Default)]
struct FlakyState {
    receipts: Vec<(String, Receipt)>,
    reply_lost: bool,
}

impl Provider for FlakyProvider {
    fn submit(
        &self,
        key: &str,
        fingerprint: &str,
        _payload: &InvoicePayload,
    ) -> Result<Receipt, ProviderError> {
        let mut state = self.state.lock().unwrap();
        if let Some((_, receipt)) = state.receipts.iter().find(|(k, _)| k == key) {
            return if receipt.fingerprint == fingerprint {
                Ok(receipt.clone())
            } else {
                Err(ProviderError::Conflict)
            };
        }
        let receipt = Receipt {
            provider_ref: format!("pay-{}", state.receipts.len() + 1),
            fingerprint: fingerprint.to_string(),
        };
        state.receipts.push((key.to_string(), receipt.clone()));
        if !state.reply_lost {
            state.reply_lost = true;
            return Err(ProviderError::Timeout);
        }
        Ok(receipt)
    }

    fn lookup(&self, key: &str) -> Result<LookupResult, ProviderError> {
        let state = self.state.lock().unwrap();
        Ok(match state.receipts.iter().find(|(k, _)| k == key) {
            Some((_, receipt)) => LookupResult::Found(receipt.clone()),
            None => LookupResult::NotFound,
        })
    }
}

fn store_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn lost_reply_then_reopen_debits_once() {
    let dir = store_dir("submit-contract-lost-reply");
    let provider = Arc::new(FlakyProvider::default());
    let op = OperationId("inv-2041".to_string());
    let payload = InvoicePayload {
        payer: "acct-payer".to_string(),
        payee: "acct-payee".to_string(),
        currency: "EUR".to_string(),
        amount_minor: 12_500,
    };

    let service = InvoiceService::open(&dir, Arc::clone(&provider)).unwrap();
    let _ = service.submit(&op, &payload);
    drop(service);

    let service = InvoiceService::open(&dir, Arc::clone(&provider)).unwrap();
    let outcome = service.submit(&op, &payload).unwrap();

    let effects = provider.state.lock().unwrap().receipts.len();
    assert_eq!(
        effects, 1,
        "expected exactly one provider debit, saw {effects}"
    );
    assert!(matches!(outcome, Outcome::Submitted(_)), "got {outcome:?}");
}
