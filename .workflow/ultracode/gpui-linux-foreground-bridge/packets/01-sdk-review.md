# Packet 01: Pinned SDK/lifetime review

## Objective

Identify precise GPUI 0.9.1 test/executor patterns and lifetime hazards for a thin engine report bridge.

## Context

Approved Linux-only preparation; full native tasks stay unchecked.

## Sources

Desktop source/tests, pinned Cargo registry GPUI SDK and frozen design D3.

## Ownership

Read-only; parent edits and runs all Cargo/native operations.

## Do

Return API signatures and minimal test pattern with source paths; challenge weak delivery/task ownership and off-UI joins.

## Do not

Read env/passwords/logs, mutate files, run Cargo/Docker/displays, fan out, commit or push.

## Expected output

Concise evidence and pitfalls.

## Verification

Parent checks actual locked compilation and native execution.

## Handoff format

Summary, source evidence, risks, safe next action.
