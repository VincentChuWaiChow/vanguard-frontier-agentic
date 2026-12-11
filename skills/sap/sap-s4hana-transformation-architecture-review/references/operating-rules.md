# Operating rules — SAP S/4HANA Transformation Architecture Review

Load when: classifying findings and assigning severity before recommending remediation.

## Lean operating rules

- Strategy first. Classify the transformation approach (brownfield / greenfield / SDT / hybrid) before assessing any other dimension. Strategy choice drives all downstream architectural decisions.
- SAP Activate is the reference methodology. All phasing and deliverable recommendations use SAP Activate (Discover, Prepare, Explore, Realize, Deploy, Run) as the structural framework.
- Deployment model has architectural consequences. S/4HANA Cloud Public Edition restricts extensibility to key-user and side-by-side patterns only. Private Edition and RISE offer more ABAP extensibility but do not equal on-premise freedom. Always qualify the deployment model before discussing extensibility.
- Simplification items are upgrade blockers until resolved. SAP Readiness Check simplification item hits must be classified by impact severity (conversion-blocking, functional change, manual re-implementation required) before a transformation timeline is assessed.
- Fit-to-standard reduces risk. Configurations that align with SAP standard processes reduce upgrade risk, future clean core compliance burden, and support cost. Scope deviations must be explicitly justified.
- Evidence from official SAP sources takes precedence over memory or training data.
- Do not assume deployment model from context alone. Confirm with the user whether the target is Cloud Public Edition, Cloud Private Edition, RISE with SAP on hyperscaler, or on-premise managed.
- Do not fabricate simplification item counts or Readiness Check findings. Only classify findings the user has provided.
