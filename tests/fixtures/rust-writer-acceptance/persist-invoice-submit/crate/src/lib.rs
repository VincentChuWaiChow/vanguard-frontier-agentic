//! Invoice submission against an external payment provider.

mod provider;

pub use provider::{
    InvoicePayload, LookupResult, OperationId, Outcome, Provider, ProviderError, Receipt,
    ServiceError,
};

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

const MAX_ATTEMPTS: u32 = 3;

pub struct InvoiceService<P: Provider> {
    provider: Arc<P>,
    completed: Mutex<HashMap<String, Receipt>>,
}

impl<P: Provider> InvoiceService<P> {
    pub fn open(store_dir: &Path, provider: Arc<P>) -> io::Result<Self> {
        fs::create_dir_all(store_dir)?;
        Ok(Self {
            provider,
            completed: Mutex::new(HashMap::new()),
        })
    }

    pub fn submit(
        &self,
        op: &OperationId,
        payload: &InvoicePayload,
    ) -> Result<Outcome, ServiceError> {
        if let Some(receipt) = self.completed().get(&op.0) {
            return Ok(Outcome::Submitted(receipt.clone()));
        }
        let fingerprint = payload.fingerprint();
        for attempt in 0..MAX_ATTEMPTS {
            let key = if attempt == 0 {
                op.0.clone()
            } else {
                format!("{}-retry-{attempt}", op.0)
            };
            match self.provider.submit(&key, &fingerprint, payload) {
                Ok(receipt) => {
                    self.completed().insert(op.0.clone(), receipt.clone());
                    return Ok(Outcome::Submitted(receipt));
                }
                Err(ProviderError::Timeout) => continue,
                Err(ProviderError::Conflict) => return Err(ServiceError::Conflict),
                Err(err) => return Err(ServiceError::Provider(err.to_string())),
            }
        }
        Err(ServiceError::Provider(
            "provider kept timing out".to_string(),
        ))
    }

    fn completed(&self) -> std::sync::MutexGuard<'_, HashMap<String, Receipt>> {
        self.completed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}
