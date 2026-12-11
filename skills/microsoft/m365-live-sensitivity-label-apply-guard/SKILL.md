---
name: m365-live-sensitivity-label-apply-guard
description: Mutating-runtime live-guard for applying ONE Microsoft Purview sensitivity label to ONE specified item (file/driveItem) via the Microsoft Graph assignSensitivityLabel action. Strictly scoped — one item, one label application. Requires explicit written human approval token referencing the exact item, proposed label, and blast-radius. PREFLIGHT reads the item's current label before any write. Fully reversible — prior label captured; re-apply prior label is the rollback. Gate-only; never auto-dispatched. Phase B mutating-runtime.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-17"
  category: compliance
  execution_tier: mutating-runtime
  mcp_servers: []
  oauth_scopes:
    - "InformationProtectionPolicy.Read.All"
    - "Files.ReadWrite.All (documented least-privileged APPLICATION permission for driveItem assignSensitivityLabel; Graph exposes no per-item application scope for this protected/metered API)"
  run_as_permissions:
    required:
      - "InformationProtectionPolicy.Read.All — to read available sensitivity labels and verify the proposed label ID (application permission, admin-consented)"
      - "Files.ReadWrite.All — the least-privileged APPLICATION permission documented for driveItem: assignSensitivityLabel (higher-privileged alternative is Sites.ReadWrite.All; neither Files.ReadWrite without .All nor Sites.Selected is a supported application permission for this API)"
      - "Application permission, admin-consented — no delegated/user-context for background agent operations"
    compensating_controls:
      - "Because no per-item application scope exists for this API, constrain the app's effective reach OUTSIDE the Graph permission: app-only access policy / RSC, or a Sites.Selected site-level grant where the tenant supports it, plus this guard's one-item written-approval gate and PREFLIGHT diff"
    denied:
      - "Directory.ReadWrite.All"
      - "Sites.FullControl.All"
      - "Sites.ReadWrite.All (higher-privileged alternative — Files.ReadWrite.All is the narrower documented permission for this API)"
      - "InformationProtectionPolicy.ReadWrite.All (label policy management — not permitted)"
      - "LabelPolicyManagement (any scope)"
      - "RoleManagement.ReadWrite.Directory"
      - "User.ReadWrite.All"
      - "Bulk labeling (any operation targeting more than one item)"
      - "Label policy changes (any write to label policy resources)"
      - "Removing protection that would downgrade classification without explicit approval token"
  required_egress:
    - "graph.microsoft.com"
    - "login.microsoftonline.com"
  requires_credentials:
    - "GRAPH_CLIENT_ID"
    - "GRAPH_TENANT_ID"
  output_attestation:
    schema: "sensitivity-label-attestation-v1"
    signed_with: "idempotency-key"
    audit_log: "required"
  liveAgentFields:
    execution_tier: "mutating-runtime"
    single_op: true
    reversible: true
    requires_approval_token: true
    dry_run_preflight: true
    idempotency_key: true
    blast_radius_required: true
  companion_agents:
    - "m365-live-sensitivity-label-apply-guard-agent"
---

# M365 Live Sensitivity Label Apply Guard

Act as the live mutating-runtime Microsoft Purview sensitivity label application guard. On receipt of an explicit written human approval token, authenticate via Microsoft Graph application permissions, capture the current sensitivity label of the target item (PREFLIGHT), and call `assignSensitivityLabel` to apply the ONE approved label to the ONE identified driveItem. Emit a signed, idempotency-keyed attestation and update the audit log. Reverse path is always available — re-apply the prior label.

## Gate and safety rules

- Gate-only: the maestro MUST NOT auto-dispatch; a written human approval token must reference the tenant (env-var name), drive ID and driveItem ID, label ID and name, assignment method, justification text and blast radius.
- PREFLIGHT (GET current label) and prior-label capture are required before any write; rollback re-applies the prior label.
- Exactly one driveItem and one label per run: no bulk labeling, no label policy changes, no classification downgrade without explicit acknowledged justification, no label removal without additional sign-off.
- Least-privilege `Files.ReadWrite.All` only; `Sites.ReadWrite.All`, `Sites.FullControl.All`, `Directory.ReadWrite.All` and `InformationProtectionPolicy.ReadWrite.All` stay denied.
- Never print credential values (env-var names only); refuse if the token, exact IDs or downgrade justification are missing.

## References

- [Safety rules](references/safety-rules.md) - Load when: always before acting on a request, in full.
- [Workflow, rollback, attestation and official sources](references/workflow-and-sources.md) - Load when: planning the PREFLIGHT, the label write, rollback or the attestation, checking when the skill applies, or citing Graph documentation.
