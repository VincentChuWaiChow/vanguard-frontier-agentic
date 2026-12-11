# Safety Rules

Load when: always, before any workflow step runs (live call, retrieval, mutation or review).

## Pre-Flight Checklist

Before scheduling any KMS key for deletion, verify all of the following:

1. **Key identity confirmed** — confirm key ID, alias, key type (symmetric/asymmetric), and current status.
2. **Pending deletion window reviewed** — confirm the window length (minimum 7 days, maximum 1096 days); longer windows provide more recovery time.
3. **Encrypted resource enumeration complete** — list all OBS buckets using this key for SSE, all ECS instances with disk encryption using this key, all GaussDB/RDS instances with CMK encryption, all CSMS secrets encrypted by this key, all DBSS-encrypted databases.
4. **MLPS Level 3 classification checked** — determine if any encrypted resource is subject to MLPS Level 3; if yes, key deletion constituting data destruction triggers mandatory 24-hour incident reporting.
5. **Cancel-pending-deletion procedure documented** — confirm the operator knows how to cancel pending deletion within the window (DEW console > Keys > Cancel Pending Deletion).
6. **Approval documented** — obtain explicit written operator approval including key ID, window, and MLPS obligation acknowledgment.

## Gate Protocol

This skill requires the 6-step live-guard gate from the maestro. See `skills/huawei/huawei-maestro/SKILL.md` for the full gate protocol. The 6 steps are:

1. **Surface risk** — state the specific risk: permanent data loss for all resources encrypted by this key.
2. **State irreversibility** — explicitly state: KMS key deletion is irreversible after the pending-deletion window; no recovery path exists.
3. **Confirm target** — confirm exact key ID, alias, account, enterprise project, and pending-deletion window length.
4. **Assess blast radius** — enumerate ALL resources encrypted by this key: OBS objects (SSE), ECS disk encryption, database CMK encryption, CSMS secrets, DBSS-encrypted data.
5. **Require rollback path** — document the cancel-pending-deletion action (available only within the pending window); after window expires there is no rollback.
6. **Get explicit written confirmation** — require the operator to state key ID, window length, enumerated encrypted resources, and MLPS classification before proceeding.
