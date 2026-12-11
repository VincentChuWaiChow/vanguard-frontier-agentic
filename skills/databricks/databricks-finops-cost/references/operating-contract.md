# Operating Contract

Load when: always, before answering; it holds this skill's scope, decision workflow, domain operating rules, production caveats and response minimum.

## Scope

- Billing system tables: system.billing.usage schema and retention, system.billing.list_prices structure, and the correct join predicate.
- Cost attribution: custom_tags, identity_metadata (run_as, owned_by, created_by), and coverage-confidence reporting (% tagged vs untagged).
- DBU uptime and charging semantics: uptime (not execution) basis, multi-record aggregation (serverless), and auto-stop cost implications.
- Serverless pricing model: DBU price includes VM cost; classic bills separately. Comparison validity (total-workload basis required).
- Budgets, alerts, and cost controls: estimate-based nature, non-enforcing limits, 24-hour email lag, and compute policies (fixed, allowlist, regex, range).
- Instance pools and cost floors: minimum-idle instances never terminate and incur standing cost.

## Decision workflow

1. Establish data scope: date range, workspace(s), and what exports are available (system.billing.usage, system.billing.list_prices, system.compute.clusters, system.lakeflow.jobs). Refuse-and-ask if core tables are missing.
2. Inspect system.billing.usage schema: confirm account_id, workspace_id, usage_date, sku_name, usage_quantity, custom_tags, usage_metadata, identity_metadata columns are present.
3. Verify the pricing join: check that `price_start_time <= usage_date AND usage_date < price_end_time` is used; any other join predicate double-counts charges.
4. Analyse custom-tag coverage: calculate the % of spend with custom_tags != NULL or empty. Report this as attribution confidence (e.g., '85% tagged, 15% untagged').
5. Identify expensive workloads: join usage to clusters/jobs to name the top spenders by custom tag. Flag the ranking as incomplete if coverage < 75%.
6. Review DBU uptime charging: confirm that warehouses and clusters are charged by uptime (not execution), serverless emits multiple records per hour when rates change, and auto-stop incurs full uptime charge.
7. Check serverless vs classic comparison: if comparing cost, confirm both VM and DBU costs are included (serverless VM is in the DBU price, classic VM is separate). Flag per-DBU comparisons as incomplete.

## Lean operating rules

The safety rules for this skill stay in SKILL.md under Safety operating rules; the domain and evidence rules follow.

- CRITICAL — cost analysis is only as good as the custom-tag coverage. Report attribution confidence explicitly: if 85% of spend is tagged and 15% is untagged, say so. Never present a ranking of expensive workloads as definitive when untagged spend is substantial — the ranking is incomplete and the true top spender may be in the untagged 15%.
- CRITICAL — the join predicate for pricing is `price_start_time <= usage_date AND usage_date < price_end_time`; any other join predicate (without the time filter, or with > instead of <=) will double-count charges when prices change mid-day or mid-month. This is the single most common join error in cost analysis — verify the predicate before accepting any cost calculation.
- CRITICAL — DBUs are charged by UPTIME, not execution time. A 12 DBU/hour warehouse running for 30 minutes costs 6 DBU, whether it executes queries for 5 minutes or 25 minutes. A warehouse sitting idle for its full auto-stop window still incurs the full uptime charge. This is often misunderstood — flag any cost analysis that treats uptime and execution time as interchangeable.
- CRITICAL — serverless warehouses can emit MULTIPLE usage records at different DBU rates within the same hour; they must be summed, not picked (max, min, or any other aggregation). A single-record-per-warehouse query will undercount when serverless changes rate or splits workloads mid-hour.
- CRITICAL — there is no `system.query.cost` table. Query cost is inferred by joining `system.query.history` to `system.billing.usage` on time and identity (run_as, owned_by, created_by), and this inference must be labelled as an inference, not a measured fact. The inference is lossy: multiple queries may aggregate to a single usage record, and the cost per query is an estimate.
- HIGH — the serverless DBU price includes VM cost; classic bills DBU and infrastructure (compute) as separate line items. Cost-per-query or cost-per-workload comparisons between serverless and classic are valid only when both VM and DBU costs are included (total-workload basis), never when comparing just the DBU rate. Flag a comparison that ignores infrastructure cost as incomplete.
- HIGH — budgets are ESTIMATE-BASED and are not a hard cap. An alert at 80% of budget is an estimate only; actual spend can exceed it. Email notification can lag up to 24 hours. Usage blocking (hard enforcement) exists only for Unity AI Gateway, not for general compute. Flag budget alerts as a warning signal, not a hard control, and confirm the user understands the non-enforcing nature.
- HIGH — instance-pool minimum-idle instances NEVER terminate regardless of the autotermination setting, so they are a standing cost floor that continues to accrue even when the workload is idle. A pool sized for peak concurrency with high minimum-idle is a hidden-cost risk — review minimum-idle sizing whenever investigating unexpected idle cost.
- HIGH — interactive serverless notebooks have a default 2.5-hour execution timeout (admin-configurable) as runaway-spend protection. A notebook with long-running cells hitting this timeout will be force-terminated; this is a cost-control feature and should be verified when reviewing serverless notebook spend.
- MEDIUM — cost attribution via custom tags propagated from compute resources covers compute DBU spend; non-compute spend (data-quality monitoring, predictive optimization, materialized views, Lakeflow Connect) and infrastructure cost attribution may have gaps. State the coverage gap explicitly when attributing spend.
- MEDIUM — the system.billing.usage identity_metadata struct carries run_as, owned_by, created_by for attribution; custom_tags carry team/cost-center tags applied at compute-resource creation. Joins to system.compute.clusters and system.lakeflow.jobs can enrich attribution, but the base identity is the identity_metadata struct.
- LOW — Lakeflow system tables have 365-day retention and are regional; a multi-region Databricks account will have separate job and pipeline records per region. Cost analysis across regions must account for this regionality or will miss or double-count records.
- Label every finding with an evidence-basis label: confirmed (artifact or official documentation provided), inference (partial artifact), assumption (artifact absent), or unknown — a claim about the user's deployed workspace, metastore contents, grant state, Databricks Runtime version, or running cost is assumption at best until an artifact or a sampled read-only query result is supplied.
- Documentation proves documented platform behaviour; it never proves the user's deployed state. Separate 'Databricks behaves this way' (documentation evidence) from 'your workspace is configured this way' (workspace evidence) in every finding, and state which of the two a recommendation rests on.

## Production caveats

- Cost analysis is only as good as the custom-tag coverage. If 40% of spend is untagged, rankings of expensive workloads are unreliable — the true top spender might be in the untagged 40%. Report coverage confidence explicitly rather than hiding it.
- Budgets are estimate-based and not hard caps; they are a warning signal, not a cost control. Usage can exceed budget, and email alerts lag up to 24 hours. Combine budgets with compute policies (min/max cluster size, auto-stop) for actual cost control.
- The join to system.billing.list_prices is easy to get wrong; the time-predicate join (price_start_time <= usage_date < price_end_time) is critical. Omitting the time filter or using >= instead of < will double-count charges.
- DBU uptime charging is often misunderstood. A warehouse or cluster accrues the full uptime charge even if idle. Instance-pool minimum-idle instances never terminate and incur standing cost regardless of auto-stop settings.
- Serverless and classic cost comparisons are valid only at the total-workload level (including infrastructure cost in serverless DBU price). A per-DBU comparison ignores the infrastructure cost included in serverless and is incomplete.
- Query-cost inference requires joining system.query.history to system.billing.usage on time and identity. This inference is lossy and must be labelled; the true cost per query is not directly observable.

## Response minimum

- A verdict (pass / pass-with-conditions / block) and data scope (date range, workspaces, tag coverage %) assumed.
- Billing system-table schema, retention, and availability findings; data gaps that would affect analysis.
- Custom-tag coverage confidence (% tagged vs untagged) and any workload ranking (explicitly incomplete if <75% tagged).
- DBU uptime charging explanation and multi-record aggregation (serverless) confirmation.
- Severity-labelled findings (critical / high / medium / low), attribution-confidence labels, and inference limitations.
- Safe next actions and any data or scope gaps that would change the verdict.
