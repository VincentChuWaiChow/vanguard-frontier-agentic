# Packet 01: Shared process preparation discovery

## Objective
Read-only admission review and smallest std-only cases shared under both consumer locks.

## Sources
Task 2.1 preparation/evals, ProgramSpec, process_contracts.rs, controlled process_helper.rs, existing shared engine test wrappers and Desktop Cargo manifest.

## Ownership
Read-only by contract, no files or external state owned.

## Do
Identify cases usable without direct Tokio in Desktop; concrete extraction signatures, explicit-root requirements and child-lifetime pitfalls. Challenge whether existing admitted preparation covers this narrow next step; otherwise recommend the exact approval question.

## Do not
Edit, run Cargo/helpers/Docker/displays/Git changes, read secrets/env/logs, install, fan out, commit or push.

## Expected output
Concise source-backed verdict, candidate tests and risks.

## Verification
Parent owns actual builds/helper runs and final integration.

## Handoff format
Summary, evidence, scope, smallest safe parent action.
