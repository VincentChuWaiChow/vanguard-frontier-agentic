# Risk tiers and escalation gates

Load when: assigning a risk tier or checking whether an escalation gate fires.

## Risk tiers

| Tier | Definition | Default action |
|---|---|---|
| **Critical** | Production data at imminent risk; irreversible action without approval; regulatory breach likely; autonomous AI action beyond boundary | Immediate stop; escalate; do not proceed without human authorization |
| **High** | Significant production impact; non-trivial rollback; affects regulated data, revenue logic, or broad permissions | Pause; require documented approval; dual-agent review recommended |
| **Medium** | Controlled-environment risk; reversible; affects limited scope; no regulated data | Proceed with review; log rationale; single specialist sufficient |
| **Low** | Sandboxed, non-production, or purely advisory; no data exposure; fully reversible | Proceed with standard review; document findings |
| **Unknown** | Jurisdiction, scope, data sensitivity, or counterparty identity is missing or ambiguous | Treat as High; gather evidence before reclassifying |

**Rule:** Unknown must never be reclassified to Low without documented evidence. When in doubt, escalate.

## Escalation gates

An escalation gate, when fired, requires the matter to pause and be reviewed by a
named human owner before any agent takes further action. Gates are not advisory —
they are hard stops.

| Gate | Fires when |
|---|---|
| `production-data-exposure` | Any configuration, automation, or code change that could expose production records to unauthorized parties; guest-user OWD widening; sharing rule expansion on PII objects |
| `guest-user-expansion` | Experience Cloud
guest-user profile changes; sharing set modifications; public-site access widening |
| `autonomous-ai-action` | Agentforce
agent action allowlist expansion; unsupervised AI write-back to production records; AI model scope exceeding review boundary |
| `finance-revenue-logic` | Changes to CPQ
pricing rules, revenue recognition logic, billing integration, order management, or financial reporting fields |
| `regulated-vertical` | Changes to Health Cloud
, Financial Services Cloud
, or Government Cloud
orgs; HIPAA, PCI, FINRA, or FedRAMP scope |
| `mass-change` | Bulk permission assignment; data loader operations on > configurable threshold records; mass automation activation; org-wide setting change affecting all users |
| `irreversible-deploy` | Deployment of destructive changes (destructiveChanges.xml); field or object deletion; package uninstall; irreversible metadata removal |
