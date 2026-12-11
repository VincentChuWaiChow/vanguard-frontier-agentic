# Audit Envelope and Output Format

Load when: shaping the audit envelope and findings output.

## Audit Envelope Schema

```yaml
audit_envelope:
  matter_id: "<caller-provided-or-generated-uuid>"
  skill_id: "salesforce-apex-log-analyzer-skill"
  skill_version: "0.1.0"
  target_org_alias: "<alias>"
  run_as_user_id: "<user_id_placeholder>"
  org_type_verified: "sandbox | production | unknown"
  log_id: "<log-id-or-hash-if-pii-risk>"
  log_size_bytes: <integer>
  transaction_entry_point: "<class or trigger name>"
  timestamp: "<ISO-8601-UTC>"
  pii_risk_assessed: true | false
  redactions_applied:
    - field_or_pattern: "<pattern>"
      reason: "<record_id|user_id|pii|session_token>"
  findings_count:
    critical: <integer>
    warning: <integer>
    info: <integer>
```

---

## Output Format

```yaml
verdict: "acceptable | caveat | reject"
quality_score: <0-100>
quality_notes: "<scoring rationale>"

transaction_summary:
  entry_point: "<class/trigger/batch>"
  transaction_type: "<trigger|class|batch|queueable|schedulable|rest>"
  org_alias: "<alias>"
  org_type: "sandbox | production | unknown"

findings:
  critical:
    - finding: "<title>"
      location: "<ClassName.method line N>"
      evidence: "<redacted log excerpt>"
      governor_limit: "<limit name if applicable>"
      current_value: <integer>
      limit_ceiling: <integer>
      suggested_fix: "<specific remediation>"
      route_to: "<skill or action>"
  warning:
    - finding: "<title>"
      location: "<ClassName.method line N>"
      evidence: "<redacted log excerpt>"
      suggested_fix: "<specific remediation>"
  info:
    - finding: "<title>"
      notes: "<optimization or hygiene note>"

soql_analysis:
  total_queries: <integer>
  governor_limit: 100
  n_plus_1_patterns:
    - query_excerpt: "<SELECT ... FROM ...>"
      invocation_count: <integer>
      loop_context: "<loop location>"
      suggested_fix: "<move SOQL outside loop; use Map pattern>"
  non_selective_queries: ["<query excerpt>"]

cpu_analysis:
  total_cpu_ms: <integer>
  cpu_limit_ms: 10000
  hotspots: ["<ClassName.method: N ms>"]

heap_analysis:
  peak_heap_bytes: <integer>
  heap_limit_bytes: 6291456
  large_allocations: ["<description>"]

audit_envelope:
  <see Audit Envelope Schema>

next_steps:
  - "<Critical/Warning: route to salesforce-apex-generator-skill for fix>"
  - "<if tests needed after fix: salesforce-apex-test-runner-skill>"

assumptions:
  - "<explicit list>"

missing_evidence:
  - "<what additional log context would help>"
```

---
