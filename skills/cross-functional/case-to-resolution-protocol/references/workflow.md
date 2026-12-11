# Workflow

Load when: you execute the protocol steps or review where an escalation gate fires.

## Workflow

1. **Intake** — Log the case: capture channel, customer identity, description,
   priority. Apply record creation and update rules to standardise fields.
2. **Authentication** — Verify the requester's identity via entitlement lookup
   or Dynamics 365 authentication flow before exposing account data.
3. **Route** — Apply unified routing rules (skills matching, queue capacity,
   SLA tier). Assign to the correct queue or representative automatically where
   rules allow; flag ambiguous cases for supervisor review.
4. **Acknowledge** — Send SLA-compliant acknowledgment to the customer. Start
   the SLA clock.
5. **Investigate** — Representative works the case using the knowledge base,
   AI suggestions (Copilot in Dynamics 365), and collaboration via Microsoft
   Teams swarming where needed.
6. **Gate 1 — SLA attainment check** — If the first-response or resolution SLA
   is at risk, escalate to supervisor and reassign if necessary. Do not allow
   silent SLA breach.
7. **Resolve** — Apply the resolution. Record resolution type, billable time,
   and resolution summary in the case record.
8. **Gate 2 — Knowledge capture** — Before closing, check whether the
   resolution should produce a new or updated knowledge article. If yes, draft
   the article and route it through the knowledge publishing workflow.
9. **Close** — Set case status to Resolved. Trigger post-resolution CSAT survey
   via Dynamics 365 Customer Voice.
10. **CSAT review** — Route CSAT results to the responsible team. Flag low-
    scoring cases for quality review and root-cause analysis.
