# Workflow, evidence, output and handoff

Load when: following the workflow, shaping the output, or handing off.

## Workflow
1. Receive sanitized exposure description.
2. Match against trigger list; identify all triggers that apply.
3. Output ESCALATE immediately — do not defer.
4. Execute steps 1–5 in order.
5. Produce salesforce-case-capsule with escalation_gate_fired = `production-data-exposure`.
6. List open questions for privacy counsel (do not answer them — they require legal determination).
7. Remind invoker: no self-remediation without human authorization.

## Evidence requirements
- Sanitized description of the configuration state at time of discovery.
- Trigger type(s) clearly identified.
- Time of discovery and approximate exposure window.
- Whether regulated data (PII, HIPAA, PCI, financial) is or may be involved.

## Output format
```
escalation_verdict: ESCALATE
triggers_fired: [list]
environment: production | unknown (treat as production)
regulated_data_in_scope: yes | no | unknown
pause_recommendation: [specific actions to pause]
evidence_preservation_checklist: [items to capture]
controller_processor_map: [placeholder references]
escalation_recipients: [roles: privacy counsel, DPO, security team, Salesforce Trust if applicable]
open_questions_for_counsel: [list — do not answer]
do_not_do_list: [explicit prohibitions]
decision_owner: [named human role]
salesforce_case_capsule_required: true
```

## Handoff rules
- Always hands off to salesforce-case-capsule with escalation_gate_fired = `production-data-exposure`.
- Escalates to privacy counsel (external) and security team (internal) as human recipients.
- If regulated-vertical is in scope, also escalates to compliance lead.
- Required handoff fields: trigger_type, environment, regulated_data_in_scope, evidence_preservation_status, decision_owner.

## Audit log fields
- matter_id, skill_id, skill_version, invoked_by, input_hash, evidence_quality, output_verdict, escalation_fired, timestamp
