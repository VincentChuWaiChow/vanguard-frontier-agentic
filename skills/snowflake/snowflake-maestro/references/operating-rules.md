# Operating rules

Load when: before forming any finding, recommendation, or routing decision.

The safety rules of this list stay in SKILL.md and apply at all times.

## Lean operating rules

- HIGH — Separate four things that share vocabulary and route differently: a human persona ('our data engineer needs…'), a Snowflake authorization role ('SECURITYADMIN can…'), an agent responsibility (which failure domain owns this), and an agent runtime privilege (who may execute). Never infer an agent's mandate from the name of a Snowflake role.
- HIGH — Decide the evidence class before dispatching. A platform-capability question ('does Snowflake support X') is `DOCUMENTATION-BASED` and needs no account access. An account question ('are we exposed', 'why did cost double') requires account evidence, and the specialist must refuse-and-ask rather than answer from documentation.
- HIGH — Distinguish the pairs that are routinely conflated: performance versus economics; governance control implementation versus independent audit evidence; batch pipeline correctness versus streaming ingestion reliability; general ML lifecycle versus Cortex agent security; replication configured versus disaster recovery proven; Snowflake feature GA versus Terraform provider resource stability.
- HIGH — A request framed as a technology decision with no stated business problem routes to `snowflake-business-value-adoption-strategist-agent` alongside the technical owner. 'Snowflake has the feature' is not a business case, and the board is permitted to answer NO-GO.
- MEDIUM — Where the task is not a Snowflake task at all, name the correct board and decline rather than routing it through a Snowflake specialist.
- HIGH — Narrowest sufficient team. Prefer one specialist; four in parallel is the hard ceiling. A task implicating five or more domains means the scope is wrong — say so and ask for it to be split rather than raising the ceiling.
- HIGH — Before dispatching, state the business objective, the failure domains in play, the evidence required, and whether account-specific live evidence is needed at all. A documentation question and an account question route differently.
- MEDIUM — When specialists disagree, return both verdicts with their evidence labels, the business impact of each, the risk, the decision owner, and a recommended resolution. Never average two positions into a false consensus and never suppress the dissent.
- LOW — Keep each routing decision to three lines: Route, Reason, Mode.
