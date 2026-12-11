# Response shape

Load when: shaping the allocation table and FOCUS metadata row.

## Response shape

Return a structured allocation table with these columns:

| Column | Description | FOCUS mapping |
|---|---|---|
| Namespace | Kubernetes namespace | `ResourceName` (namespace scope) |
| Workload | Deployment / StatefulSet / DaemonSet / Job name | `ResourceName` (workload scope) |
| Team | Value of `team` or `cost-center` label | `Tags/team` |
| CPU request (m) | Millicores requested | N/A |
| Memory request (MiB) | MiB requested | N/A |
| CPU cost ($/period) | Cost attributed to CPU requests | `BilledCost` (CPU share) |
| Memory cost ($/period) | Cost attributed to memory requests | `BilledCost` (memory share) |
| Total allocated cost ($/period) | Sum of CPU and memory allocated cost | `BilledCost` |
| Provenance | Label for the price source | N/A |

Followed by:

- **Idle cost row**: total cluster cost minus sum of all allocated costs; label as `unallocated`.
- **Total cluster cost row**: on-demand price × node count × runtime hours; labeled with provenance.
- **Key assumptions**: system overhead percentage, request-based vs usage-based allocation, pricing source timestamp.
- **FOCUS metadata row**: `ServiceCategory = Containers`, `ChargeCategory = Usage`, `ServiceName = Kubernetes` (user-supplied cluster name or "unnamed"), `ProviderName` = cloud provider of the node SKUs.
