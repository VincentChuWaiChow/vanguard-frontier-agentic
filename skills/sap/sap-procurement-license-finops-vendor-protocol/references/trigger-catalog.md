# Full trigger list — SAP Procurement / License / FinOps / Vendor Protocol

Load when: deciding whether a request fits this protocol beyond the headline triggers.

## Additional triggers

Activate this protocol when one or more of the following conditions apply:

- A RISE with SAP contract event arises — SLA breach, support escalation, hyperscaler region change, contract renewal, or exit clause evaluation.
- Vendor lock-in risk has been identified — single-vendor dependency on BTP services with no exit path documented, or architectural decisions that increase switching costs without business justification.
- Contractual exposure has been flagged — penalty clauses, auto-renewal commitments, minimum consumption guarantees, or true-up obligations approaching a deadline.
- Underused or idle subscriptions exist — BTP service subscriptions that have not been consumed for 60 days or more, or CF/Kyma environments with zero workloads.
- Over-provisioned services are suspected — entitlement quota far exceeding actual measured consumption, or CPEA/BTPEA credits allocated to services with near-zero usage.
