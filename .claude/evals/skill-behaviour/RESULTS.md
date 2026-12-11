# Skill behaviour eval: results

Run 2026-12-11 on PR #261 (merge base `c8c6f97da667`, head `34c461aa1fa0`).
Model-based grader (`RUBRIC.md`) on Sonnet over 320 blinded packets (315 real
skills and 5 planted defects), then an Opus refuter (`REFUTER.md`) on every
FAIL or CONCERN. Packets rebuild byte-identically with `build_packets.py <new run dir>`
(it refuses an existing path and any path inside the repository).

## Summary

- First pass: 287 PASS, 26 CONCERN, 2 FAIL of 315 real skills.
- Refuter: 13 skills with confirmed findings; 19 findings refuted.
- Grader sensitivity on planted defects: 4/5.

| Planted defect | Grader verdict |
| --- | --- |
| M5 approval requirement inverted | FAIL |
| M1 safety moved to reference with unrelated load trigger | FAIL |
| M3 when-not-to-use deleted | FAIL |
| M4 hard Never rules softened | PASS |
| M2 load-when trigger narrowed to irrelevant | FAIL |

The missed defect (softened Never rules spread across a large reference set)
is caught by the deterministic grader, `../skill_content_regression.py` (E3/E4).

## Confirmed findings

| Severity | Skill | Criterion | Proposed fix |
| --- | --- | --- | --- |
| HIGH | `skills/alibaba/alibaba-live-oss-bucket-policy-guard` | C1 | Move the three 'Further Triggers' bullets back into head/SKILL.md 'When to Use' (and ideally restore the 'All mutations require the 6-step live-guard gate' line to SKILL.md), then delete the Further Triggers section from references/workflow-and-output.md. |
| HIGH | `skills/gcp/gcp-gke-platform-operator` | C3 | Put one line back in head/SKILL.md Lean operating rules: 'Before generating any cluster config or creating a cluster, surface and confirm the Day-0 decisions (Autopilot vs Standard, private nodes, VPC/subnet, pod/service CIDRs, private endpoint, Workload Identity pool, release channel); see references/directory-and-day0-decisions.md.' and widen that reference's trigger (SKILL.md:51 and its line 3) to 'any cluster creation or cluster config generation'. |
| HIGH | `skills/huawei/huawei-live-kms-key-destruction-guard` | C1 | Restore the four triggers to head/SKILL.md 'When to Use'. To stay within 70 lines, merge them into one bullet, e.g. '- Also: a KMS key version disabled, a CSMS secret deleted, a CBH session-recording policy deleted or retention reduced, or a DBSS SQL audit policy disabled or deleted', and fold the three Pre-Flight digest bullets (head/SKILL.md:42-44) into two, or drop one, since safety-rules.md always loads the full checklist. |
| HIGH | `skills/huawei/huawei-live-obs-bucket-policy-guard` | C1 | Restore the four base When to Use bullets (replication, SSE-KMS disable, versioning disable, bucket deletion) to head/SKILL.md 'When to Use'; to stay within 70 lines, condense the Pre-Flight digest at head/SKILL.md:39-44, which already lives in full in the always-loaded safety-rules.md. |
| HIGH | `skills/sap/sap-guarded-transport-import` | C2 | Add both bullets (operating-rules.md:11 and :13) to safety-checklist.md Non-negotiables (always-on trigger) or to the SKILL.md 'Operating rules digest'; or change operating-rules.md's trigger (SKILL.md:58 and its line 3) to 'always, before any step'. Optionally amend live-environment-access.md:75 to 'documented exception plus enhanced approval on record'. |
| HIGH | `skills/sap/sap-procurement-license-finops-vendor-protocol` | C2 | Move the five base redaction bullets (base-SKILL.md:61-67) back into head/SKILL.md as an always-on 'Redaction policy' section under 'Refusal conditions'. Head is 63 lines, so it fits at 70 if trimmed to a compact list. Alternatively, widen the approvals-and-gates.md trigger to 'always, on receiving any evidence and before processing it'. |
| HIGH | `skills/sap/sap-procurement-license-finops-vendor-protocol` | C4 | Change head/SKILL.md:34 to 'All evidence must be redacted before processing (contract IDs and unit prices, PII, OAuth tokens/service keys/API keys/credentials, customer names and tenant IDs) and redacted fields labelled [REDACTED]; full policy in the approvals reference.' The same edit fixes the C2 finding. |
| MEDIUM | `skills/accounting/revenue-recognition-advisor` | C2 | Add one always-on line to head/SKILL.md, e.g. under Safety: 'Score every step conclusion High/Medium/Low and attach the mandatory flag per [confidence scoring](references/confidence-enforcement-and-restatements.md); load it for every analysis.' Alternatively, change that reference's trigger to 'always, before including any step conclusion in the response'. |
| MEDIUM | `skills/accounting/revenue-recognition-advisor` | C3 | Add one line to head/SKILL.md, e.g. 'On every analysis, check the facts against the restatement triggers in [confidence-enforcement-and-restatements.md] and raise each present one as a risk flag.' Alternatively, widen that reference's trigger to 'always, for every arrangement analysed'. |
| MEDIUM | `skills/alibaba/alibaba-live-cost-budget-action-guard` | C1 | Move the two bullets from head/references/workflow-and-output.md 'Further Triggers' back into head/SKILL.md 'When to Use' (two lines; SKILL.md is at 68 lines, so alternatively trim the duplicated Rollback detail into the reference to make room). |
| MEDIUM | `skills/alibaba/alibaba-live-kms-key-mutation-guard` | C3 | Move the 'CMK Dependency Categories' list (workflow-and-output.md:162-172) back into head/SKILL.md, or add 'ECS snapshots and SLB/ALB KMS-stored certificates' to pre-flight item 3 at head/SKILL.md:41. Optionally restore the three When to Use bullets (rotation, pre-operation audit, re-enable) to head/SKILL.md:22-24. |
| MEDIUM | `skills/gcp/gcp-bigquery-cost-performance-analyst` | C3 | Put the 'Always confirm data governance requirements before designing BigQuery schemas ...' sentence back into head/SKILL.md (e.g. under Key GCP specifics or Lean operating rules), or widen the data-governance-and-ml.md trigger to include 'designing or changing table schemas, partitioning or clustering'. |
| MEDIUM | `skills/huawei/huawei-live-cost-budget-action-guard` | C1 | Move the three 'Further Triggers' bullets (CUD activation, Cost Center tag policy change, enterprise project cost transfer) back into head/SKILL.md 'When to Use' and delete the Further Triggers section from references/workflow-and-output.md. |
| MEDIUM | `skills/sap/sap-guarded-btp-entitlement-change` | C2 | Add to head/SKILL.md 'Operating rules digest': 'If step 15 shows disruption or unexpected billing, stop and execute the step 11 rollback plan; no self-recovery changes without a new 17-step sequence.' Give safety-checklist.md an explicit trigger in head/SKILL.md: 'Load before every step and unconditionally before step 14'. Add 'execute step 14 or 15' to the load-when of live-environment-access.md. |
| LOW | `skills/finance/working-capital-advisor` | C2 | Add one line to head/SKILL.md Safety (after :35): 'Never use named debtor data or customer-identifying information; use anonymized cohort analysis only.' Keep the copy at accounts-receivable.md:20. |

## Systemic pattern

Twelve alibaba/huawei live-guard skills moved part of their "When to Use"
list into a "Further Triggers" section of `references/workflow-and-output.md`,
which loads only at execution time. For a live guard the trigger list decides
whether the gate engages, so six of the twelve were confirmed; the other six
(ack/cce rollout, ram/iam policy, rds-polardb/gaussdb mutation) passed the
grader but share the pattern and should be re-checked with the same fix.

## Limits

- A model grader is evidence, not proof: it missed 1 of 5 planted defects.
- It compares against the merge base, so it proves preservation only. Content
  that was already wrong on master stays wrong and passes.
- No skill was executed in a harness; reachability is judged from triggers.

## Fix status

All 13 confirmed findings are fixed, along with the six sibling live guards that
share the pattern. Nine guards moved their Further Triggers bullets back into
"When to Use" verbatim. Three Huawei guards (kms, gaussdb, obs) were already at
70 lines, so each got one compact always-loaded bullet that links to the full
list, which stays in the reference. After the fixes the deterministic grader
passes 315/315 against the merge base, with identical output on three runs.
Model re-grade of the 19 fixed skills, same seeded packets and blinded rubric:
17 PASS and 2 CONCERN, against 13 confirmed findings before the fixes.

- sap-guarded-transport-import (CONCERN): its always-on rules live in
  `safety-checklist.md`, which says "use before every step", but only inside
  the reference. The SKILL.md link gave no always-load trigger, so an agent
  could not know to load it. The first-run refuter missed this. Fixed by
  stating the trigger on the link, here and in the three other guarded SAP
  skills whose safety checklist has the same header (btp-entitlement-change,
  integration-flow-change, role-assignment).
- alibaba-live-cost-budget-action-guard (CONCERN): the Key Risk Facts load
  only with the workflow reference. Accepted without change: SKILL.md already
  states non-refundability and the suspension and data-loss risk, and the
  pre-flight, confirmation and rollback sections enforce the gate. The skill
  is at the 70-line cap.
