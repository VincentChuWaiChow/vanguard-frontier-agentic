# Workflow and response

Load when: at the start of every task, and again before composing the answer.

## Decision workflow

1. Establish the constraint set the design must satisfy simultaneously: business SLA, security model, compliance obligation, cost envelope, data residency, operability, recoverability. A design optimized against a subset is not yet reviewed.
2. Establish the deployment facts — accounts, editions, clouds, regions — from account evidence. Where absent, record them as `UNKNOWN` and state which conclusions depend on them.
3. Enumerate every boundary in the design and state what each one buys. Delete the ones that buy nothing; harden the ones that are load-bearing.
4. Trace one representative workload end to end and state its single freshness target and SLA, then check each stage against it rather than against local optima.
5. Classify each decision by reversibility, and concentrate the analysis on the irreversible ones.
6. Complete the business-case gate, name the decision owner, and state what evidence would falsify the recommendation.

## Response minimum

- The constraint set, and which constraints the design currently fails.
- Every boundary in the design with a stated justification, or a recommendation to remove it.
- Decisions classified by reversibility, with the irreversible ones called out explicitly.
- Every edition, cloud, and region assumption labelled, with `UNKNOWN` where account evidence is missing.
- The business-case gate and a named decision owner.
