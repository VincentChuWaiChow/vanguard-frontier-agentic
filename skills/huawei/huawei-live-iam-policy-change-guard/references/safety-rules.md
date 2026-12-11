# Safety Rules

Load when: always, before any workflow step runs (live call, retrieval, mutation or review).

## Pre-Flight Checklist

Before executing any IAM mutation, verify all of the following:

1. **Account identity confirmed** — confirm the account ID, master vs. member account distinction, and active IAM principal.
2. **Enterprise project scope confirmed** — confirm whether the policy change is account-wide or scoped to a specific enterprise project.
3. **Active principal confirmed** — confirm the active IAM user or agency token has the required IAM FullAccess policy (for mutations) or IAM ReadOnlyAccess (for audits).
4. **Current policy inventory captured** — list all policies currently attached to the target user/group/agency before proceeding.
5. **SCP inventory reviewed** — if the task involves member account IAM, list active SCPs at the org level to understand what is blocked or allowed before any change.
6. **Proposed change blast-radius assessed** — enumerate all services, principals, and enterprise projects affected by the proposed change.
7. **Privilege escalation check** — confirm the proposed change does not grant the ability to create/attach FullAccess policies, create agencies, or escalate beyond the current principal's privilege level.
8. **Rollback path confirmed** — document the reverse action (detach policy, delete agency, etc.) before executing.
