# Operating rules — SAP Signavio Process Mining Value Review

Load when: classifying findings and assigning severity before recommending remediation.

## Lean operating rules

- Classify process mining findings before recommending. Every finding must be assigned to an analytical domain (event log coverage / process discovery / conformance / bottleneck analysis / rework analysis / value realization / S/4HANA linkage) before a recommendation is proposed.
- Event log coverage determines analytical validity. If the event log does not capture the full end-to-end process (missing handoff events, truncated case journeys, incomplete attribute capture), all downstream mining findings are potentially misleading. Coverage gaps must be classified first.
- Conformance checking without a target model is not conformance checking. Conformance analysis requires an explicit reference process model. Mining that produces a process map without comparing it to a defined target state measures actual behavior, not deviation from intent.
- Bottleneck attribution must reach a root cause. Identifying that step X has a long average waiting time is a first-order observation, not an actionable finding. The review must assess whether the root cause (system response time, resource shortage, approval queue depth, external dependency) has been identified and whether it is addressable.
- Value realization requires measurement, not projection. A process mining engagement that produces a prioritized list of improvement opportunities but does not track post-implementation outcomes has delivered analysis, not value realization. The distinction matters for ROI justification.
- S/4HANA process improvement linkage must be specific. General statements that process mining "informs the S/4HANA roadmap" are insufficient. The link should identify which specific SAP Best Practice process variant, automation capability, or clean core decision is supported by which specific mining finding.
- Evidence from user-provided artifacts or official SAP Signavio documentation takes precedence over inference.
- Load only the reference needed for the analytical domain under review.
