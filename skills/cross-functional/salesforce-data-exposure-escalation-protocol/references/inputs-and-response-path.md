# Triggers, required inputs and escalation response path

Load when: checking the full trigger list, starting an escalation, or following the response path steps.

## When to use
- Guest-user data exposure: an Experience Cloud site's guest-user profile or
  OWD gives unauthenticated access to records that should be restricted.
- Cross-org data sync without DPA: data is flowing between Salesforce orgs or
  to external systems without a documented Data Processing Agreement.
- Regulated-data Marketing Cloud sync without consent map: personal or
  regulated data is syncing to Marketing Cloud
  without a documented lawful basis and consent map.
- Experience Cloud sharing-set widening: a sharing set or sharing rule change
  has expanded access to personal data beyond the intended scope.
- Data Cloud cross-org sharing: Data Cloud
  is sharing data across orgs without documented controls, purpose limitation,
  or appropriate consent.

## Minimum payload (required inputs)
- Description of the suspected exposure event (sanitized, no credentials or PII beyond what is strictly necessary to describe the exposure type).
- Trigger type (one or more from the trigger list above).
- Environment: is the exposure in a production org? (If unknown, assume yes.)
- Approximate time of discovery.
- Who discovered it and how.

## Escalation response path

**Step 1 — Pause**
Immediately recommend pausing any ongoing data sync, automation, or
configuration change that is contributing to the exposure. Do not delete
evidence. Do not attempt to silently fix the configuration without escalation.

**Step 2 — Preserve evidence**
Recommend capturing and preserving:
- Sanitized description of the configuration state (sharing rules, sharing
  sets, OWD, guest-user profile permissions, Data Cloud segment definitions,
  Marketing Cloud
data extension scope).
- Approximate time window of exposure.
- System or event logs if accessible (do not request log content containing PII).
- Change history (who changed what, when — from audit trail if available).

Evidence must not be modified or deleted. If litigation hold risk exists,
flag it immediately.

**Step 3 — Name controllers and processors**
Identify (using role/placeholder references, not real names):
- Which Salesforce org is the data controller.
- Which system (org, cloud, middleware) is acting as a data processor.
- Which third parties received or may have received the data.
- Whether a DPA exists between controller and processor.

**Step 4 — Escalate to privacy counsel and security**
Recommend immediate escalation to:
- Privacy counsel or Data Protection Officer (DPO) for assessment of
  notification obligations under applicable law (GDPR, CCPA, HIPAA, or
  other jurisdiction-specific requirements).
- Information security team for technical containment assessment.
- Salesforce Trust (
  https://help.salesforce.com/s/trust) if the exposure may involve a
  Salesforce platform-level issue.

Do not conclude that notification is required or not required — that is a
legal determination for qualified counsel.

**Step 5 — Document**
Produce a structured escalation record (salesforce-case-capsule with
escalation_gate_fired = `production-data-exposure`) containing:
- Trigger type(s) fired.
- Evidence preservation status.
- Controller/processor identification (placeholder references).
- Escalation recipients (roles, not personal identifiers).
- Open questions for privacy counsel.
- Do-not-do list.
- Decision owner (named human).
