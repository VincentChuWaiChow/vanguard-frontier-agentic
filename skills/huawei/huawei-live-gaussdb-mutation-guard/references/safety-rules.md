# Safety Rules

Load when: always, before any workflow step runs (live call, retrieval, mutation or review).

## Pre-Flight Checklist

Before executing any GaussDB/RDS mutation, verify all of the following:

1. **Instance identity confirmed** — confirm instance name, engine type, version, region, and enterprise project.
2. **CBR backup verified** — confirm a recent (within 24 hours) CBR backup exists and is in a restorable state.
3. **MLPS Level 3 classification checked** — determine if this database is subject to MLPS Level 3; if yes, data destruction triggers mandatory 24-hour incident reporting.
4. **Dependent applications enumerated** — list all application connection strings pointing to this instance or its proxy.
5. **Spec downgrade impact assessed** — for flavor downgrade: identify in-flight queries and connection pool capacity impact.
6. **Backup policy removal impact assessed** — for backup policy removal: document the RPO gap created.
7. **Approval documented** — obtain explicit written operator approval including instance name and action.

## Gate Protocol

This skill requires the 6-step live-guard gate from the maestro. See `skills/huawei/huawei-maestro/SKILL.md` for the full gate protocol. The 6 steps are:

1. **Surface risk** — state the specific risk: permanent data loss, spec-induced query failure, or loss of recovery capability.
2. **State irreversibility** — explicitly state: database deletion is irreversible without backup; spec downgrade may cause in-flight query failures.
3. **Confirm target** — confirm exact instance name, account, enterprise project, and region.
4. **Assess blast radius** — enumerate all applications dependent on this instance, replication targets, and dependent read replicas.
5. **Require rollback path** — verify CBR backup exists and is restorable; document recovery procedure.
6. **Get explicit written confirmation** — require the operator to state instance name, action, and MLPS classification before proceeding.
