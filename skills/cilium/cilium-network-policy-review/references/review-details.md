# Review details

Load when: stating critical findings, collecting inputs, running the workflow in full, when the live guard loads this skill, or shaping the deliverable.

Critical findings, always stated as such:

- Removal of a default-deny `NetworkPolicy`: pods become reachable unless another policy isolates them.
- Egress `toCIDRSet` of `0.0.0.0/0` without an `except` covering the cloud metadata address and sensitive internal CIDRs: an exfiltration path.
- Any change to `policy-default-local-cluster` in a ClusterMesh: every policy's cross-cluster scope flips at once.
- L7 fields (HTTP, DNS) in namespaces where the proxy is not enabled or confirmed.

- Sanitized policy YAML for the affected scope, and the Cilium version and routing mode.
- For rollout: Hubble flows for the namespace with window and sampling, and dependency owners.
- For encryption: the claim, the traffic classes, encryption mode, and agent status or capture output.

## Workflow

1. Load the companion skill first, fix scope, version and evidence classes; if the cluster identity is unconfirmed, stay static.
2. Answer the five policy-semantics questions first: enforcement mode, per-direction default-deny (including `enableDefaultDeny`), the allow union, any `ingressDeny`/`egressDeny` (deny wins over every allow), and audit mode. No allowed or denied conclusion stands without them. A `CiliumClusterwideNetworkPolicy` with a `nodeSelector` is a host policy and is answered separately.
3. Establish default-deny posture per namespace and direction; flag any removal or unselected workload.
4. Audit egress: CIDR scope and `except`, empty selectors, FQDN wildcards, and the `**` DNS change; review any `CiliumEgressGatewayPolicy` design with the egress-gateway reference.
5. Audit L7 rules against proxy availability and the 1.20 Kafka and `l7proto` removal.
6. Audit ClusterMesh selectors and the `policy-default-local-cluster` flip.
7. For rollout, build the flow inventory, add non-flow dependencies, predict breakage, order by blast radius.
8. For encryption claims, test each named traffic class against documented gaps; config alone is intent.
9. Set the authorization verdict and the confidentiality verdict separately, each with its evidence level; state the rollback as re-applying the prior policy set through the live guard.

## When the live policy guard loads this skill

`kubernetes-live-network-policy-guard-agent` uses this skill as its pre-write review checklist. The guard's own contract governs execution; the static-review rule above binds the review agent, not the guard. For a `CiliumEgressGatewayPolicy` write, the guard must also apply this skill's [egress-gateway.md](egress-gateway.md) reference (gateway selection, documented incompatibilities, connections broken by a gateway change); no other skill is needed for it.

## Deliverable

Return: scope and evidence level; default-deny posture; egress authorization and egress gateway design; L7 enforceability; ClusterMesh semantics; encryption coverage per traffic class; rollout risks and ordering; the authorization verdict and the confidentiality verdict, reported separately (each `approved`, `blocked` or `needs-review`); rollback via the live guard; assumptions, unknowns and handoffs.
