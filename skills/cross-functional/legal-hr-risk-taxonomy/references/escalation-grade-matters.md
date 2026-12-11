# Escalation-grade matter types and audit-log schema

Load when: checking whether a matter type is escalation-grade or filling an audit-log event.

## Escalation-grade matter types
The following are escalation-grade by default — they always reach a qualified
human owner regardless of severity rating: harassment, discrimination,
retaliation, whistleblower, workplace safety, wage/hour, worker classification,
union/labor, immigration, medical leave, disability accommodation, pay equity,
executive misconduct, mass layoff or reorganization, employee data breach, and
litigation-hold or discovery matters.

## Audit-log schema
Every handoff and escalation produces one audit-log event with the minimum
necessary fields: `event_id`, `case_id`, `timestamp`, `initiating_agent`,
`receiving_agent`, `human_owner`, `matter_type`, `risk_rating`,
`escalation_status`, `data_sensitivity`, `privilege_sensitivity`,
`action_recommended`, `action_prohibited`, `evidence_summary`,
`open_questions`, `decision_status`, `retention_category`. Field rules are in
the reference file.
