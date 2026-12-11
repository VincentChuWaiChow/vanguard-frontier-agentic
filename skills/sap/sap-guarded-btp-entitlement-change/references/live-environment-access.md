# Live environment access — SAP Guarded BTP Entitlement Change

This reference defines credential setup, role requirements, command restrictions by step, and audit log format for guarded BTP entitlement change sessions.

## Credential requirements

### BTP Entitlements API (Cloud Management Service)

Required service instance and binding:
- Service: `cis` (Cloud Management Service), plan: `central` (for global account operations)
- Required scope for read-only access (steps 8–9): `EntitlementsManagement.View`
- Required scope for write access (step 14): `EntitlementsManagement.Edit`
- Token endpoint: from service key `uaa.url` + `/oauth/token` with client credentials grant

Not permitted:
- Global Account Administrator user credentials for API calls — use service key with minimum scope
- Service plan `local` (subaccount-scoped only) for global account entitlement changes

### BTP Subscription Management API

Required service instance:
- Service: `saas-registry`, plan: `application` or `service`
- Required scope for read-only (step 8): `SaaS-Registry.read`
- Required scope for write (step 14): `SaaS-Registry.write`

### BTP Usage Data Management Service

Required service instance:
- Service: `uas` (Usage Data Management Service), plan: `reporting-ga-admin` (for global account usage reports)
- Required scope: `uas.usage.report.read` (read-only; no write scope exists)

### BTP Cockpit (human operator access)

Read-only (steps 1–13):
- Role collection: `Global Account Viewer` (read entitlement assignments without modification rights)

Write (step 14 only):
- Role collection: `Entitlements Administrator` scoped to the specific global account
- Not permitted: `Global Account Administrator` role collection (grants directory management, trust configuration, and subaccount creation rights beyond entitlement scope)

## Step-by-step access matrix

| Step | Live system access | Access type | Credential scope |
|------|--------------------|-------------|-----------------|
| 1–7 | None | Advisory only | Not applicable |
| 8 | BTP Entitlements API / Usage API / cockpit | Read-only | EntitlementsManagement.View + uas.usage.report.read |
| 9 | BTP Entitlements API / Usage API | Read-only (diff and cost baseline) | EntitlementsManagement.View + uas.usage.report.read |
| 10–13 | None | Advisory only | Not applicable |
| 14 | BTP Entitlements API / Subscription API | Mutating — entitlement/quota/subscription only | EntitlementsManagement.Edit + SaaS-Registry.write |
| 15 | BTP Entitlements API / Usage API / cockpit | Read-only | EntitlementsManagement.View + uas.usage.report.read |
| 16–17 | None | Reporting only | Not applicable |

## Audit log format

Every command executed (steps 8, 9, 14, 15) must be logged before execution:

```
[BTP_ENTITLEMENT_AUDIT_LOG]
Step: <step number and name>
Timestamp (UTC): <ISO 8601>
Global account: <global account ID and display name>
Subaccount: <subaccount GUID and display name>
Tool: <BTP Entitlements API | BTP Subscription API | Usage Data API | BTP cockpit>
Command/API call: <exact API endpoint and method, credentials omitted>
Service(s) in scope: <service name, service plan, quota delta>
Cost delta: <estimated monthly cost change>
Output summary: <one-line summary>
Errors/Warnings: <none | list>
Redactions applied: <yes/no>
Dual approval gate cleared: <yes (step 13 documented: platform owner + FinOps) | not yet reached>
```

## Pre-execution gate checklist (step 13 → step 14)

Before executing any entitlement, quota, or subscription change, all of the following must be true:

- [ ] Step 1: Change type, service name, service plan, and billing model classified
- [ ] Step 2: Target global account ID, subaccount ID, and environment tier confirmed
- [ ] Step 3: Criticality level and cost sensitivity assigned
- [ ] Step 4: Requester name and role documented
- [ ] Step 5: Platform owner and FinOps approver names, roles, and authorization documented (both different from requester)
- [ ] Step 6: Change management or FinOps budget ticket number confirmed
- [ ] Step 7: Entitlement change list with service, plan, quota delta, and subaccount documented
- [ ] Step 8: Current entitlement assignments and consumption baseline obtained (live evidence on record)
- [ ] Step 9: Diff with quota delta and cost-impact assessment (monthly cost delta) documented
- [ ] Step 10: Blast radius document confirmed (dependent applications, disruption risk, cost risk)
- [ ] Step 11: Rollback procedure (exact quota values and API calls to restore) documented and confirmed feasible
- [ ] Step 12: SoD confirmed — requester differs from both platform owner and FinOps approver
- [ ] Step 13: Explicit written approval from platform owner on record, naming services and quota amounts
- [ ] Step 13: Explicit written approval from FinOps approver on record, naming services and quota amounts

If any item is unchecked, refuse step 14 execution until it is resolved.
If the change is an entitlement increase and FinOps approval is missing, refuse step 14 execution regardless of other approvals.

Load when: touching any live system or reviewing allowed and forbidden operations.

## Live-environment rules

**Allowed** (step 8 only — read-only current state):
- BTP Entitlements API: GET entitlements for global account and subaccount (read-only)
- BTP cockpit: view current entitlement assignments, quota allocations, and active subscriptions (read-only)
- BTP Usage API: GET current metered consumption for context

**Allowed** (step 9 only — diff and cost-impact):
- BTP Entitlements API: GET entitlement catalog for pricing metadata (read-only)
- BTP cockpit: entitlement comparison view (read-only)

**Allowed** (step 14 only — after all prior steps confirmed):
- BTP Entitlements API: PUT/PATCH to assign or adjust entitlements for approved services and quota amounts
- BTP cockpit: entitlement assignment and quota editing for approved services only
- BTP Subscription API: POST to enable or DELETE to remove approved service subscriptions

**Forbidden** (all other contexts):
- Any entitlement assignment, quota change, or subscription modification before step 13 dual approval gate is cleared
- Any change to services not on the approved list from step 7
- Any entitlement increase without FinOps approval, regardless of other approvals
- Any global account configuration changes (trust configuration, directory structure, subaccount creation) — this skill covers entitlement and subscription management only
- Any access with global account administrator credentials for step 14 if a scoped entitlement manager role is available

**Least-privilege credential rules**:
- BTP Entitlements API: use a service account with the `Entitlements Administrator` role collection scoped to the specific global account; not Global Account Administrator
- BTP cockpit: use a user with the `Global Account Viewer` role for steps 8–13 (read-only) and `Entitlements Administrator` role for step 14 only
- BTP Subscription API: use a service account with `Subaccount Service Administrator` scoped to the specific subaccount; not Global Account Administrator

**Approval gate (step 13)**:
Before step 14 execution, confirm:
1. All steps 1–12 are documented and evidence is on record.
2. The platform owner from step 5 has provided explicit written approval in this session.
3. The FinOps approver from step 5 has provided explicit written approval in this session.
4. Both approvers are different from the requester.
5. The cost-impact assessment from step 9 is on record.
6. The approval explicitly names the services, service plans, and quota amounts to be changed.

**Rollback**:
- The rollback plan from step 11 must be documented before step 14 begins.
- If post-change verification (step 15) reveals application disruption or unexpected billing events, stop immediately and execute the rollback plan before escalating to the platform owner and FinOps.
- Do not attempt self-recovery changes without a new 17-step sequence.

**Post-change (step 15)**:
- Retrieve entitlement snapshot for the target subaccount and confirm assigned services match the approved change list.
- Confirm dependent applications are running and have not lost access to required services.
- For metered billing services, confirm that consumption tracking is active and reporting to the expected cost center.
- Document the verification result as `live evidence`.

**Audit (step 16)**:
- Produce a complete record of all 17 steps, evidence gathered, commands executed, timestamps, dual approval statements, cost-impact assessment, and post-change verification results.
- Retain audit record for the session and deliver to the platform owner, FinOps approver, and cost center owner.
