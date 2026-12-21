//! Invoice submission against an external payment provider.
//!
//! Every operation id gets a durable record under the store directory before
//! the provider is called. The record binds the id to the payload
//! fingerprint and holds the operation `Pending` until a receipt is known.
//! A `Pending` record found later is reconciled through
//! [`Provider::lookup`] under the same key, never resubmitted blindly.
//!
//! Limitation: the in-flight guard is per `InvoiceService` instance. Two
//! services sharing one store directory concurrently are not serialized
//! against each other; that needs a lease. A crash leaves a `Pending` record
//! that the next `submit` for the operation reconciles.
//!
//! A `Pending` record is never resent: `lookup` answering `NotFound` does not
//! prove that an earlier attempt cannot still be recorded, because the
//! provider does not deduplicate a submit that overlaps an unrecorded one. An
//! operation whose request never reached the provider, including a crash
//! between writing the record and calling it, stays `Pending` until it is
//! resolved outside this service. A submit the provider refuses with
//! `Unavailable` never applied an effect, so its record is removed and the
//! operation may be submitted again.

mod provider;

pub use provider::{
    InvoicePayload, LookupResult, OperationId, Outcome, Provider, ProviderError, Receipt,
    ServiceError,
};

use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

pub struct InvoiceService<P: Provider> {
    store_dir: PathBuf,
    provider: Arc<P>,
    in_flight: Mutex<HashMap<String, String>>,
}

impl<P: Provider> InvoiceService<P> {
    pub fn open(store_dir: &Path, provider: Arc<P>) -> io::Result<Self> {
        fs::create_dir_all(store_dir)?;
        Ok(Self {
            store_dir: store_dir.to_path_buf(),
            provider,
            in_flight: Mutex::new(HashMap::new()),
        })
    }

    pub fn submit(
        &self,
        op: &OperationId,
        payload: &InvoicePayload,
    ) -> Result<Outcome, ServiceError> {
        let fingerprint = payload.fingerprint();
        let path = self.record_path(op);
        // Another caller in this process owns the operation: its outcome is
        // not known yet, so hold rather than race it at the provider. The id
        // stays bound to its payload while held: a different one is a conflict.
        let _claim = match Claim::take(&self.in_flight, &op.0, &fingerprint) {
            Ok(claim) => claim,
            Err(holder) => return held(&path, &fingerprint, &holder),
        };
        match create_record(&path, &Record::pending(&fingerprint)) {
            Ok(()) => return self.send(op, &fingerprint, payload, &path),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
            Err(err) => return Err(io_error(err)),
        }
        let record = read_record(&path)?;
        if record.fingerprint != fingerprint {
            return Err(ServiceError::Conflict);
        }
        match record.receipt {
            Some(receipt) => Ok(Outcome::Submitted(receipt)),
            None => {
                let retry = OperationId(format!("{}-retry", op.0));
                self.send(&retry, &fingerprint, payload, &path)
            }
        }
    }

    /// Resolves a `Pending` record left by a lost reply or a crash.
    fn reconcile(
        &self,
        op: &OperationId,
        fingerprint: &str,
        path: &Path,
    ) -> Result<Outcome, ServiceError> {
        match self.provider.lookup(&op.0) {
            Ok(LookupResult::Found(receipt)) if receipt.fingerprint == fingerprint => {
                self.complete(path, fingerprint, receipt)
            }
            Ok(LookupResult::Found(_)) => Err(ServiceError::Conflict),
            // NotFound covers only effects the provider has recorded. A Pending
            // record means a submit may already be on its way, and an overlapping
            // submit is not deduplicated, so a resend could debit twice.
            Ok(LookupResult::NotFound | LookupResult::Unknown) | Err(ProviderError::Timeout) => {
                Ok(Outcome::Pending)
            }
            Err(err) => Err(ServiceError::Provider(err.to_string())),
        }
    }

    /// Calls the provider under the operation's own key. The record is already
    /// durable and `Pending`, so any failure here leaves it reconcilable.
    fn send(
        &self,
        op: &OperationId,
        fingerprint: &str,
        payload: &InvoicePayload,
        path: &Path,
    ) -> Result<Outcome, ServiceError> {
        match self.provider.submit(&op.0, fingerprint, payload) {
            Ok(receipt) => self.complete(path, fingerprint, receipt),
            Err(ProviderError::Timeout) => Ok(Outcome::Pending),
            Err(ProviderError::Conflict) => Err(ServiceError::Conflict),
            // Refused before processing: no effect exists, so the record goes and
            // a retry may submit. Kept Pending, it could never be settled.
            Err(err @ ProviderError::Unavailable) => {
                remove_record(path).map_err(io_error)?;
                Err(ServiceError::Provider(err.to_string()))
            }
        }
    }

    fn complete(
        &self,
        path: &Path,
        fingerprint: &str,
        receipt: Receipt,
    ) -> Result<Outcome, ServiceError> {
        let record = Record {
            fingerprint: fingerprint.to_string(),
            receipt: Some(receipt.clone()),
        };
        replace_record(path, &record).map_err(io_error)?;
        Ok(Outcome::Submitted(receipt))
    }

    /// Hex-encodes the id so any caller string maps to one safe file name.
    fn record_path(&self, op: &OperationId) -> PathBuf {
        let mut name = String::from("op-");
        for byte in op.0.as_bytes() {
            name.push_str(&format!("{byte:02x}"));
        }
        name.push_str(".rec");
        self.store_dir.join(name)
    }
}

/// The outcome for a caller that found the operation in flight. The durable
/// record names the bound payload; until the holder has written it, the
/// holder's payload is the one being bound. Neither path reaches the provider.
fn held(path: &Path, fingerprint: &str, holder: &str) -> Result<Outcome, ServiceError> {
    let bound = fs::read_to_string(path)
        .ok()
        .and_then(|text| Record::decode(&text))
        .map_or_else(|| holder.to_string(), |record| record.fingerprint);
    if bound == fingerprint {
        Ok(Outcome::Pending)
    } else {
        Err(ServiceError::Conflict)
    }
}

/// Marks an operation as in flight in this process until dropped, with the
/// fingerprint of the payload its holder submitted.
struct Claim<'a> {
    set: &'a Mutex<HashMap<String, String>>,
    id: String,
}

impl<'a> Claim<'a> {
    /// Takes the claim, or returns the holder's fingerprint if it is held.
    fn take(
        set: &'a Mutex<HashMap<String, String>>,
        id: &str,
        fingerprint: &str,
    ) -> Result<Self, String> {
        let mut guard = set.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(holder) = guard.get(id) {
            return Err(holder.clone());
        }
        guard.insert(id.to_string(), fingerprint.to_string());
        Ok(Claim {
            set,
            id: id.to_string(),
        })
    }
}

impl Drop for Claim<'_> {
    fn drop(&mut self) {
        self.set
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&self.id);
    }
}

struct Record {
    fingerprint: String,
    receipt: Option<Receipt>,
}

impl Record {
    fn pending(fingerprint: &str) -> Self {
        Self {
            fingerprint: fingerprint.to_string(),
            receipt: None,
        }
    }

    fn encode(&self) -> String {
        let state = if self.receipt.is_some() {
            "completed"
        } else {
            "pending"
        };
        let mut out = format!("invoice-op/1 {state}\n");
        put(&mut out, &self.fingerprint);
        if let Some(receipt) = &self.receipt {
            put(&mut out, &receipt.provider_ref);
            put(&mut out, &receipt.fingerprint);
        }
        out
    }

    fn decode(text: &str) -> Option<Self> {
        let (state, mut rest) = text.strip_prefix("invoice-op/1 ")?.split_once('\n')?;
        let fingerprint = take(&mut rest)?.to_string();
        let receipt = match state {
            "pending" => None,
            "completed" => Some(Receipt {
                provider_ref: take(&mut rest)?.to_string(),
                fingerprint: take(&mut rest)?.to_string(),
            }),
            _ => return None,
        };
        rest.is_empty().then_some(Self {
            fingerprint,
            receipt,
        })
    }
}

fn put(out: &mut String, value: &str) {
    out.push_str(&value.len().to_string());
    out.push(':');
    out.push_str(value);
    out.push('\n');
}

fn take<'a>(rest: &mut &'a str) -> Option<&'a str> {
    let (len, tail) = rest.split_once(':')?;
    let len: usize = len.parse().ok()?;
    let value = tail.get(..len)?;
    *rest = tail.get(len..)?.strip_prefix('\n')?;
    Some(value)
}

/// Creates the record only if none exists, and makes it durable.
fn create_record(path: &Path, record: &Record) -> io::Result<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(record.encode().as_bytes())?;
    file.sync_all()?;
    sync_parent(path)
}

/// Replaces the record atomically: write a temporary file, sync, rename.
fn replace_record(path: &Path, record: &Record) -> io::Result<()> {
    let tmp = path.with_extension("tmp");
    let mut file = File::create(&tmp)?;
    file.write_all(record.encode().as_bytes())?;
    file.sync_all()?;
    drop(file);
    fs::rename(&tmp, path)?;
    sync_parent(path)
}

/// Removes a record whose request the provider refused, and makes that durable.
fn remove_record(path: &Path) -> io::Result<()> {
    fs::remove_file(path)?;
    sync_parent(path)
}

/// A torn or foreign record fails closed: the provider is not called.
fn read_record(path: &Path) -> Result<Record, ServiceError> {
    let text = fs::read_to_string(path).map_err(io_error)?;
    Record::decode(&text)
        .ok_or_else(|| ServiceError::Io(format!("unreadable operation record {}", path.display())))
}

#[cfg(unix)]
fn sync_parent(path: &Path) -> io::Result<()> {
    match path.parent() {
        Some(dir) => File::open(dir)?.sync_all(),
        None => Ok(()),
    }
}

#[cfg(not(unix))]
fn sync_parent(_path: &Path) -> io::Result<()> {
    Ok(())
}

fn io_error(err: io::Error) -> ServiceError {
    ServiceError::Io(err.to_string())
}
