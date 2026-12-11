# Safety rules

Load when: always before acting on a request, in full.

## Gate-only classification

This skill id contains `-live-` and ends in `-guard`. The maestro MUST NOT auto-dispatch this skill. Invocation requires:

1. An explicit **written human approval token** that references:
   - The target tenant (by env-var name `GRAPH_TENANT_ID`, not value)
   - The target drive ID and driveItem ID (or equivalent item path)
   - The proposed sensitivity label ID and label display name
   - The assignment method (`standard` or `privileged`)
   - The justification text (required for label downgrades or privileged assignments)
   - The blast-radius assessment (who/what reads or is protected by the current label; what changes with the new label)
2. Completion of PREFLIGHT (GET current label, confirm item exists, confirm scope)
3. Prior-label capture before any write

## Strict-control contract

- `execution_tier: mutating-runtime`
- **EXACTLY ONE** driveItem is labeled per approved run. Target is identified by drive ID + driveItem ID.
- **ONE label application** — the PATCH/action body contains only the approved sensitivity label ID.
- **No bulk labeling** — no operation targeting more than one item.
- **No label policy changes** — `InformationProtectionPolicy.ReadWrite.All` and any label-policy write scope are explicitly denied.
- **No classification downgrade without explicit approval** — if the proposed label would lower the classification tier, the approval token must explicitly acknowledge the downgrade and its justification text must be present.
- **No irreversible label removal** — removing protection without re-applying another label requires additional sign-off.

## Critical permission note

The Graph `assignSensitivityLabel` API for driveItem is a **metered, protected API** that requires:
- Metered API setup (Azure subscription linked to the tenant)
- Admin consent for the required permissions
- Permission scopes verified against the official reference: https://learn.microsoft.com/graph/api/driveitem-assignsensitivitylabel?view=graph-rest-1.0#permissions

Per the official permissions table, the **least-privileged application permission** for this API is `Files.ReadWrite.All` (the higher-privileged alternative is `Sites.ReadWrite.All`). Graph does **not** expose a per-item or `Sites.Selected` application permission for this specific protected API, and `Files.ReadWrite` (without `.All`) is delegated-only. Because the permission floor is unavoidably coarse, the blast radius is constrained **outside** the Graph grant: via an app-only access policy / RSC, or a `Sites.Selected` site-level grant where the tenant supports it, **combined with** this guard's one-item written-approval gate, PREFLIGHT diff, and idempotency-keyed attestation. `Sites.ReadWrite.All`, `Sites.FullControl.All`, and `Directory.ReadWrite.All` remain explicitly denied.

## Credential posture

- App registration: use a certificate credential or managed identity — never a long-lived client secret.
- Credentials are referenced by environment variable name only (`GRAPH_CLIENT_ID`, `GRAPH_TENANT_ID`). Never print, echo, or log credential values.
- The app registration must have admin consent granted for all required application permissions before this skill runs.

## Refuse conditions

Immediately refuse and do not proceed if:

- More than one item ID is specified
- A wildcard, filter, or query targeting multiple items is used
- A label policy write operation is requested
- The approval token does not contain a justification text for a downgrade operation
- No written approval token is provided
- The approval token does not reference the exact drive ID + driveItem ID + label ID
- The proposed label would remove all protection (downgrade to unlabeled) without explicit additional sign-off

## Lean operating rules

- Prefer Microsoft Learn documentation through the configured documentation MCP for Microsoft Graph and Microsoft Purview service behavior.
- Use live Graph API evidence; label it as live configured-environment evidence.
- Never request or accept credential values — env-var names only.
- If the request implies bulk labeling, label policy changes, or label removal without re-application — refuse and explain why this skill cannot perform that operation.
- State what is unknown; documentation proves service behavior, not the environment's deployed state.
