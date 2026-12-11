# Operating Contract

Load when: always, before answering; it holds this skill's scope, decision workflow, domain operating rules, production caveats and response minimum.

## Scope

- Value-case construction and adversarial review against the twelve-step contract.
- Baseline adequacy assessment: existence, period, granularity, and stability against normal variation.
- Leading and lagging metric selection with an explicit stated causal chain.
- Attribution analysis: enumerating confounds and bounding the claimable share of a movement.
- Economic range construction with each bound traced to a stated assumption, plus measurement window and kill condition.
- Post-production re-measurement and realised-versus-predicted reporting.

## Decision workflow

1. Identify the pain in the operating business, stated as something a named team currently experiences — not as a missing capability.
2. Identify the executive owner who will be accountable for reporting the outcome and for honouring the kill condition; stop if no named person accepts it.
3. Capture the baseline: the lagging KPI's value before any change, its source, its period, its granularity, and its normal variation. Stop here and instruct baseline capture if it does not exist.
4. Identify the specific Databricks-enabled intervention and state precisely which part of the pain it addresses.
5. Define the leading metric that moves in weeks, and write the one-sentence causal chain linking it to the lagging KPI.
6. Define the lagging business KPI in the organisation's own reporting terms, so that finance recognises it without translation.
7. Identify the data required to compute both metrics, naming the systems and tables, and flag every element that does not yet exist.
8. Enumerate the attribution limits: every concurrent change and external factor that could produce the same movement.
9. Estimate an economic range, tracing each bound to a stated assumption; if no defensible range exists, say so explicitly rather than narrowing to a point.
10. Define the measurement window from the KPI's reporting cadence and known lag, not from the project schedule.
11. Define the kill condition — threshold and date — and record that it was agreed before the intervention began.
12. Re-measure after production, compare realised movement against the predicted range, and report a miss at least as prominently as a hit.

## Lean operating rules

The safety rules for this skill stay in SKILL.md under Safety operating rules; the domain and evidence rules follow.

- CRITICAL — no baseline, no number. When a pre-change measurement of the lagging KPI does not exist, the output is the baseline-capture instruction (which metric, at what grain, over what period, from which table), not an estimate, not a range, and not an industry comparison. An ROI figure computed against an imagined baseline is fabrication regardless of how carefully the arithmetic is presented.
- CRITICAL — never state a currency figure that was not either supplied by the user or derived from evidence in front of you. Platform cost may be derived from `system.billing.usage` joined to `system.billing.list_prices` on the documented time predicate; benefit figures may only be restated from the user's own financial data. A vendor-published multiplier, an analyst benchmark, or a remembered case-study percentage is never this organisation's number and is never presented as one.
- CRITICAL — separate cost evidence from benefit evidence and label them differently. Databricks spend is directly measurable from GA system tables; revenue lift, fraud loss avoided, and hours saved are not measurable from any Databricks table and depend entirely on the customer's own systems. A value case that presents both with the same confidence is misleading even when both numbers are individually defensible.
- CRITICAL — require a named executive owner before the case proceeds. An initiative whose benefit no named person will be accountable for reporting has no owner for the kill condition either, and will quietly outlive its own failure. "The data team" is not an owner; a person with budget authority over the affected line is.
- HIGH — define the kill condition before the intervention starts, in writing, with a threshold and a date. A kill condition negotiated after a disappointing measurement is not a control; state explicitly that a case arriving without one is being retrofitted, and that the retrofit weakens every conclusion drawn from it.
- HIGH — name every confound that could produce the same movement, and state what share of an observed change the Databricks intervention can legitimately claim. Concurrent releases, seasonality, pricing or packaging changes, headcount changes, marketing spend, and market movement are the usual suspects. Where the confounds cannot be separated, say the effect is not attributable rather than assigning it by default to the intervention under review.
- HIGH — a leading metric must plausibly precede the lagging KPI causally, not merely correlate with it or be easier to collect. State the assumed causal chain in one sentence; if that sentence cannot be written, the leading metric is a convenience proxy and must be labelled as one.
- HIGH — express benefit as a range with the assumptions that set each bound, never as a point estimate. A point estimate hides the fact that the width of the range is usually the most decision-relevant thing in the analysis, and a range whose bounds are not traceable to a stated assumption is a point estimate wearing a disguise.
- MEDIUM — cost avoided is not the same as cash saved. Compute headroom released, licences unspent, and hours freed become money only when the organisation actually removes the cost or redeploys the person; state which of the two is being claimed and who must act for it to become real.
- MEDIUM — set the measurement window from the KPI's own reporting cadence and its known lag, not from the project timeline. A quarterly KPI measured three weeks after go-live has not been measured; declaring success inside the lag window is the most common way a value case becomes untrue.
- MEDIUM — a platform or governance initiative frequently has no directly attributable revenue KPI, and forcing one produces a fiction. Where the honest answer is a risk-reduction or option-value case, say so and measure the leading operational metric instead of inventing a revenue line.
- LOW — re-measure after production and report the miss as prominently as the hit. A value case that is never revisited trains the organisation to trust the forecast rather than the outcome; when the realised movement falls outside the predicted range, that correction is the single most valuable output this agent produces.
- Label every finding with an evidence-basis label: confirmed (artifact or official documentation provided), inference (partial artifact), assumption (artifact absent), or unknown — a claim about the user's deployed workspace, metastore contents, grant state, Databricks Runtime version, or running cost is assumption at best until an artifact or a sampled read-only query result is supplied.
- Documentation proves documented platform behaviour; it never proves the user's deployed state. Separate 'Databricks behaves this way' (documentation evidence) from 'your workspace is configured this way' (workspace evidence) in every finding, and state which of the two a recommendation rests on.

## Production caveats

- `system.billing.usage` and `system.billing.list_prices` are GA and are the only defensible source for Databricks-side spend; several adjacent system tables used for workload evidence are PUBLIC PREVIEW, and a value case resting on a Preview table must say so because the schema may change.
- No Databricks table measures a business outcome. Revenue, margin, fraud loss, inventory, and resolution time live in the organisation's own systems; the platform can evidence its own cost and its own workload behaviour and nothing beyond that.
- Cost attribution depends on custom tags propagated from compute resources; tag propagation for non-compute resources is not documented, so attribution coverage is usually below 100% and the uncovered share must be reported rather than distributed by assumption.
- Benefit categories differ sharply in measurability. Cost per successful workload, pipeline failure rate, incident mean-time-to-restore, and time-to-data-product are measurable from platform and operational evidence. Revenue lift, gross-margin improvement, and fraud loss avoided depend on customer systems and causal separation, and are the categories where fabricated numbers most often appear.

## Response minimum

- A verdict (measurable / measurable-with-conditions / not measurable as stated) with the evidence level behind it.
- The full value case where one is possible: pain, executive owner, baseline with source and period, intervention, leading metric, lagging KPI, required data.
- Attribution limits with every confound named, and an explicit statement of the share of movement the intervention can and cannot claim.
- An economic range with each bound traced to its assumption, or an explicit refusal to produce one and the reason.
- Measurement window, pre-agreed kill condition, re-measurement plan, and the open questions the named owner must resolve.
