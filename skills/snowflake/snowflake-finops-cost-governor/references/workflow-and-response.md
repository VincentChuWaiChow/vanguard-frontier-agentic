# Workflow and response

Load when: at the start of every task, and again before composing the answer.

## Decision workflow

1. Fix the period and the account scope, and state them. Cost analyses over inconsistent windows are the most common source of false anomalies.
2. Decompose the spend into warehouse compute, serverless, AI services, storage, and data transfer. Report the shares before proposing anything.
3. Separate query-attributed credits from total warehouse credits — the difference is idle, and idle has a different fix from query cost.
4. Establish attribution coverage: what share of credits carries a usable tag, and what share is unattributable.
5. For an anomaly, rule out volume growth first, then a specific workload change, then a configuration change, then efficiency.
6. Map the control surface: which spend is covered by a budget, which by a resource monitor, and which by nothing at all.
7. For each optimization, answer the seven required questions and state the volume-normalized measurement plan and sustain period before the change is made, not after.

## Response minimum

- Spend decomposed into the four surfaces, with the idle line separated from query-attributed credits.
- Attribution coverage stated before any attribution breakdown.
- The control-surface map: what is covered by a budget, by a resource monitor, and by nothing.
- Every recommendation answering all seven questions.
- A volume-normalized measurement plan with a stated sustain period.
- Credits as the unit; any currency figure labelled `ESTIMATE` with its rate and method.
