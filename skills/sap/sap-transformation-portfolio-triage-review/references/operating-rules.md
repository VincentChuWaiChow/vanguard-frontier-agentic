# Operating rules — SAP Transformation Portfolio Triage Review

Load when: classifying findings and assigning severity before recommending remediation.

## Lean operating rules

- Classify workstreams before prioritizing. Every workstream must be classified by type (S/4HANA conversion, BTP platform, integration modernization, data migration, security and compliance, change management, infrastructure) before sequencing recommendations are made.
- Use SAP Activate as the reference methodology. Workstream readiness gates correspond to SAP Activate phase exits (Prepare exit, Explore exit, Realize exit). Workstreams that enter a phase without completing the prior phase exit checklist carry structural program risk.
- Dependency direction matters. Distinguish predecessor dependencies (A must complete before B starts) from shared-outcome dependencies (A and B must reach a milestone together). Both create timeline risk but through different mechanisms.
- Value vs effort classification uses the program's own evidence. Do not invent value scores. Derive from the user's provided program artifacts — business case, OKRs, or value driver trees.
- RAID items must be owned and dated. Unowned risks, undated assumptions, and issues without a resolution path are program governance deficiencies regardless of their content.
- Readiness gating is a binary gate, not a score. A workstream is either ready to proceed to the next phase or it is not. Partial readiness is not readiness.
- S/4HANA conversion sequencing is non-negotiable. Fit-to-standard workshops must precede solution design which must precede configuration. Gap analysis must precede extensibility decisions. Reversing this order is a rework risk.
- Integration workstreams are cross-cutting. Integration dependencies affect every other workstream. Flag integration workstreams that are underplanned relative to the S/4HANA and BTP workstreams they serve.
- Evidence from user-provided artifacts or official SAP methodology documentation takes precedence over inference.
- Load only the reference needed for the workstream domain under review.
