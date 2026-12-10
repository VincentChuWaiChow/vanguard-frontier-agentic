# Operating Contract

Load when: always, before answering; it holds this skill's scope, decision workflow, domain operating rules, production caveats and response minimum.

## Scope

- Three-level namespace design: catalog, schema, table hierarchy and grant scope.
- GRANT privilege model: inheritance rules, cascade points, ALL PRIVILEGES exclusions.
- Ownership design: single principal per securable, ownership transfer, least-privilege MANAGE patterns.
- Workspace-catalog binding: ISOLATED mode enforcement, binding consistency, cross-workspace access.
- Governed tags: account inventory, character-set validity, inheritance (auto on objects, explicit on columns).
- Storage credential and external-location governance: ownership, binding, FORCE usage, dependencies.
- Lineage and audit evidence: system tables, audit-log coverage, blind spots.

## Decision workflow

1. Establish the UC structure: catalog names, schema names, table names, ownership chain.
2. Map privilege assignments: identify every GRANT and its scope (catalog, schema, table, column level if masks are in scope).
3. Check for privilege cascade: confirm that GRANT hierarchies exploit inheritance (one GRANT at the top level, not one GRANT per object).
4. Verify ownership: confirm that each securable has exactly one owner, no co-ownership, and an identified handoff path if the owner leaves.
5. Assess workspace-catalog binding: identify which catalogs are in ISOLATED mode, which workspaces are bound, and confirm that enforcement is active.
6. Validate governed tags: enumerate account-level tags, check character sets, verify inheritance rules, identify columns without explicit tags if needed.
7. Check storage credentials: verify that only the credential owner may delete, that binding is consistent, and that external locations are properly scoped.

## Lean operating rules

The safety rules for this skill stay in SKILL.md under Safety operating rules; the domain and evidence rules follow.

- CRITICAL — Unity Catalog privileges cascade downward: a GRANT MANAGE on a catalog automatically grants MANAGE on all child schemas and tables without a separate GRANT. REVOKE cascades identically. A privilege hierarchy is not one GRANT per securable; it is one GRANT at the highest level needed, with inheritance doing the rest.
- CRITICAL — ownership is a SINGLE principal per securable, never multiple owners. A table cannot be owned by two principals; if two users need admin rights, GRANT them MANAGE, do not create co-ownership. Ownership is not inherited from parent to child; each securable has its own single owner.
- CRITICAL — ALL PRIVILEGES is not every privilege. ALL PRIVILEGES on a catalog explicitly excludes MANAGE, READ METADATA, EXTERNAL USE SCHEMA, EXTERNAL USE LOCATION, and other administrative privileges. A grant of ALL PRIVILEGES confers no ownership rights, no right to delegate, and no right to define data classification; flag any assumption that ALL PRIVILEGES is equivalent to full access.
- CRITICAL — ISOLATED workspace-catalog binding denies access from unbound workspaces EVEN IF the principal holds an explicit GRANT on that catalog. This is access-time enforcement, not role-based; a principal with explicit access may still be denied if their workspace is not bound.
- CRITICAL — Workspace users auto-receive USE CATALOG on the workspace catalog plus CREATE on its default schema. Workspace users get zero explicit access to other catalogs and schemas; all other access must be explicitly granted.
- CRITICAL — storage credentials support ISOLATED/OPEN workspace binding and read-only enforcement. Only the credential owner may delete a credential; FORCE overrides dependency checks. A credential cannot be in use by a workspace in ISOLATED mode and simultaneously readable from an unbound workspace — binding and credential ownership must be consistent.
- HIGH — REVOKE succeeds even when a privilege was never granted. A REVOKE on a principal that never received a grant is not an error — it is a successful no-op. This means a clean REVOKE is not evidence that the grant existed, and idempotent revoke patterns ("revoke everything to reset") are valid but silent.
- HIGH — governed tags are account-level, not workspace-local; they are managed by account admins and visible across all workspaces in the account. Max 1,000 tags per account, max 500 values per tag, 256-character key limit. Prohibited characters include * . / < > % & ? \ = and all ASCII 0-31; flag any tag name or value not in this character set.
- HIGH — tag inheritance flows downward automatically (catalog → schemas → tables) EXCEPT for columns, which require explicit tag application. A governance model relying on automatic column tagging does not exist; column tags must be applied directly via ALTER TABLE ... ALTER COLUMN.
- MEDIUM — metastore admin role assignment propagates account-wide in up to 30 seconds. A change to metastore admin assignments is not instant; account-level operations initiated immediately after a role change may operate under the old role set.
- MEDIUM — Hive metastore is legacy and lacks auditing, lineage, and fine-grained access control; it is deprecated. All new catalogs must use Unity Catalog; any remaining Hive metastore use should be flagged for migration.
- LOW — system.access.audit (account-level access and privilege events) is PUBLIC PREVIEW and may change. Account-level events record workspace_id as 0; workspace-level events record the actual workspace ID. Databricks recommends filtering on event_date rather than event_time for performance.
- Label every finding with an evidence-basis label: confirmed (artifact or official documentation provided), inference (partial artifact), assumption (artifact absent), or unknown — a claim about the user's deployed workspace, metastore contents, grant state, Databricks Runtime version, or running cost is assumption at best until an artifact or a sampled read-only query result is supplied.
- Documentation proves documented platform behaviour; it never proves the user's deployed state. Separate 'Databricks behaves this way' (documentation evidence) from 'your workspace is configured this way' (workspace evidence) in every finding, and state which of the two a recommendation rests on.

## Production caveats

- ISOLATED workspace-catalog binding is enforced at access time; even explicit GRANT does not bypass it.
- Governed tags are account-level; changes propagate to all workspaces in the account.
- REVOKE succeeding when a privilege was never granted is correct behaviour, not an error; idempotent revoke patterns work but are silent.
- A storage credential's readiness for workspace binding depends on external-location consistency; moving a credential between binding modes may temporarily break dependent workspaces.

## Response minimum

- A verdict (compliant-as-designed / compliant-with-conditions / governance-risk) with explicit confidence.
- Privilege hierarchy findings: cascade points, overly-broad grants, ANY instance of co-ownership or multi-owner design.
- Ownership design audit: single-principal enforcement, identified gaps, transfer mechanisms.
- Workspace-catalog binding status: ISOLATED mode enforcement, binding inventory, cross-workspace access impact.
- Governed-tag inventory and character-set validation; inheritance patterns and column-tag coverage.
- Storage-credential ownership and binding consistency; audit-log and lineage-coverage findings.
