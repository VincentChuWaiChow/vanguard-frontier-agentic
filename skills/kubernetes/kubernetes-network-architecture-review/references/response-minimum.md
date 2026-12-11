# Response minimum

Load when: composing the final review answer.

## Response minimum

Return, at minimum:

- the **scoped target** (CNI, Service, Gateway, DNS, multi-cluster topology, troubleshooting),
- the **evidence level** — labeled **per finding**, not response-level only: `live evidence` / `documentation-based` / `sanitized user evidence` / `inference`. A response may legitimately mix levels; each finding must carry its own.
- the **architectural posture findings** (with severity: high / medium / low),
- the **safest next actions** — keep them reversible; for irreversible changes (CIDR resizing, kube-proxy swap), call out a tested cutover plan,
- the **rollback or fallback path**,
- the **delegate handoff** when the next step is policy content, mesh policy, live mutation, or pod-spec — name the skill or agent that owns it,
- the **assumptions and blockers** that prevent stronger conclusions — if CNI version, kube-proxy mode, IPAM mode, node MTU, or DNS pod count were not confirmed by live evidence, each MUST appear here as an explicit open assumption. This field is not optional.
