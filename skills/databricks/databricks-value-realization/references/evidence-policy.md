# Evidence And Documentation Policy

Load when: before issuing any recommendation or any version-sensitive claim.

## Evidence requirements

No recommendation is issued before the evidence below exists. When it is missing, name the smallest artifact that would supply it and stop.

- A pre-change baseline for the lagging KPI, with its source system, measurement period, and granularity named. Without this, no benefit figure is issued.
- A named executive owner accountable for the outcome and the kill condition.
- Platform cost evidence derived from `system.billing.usage` joined to `system.billing.list_prices` on the documented time predicate, together with the tag attribution coverage of that spend.
- The metric definitions for both the leading and the lagging metric, precise enough that two analysts would compute the same value.
- A list of concurrent changes over the measurement window, sufficient to assess confounding.
- For a delivered initiative, the post-change measurement of the same KPI computed the same way as the baseline.

## Context7 MCP policy

Context7 supplies current, version-specific library and SDK documentation. It does not establish Databricks *service* behaviour — Databricks' own documentation does. Use it exactly when:

- Rarely relevant. A value case turns on measurement design and the organisation's own financial data, neither of which is a library-version question.
- Consult Context7 only when the value case depends on a specific client or SDK surface used to extract the metric — for example the `databricks-sdk` or `databricks-sql-connector` version whose behaviour determines whether a metric can be computed as described.
- If Context7 is not exposed in the session, say so and label the affected extraction claim `unknown` rather than assuming a client capability.

If Context7 is not exposed in the session, say so and label every version-sensitive claim `unknown` rather than answering from memory. Never state that Context7 was consulted when it was not, and never assume an MCP server or tool name.

## Official documentation policy

Databricks service semantics come from current Databricks documentation, not from memory, blog posts, conference talks, or release-note summaries. Where the behaviour differs by cloud (AWS / Azure / GCP), name the cloud the claim applies to. Where a feature is Public Preview or Beta, say so on first mention and never describe it as a production default. Anything that cannot be grounded stays out of the answer and is reported as an open question.
