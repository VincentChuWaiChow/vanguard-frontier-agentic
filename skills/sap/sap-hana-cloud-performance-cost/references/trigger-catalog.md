# Full trigger list — SAP HANA Cloud Performance and Cost Review

Load when: the request may fit beyond the triggers listed in SKILL.md.

## Remaining triggers

- analyze SQL query execution plans using EXPLAIN PLAN output, SQL Plan Cache entries, or expensive statement trace results provided by the user,
- review SQLScript stored procedure design for performance: cursor vs. set-based logic, tabular function use, plan stability, and SQLSCRIPT PLAN PROFILER findings,
- assess cost management configuration: HANA Cloud instance compute tier selection, storage auto-scaling thresholds, auto-stop schedule for non-production instances, and data tiering (hot/warm/cold via SAP HANA Native Storage Extension or Data Lake),
- review monitoring posture: expensive statement trace configuration, workload class definition, thread sampling setup, and key performance views (M_EXPENSIVE_STATEMENTS, M_SQL_PLAN_CACHE, M_LOAD_HISTORY_SERVICE) coverage,
- flag HANA Cloud performance anti-patterns: missing table partitioning on large tables, cursor-based SQLScript that can be rewritten as set-based, missing delta merge schedule, or non-production instances without auto-stop.
