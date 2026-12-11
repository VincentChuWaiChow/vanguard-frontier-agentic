# Full trigger list — SAP Analytics Cloud Planning Governance Review

Load when: the request may fit beyond the triggers listed in SKILL.md.

## Remaining triggers

- review allocation step design: allocation method selection (spread, distribution, breakback), driver dimension choice, and allocation result validation approach,
- assess value driver tree (VDT) design for formula correctness, node connectivity, and planning model binding,
- audit multi-action configuration for step ordering, action dependencies, and failure handling between actions,
- review live connection vs. import connection decisions for each SAC model: connection type appropriateness, import schedule cadence, incremental load vs. full refresh trade-offs,
- evaluate data access control: role assignment (BI Admin, Planner, Viewer, custom roles), team-level data access, dimension member-level access restrictions in planning models,
- flag planning anti-patterns: missing version locking after actuals close, overly complex data action scripts, unbounded allocation hierarchies, or stories consuming too many import models without caching.
