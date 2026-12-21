//! Foreground subscriptions to report and process outcomes, not application or
//! process lifecycle ownership: the engine host owns the processes.
//!
//! The caller owns EngineHost off the UI thread. Dropping this entity cancels
//! only delivery tasks: engine work/outcomes remain owned until explicit cleanup.

use std::{collections::BTreeMap, sync::Arc, time::Duration};

use gpui_kit::{Context, Task};
use vfa_engine::{
    engine::{
        contracts::{
            Cancellation, EngineError, MAX_RETAINED_REQUESTS, ReportOutcome, RequestId,
            RequestPhase, ShutdownChoice, SourceWatchState,
        },
        operations::ProcessOutput,
        runtime::{EngineClient, ReportTicket, ShutdownTicket, SourceFeed},
    },
    headless::ReportRequest,
    subprocess::{bounded::OutputProtocol, program::ProgramSpec},
};

struct Subscription {
    outcome: Option<Result<Arc<ReportOutcome>, EngineError>>,
    _delivery: Task<()>,
}

pub struct EngineBridge {
    client: EngineClient,
    subscriptions: BTreeMap<RequestId, Subscription>,
}

impl EngineBridge {
    pub fn new(client: EngineClient) -> Self {
        Self {
            client,
            subscriptions: BTreeMap::new(),
        }
    }

    pub fn build_report(
        &mut self,
        request: ReportRequest,
        cx: &mut Context<Self>,
    ) -> Result<RequestId, EngineError> {
        if self.subscriptions.len() >= MAX_RETAINED_REQUESTS {
            return Err(EngineError::Busy);
        }
        let ticket = self.client.build_report(request)?;
        Ok(self.subscribe(ticket, cx))
    }

    /// Submit a bounded process operation to the engine host, which launches,
    /// supervises and reaps it; the bridge only subscribes to its outcome.
    pub fn start_process(
        &mut self,
        spec: ProgramSpec,
        timeout: Duration,
        protocol: OutputProtocol,
        cx: &mut Context<Self>,
    ) -> Result<(RequestId, ProcessOutput), EngineError> {
        if self.subscriptions.len() >= MAX_RETAINED_REQUESTS {
            return Err(EngineError::Busy);
        }
        let (ticket, output) = self.client.start_process(spec, timeout, protocol)?;
        Ok((self.subscribe(ticket, cx), output))
    }

    /// Reattach an engine-retained outcome after losing a view/subscription.
    pub fn observe(&mut self, id: RequestId, cx: &mut Context<Self>) -> Result<(), EngineError> {
        if self.subscriptions.contains_key(&id) {
            return Ok(());
        }
        if self.subscriptions.len() >= MAX_RETAINED_REQUESTS {
            return Err(EngineError::Busy);
        }
        let ticket = self.client.observe(id)?;
        self.subscribe(ticket, cx);
        Ok(())
    }

    fn subscribe(&mut self, ticket: ReportTicket, cx: &mut Context<Self>) -> RequestId {
        let id = ticket.id();
        let delivery = cx.spawn(async move |weak, cx| {
            let outcome = ticket.wait().await;
            // A lost view is not cancellation/cleanup of the engine request.
            let _ = weak.update(cx, |bridge, cx| {
                if let Some(subscription) = bridge.subscriptions.get_mut(&id) {
                    subscription.outcome = Some(outcome);
                    cx.notify();
                }
            });
        });
        self.subscriptions.insert(
            id,
            Subscription {
                outcome: None,
                _delivery: delivery,
            },
        );
        id
    }

    pub fn outcome(&self, id: RequestId) -> Option<&Result<Arc<ReportOutcome>, EngineError>> {
        self.subscriptions.get(&id)?.outcome.as_ref()
    }

    /// The engine's phase for any request it still retains.
    pub fn phase(&self, id: RequestId) -> Result<RequestPhase, EngineError> {
        self.client.phase(id)
    }

    /// Independent control path; ordinary admission/retention cannot starve it.
    pub fn cancel(&self, id: RequestId) -> Result<Cancellation, EngineError> {
        self.client.cancel(id)
    }

    /// Require foreground delivery before acknowledging/releasing engine state.
    pub fn release(&mut self, id: RequestId) -> Result<(), EngineError> {
        let subscription = self
            .subscriptions
            .get(&id)
            .ok_or(EngineError::UnknownRequest(id))?;
        if subscription.outcome.is_none() {
            return Err(EngineError::NotTerminal(id));
        }
        match self.client.release(id) {
            // Another holder of this id already released the delivered outcome.
            Ok(()) | Err(EngineError::UnknownRequest(_)) => {}
            Err(error) => return Err(error),
        }
        self.subscriptions.remove(&id);
        Ok(())
    }

    /// A stopped ticket proves runtime destruction, not host-thread join.
    pub fn request_shutdown(&self, choice: ShutdownChoice) -> ShutdownTicket {
        self.client.request_shutdown(choice)
    }
}

/// Deliver the engine host's source-watch observations to `T` on the
/// foreground, each newest value once (the feed coalesces). Weak delivery as
/// in [`EngineBridge`]: a released target ends the loop, and dropping the
/// returned task cancels delivery only, never the host's watch. The loop ends
/// when the host's supervisor has stopped and its last value was delivered;
/// then `ended` runs once, so the target can stop claiming a live watch.
pub fn deliver_source_changes<T: 'static>(
    mut feed: SourceFeed,
    cx: &mut Context<T>,
    apply: impl Fn(&mut T, SourceWatchState, &mut Context<T>) + 'static,
    ended: impl FnOnce(&mut T, &mut Context<T>) + 'static,
) -> Task<()> {
    cx.spawn(async move |weak, cx| {
        while let Some(state) = feed.next().await {
            if weak
                .update(cx, |target, cx| apply(target, state, cx))
                .is_err()
            {
                return;
            }
        }
        let _ = weak.update(cx, ended);
    })
}
