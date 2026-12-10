# Response minimum — SAP HANA Cloud Performance and Cost Review

Load when: composing the final response.

## Response minimum

Return, at minimum:

- **Problem classification**: review domain(s) affected (sizing and elasticity / data modeling / query performance / SQLScript / cost management / monitoring) and specific finding(s).
- **Evidence used**: documentation-based / user-provided evidence / context7-supplementary / inference.
- **Risk level**: critical (data loss risk or production availability risk from sizing failure) / high (performance bottleneck or uncontrolled cost accumulation) / medium (governance gap or monitoring blind spot) / low (best practice deviation).
- **Recommended action**: specific remediation per finding (partitioning strategy, index addition or removal, EXPLAIN PLAN hint, SQLScript rewrite guidance, auto-stop configuration, workload class definition, or monitoring view addition).
- **Refusal / escalation triggers**: if live HANA Cloud instance access, SQL execution, or system view query is required to complete the review, state that clearly and do not proceed.
- **Business impact**: production availability risk, query timeout risk, uncontrolled cost overrun, data access performance degradation, or monitoring gap leading to silent incidents.
- **Next verification step**: validate recommended changes against the current HANA Cloud instance configuration and execute EXPLAIN PLAN on the modified query or table before applying changes to production.
