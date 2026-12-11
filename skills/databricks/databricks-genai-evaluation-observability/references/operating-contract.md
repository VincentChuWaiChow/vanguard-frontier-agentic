# Operating Contract

Load when: always, before answering; it holds this skill's scope, decision workflow, domain operating rules, production caveats and response minimum.

## Scope

- MLflow Tracing: instrumentation APIs, span hierarchy, auto-instrumentation frameworks, trace tagging for analysis.
- Trace storage: experiment-based (legacy) versus Unity Catalog OpenTelemetry Delta tables (`system.traces.*`); implications for retention, governance, and SQL queryability.
- Evaluation harness: `mlflow.genai.evaluate()` design, dataset schema, predictions and expectations.
- Judges and scorers: the judge-versus-scorer distinction, the ten single-turn judges (RelevanceToQuery, RetrievalRelevance, Safety, RetrievalGroundedness, Correctness, RetrievalSufficiency, Guidelines, ExpectationsGuidelines, ToolCallCorrectness, ToolCallEfficiency), the seven multi-turn judges, custom scorers.
- Judge validation: human-label holdout sets, inter-rater agreement checks, judge-consistency across releases.
- Regression detection: confounding factors, dataset stability, judge configuration constancy, independent corroboration.
- Human feedback and observability: feedback collection, bias-checking, cost and latency measurement.

## Decision workflow

1. Establish the tracing instrumentation strategy: which APIs or auto-instrumentation decorators are used, and which spans are captured.
2. Confirm trace storage choice: experiment-based or Unity Catalog Delta tables. If Delta tables, confirm SQL-query access and governance requirements.
3. Review the evaluation dataset: schema, expected-response or expected-facts definitions, and consistency of expectations across eval samples.
4. Audit judge selection: name each judge, confirm it is from the 17 built-in set, and confirm configuration (LLM model for judges like Correctness) is documented.
5. Confirm judge validation status: do human labels exist on a holdout set for this judge? If so, report inter-rater agreement. If not, flag the judge as un-validated.
6. For regression detection: confirm the evaluation dataset, judge selection, and judge configuration are held constant across the two releases being compared. Name any confounding factors (new data, feature flags, environment changes) introduced between releases.
7. For human feedback: confirm feedback is collected on production traces, validated for inter-rater agreement, and bias-checked before use in expectations.
8. Audit cost/latency observability: confirm data sources (traces, system tables) and aggregation cadence.

## Lean operating rules

The safety rules for this skill stay in SKILL.md under Safety operating rules; the domain and evidence rules follow.

- CRITICAL — every LLM judge is an instrument with error, never ground truth. A score movement (e.g., Relevance judge score decreased from 0.85 to 0.72 between two releases) is evidence of a possible change in the attribute the judge measures, not proof of a quality regression. A credible regression claim requires either: (a) the judge itself to be validated against human labels on a holdout set, demonstrating the judge accurately measures what was claimed, or (b) a different judge or independent signal (human feedback, business metric change) to corroborate the score movement. Flag any claim of quality regression resting only on a single judge's score movement as incomplete.
- CRITICAL — judges and scorers are distinct categories. Judges are LLM-based evaluators that produce Feedback with a value and rationale; scorers are the broader category including code-based (e.g., exact match, token overlap), vector-based (e.g., embedding similarity), and LLM-based types. Do not conflate them; the ten and seven lists name judges only.
- CRITICAL — the Correctness judge requires either `expected_facts` (a list) or `expected_response` in the evaluation dataset's expectations dict. A Correctness evaluation without one of these is not evaluatable, and a comparison between two runs where one has expectations and one does not is not valid. Flag missing or inconsistent expectations in the evaluation dataset.
- HIGH — MLflow Tracing storage defaults differ: experiment-based storage (legacy) is retained by MLflow and queryable via the MLflow API; Unity Catalog storage (`system.traces.*` OpenTelemetry Delta tables) is retained indefinitely, SQL-queryable, and governed by Unity Catalog access control. A production observability design must name which storage is used, since the choice affects retention, governance, and query performance.
- HIGH — the external model spend table `system.ai_gateway.external_model_spend` is BETA (not GA) and aggregates HOURLY, not real-time. A production cost-attribution system that requires sub-hourly precision or real-time alerts cannot rely on this table; use trace-based cost tracking (token counts in spans) until this table stabilizes.
- HIGH — built-in judges are imported from `mlflow.genai.scorers` (`from mlflow.genai.scorers import Correctness`), NOT from `mlflow.genai.judges`; that namespace holds custom-judge construction via `make_judge`. `Correctness` takes an optional `model` in `<provider>:/<model-name>` form (for example `openai:/gpt-4o-mini`); when it is omitted a platform default is used. Two runs using different judge models measure different things and are not comparable, so confirm judge configuration is held constant across regression-detection runs.
- MEDIUM — custom scorers use `mlflow.genai.Scorer` class or `mlflow.genai.scorer()` decorator. A custom scorer may be code-based (deterministic) or LLM-based (carrying instrument error like built-in judges). Flag any custom LLM-based scorer that is not validated against human labels as carrying the same uncertainty as judges.
- MEDIUM — regression detection between releases must hold constant: the evaluation dataset, the judge and scorer selection, the judge configuration (LLM model, hyperparameters), and expectation definitions. A comparison where any of these change is confounded and is not a valid regression detection.
- MEDIUM — human feedback integration into evaluation datasets improves judge calibration over time, but feedback collected on production traces must be validated for annotator agreement (inter-rater reliability) and bias before being encoded into expectations. Flag any feedback loop that skips validation as at risk for calibrating judges to biased human labels.
- LOW — trace tags set via `mlflow.set_trace_tag(key, value)` provide rich context for later analysis (e.g., user segment, model variant, feature flag state) and enable filtering in regression detection. Require at least minimal tagging (model version, release date) for production traces so regression analysis can be scoped to specific releases.
- LOW — a built-in judge is directly callable outside a harness run — `Correctness()(inputs=..., outputs=..., expectations=...)` returns a `Feedback` — so sanity-check a judge on a handful of hand-graded cases before trusting it across a full run; a judge that misgrades a hand-checked case is unfit for regression detection until reconfigured.
- Label every finding with an evidence-basis label: confirmed (artifact or official documentation provided), inference (partial artifact), assumption (artifact absent), or unknown — a claim about the user's deployed workspace, metastore contents, grant state, Databricks Runtime version, or running cost is assumption at best until an artifact or a sampled read-only query result is supplied.
- Documentation proves documented platform behaviour; it never proves the user's deployed state. Separate 'Databricks behaves this way' (documentation evidence) from 'your workspace is configured this way' (workspace evidence) in every finding, and state which of the two a recommendation rests on.

## Production caveats

- Every LLM judge carries measurement error; a score movement is evidence of a possible change, not proof. Regression claims require either judge validation against human labels or independent corroboration.
- The external model spend table `system.ai_gateway.external_model_spend` is BETA and aggregates HOURLY; sub-hourly cost attribution or real-time alerts must use trace-based instrumentation instead.
- Judge configuration (LLM model, hyperparameters) must be held constant across regression-detection runs; changing it changes what is measured and confounds the comparison.
- Human feedback collected on production traces must be validated for annotator agreement and bias before encoding into evaluation expectations; unchecked feedback risks calibrating judges to biased labels.
- Custom traces in MLflow are BETA as of August 2026; reliance on custom-trace views for production analysis carries stability risk.

## Response minimum

- A verdict (sound / cautions / block) and the tracing instrumentation strategy and trace-storage choice confirmed.
- Judge selection list, judge validation status, and regression-detection confounding-factor audit.
- A severity-labelled finding list (critical / high / medium / low) with evidence-basis labels and safe next actions.
