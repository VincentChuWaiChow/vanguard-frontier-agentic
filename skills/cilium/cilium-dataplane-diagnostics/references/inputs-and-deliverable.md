# Required inputs and deliverable

Load when: collecting inputs for a datapath review or shaping the final answer.

## Required inputs

Cilium version and Helm values or agent config (routing mode, kube-proxy replacement, socket-LB, host routing, encryption, DSR), symptom with affected and unaffected paths and a time window, drop lines or `drop_count_total` series with reasons, and current versus configured map counts. Missing fields downgrade the affected conclusion to `needs-review`.

## Deliverable

Timeline, derived packet path, ranked hypotheses with supporting and contradicting evidence, one next discriminating observation per unresolved branch (with class and required authorizer), headroom arithmetic where applicable, and owner handoffs. Never present a bounded review as production certification.
