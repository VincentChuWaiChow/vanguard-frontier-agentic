# Required input and allocation methodology

Load when: collecting cluster inputs or computing the allocation.

## Required input

The caller must supply:

- **Node SKU mix**: cloud provider, instance type (e.g., `m6i.4xlarge`), region, and count per node pool.
- **Namespace list**: names of all namespaces to include in the allocation.
- **Pod resource requests**: for each pod or workload, CPU request (millicores) and memory request (MiB), plus the namespace and owner (Deployment, StatefulSet, DaemonSet, Job, or standalone Pod).
- **Runtime hours**: the reporting window in hours (e.g., 720 for a calendar month).
- **Team labels** (optional): namespace or workload label values for the `team` or `cost-center` label key, used to group allocation by team.

If any required input is missing, ask one clarifying question per gap. Do not fabricate cluster data.

## Allocation methodology

1. **Node cost per hour**: fetch on-demand price for each node SKU. Multiply by node count and runtime hours to get total cluster node cost.
2. **Allocatable resources per node**: CPU = (node vCPU count - system overhead, default 10%) allocatable; memory = (node RAM - system overhead, default 10%) allocatable.
3. **Split node cost by dimension**: divide total cluster cost between CPU and memory (default: 50% CPU, 50% memory; adjust if provider publishes component pricing).
4. **Request-based share per dimension**: for each pod, compute CPU share = pod CPU request / total cluster allocatable CPU; and memory share = pod memory request / total cluster allocatable memory.
5. **Allocated cost per pod**: CPU cost = CPU share × CPU portion of node cost; Memory cost = Memory share × memory portion of node cost.
6. **Idle cost**: cluster cost minus sum of all pod-allocated costs.
7. **Aggregate by namespace / workload / team**: sum pod-level costs to produce namespace, workload, and team totals.
