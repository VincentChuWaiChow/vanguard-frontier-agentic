# Workflow

Load when: you execute the protocol steps or review where an escalation gate fires.

## Workflow

1. **Oversharing baseline** — Run (or review) the Microsoft Purview DSPM Data
   Risk Assessment and SAM Content Management Assessment. Identify sites with
   EEEU access, broken permission inheritance, ownerless sites, inactive sites,
   and sensitive content exposed broadly.
2. **Interim protections** — Before remediating, apply SAM Restricted Content
   Discovery (RCD) to exclude high-risk sites from Copilot discovery. Apply
   Purview DLP policies scoped to the Copilot location to exclude sensitive
   content from grounding.
3. **Sensitivity label review** — Confirm that sensitivity labels are published
   to all users in scope. Identify content lacking labels on high-risk sites.
   Draft labelling recommendations for data owners.
4. **Permissions remediation** — For sites flagged as high-risk: remove
   excessive access and company-wide sharing links, correct broken inheritance,
   rescope sharing to approved users or groups, confirm site ownership.
5. **Gate 1 — Oversharing remediation sign-off** — Confirm that all
   critical-risk sites have been remediated or have accepted interim protections.
   Do not proceed to Copilot enablement without this sign-off from the data
   owner and copilot-governance-maestro-agent.
6. **Identity layer check** — Invoke m365-identity-zero-trust-agent to confirm
   that Conditional Access policies for Copilot users enforce MFA and device
   compliance. Flag any gaps.
7. **DLP guardrails** — Confirm DLP policies cover the Copilot location and
   are actively monitoring sensitive content interactions. Validate Insider Risk
   Management (IRM) adaptive protection is configured for high-risk users.
8. **Gate 2 — Permissions baseline** — Produce a permissions baseline document:
   confirmed label coverage rate, EEEU status, high-risk site count (open vs.
   remediated), DLP policy coverage. This is the minimum viable baseline
   before Copilot enablement.
9. **Copilot readiness recommendation** — copilot-governance-maestro-agent
   produces a go / conditional-go / no-go recommendation per user group.
   Conditional-go requires time-bound remediation commitments.
10. **Human confirmation** — Route the readiness recommendation to the data
    owner, security team, and Copilot programme owner for final sign-off.
    This protocol never enables Copilot autonomously.
