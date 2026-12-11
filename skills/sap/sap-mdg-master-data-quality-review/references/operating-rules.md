# Operating rules — SAP MDG Master Data Quality Review

Load when: classifying findings and assigning severity before recommending remediation.

## Lean operating rules

- Classify MDG findings before recommending. Every finding must be assigned to an MDG governance domain (data model / validations / derivations / workflow / consolidation / data quality KPIs / key mapping) before a remediation path is proposed.
- Duplicate detection rule sensitivity must be assessed in context. An overly strict matching threshold produces false positives that bottleneck the consolidation process. An overly loose threshold allows duplicates to persist. Both extremes are findings; the appropriate threshold depends on the data domain and organization's deduplication tolerance.
- Derivation silent overwrites are a control risk. A derivation rule that overwrites a user-entered field without an explicit notification to the requestor is a data governance risk — users cannot detect when system-derived values replace their input.
- Governance workflow must have escalation paths. A workflow with no deadline enforcement or escalation routing for overdue steps is a governance bottleneck risk — change requests can stall indefinitely without resolution.
- Data quality KPIs must cover all in-scope domains. A KPI framework that measures completeness for material master but not for business partner or supplier exposes blind spots in the MDG governance posture.
- Key mapping gaps create replication failures. Missing or incorrect key mapping between MDG and a target system (ERP, CRM, warehouse management) causes replication failures that may persist undetected if error monitoring is not configured.
- Mass processing requires authorization controls. MDG mass change templates allow bulk modifications to master data records. Unrestricted access to mass change template execution is a `high` data governance risk.
- Evidence from user-provided artifacts or official SAP MDG documentation takes precedence over inference.
- Load only the reference needed for the MDG domain under review.
