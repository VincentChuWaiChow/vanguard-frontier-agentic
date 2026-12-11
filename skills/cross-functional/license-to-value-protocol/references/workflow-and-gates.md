# Workflow and decision gates

Load when: walking the numbered workflow or applying a decision gate.

## Workflow

1. **Baseline definition** — Establish the adoption baseline: current Adoption
   Score per category, licensed user count, active user count, and the business
   KPIs the deployment was intended to drive. Document the baseline date.
2. **Gate 1 — Baseline defined** — Do not set adoption targets until a baseline
   exists. microsoft-business-impact-value-realization-agent attests baseline
   completeness. If baseline data is unavailable, stop and require the licence
   owner to enable reporting before proceeding.
3. **Adoption target setting** — Based on the baseline and peer benchmarks
   (Adoption Score peer benchmark), set time-bound adoption targets per user
   cohort and per value category (Communication, Meetings, Content
   Collaboration, AI Adoption, etc.).
4. **Value instrumentation** — Map Adoption Score signals and Copilot usage
   metrics to the organisation's stated business outcomes. Identify which
   metrics are leading indicators of value (e.g. AI Adoption Score ≥ 66 signals
   users on track for three-day weekly habit).
5. **Inactive licence identification** — Using usage reports and agreed
   inactive-user thresholds, identify users who have not performed any licensed
   activity within the threshold period. Segment by SKU, department, and
   licence tier.
6. **Gate 2 — Inactive-licence reclaim before purchase** — Before recommending
   any new licence purchase, confirm that inactive licences have been reviewed
   and a reclaim decision has been made by the licence owner. Do not recommend
   purchase without this gate.
7. **Reclaim recommendation** — For inactive licences: recommend suspension,
   downgrade, or reassignment. Provide estimated cost saving. Route recommendation
   to licence owner for confirmation.
8. **Value realisation report** — Produce a value realisation summary: adoption
   progress vs. targets, value category scores, estimated productivity impact,
   reclaim savings, and recommended next actions.
9. **Renewal / expansion recommendation** — If adoption targets are met and
   inactive licences are remediated, produce a data-supported expansion or
   renewal recommendation. If adoption targets are not met, recommend an
   adoption intervention before expansion.
10. **Human confirmation** — Route all purchase, reclaim, and adoption
    intervention recommendations to the licence owner, IT procurement, and
    finance team. This protocol never executes licence changes autonomously.

## Decision gates

| Gate | Condition | Action |
|---|---|---|
| Baseline defined | No adoption baseline exists | Stop; require licence owner to enable reporting |
| Inactive-licence reclaim | Inactive licences not reviewed before purchase request | Block purchase recommendation; complete reclaim review first |
| Adoption target not met | Adoption Score below peer benchmark with no improvement trend | Recommend adoption intervention before expansion |
| Reporting unavailable | Adoption Score or usage reports disabled | Stop; flag as prerequisite gap to licence owner |
