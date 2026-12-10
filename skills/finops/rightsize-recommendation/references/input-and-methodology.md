# Required input and recommendation methodology

Load when: collecting pod metrics or computing recommendations, savings and Karpenter eligibility.

## Required input

The caller must supply, per pod or workload:

- **Pod name and namespace** (or Deployment/StatefulSet name)
- **Current CPU request** (millicores) and **current memory request** (MiB)
- **Current CPU limit** (millicores) and **current memory limit** (MiB); state `no-limit` if unset
- **p50 CPU** (millicores), **p95 CPU** (millicores), **p99 CPU** (millicores)
- **p50 memory** (MiB), **p95 memory** (MiB), **p99 memory** (MiB)
- **Metric window** (days, must be 7-14; shorter accepted with warning)
- **Unit price per vCPU-hour and per GiB-hour** (optional; required only for $/mo saved estimate)

If any field is missing, ask one clarifying question per gap. Do not fabricate metric values.

## Recommendation methodology

### CPU

| Output | Formula | Rationale |
|---|---|---|
| Recommended CPU request | p95 CPU + 20% | p95 covers normal burst; 20% headroom absorbs measurement noise and brief spikes |
| Recommended CPU limit | p99 CPU + 30% | p99 covers rare spikes; 30% headroom prevents throttling during outlier bursts |

### Memory

| Output | Formula | Rationale |
|---|---|---|
| Recommended memory request | p95 memory + 20% | Same headroom logic as CPU; memory pressure leads to OOMKill rather than throttling |
| Recommended memory limit | p99 memory + 30% | Tighter limits risk OOMKill; 30% buffer is conservative for stateful workloads |

Round all recommendations up to the nearest 10 millicores (CPU) or 16 MiB (memory) for cleaner manifests.

### Monthly savings estimate

If the caller supplies unit price ($/vCPU-hour and $/GiB-hour):

```
cpu_savings_per_month = (current_cpu_request - recommended_cpu_request) / 1000
                       × unit_price_per_vcpu_hour × 730

memory_savings_per_month = (current_memory_request - recommended_memory_request) / 1024
                          × unit_price_per_gib_hour × 730
```

Label: `inference`. Note: savings are approximate; they assume the freed capacity is not replaced by new workloads and that the node pool scales down proportionally.

If unit price is not supplied, state the savings formula and mark the $/mo cell as `excluded — unit price not provided by caller`.

### Karpenter consolidation eligibility

A pod is flagged as consolidation-eligible when all of the following are true:

- No `PodDisruptionBudget` with `maxUnavailable: 0` or `minAvailable: 100%` applies to the pod.
- No `pod-anti-affinity` or `topologySpreadConstraints` rule that would prevent the pod from co-locating with other pods of the same owner.
- No `hostPath` or `local` PersistentVolume mount.
- No `nodeName` node selector pinning the pod to a specific node.
- The pod's request fits within a standard node SKU that Karpenter would provision (the caller must confirm the NodePool SKU list).

If the caller has not supplied enough information to confirm all five conditions, state which conditions could not be verified and flag as `not-verified — [missing conditions]`. Do not assume eligibility when data is incomplete; unknown blockers present a consolidation risk.
