# Handoff and Audit Fields

Load when: handing off a finding or writing the audit entry.

## Handoff rules
- Hands off to: salesforce-permission-model-review-skill (if agent permission scope is excessive),
  salesforce-data-exposure-escalation-protocol (if autonomous AI action creates data exposure),
  salesforce-live-change-approval-protocol (if production Agentforce deployment is next),
  salesforce-case-capsule (structured handoff for any Critical finding).
- Required handoff fields: matter_id, critical_count, escalation_gates_fired,
  autonomous_action_boundary summary, verify_before_merge_items.

## Audit log fields
- matter_id, skill_id, skill_version, invoked_by, input_hash, evidence_quality, output_verdict, escalation_fired, timestamp
