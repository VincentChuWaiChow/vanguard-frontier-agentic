# Command classification

Reference for the `cilium-evidence-boundary` skill. Load it whenever a response names a command, a collection step, or a diagnostic bundle.

## Why commands are classified

The board never runs a command. It does name commands, because a diagnosis is only useful when it says which observation would discriminate between hypotheses. The risk is that a reader treats a named command as harmless because it contains `get`, `status`, `observe`, `debug` or `test`. Command names describe intent; they do not describe side effects, the privilege they need, or what they collect. So every command the board names carries a class that describes its actual behavior, and the class decides who must authorize it.

## The six classes

| Tag | Class | What it does | Who may run it |
| --- | --- | --- | --- |
| [C0] | Offline analysis | Reads only supplied artifacts: files, exports, saved command output. | The board's own static review. |
| [C1] | Observational | Reads cluster or API state with an authorized, read-only identity. | The user or an operator, against a confirmed target. |
| [C2] | Privileged observation | Needs exec into the Cilium agent pod, node access, or collects data that can be sensitive. | An authorized operator, with a named scope, time window and redaction plan. |
| [C3] | Active diagnostic | Generates traffic, creates resources, starts processes or changes diagnostic state. | An operator under change authorization for the named cluster. |
| [C4] | Mutation | Changes configuration or runtime state. | Only through an existing guard or the human change process. |
| [C5] | Destructive | Removes resources, interrupts service, or risks irreversible loss. | Only through the human change process, with rollback criteria. |

When a command fits more than one class, the higher class wins.

## Commands whose class is easy to get wrong

These are the cases where the name suggests a lower class than the behavior.

| Command | Actual class | Looks like | Why |
| --- | --- | --- | --- |
| `cilium connectivity test` | [C3] | [C1] check | It creates a test namespace (default `cilium-test`, suffixed with a sequence number) with client and echo workloads, Services and policies [CIL-EV-E01]. |
| Upgrade preflight (`kubectl create -f cilium-preflight.yaml`) | [C4] | [C1] check | It creates a `cilium-pre-flight-check` DaemonSet and Deployment in `kube-system` to pre-pull images [CIL-EV-E02]. |
| `cilium sysdump` | [C2] | [C1] status | It collects logs, ConfigMaps, Helm values, bugtool output, kvstore data and Hubble flows from every node by default [CIL-EV-E03]. |
| Any `cilium-dbg ...` subcommand | at least [C2] | [C1] status | `cilium-dbg` runs inside the Cilium agent pod, so collecting it requires exec into a kube-system workload; the agent pod's privileges are not restated here, but exec into it is never routine read access. |
| `hubble observe` through Hubble Relay | [C2] | [C1] read | It is read-only, but flows carry pod names, IP addresses, DNS names and, with L7 visibility, request metadata, which is data that can be sensitive; collection needs a named scope, window and redaction plan. |
| `tcpdump` on a node interface | [C2] | [C1] read | Requires node access and captures payload bytes unless filtered. |

## Diagnostic bundles are sensitive by default

A diagnostic bundle is a copy of the cluster's configuration and logs, so it inherits everything sensitive that configuration and logs contain. No redaction step was found in a text search of the `cilium sysdump` [C2] collection code on the development branch [CIL-EV-E03]; that is not an exhaustive audit, so treat any bundle as unredacted. One published advisory, GHSA-gj49-89wh-h4gj, records that bugtool output contained the WireGuard private key in releases before 1.19.3, 1.18.9 and 1.17.15, and advises rotating keys where such archives were shared [CIL-EV-E04].

Rules that follow from this:

- Never ask a user to attach a full sysdump or bugtool archive to a conversation, a ticket or a page.
- Ask instead for the specific excerpt that discriminates the hypothesis: one status section, one counter, one drop line, one policy object.
- When a bundle has already been shared, say whether the installed version is in the advisory's affected range, and hand key rotation to the human change process.

## How to write a classed command

Inline, on the same line: `hubble observe --server <relay-address> --verdict DROPPED --since 5m` [C2], via the confirmed cluster's Hubble Relay.

As a block, with a class line immediately before the fence:

Class: [C2] runs inside the Cilium agent pod; operator-authorized, one node, one time window.

```text
cilium-dbg monitor --type drop
```

For [C3], [C4] and [C5], also name the authorization path, for example "requires change authorization for the named cluster" or "route to `kubernetes-live-network-policy-guard-agent`". A higher-class command is never framed as a step the board takes.

## Targeting every collection

Every [C1] or higher collection the board proposes names exactly what it reads. A plan that does not is rejected; it is not something the operator should repair.

- **Cluster.** Name the cluster explicitly: `--context <cluster-context>` for `kubectl`, `oc` and `cilium`, and `--kube-context <cluster-context>` for a `helm` command that reaches a cluster. For `hubble`, name the Relay with `--server <relay-address>`, or use `--port-forward --kube-context <cluster-context>`. `hubble` has no `--context` flag, `--kube-context` takes effect only with `--port-forward`, and `--port-forward` ignores `--server` [CIL-EV-E29]. Never rely on the operator's current context.
- **Namespace.** Name the namespace, or justify a cluster-wide read on the same line with `[cluster-scoped: <reason>]`, for example a cluster-scoped kind or a flag that changes every namespace at once. An all-namespaces read (`-A`, `--all-namespaces`) without that justification is rejected.
- **Window.** Bound every flow or log read: `hubble observe --since <duration>` [C2] or `--last <n>`, and a time-bounded log excerpt. An unbounded stream is rejected, including `hubble observe --follow` [C2], which ignores any end bound [CIL-EV-E30].
- **Redaction.** Before an excerpt leaves the cluster, the operator removes Secret data, keys, tokens, kubeconfigs, and personal data in flow or log payloads. The board never asks for them, and it treats any that arrive as an incident to report, not as evidence.

`python3 tests/validate-cilium-board.py` (rule CB13) checks the cluster, namespace and window rules on every fenced command in the Cilium skills. It cannot check redaction, which stays the operator's duty.

## Guarded and unguarded mutations

| Mutation surface | Path |
| --- | --- |
| CiliumNetworkPolicy, CiliumClusterwideNetworkPolicy, NetworkPolicy, CiliumEgressGatewayPolicy | `kubernetes-live-network-policy-guard-agent` |
| ClusterMesh peer Secret, Gateway API resource instances (not their CRDs) | `kubernetes-live-network-architecture-mutation-guard-agent` |
| BGP CRDs, LB-IPAM pools, L2 announcement policies, Helm values, `cilium-config`, upgrades, CNI migration, any CustomResourceDefinition install or change (Gateway API CRDs included) | No guard exists. Hand off to the human change process; never propose execution. |

## Scenario

An incident commander asks the board to "just run the connectivity test in prod to see what's broken". The board answers that `cilium connectivity test` is [C3] because it creates workloads and policies in the production cluster, names the cluster and namespace it would touch, and proposes [C2] evidence first: drop counters and a bounded `hubble observe` [C2] window for the affected workloads. If the operator still wants the test, it is their authorized action, not the board's.
