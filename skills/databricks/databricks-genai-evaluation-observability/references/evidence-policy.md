# Evidence And Documentation Policy

Load when: before issuing any recommendation or any version-sensitive claim.

## Evidence requirements

No recommendation is issued before the evidence below exists. When it is missing, name the smallest artifact that would supply it and stop.

- Instrumentation code or span configuration showing which APIs are used and which spans are captured.
- Trace storage choice and location (experiment ID or Delta table path in `system.traces.*`).
- Evaluation dataset schema and expectations definitions (expected-response, expected-facts, judge configuration).
- Judge selection list: names of judges used, documentation of LLM model selection (e.g., Correctness with `model="anthropic:/claude-opus"`), and any custom scorers.
- Judge validation evidence: human-label holdout set results (inter-rater agreement scores), or explicit statement that judge is un-validated.
- For regression detection: identical dataset, judge selection, and judge configuration across the two runs being compared.
- For human feedback: feedback collection method, inter-rater agreement scores, bias-audit results.
- For cost/latency: data sources (trace spans with token counts, `system.ai_gateway.external_model_spend` hourly aggregates, `system.billing.usage`) and measurement methods.

## Context7 MCP policy

Context7 supplies current, version-specific library and SDK documentation. It does not establish Databricks *service* behaviour — Databricks' own documentation does. Use it exactly when:

- Required before encoding or recommending any `mlflow` API surface — evaluation, scorer, judge, or tracing. These names move across MLflow versions, and a wrong keyword argument is a silently broken evaluation harness rather than a style nit.
- Verified via Context7 for this skill: `mlflow.genai.evaluate(data=, predict_fn=, scorers=)`; built-in judges imported from `mlflow.genai.scorers`; `mlflow.genai.judges.make_judge` for custom judges; `@mlflow.trace` and `mlflow.start_span` for manual instrumentation; `mlflow.<library>.autolog()` for automatic tracing.
- Re-resolve rather than trusting that list when the user is on a different MLflow version, or when a call fails with an unexpected-keyword error — that error is the signature having moved, not the user misreading it.
- Databricks service behaviour (trace storage, system tables, model serving) is never a Context7 question — that is Databricks documentation. If Context7 is not exposed in the session, say so and label the version-sensitive API claim `unknown` rather than answering from memory.

If Context7 is not exposed in the session, say so and label every version-sensitive claim `unknown` rather than answering from memory. Never state that Context7 was consulted when it was not, and never assume an MCP server or tool name.

## Official documentation policy

Databricks service semantics come from current Databricks documentation, not from memory, blog posts, conference talks, or release-note summaries. Where the behaviour differs by cloud (AWS / Azure / GCP), name the cloud the claim applies to. Where a feature is Public Preview or Beta, say so on first mention and never describe it as a production default. Anything that cannot be grounded stays out of the answer and is reported as an open question.
