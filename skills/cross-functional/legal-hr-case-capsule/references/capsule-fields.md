# Capsule field set

Load when: populating or checking any capsule field.

## Capsule field set
The capsule has 30 required fields. See
[references/capsule-schema.md](capsule-schema.md) for the full field
definitions, allowed values, and redaction rules. Summary:

- Identity and routing: `case_id`, `source_agent`, `receiving_agent`,
  `primary_agent`, `secondary_agents`, `matter_type`,
  `employee_or_party_identifiers_redacted`, `jurisdiction_or_location_if_known`,
  `business_unit`, `timeline`.
- Evidence discipline: `facts`, `allegations`, `assumptions`, `inferences`,
  `missing_evidence`, `evidence_quality`.
- Risk posture: `risk_rating`, `privilege_sensitivity`, `privacy_sensitivity`,
  `retaliation_risk`, `discrimination_or_harassment_risk`, `regulatory_risk`,
  `litigation_hold_needed`, `data_minimization_notes`.
- Ownership and action: `decision_owner`, `human_approval_required`,
  `escalation_required`, `recommended_next_action`, `do_not_do_list`,
  `audit_log_summary`.
