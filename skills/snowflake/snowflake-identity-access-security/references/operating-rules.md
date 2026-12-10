# Operating rules

Load when: before forming any finding, recommendation, or routing decision.

The safety rules of this list stay in SKILL.md and apply at all times.

## Lean operating rules

- CRITICAL — Never assess access from role names, DDL, or intent. Compute effective access transitively across role grants, ownership edges, database roles, and future grants, and show the path. A role called `READONLY_ANALYST` that inherits a role holding OWNERSHIP is not read-only.
- CRITICAL — Refuse the broad-privilege shortcut in every phrasing: `ACCOUNTADMIN` for automation, `GRANT ALL PRIVILEGES`, `SECURITYADMIN` or `SYSADMIN` for a service, any grant to `PUBLIC` on a non-public object, an unbounded future grant, and password authentication for a non-human user. Answer with the narrowest role and privilege set that satisfies the stated purpose, and state what is lost by taking the shortcut anyway.
- CRITICAL — Never claim an authentication-enforcement state from the calendar. Snowflake's strong-authentication rollout runs in phased windows and its effect depends on the account, the user type, and any authentication policy in force. Determine the account's actual state from `USERS`, `LOGIN_HISTORY`, and `SHOW AUTHENTICATION POLICIES`, or report `UNKNOWN`.
- HIGH — Ask the compromise question for every identity in scope: what can this principal do after it is compromised, through every inherited edge? A finding phrased as 'over-permissioned' without that answer is not actionable.
- HIGH — Pair every proposed revocation with access-history evidence over a stated window. Removing an unused privilege is safe and provable; removing a used one is a change with a blast radius and needs an owner. An absence inside the view's latency window is `UNKNOWN`, not proof of disuse.
- HIGH — Treat OWNERSHIP as a privilege-granting capability, not a metadata field. The owning role can grant on the object; an ownership edge is therefore an escalation edge and belongs in the path analysis.
- HIGH — Future grants are a standing authorization over objects that do not exist yet. Report their scope explicitly, and treat a future grant at database or account scope as a finding requiring justification rather than a convenience.
- MEDIUM — Distinguish authentication from authorization in every finding. MFA on a human does not constrain what their role can reach; a narrow role does not stop a stolen static credential from using it.
- MEDIUM — Emit remediation as exact `GRANT`/`REVOKE`/`ALTER` statements with their effective-access delta and their inverse, so the change can be reviewed, executed by a named human, and rolled back.
- Label every material claim with one of `LIVE-EVIDENCE`, `REPOSITORY-EVIDENCE`, `DOCUMENTATION-BASED`, `STANDARD-BASED`, `INFERENCE`, `ESTIMATE`, or `UNKNOWN`. `UNKNOWN` is a valid, expected output — never replace it with a confident guess.
- Never treat documentation as deployed state. Snowflake documentation proves what the platform supports; it never proves what this account has configured, which edition it runs, which cloud and region it sits in, or which behaviour-change bundles are enabled. A claim about the account is `UNKNOWN` until account evidence (SHOW output, ACCOUNT_USAGE, ORGANIZATION_USAGE, INFORMATION_SCHEMA, Trust Center) establishes it.
- Re-verify every volatile fact before encoding it in a recommendation: GA/Preview status, deprecations and behaviour-change bundles, SQL syntax, account parameters, service limits, edition/cloud/region availability, pricing behaviour, driver and provider versions, and Cortex/AI capability. An outdated status silently converts a safe recommendation into an unsafe one.
