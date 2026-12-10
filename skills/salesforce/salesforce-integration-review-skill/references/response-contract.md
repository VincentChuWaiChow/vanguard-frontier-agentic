# Response Contract

Load when: composing the output, handing off, or recording the audit log.

## Output format
```
integration_review_findings:
  api_choice:
    - finding: [description]
      severity: Critical | High | Medium | Low
      recommendation: [brief]
  middleware_position: [same structure]
  retry_idempotency: [same structure]
  error_queue_design: [same structure]
  observability: [same structure]
  secret_handling: [same structure]
  oauth_scope: [same structure]
  named_credential_usage: [same structure]
  middleware_vs_point_to_point: [same structure]

summary:
  total_findings: [count]
  critical_count: [count]
  high_count: [count]
escalation_gates_fired: [from salesforce-risk-taxonomy, or "none"]
assumptions: [list]
missing_evidence: [what would improve the review]
```

## Handoff rules
- Hands off to: salesforce-apex-lwc-code-review-skill (if callout Apex code needs review),
  salesforce-marketing-consent-review-skill (if integration involves Marketing Cloud data flows),
  salesforce-data-exposure-escalation-protocol (if integration creates data exposure risk).
- If escalation gate fires: salesforce-case-capsule with escalation_required = true.
- Required handoff fields: matter_id, critical_count, escalation_gates_fired,
  secret_handling summary.

## Audit log fields
- matter_id, skill_id, skill_version, invoked_by, input_hash, evidence_quality, output_verdict, escalation_fired, timestamp
