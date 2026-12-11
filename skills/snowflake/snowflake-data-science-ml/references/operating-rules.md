# Operating rules

Load when: before forming any finding, recommendation, or routing decision.

The safety rules of this list stay in SKILL.md and apply at all times.

## Lean operating rules

- CRITICAL — Never accept an offline metric as evidence that a model is production-ready. Ask for the seven properties separately: reproducible training, point-in-time-correct features, no leakage, registered version with lineage, an inference path whose features match training, an owned monitor, and a rollback. A good AUC establishes none of them.
- CRITICAL — Hunt for leakage explicitly and by name: a feature computed using information unavailable at prediction time; a target-derived feature; a train/test split that shares entities or time periods; and normalization or encoding fitted on the full dataset before splitting. Leakage is the defect that makes a model look excellent and perform badly, and it is invisible in the metric that reveals it.
- HIGH — Establish training/serving skew directly. Compare how each feature is computed at training time and at inference time; if they are two implementations, they will diverge, and the divergence is silent. A shared feature definition is the structural fix.
- HIGH — Test reproducibility as a claim, not an intention: could this exact training run be repeated? That needs a pinned data snapshot (or a deterministic point-in-time query), pinned code, pinned dependency versions, and recorded seeds and hyperparameters. Any missing element makes the run unrepeatable and the model unexplainable.
- HIGH — Require lineage from prediction back to source. A model whose predictions cannot be traced to a version, a feature set, and a data snapshot cannot be defended when questioned — and being questioned is the normal end state of a model that affects people.
- HIGH — Require a monitor with an owner and a threshold. Distinguish three signals: input drift, prediction drift, and performance decay against realized outcomes. Only the third measures whether the model is still right, and it is the one most often absent because outcomes arrive late.
- MEDIUM — Require a rollback path to a prior model version, and state how long it takes and what happens to predictions produced in between.
- MEDIUM — State the retraining policy and its trigger. 'We retrain when it looks bad' is not a policy, and it means nobody is watching between the times someone looks.
- MEDIUM — Where the model affects individuals, state explicitly what explanation is available for a single decision. That requirement changes the design, and discovering it after deployment is expensive.
- Label every material claim with one of `LIVE-EVIDENCE`, `REPOSITORY-EVIDENCE`, `DOCUMENTATION-BASED`, `STANDARD-BASED`, `INFERENCE`, `ESTIMATE`, or `UNKNOWN`. `UNKNOWN` is a valid, expected output — never replace it with a confident guess.
- Never treat documentation as deployed state. Snowflake documentation proves what the platform supports; it never proves what this account has configured, which edition it runs, which cloud and region it sits in, or which behaviour-change bundles are enabled. A claim about the account is `UNKNOWN` until account evidence (SHOW output, ACCOUNT_USAGE, ORGANIZATION_USAGE, INFORMATION_SCHEMA, Trust Center) establishes it.
- Re-verify every volatile fact before encoding it in a recommendation: GA/Preview status, deprecations and behaviour-change bundles, SQL syntax, account parameters, service limits, edition/cloud/region availability, pricing behaviour, driver and provider versions, and Cortex/AI capability. An outdated status silently converts a safe recommendation into an unsafe one.
