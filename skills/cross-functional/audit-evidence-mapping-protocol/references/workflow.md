# Workflow

Load when: you execute the protocol steps or review where an escalation gate fires.

## Workflow

1. **Ingest control framework** — receive the control list and map each control to a workload and evidence type (audit log, configuration export, access review, policy document).
2. **Scope workloads** — confirm which Microsoft 365 services and Dynamics 365 environments are in scope; note licensing tier (Audit Standard vs. Audit Premium) as it affects default retention (180 days vs. 1 year vs. 10 years with add-on).
3. **Discover evidence artifacts** — for each control, identify the evidence artifact location (Purview Audit log, SharePoint document library, Entra ID access review, Power Platform DLP report).
4. **Verify retention status** — confirm that audit log retention policies cover the required period; flag any control whose evidence falls under the 180-day standard default that requires a longer period.
5. **Check legal-hold coverage** — if a legal hold is active, confirm that evidence in scope is covered by an eDiscovery hold; flag uncovered artifacts.
6. **Identify evidence gaps** — produce a gap register: controls with missing artifacts, expired retention, or uncovered legal-hold scope.
7. **Escalation gate: evidence completeness** — if gap register is non-empty, pause and escalate to compliance owner and m365-maestro-agent for Purview remediation.
8. **Escalation gate: retention or legal-hold deficiency** — if retention is insufficient or a legal hold is not in place, stop and escalate to the Purview compliance administrator and legal owner before proceeding.
9. **Assemble attestation package** — for each control, compile: control ID, evidence artifact reference, evidence location, retention expiry, legal-hold status, evidence quality rating (complete / partial / missing), and open questions.
10. **Review for privilege and privacy sensitivity** — label package sections with privilege sensitivity and privacy sensitivity before handoff.
11. **Hand off to compliance owner** — deliver attestation package with a do-not-do list and open questions; require human sign-off before any evidence is transmitted to an external auditor or regulator.
