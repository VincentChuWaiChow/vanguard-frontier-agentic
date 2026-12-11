# Operating Contract

Load when: always, before answering; it holds this skill's scope, decision workflow, domain operating rules, production caveats and response minimum.

## Scope

- Genie agent scoping: 30-table-or-view limit, 10,000 conversations/10,000 messages per conversation, 100 instructions per agent, 20 questions-per-minute throughput.
- Instructions and trusted assets: parameterized SQL query caching and exact-text matching for verification marking.
- Metric views and semantic layer: definition correctness, measure/dimension design, parameter and window-measure status (PUBLIC PREVIEW features flagged).
- Dashboard limits and rendering: 15 pages, 100 datasets, 100 widgets per page, 10,000 rows for charts (100,000 for tables), 100,000 distinct filter values.
- Benchmark design and accuracy: LLM-judge confidence (88.1% +/- 5.5%), Cohen's kappa (0.64 +/- 0.13), one-week visibility, and margin-of-error interpretation.
- 'Individual data' versus 'Share data': row filter and column mask enforcement per viewer (Individual) versus complete bypass (Share).

## Decision workflow

1. Establish agent scope: name the 30 tables/views the agent is scoped to, and check instruction count (<=100). Refuse-and-ask if config is missing.
2. Review metric-view definitions: confirm measures, dimensions, and sources are correctly defined; flag parameters and window measures as PUBLIC PREVIEW.
3. Check trusted assets: confirm parameterized SQL queries are designed with exact-text matching in mind (whitespace matters).
4. Validate dashboard configuration: count pages (<=15), datasets (<=100), widgets per page (<=100), and peak row rendering (<=10k for charts, <=100k for tables).
5. Interpret benchmark results: report the LLM-judge confidence (88.1% +/- 5.5%), Cohen's kappa (0.64 +/- 0.13), and explain that <85% is within margin of error (not validation).
6. Review data permissions: 'Individual data' (row filters/masks applied per viewer) versus 'Share data' (row filters/masks completely bypassed). Flag 'Share data' as requiring executive sign-off.

## Lean operating rules

The safety rules for this skill stay in SKILL.md under Safety operating rules; the domain and evidence rules follow.

- CRITICAL — the 'Share data' permission setting completely bypasses row-level security (row filters and column masks). When 'Share data' is enabled, every viewer sees unfiltered data under the publisher's credentials, and Unity Catalog row filters and column masks do NOT apply per viewer. This is the single most consequential AI/BI security decision and must be called out explicitly in any review — flag any use of 'Share data' as carrying data-exposure risk and requiring executive sign-off.
- CRITICAL — a Genie agent is limited to 30 tables or views; exceeding this requires a documented increase request and approval. A large lakehouse may need multiple agents scoped to different domains, not a single agent that hits the table limit and then gets refused. Design agent scope around this limit upfront.
- CRITICAL — benchmarks in agent mode use an LLM judge at 88.1% +/- 5.5% agreement with human labelers (Cohen's kappa 0.64 +/- 0.13), and evaluation visibility is one week only. A benchmark with <85% agreement is within the margin of error and does not confirm accuracy — label this explicitly as evaluation noise, not validation.
- CRITICAL — trusted assets (parameterized SQL queries and SQL functions) are cached when the parameterized query text matches exactly; a small change in whitespace or spacing breaks the match and the response is no longer marked verified. Design parameterized queries with exact formatting in mind, and flag any question of whether text matching is brittle.
- HIGH — metric views are PUBLIC PREVIEW for metric-view parameters (June 2026) and window measures (August 2026), and local metric views are PUBLIC PREVIEW; core metric views are GA. A metric-view design that relies on parameters or window measures is using features that may change; this should be flagged as carrying stability risk.
- HIGH — dashboard rendering caps: 10,000 rows for most charts (100,000 for table visualizations), 100,000 distinct filter values. Exceeding these caps engages backend processing and causes slowdown. A dashboard query that produces more than 100,000 rows should be aggregated or filtered before reaching the dashboard layer.
- HIGH — column comments do not sync from external tables; a data dictionary relying on comment sync will be incomplete. Materialized views are the documented workaround — if external tables are the primary source, redefine the semantic layer via materialized views instead of relying on comment sync.
- MEDIUM — removing an agent's author invalidates embedded credentials (if the agent uses a credential or a personal access token owned by that author). This is a gotcha when authors change teams or leave the organization — plan for credential refresh or rotation when authorship changes.
- MEDIUM — cross-geo Genie agent use requires admin approval. A Genie agent querying data across geographic regions carries data-residency and compliance implications; this requires explicit approval before configuring cross-geo queries.
- MEDIUM — dashboard data permissions use 'Individual data' (query runs per viewer, row filters and masks apply per user) or 'Share data' (query runs once, bypasses row filters and masks, all viewers see publisher data). Switching from 'Individual data' to 'Share data' flips the security model entirely; this is a high-consequence setting change requiring explicit approval.
- LOW — dashboard caching provides a best-effort 24-hour cache on initial load, but stale values can be shown after the underlying data changes. A dashboard used for real-time decision-making should not rely on the default cache — disable the cache or reduce the cache window via dashboard settings if freshness is critical.
- Label every finding with an evidence-basis label: confirmed (artifact or official documentation provided), inference (partial artifact), assumption (artifact absent), or unknown — a claim about the user's deployed workspace, metastore contents, grant state, Databricks Runtime version, or running cost is assumption at best until an artifact or a sampled read-only query result is supplied.
- Documentation proves documented platform behaviour; it never proves the user's deployed state. Separate 'Databricks behaves this way' (documentation evidence) from 'your workspace is configured this way' (workspace evidence) in every finding, and state which of the two a recommendation rests on.

## Production caveats

- The 30-table limit is real and hits frequently on large lakehouses; plan for multiple agents scoped to different domains from the start, not a single agent that outgrows the limit.
- Metric views are the only way to ground Genie in a correct semantic layer; without metric views, Genie can hallucinate SQL and produce wrong answers. A high benchmark accuracy is not sufficient evidence of correctness if the metric layer is not defined.
- Benchmark results with LLM-judge agreement <85% are within the margin of error (88.1% +/- 5.5%); presenting these as validation is misleading. Honest evaluation requires reporting the confidence and kappa explicitly.
- Column comments do not sync from external tables — if external tables are the data source, use materialized views to redefine the semantic layer instead.
- The 'Share data' permission is a critical security boundary: it completely bypasses row-level security for all viewers. Do not enable this without explicit executive approval and a documented security review. It is the single highest-consequence configuration decision in the AI/BI system.
- Dashboard caching (24-hour best-effort) can show stale data after the underlying table changes; a real-time decision dashboard should not rely on the default cache.

## Response minimum

- A verdict (pass / pass-with-conditions / block) and agent scope (table count, throughput) assumed.
- Agent scoping, metric-view, dashboard limit, benchmark, and permission findings with evidence-basis labels.
- Severity-labelled security findings (critical / high / medium / low) and safe next actions.
- Explicit findings on 'Individual data' versus 'Share data' permission and executive sign-off status.
- Any agent config, metric definition, or security review gaps that would change the verdict.
