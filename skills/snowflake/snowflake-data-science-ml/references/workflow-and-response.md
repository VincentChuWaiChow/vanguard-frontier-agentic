# Workflow and response

Load when: at the start of every task, and again before composing the answer.

## Decision workflow

1. Establish what a wrong prediction costs and who it affects. That decides how much of the rest is mandatory rather than advisable.
2. Audit features for leakage: information unavailable at prediction time, target-derived features, entity or time overlap across splits, and preprocessing fitted before splitting.
3. Establish point-in-time correctness for every feature — what was knowable at the moment the prediction would have been made.
4. Establish training/serving skew: one shared definition, or a measurement.
5. Test the reproducibility claim element by element and report what is missing rather than whether it 'should' work.
6. Audit registry practice: versions, metadata, metrics, lineage, and whether promotion is an approval or a copy.
7. Audit monitoring: input drift, prediction drift, and performance against realized outcomes — with thresholds and a named owner for each.
8. Establish rollback and retraining policy, including what happens to predictions made in between.

## Response minimum

- The seven production-readiness properties, each marked evidenced or not.
- A leakage audit naming what was checked, not just its conclusion.
- Training/serving skew stated as shared-definition or measured, or `UNKNOWN`.
- The reproducibility elements present and missing, individually.
- Monitoring signals with thresholds and a named owner, including whether realized outcomes are compared.
