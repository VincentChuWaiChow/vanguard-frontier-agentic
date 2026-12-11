# Foreground bridge contract

- Shape: reuse EngineClient, ReportRequest, RequestId, ReportOutcome, EngineError, Cancellation and ShutdownTicket; expose a GPUI entity adapter, not another engine/session domain model.
- Semantics: nonblocking submission, at most MAX_RETAINED_REQUESTS subscriptions, retained owned outcome, explicit release; cancel/control never enters ordinary queue.
- Lifetime: task handles remain in entity state, weak foreground update only; dropping a subscription is not engine cleanup. No EngineHost/joins in bridge state or UI callbacks.
- Native probe: real report through persistent Tokio host, GPUI foreground delivery and renderer/native handle observations; engine join runs off UI before normal probe completion.
- Invariants: no CWD fixture fallback, no implicit profile or writes, no full D10/session/lifecycle/process admission claim.
- Artifacts: new bridge module/library export; deterministic contracts; additive native scenario; exact evidence and source/lock digests.
- Positive: real owned report/producer/root reaches GPUI state, two requests use same host, explicit terminal release returns bounded budget.
- Negative: full budget gives Busy but cancel/shutdown works; dropped view retains engine outcome; unavailable engine never yields success; unwired callback/delivery mutant fails.
- Blocking: altered dependency graph, UI-thread engine join, detached mutations, unbounded retention or unavailable native platform falsely passed.
- Verification order: RED, implementation/contracts, existing engine regressions, explicit native target and real backends, scoped format/lint/boundary/review.
