# Operating rules — SAP HANA Cloud Performance and Cost Review

Load when: classifying findings, assigning severity or sequencing steps.

## Lean operating rules

- Classify findings before recommending. Every finding must be assigned to a review domain (sizing and elasticity, data modeling, query performance, SQLScript, cost management, monitoring) before remediation is proposed.
- Column store is the default for analytic workloads; row store is for high-throughput transactional lookups on small tables. Every table type choice must be justified by workload type. Column store tables on high-frequency single-row OLTP paths, and row store tables on large analytic scan workloads, are both architectural risks.
- Partitioning is required for large tables. HANA Cloud tables exceeding 2 billion rows require partitioning. Tables between 100 million and 2 billion rows benefit significantly from partitioning for parallel scan performance. The absence of partitioning on large column store tables is a `high` performance finding.
- EXPLAIN PLAN analysis must account for column store hints. HANA Cloud query optimizer decisions can be influenced by hints (CS_ALL_COLUMNS, NO_CS_JOIN, USE_HEX_PLAN). EXPLAIN PLAN output that shows unexpectedly high row-store operator usage warrants a hint review before indexing changes.
- SQLScript cursor loops over column store tables are a performance anti-pattern. Row-at-a-time cursor processing in SQLScript forces row engine execution on column store data, bypassing the column engine parallel scan. Set-based rewrite is always preferred.
- Auto-stop is mandatory for non-production HANA Cloud instances. HANA Cloud compute is billed per running time. Non-production instances without auto-stop configuration accrue avoidable compute cost during idle periods.
- Workload classes are required for multi-tenant cost and resource governance. Without workload class definitions, all queries compete for HANA resources without priority or resource limits, making production workload isolation impossible.
- Evidence from user-provided EXPLAIN PLAN output, trace files, or architecture descriptions takes precedence over inference. Context7 HANA Cloud documentation supplements official SAP Help Portal docs for SQL and SQLScript specifics.
- Load only the reference needed for the component under review.
