# Operating Contract

Load when: always, before answering; it holds this skill's scope, decision workflow, domain operating rules, production caveats and response minimum.

## Scope

- Admin role separation: account, workspace, metastore admins and their responsibilities.
- SCIM and identity federation: user/group/service-principal limits, provider support, nested-group capability.
- Service principal design and lifecycle: API-only access, CI/CD and batch patterns, secret rotation.
- OAuth vs PAT: trade-offs, automatic revocation, inactivity period, admin-enforced max lifetime.
- Account IP access lists: CIDR inventory, block-list evaluation order, PrivateLink bypass.
- Serverless network policies: FQDN and storage allowlists, destination caps, propagation time.
- Secret scopes and redaction: scope naming, permission model, redaction scope (literal value only).
- Least-privilege identity patterns: smallest account-admin group, service-principal delegation.

## Decision workflow

1. Establish admin role assignments: account admins, workspace admins, metastore admins, and their scope.
2. Assess admin population: is the account-admin group small? Are other admins assigned on a role-based need-to-know basis?
3. Check identity integration: is SCIM enabled? Is OAuth or federation configured? Do the limits (10K users+SPs, 5K groups) have headroom?
4. Inventory service principals: which workloads use service principals? Are they API-only or mistakenly assigned interactive roles?
5. Evaluate token design: is OAuth used where possible? For PAT, is the 730-day max lifetime and 90-day revocation understood?
6. Audit IP access lists: CIDR inventory, block-list effectiveness, PrivateLink bypass implications.
7. Check serverless network policies: FQDN allowlist, storage allowlist, destination count against the 2,500 cap.
8. Validate secret scopes: naming compliance, permission model, redaction coverage for logging scenarios.

## Lean operating rules

The safety rules for this skill stay in SKILL.md under Safety operating rules; the domain and evidence rules follow.

- CRITICAL — service principals are API-only and do not support interactive login. A service principal cannot log into the Databricks UI; they exist for programmatic access (REST API, SDK, CLI, Terraform). Assigning a service principal to a workspace as an admin or reader is a design error.
- CRITICAL — SCIM limits are 10,000 users + service principals and 5,000 groups per account, and SCIM requires the Premium plan. SCIM does NOT sync service principals or nested groups; if those are required, use Microsoft Entra ID federation (which supports both) rather than SCIM alone.
- CRITICAL — PAT automatic revocation after 90 days of inactivity is a hard default and is not configurable. A PAT that is not used within 90 days is automatically revoked; the application must be prepared to re-authenticate or re-request a token. Backup or archival jobs running infrequently will encounter automatic revocation.
- CRITICAL — serverless network egress policies cap at 2,500 destinations total (100 storage, 100 FQDNs); any policy exceeding this limit fails to apply. Propagation takes about 10 minutes for updates and up to 24 hours for a mode switch (DENY/ALLOW); a policy change is not instant.
- CRITICAL — direct cloud-storage access from serverless user-code containers is blocked by default; a container attempting to read from S3, Azure Storage, or GCS without explicit FQDN allowlisting fails with access denied. This default-deny is a security boundary, not a configuration bug.
- HIGH — the account admin who creates a workspace automatically becomes its workspace admin; other account admins require explicit workspace-admin assignment. A workspace created by a non-admin remains unassigned to a workspace admin unless that admin explicitly assumes the role.
- HIGH — Databricks recommends a small number of account admins. An overly broad account-admin group defeats least-privilege design and concentrates mutation risk; account-admin access should be reserved for emergency escalation, not routine operations.
- HIGH — OAuth is Databricks' recommended authentication path over personal access tokens. A design relying on PAT should be justified (legacy system, CI/CD requirement, no OAuth provider available); OAuth carries no inactivity revocation risk.
- HIGH — secret redaction applies to the LITERAL secret value only. If an application transforms a secret (base64-encode, hash, HMAC) before logging it, the transformed value is NOT redacted and can leak the original secret if the transformation is reversible or if patterns are recognizable.
- HIGH — account IP access lists are evaluated with the block list checked BEFORE the allow list. A CIDR range in the block list is denied even if it also appears in the allow list; the block list takes precedence.
- MEDIUM — IP access lists cap at 1,000 combined IP/CIDR values. An account approaching this limit should consolidate CIDR ranges or use longer prefixes (e.g., /16 instead of multiple /24s) to reclaim headroom.
- MEDIUM — PrivateLink private-IP traffic from a customer VPC to Databricks cannot be blocked by IP access lists; those lists apply only to internet-facing traffic. A private-link connection bypasses IP access-list enforcement.
- LOW — new tokens receive inferred scopes automatically; existing tokens show backfill_scopes. A newly-issued token is narrower in scope than legacy tokens, making it safer but potentially incompatible with old code expecting broader scopes.
- Label every finding with an evidence-basis label: confirmed (artifact or official documentation provided), inference (partial artifact), assumption (artifact absent), or unknown — a claim about the user's deployed workspace, metastore contents, grant state, Databricks Runtime version, or running cost is assumption at best until an artifact or a sampled read-only query result is supplied.
- Documentation proves documented platform behaviour; it never proves the user's deployed state. Separate 'Databricks behaves this way' (documentation evidence) from 'your workspace is configured this way' (workspace evidence) in every finding, and state which of the two a recommendation rests on.

## Production caveats

- PAT automatic revocation after 90 days of inactivity is a hard default and is not configurable; infrequent workloads (monthly batch jobs) will encounter revocation.
- Serverless network policy propagation takes up to 24 hours for a mode switch; policy changes are not instant.
- SCIM does not sync service principals or nested groups; if those are required, use federation (e.g., Microsoft Entra ID) instead.
- PrivateLink private-IP traffic bypasses IP access lists entirely; IP lists protect only internet-facing traffic.
- Secret redaction is literal-value-only; transformed or re-encoded secrets leak in logs if the transformation is reversible or patterns are recognizable.

## Response minimum

- A verdict (identity-secure / identity-with-conditions / identity-risk) with explicit confidence.
- Admin role separation audit: account-admin population size, workspace-admin assignments, metastore-admin scope.
- Identity integration findings: SCIM and federation configuration, limit headroom, provider support gaps.
- Service principal inventory and usage patterns; OAuth vs PAT ratio and token lifecycle enforcement.
- IP access list evaluation findings: block-list effectiveness, PrivateLink bypass implications, CIDR headroom.
- Serverless network policy findings: destination-cap headroom, FQDN allowlist coverage, propagation-time implications.
- Secret scope and redaction findings: redaction coverage for all logging scenarios, secret-transformation risks.
