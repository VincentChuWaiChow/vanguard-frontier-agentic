# Result 01: Exact SDK and lifetime review

## Summary

A thin EngineBridge can reuse EngineClient and runtime-neutral report tickets.

## Evidence

Pinned gpui-pre 0.3.12 Context::spawn takes WeakEntity<T> and mutable AsyncApp; WeakEntity::update is synchronous. Task Drop cancels delivery. Test executors need allow_parking for real external Tokio wakeups; simulated background scheduling does not prove OS thread separation.

## Handoff

Retain tasks in a bounded entity-owned map, perform only weak foreground mutation, keep EngineHost entirely outside that entity. Await actual engine completion before draining the test foreground executor. Native probe must join on a real OS owner and await it before normal quit.

## Files changed

None by reviewer.

## Decisions

Tagged Context7 docs corroborate the design; exact cached API wins over conflicting await-update prose. No engine or dependency changes needed.

## Risks

Dropped subscriptions are not cleanup; stopped ticket is not host-thread exit. Full application/session/process lifecycle remains deferred.

## Verification run

Source-only native sidecar; parent owns execution. Actual serving model/effort unverified.

## Open questions

None for the scoped report bridge.
