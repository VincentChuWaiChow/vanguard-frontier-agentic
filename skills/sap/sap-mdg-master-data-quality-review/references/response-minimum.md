# Response minimum — SAP MDG Master Data Quality Review

Load when: composing the final response.

## Response minimum

Return, at minimum:

- **Problem classification**: MDG governance domain(s) affected (data model / validations / derivations / workflow / consolidation / data quality KPIs / key mapping) and specific finding(s) per domain.
- **Evidence used**: documentation-based / user-provided evidence / inference.
- **Risk level**: critical (governance bypass, undetected duplicate propagation, unrestricted mass change execution) / high (derivation silent overwrite, missing escalation path, key mapping gap causing replication failures, KPI blind spot for a high-risk domain) / medium (workflow bottleneck, duplicate threshold misconfiguration, incomplete KPI rule mapping) / low (best practice deviation in data model design).
- **Recommended action**: specific configuration or process remediation per finding (BRFplus rule addition, derivation notification step, workflow escalation configuration, matching threshold adjustment, KPI rule extension, key mapping completion, mass change authorization tightening, etc.).
- **Refusal / escalation triggers**: if a finding requires live MDG system access to evaluate (active change request status, live data quality scores, replication queue state), state clearly that live inspection is out of scope and ask the user to supply the relevant export or description.
- **Business impact**: data quality degradation risk, regulatory compliance gap (data accuracy for financial reporting, supplier risk management), operational process disruption from replication failures, or audit finding risk.
- **Next verification step**: confirm recommended configuration changes against the current MDG setup in a development or quality system before promoting to production.
