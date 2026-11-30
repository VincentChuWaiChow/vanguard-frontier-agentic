# Hypothesis trees

## Rule

One status code or one drop line is not a root cause. For each symptom, hold at least two competing hypotheses, record supporting and contradicting evidence, and pick the least-invasive check that separates them. Generic DNS, EndpointSlice and traffic-policy triage is owned by `kubernetes-network-architecture-review-agent` (hand off; that skill is not bundled with this one); this reference goes deeper into the Cilium datapath only. Command classes follow the companion skill `cilium-evidence-boundary`. Every command below is evidence an authorized operator may collect, never a step this skill takes. Bare `cilium-dbg` commands run in the Cilium agent pod of the named affected node, reached with `kubectl --context <cluster-context> -n <cilium-namespace> exec` [C2]; `kubectl` and `cilium` commands name the cluster with `--context <cluster-context>`.

## 1. Intermittent connection timeouts

| Hypothesis | Supports | Contradicts | Next least-invasive check |
| --- | --- | --- | --- |
| CT or NAT map full | `CT: Map insertion failed` drops; `cilium_bpf_map_pressure` at or above 1.0 for the CT or NAT map | Pressure well below 1.0 at failure time; no such drops | `cilium-dbg monitor --type drop` [C2]; metric series for the map [C1] |
| Backend churn or missing backend | `Service backend not found` drops; failures track rollouts | Stable backends and no such drops | `cilium-dbg service list` [C2] |
| Endpoint regeneration failing | `endpoint_regenerations_total` with `outcome=fail`; endpoints not in ready state | All endpoints ready; no failures | `cilium-dbg endpoint list` [C2] |
| MTU or PMTU black hole | Only larger transfers stall; see hypothesis tree 4 | Failures on small requests | See the routing and MTU reference |
| Policy drop presenting as a timeout | `Policy denied` drops for the flow; by default a policy drop is silent, so the client times out [CIL-DP-E43] | No policy drops for the flow, counted only when drop visibility for that node and window is shown complete | `cilium-dbg monitor --type drop` [C2]; ask for the `policy-deny-response` setting; hand the verdict to `cilium-network-policy-review-agent` |

Refs: [CIL-DP-E16] [CIL-DP-E18] [CIL-DP-E34] [CIL-DP-E35] [CIL-DP-E43].

## 2. Service VIP or NodePort unreachable while pods are healthy

| Hypothesis | Supports | Contradicts | Next check |
| --- | --- | --- | --- |
| KPR not active on the affected node | `status` lacks `KubeProxyReplacement: True` there | True on that node | `cilium-dbg status` [C2] |
| Socket-LB bypassed in pod namespaces | `hostNamespaceOnly` set; sidecar present; failure only from meshed pods | Unmeshed pods also fail | Helm values review [C0] |
| Backend not programmed in LB map | VIP present in service list, no backends in LB list | Backends listed | `cilium-dbg bpf lb list` [C2] |
| DSR dispatch unsupported for routing mode | DSR on with opt dispatch under tunnel; or routers drop IP options | Native routing with supported mode | Values review [C0]; see the service load balancing reference |
| KPR toggled live | Failures began when kube-proxy was removed or KPR switched | No toggle in the window | Change timeline; co-route to `cilium-lifecycle-readiness-agent` |

Refs: [CIL-DP-E21] [CIL-DP-E23] [CIL-DP-E26] [CIL-DP-E27] [CIL-DP-E07].

## 3. Cross-node-only failure

| Hypothesis | Supports | Contradicts | Next check |
| --- | --- | --- | --- |
| Encapsulation or underlay path fault | Same-node works; tunnel mode; underlay UDP filtered | Native routing with working underlay | `hubble observe --since <duration>` flows by node via Hubble Relay [C2] (or [C2] when run inside the agent pod); per-node evidence |
| Encryption peer or key problem | WireGuard peer count differs from nodes minus one; port 51871 blocked | Peer count matches | `cilium-dbg status` [C2] encryption line |
| Asymmetric routing | Request seen at destination, reply not seen at source | Both directions captured | Paired captures; see the routing and MTU reference |
| Stale or unroutable IP | `Stale or unroutable IP` drops | Absent | `cilium-dbg monitor --type drop` [C2] |

Refs: [CIL-DP-E38] [CIL-DP-E09].

## 4. Large payloads fail, small succeed

| Hypothesis | Supports | Contradicts | Next check |
| --- | --- | --- | --- |
| Effective MTU too high for encap, encryption or DSR overhead | Handshake succeeds; failure above a size threshold; overhead layers enabled | Failure at all sizes | Compute expected MTU from supplied settings [C0] |
| ICMP fragmentation-needed filtered (PMTU black hole) | Underlay or cloud filters ICMP; no PMTU adaptation | PMTU adaptation observed | Controlled DF probe, [C3], authorized operator only |
| Policy L7 or proxy path | Failure only on L7-redirected flows | Failure on plain L4 flows too | Redirect verdicts in Hubble [C1] |

Refs: [CIL-DP-E29] [CIL-DP-E32].

## 5. Latency or throughput regression after a change

| Hypothesis | Supports | Contradicts | Next check |
| --- | --- | --- | --- |
| Host routing fell back to legacy | `status` no longer shows `Host Routing: BPF` | Still BPF | `cilium-dbg status` [C2] |
| Hubble or monitor overhead | Documented 1-15 percent range; recent enablement | Hubble unchanged | Values diff [C0] |
| Encryption enabled or changed | Overhead and CPU tied to enablement | No encryption change | Values diff [C0] |
| Map or regeneration pressure | Rising regeneration time stats; map pressure rising | Flat | Metric series [C1] |

Refs: [CIL-DP-E33] [CIL-DP-E34] [CIL-DP-E39]. Regression after an upgrade: co-route with `cilium-lifecycle-readiness-agent`.

## 6. Drops with non-policy reasons

Do not treat the reason alone as the cause. Use the table in the drop reasons reference to pick the owner, then:

- `CT: Map insertion failed` -> capacity reference.
- `No mapping for NAT masquerade` -> NAT map and masquerade configuration.
- `FIB lookup failed` or `Stale or unroutable IP` -> routing hypotheses (tree 3).
- `Policy denied` -> hand off to `cilium-network-policy-review-agent`.

Refs: [CIL-DP-E09] [CIL-DP-E10].

## 7. Egress gateway traffic not leaving through the expected gateway or IP

| Hypothesis | Supports | Contradicts | Next check |
| --- | --- | --- | --- |
| Startup window: the pod sent traffic before the policy applied to it | Wrong source IP only on early connections of newly started pods | Long-running pods also leave with node IPs | Pod start times against destination-side access log source IPs (outside the cluster; ask the partner) [CIL-DP-E45] |
| Destination not covered, or excluded | Destination outside `destinationCIDRs` or inside `excludedCIDRs` | Destination inside `destinationCIDRs` and not excluded | `kubectl --context <cluster-context> get <CiliumEgressGatewayPolicy kind> -o yaml` [C1] (cluster-scoped resource): selectors, destination and excluded CIDRs, chosen gateway selector [CIL-DP-E46] |
| Datapath requirement unmet | BPF masquerade or kube-proxy replacement off | Both on | Helm values review [C0] [CIL-DP-E37]; check requirements before suspecting the datapath |
| Node does not hold the egress entries for the policy | No entry for the policy on the node | Entry present | `cilium-dbg bpf egress list` [C2] on the node [CIL-DP-E46] |
| Active gateway is not the expected node, or no node matches | Matching nodes and their lexical order point at another node; with no match, traffic to the destination CIDRs is dropped | The expected node is the lexically first match | `kubectl --context <cluster-context> get nodes --show-labels` [C1] (nodes are cluster-scoped) [CIL-DP-E47] |
| Egress IP or interface missing on the chosen gateway | Drops with reason `No Egress IP configured` | No such drops | `cilium-dbg monitor --type drop` [C2] on the gateway node; then confirm the selected interface or `egressIP` exists on that node [CIL-DP-E47] |

Contradictory result: the gateway moved cleanly in a test but "HA works" is claimed. A single successful switch, with connection resets, is consistent with the documented rule that changing the gateway node breaks existing egress connections [CIL-DP-E48] and does not show seamless failover. Ground truth for which source IP the destination saw is the destination-side access log.

Refs: [CIL-DP-E37] [CIL-DP-E45] [CIL-DP-E46] [CIL-DP-E47] [CIL-DP-E48]. Handoffs: egress gateway policy and design, HA claims and egress authorization to `cilium-network-policy-review-agent`; selected pods in a ClusterMesh peer cluster are a documented incompatibility [CIL-DP-E45], a design question for `kubernetes-network-architecture-review-agent`.

## 8. Cross-cluster (ClusterMesh) service unreachable or stale

| Hypothesis | Supports | Contradicts | Next check |
| --- | --- | --- | --- |
| Stale remote cache after a cluster loss | Mesh connectivity status healthy yet requests fail after a cluster loss; `clustermesh.cacheTTL` unset or `0s`, so the cache is never revoked | Non-zero TTL already elapsed and the lost cluster's backends withdrawn | Helm values for `clustermesh.*` [C2] if from sysdump or Helm values (sensitive); prefer a supplied excerpt: configured cacheTTL, maxConnectedClusters, KVStoreMesh [CIL-DP-E49] |
| Remote cluster not connected or not synced | Mesh status shows a remote cluster disconnected or out of sync | Status shows every remote cluster connected and synced | Owner-supplied mesh status, per cluster: `cilium --context <cluster-context> clustermesh status` [C2] [CIL-DP-E52]; from inside an agent pod, `cilium-dbg troubleshoot clustermesh` [C2] [CIL-DP-E53]; in KVStoreMesh mode, `kubectl --context <cluster-context> -n <cilium-namespace> exec deploy/clustermesh-apiserver -c kvstoremesh -- clustermesh-apiserver kvstoremesh-dbg troubleshoot` [C2] [CIL-DP-E53]. The container name `kvstoremesh` is `derived`; confirm it against the deployment |
| Affinity `local` set but local backends unhealthy or absent | Traffic crosses clusters; local backends not ready | Local backends ready and traffic still crosses | `cilium-dbg service list --clustermesh-affinity` [C2] on the node for local versus remote backend selection; then local backend readiness, not the annotation [CIL-DP-E50] |
| Service is not global across the mesh | Global annotation present in one cluster only, or name or namespace differs | Same name, namespace and annotation in every cluster | `kubectl --context <cluster-context> get service <name> -n <namespace> -o yaml` [C1], once per cluster context: global, shared and affinity annotations and name/namespace parity [CIL-DP-E51] |

Time to stop sending to a lost cluster is measured only by a recorded failure drill with timestamps [C5]: it interrupts service, so it runs only through the human change process with an authorized operator. Cross-cluster Hubble flow interpretation and sensitive collection follow the companion skill `cilium-evidence-boundary`.

Refs: [CIL-DP-E49] [CIL-DP-E50] [CIL-DP-E51]. Handoffs: ClusterMesh architecture and resilience design (prerequisites, cluster identity, global services and affinity, `cacheTTL` choice against the recovery objective) to `kubernetes-network-architecture-review-agent`; cross-cluster policy selection and `policy-default-local-cluster` to `cilium-network-policy-review-agent`.

## Contradictory results

- Drops absent in monitor but symptom persists: the drop may occur outside the datapath, or the monitor missed events. Interpretation of lost events belongs to companion skill `cilium-evidence-boundary`.
- Pressure metric below 1.0 but `CT: Map insertion failed` seen: the metric may be a different map or a different time window; do not discard either.

## Scenario

A payments platform reports sporadic 30-second stalls to a database Service every few hours. Tree 1 gives two live hypotheses: CT full versus backend churn. The supplied metric shows the CT pressure ratio peaking at 0.97 and no `Service backend not found` drops. The next observation is the drop stream at the next stall, not a map resize.
