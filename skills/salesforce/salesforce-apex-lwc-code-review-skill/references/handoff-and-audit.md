# Handoff and Audit Fields

Load when: handing off a finding or writing the audit entry.

## Handoff rules
- Hands off to: salesforce-flow-automation-review-skill (if automation logic is intertwined),
  salesforce-permission-model-review-skill (if sharing or FLS findings are systemic),
  salesforce-release-readiness-skill (for deployment readiness after review).
- If escalation gate fires: salesforce-case-capsule with escalation_required = true.
- Required handoff fields: matter_id, critical_count, high_count, escalation_gates_fired,
  sharing_enforcement summary.

## Audit log fields
- matter_id, skill_id, skill_version, invoked_by, input_hash, evidence_quality, output_verdict, escalation_fired, timestamp
