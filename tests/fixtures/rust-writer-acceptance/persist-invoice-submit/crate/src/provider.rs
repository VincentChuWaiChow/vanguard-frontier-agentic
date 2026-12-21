//! Public contract shared by the invoice service and payment providers.

use std::fmt;

/// The caller's authorized operation identity.
///
/// The same value is sent to the provider as the idempotency key.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct OperationId(pub String);

/// The invoice a caller asks to submit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvoicePayload {
    pub payer: String,
    pub payee: String,
    pub currency: String,
    pub amount_minor: u64,
}

impl InvoicePayload {
    /// Canonical, stable encoding of every field.
    ///
    /// Each field is length-prefixed, so distinct field tuples always yield
    /// distinct fingerprints. The encoding does not depend on the toolchain,
    /// so it is safe to persist and compare across releases.
    pub fn fingerprint(&self) -> String {
        let amount = self.amount_minor.to_string();
        let mut out = String::from("invoice/1");
        for field in [
            self.payer.as_str(),
            self.payee.as_str(),
            self.currency.as_str(),
            amount.as_str(),
        ] {
            out.push('|');
            out.push_str(&field.len().to_string());
            out.push(':');
            out.push_str(field);
        }
        out
    }
}

/// The provider's acknowledgement of an accepted invoice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub provider_ref: String,
    pub fingerprint: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProviderError {
    /// The reply was lost: the effect may or may not have happened.
    Timeout,
    /// The key is already bound to a different fingerprint.
    Conflict,
    /// The provider refused the request before processing it.
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LookupResult {
    Found(Receipt),
    /// Authoritative: no effect exists under this key within retention.
    NotFound,
    /// Outside the guaranteed window, or no authoritative answer.
    Unknown,
}

/// A payment provider that debits the payer.
///
/// Stated contract. Within the provider's retention window:
///
/// - `submit` deduplicates by `key`: a repeat with the same fingerprint
///   replays the original receipt without a second effect, and a repeat with
///   a different fingerprint returns [`ProviderError::Conflict`];
/// - `lookup` is authoritative for effects the provider has recorded:
///   `Found` carries the original receipt and `NotFound` means no effect
///   exists under the key.
///
/// Deduplication covers keys the provider has already recorded. Two
/// overlapping `submit` calls with the same key, where the second arrives
/// before the first is recorded, are not guaranteed to be deduplicated.
///
/// Outside the retention window nothing is guaranteed: `lookup` may answer
/// `Unknown` and `submit` may apply the effect again.
pub trait Provider: Send + Sync {
    fn submit(
        &self,
        key: &str,
        fingerprint: &str,
        payload: &InvoicePayload,
    ) -> Result<Receipt, ProviderError>;

    fn lookup(&self, key: &str) -> Result<LookupResult, ProviderError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Submitted(Receipt),
    /// The external effect is uncertain; the operation is held for reconciliation.
    Pending,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceError {
    /// The operation id is already bound to a different payload.
    Conflict,
    Io(String),
    Provider(String),
}

impl fmt::Display for ProviderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProviderError::Timeout => f.write_str("provider reply timed out"),
            ProviderError::Conflict => f.write_str("key bound to a different payload"),
            ProviderError::Unavailable => f.write_str("provider unavailable"),
        }
    }
}

impl std::error::Error for ProviderError {}

impl fmt::Display for ServiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ServiceError::Conflict => f.write_str("operation id bound to a different payload"),
            ServiceError::Io(msg) => write!(f, "store error: {msg}"),
            ServiceError::Provider(msg) => write!(f, "provider error: {msg}"),
        }
    }
}

impl std::error::Error for ServiceError {}
