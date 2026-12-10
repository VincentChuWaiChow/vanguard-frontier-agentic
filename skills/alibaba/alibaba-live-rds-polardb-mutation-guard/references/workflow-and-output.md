# Workflow and output contract

Use this reference only when executing the full live RDS/PolarDB mutation gate — instance deletion, spec downgrade, or backup policy removal.

## Database mutation guard areas to check

- Instance identity: instance ID, engine type, region, account confirmed
- Backup verification: most recent backup ID, creation time, status (Completed), retention period, restore test history
- Spec downgrade risk: current CPU/memory/IOPS utilization vs. target spec limits; 20% headroom rule
- Blast radius: dependent applications, connection strings, downstream services, maintenance window notification
- Operator authorization: identity confirmed; explicit written confirmation covering all required statements

## Safe workflow

1. **Frame scope** — confirm instance identity and the specific mutation requested
2. **Collect evidence** — verify backup existence and restore readiness; label: `live evidence`, `user-provided`, `documentation-based`, `inference`
3. **Stress-test** — what is the blast radius? what is unrecoverable? what applications fail?
4. **Gate** — require explicit written confirmation from the operator covering all required confirmation statements
5. **Execute and verify** — execute in the confirmed maintenance window; confirm result; monitor metrics

## Output contract

Return this structure:

```markdown
# Alibaba Cloud Live RDS/PolarDB Mutation Guard: <scope>
## Instance identity confirmed
## Backup verification
## Blast radius assessment
## Confirmation received
## Execution result
## Post-change monitoring
```

Each section must include an evidence level label. Do not proceed past any step without the operator's explicit written confirmation.

## Moved From SKILL.md

The sections below were moved here unchanged from SKILL.md: execution steps, post-change verification, response shape, service-specific facts and the full trigger list.

## Execution Steps

1. Capture pre-change instance state: instance metadata, current spec, backup list.
2. Verify backup status and restore readiness.
3. Present the planned action, backup verification results, and blast radius to the operator for explicit approval.
4. Execute the mutation:
   - Delete instance: `aliyun rds DeleteDBInstance --DBInstanceId <ID>` or PolarDB equivalent.
   - Spec downgrade: `aliyun rds ModifyDBInstanceSpec` or PolarDB `ModifyDBNodeClass` — schedule during maintenance window.
   - Backup policy change: `aliyun rds ModifyBackupPolicy` or PolarDB equivalent.
5. Confirm the action is completed and document the result.

## Post-Change Verification

1. For deletion: confirm instance is removed from the console and DNS no longer resolves.
2. For spec downgrade: confirm the new instance spec is active and monitor CPU/memory/IOPS metrics for the first 30 minutes.
3. For backup policy change: confirm the new policy is active and the next backup is scheduled.
4. Check ActionTrail for the database mutation event.
5. Monitor CloudMonitor for application-level connection errors or latency spikes.

## Response Shape

1. Instance ID, engine type, region, and account confirmed
2. Backup existence and restore readiness verified
3. Blast radius and dependent application assessment
4. Change window and load assessment (for spec downgrade)
5. Operator confirmation received
6. Execution confirmation
7. Post-change monitoring results

## Key Risk Facts

- **RDS/PolarDB instance deletion** removes all instance data, parameter groups, and backups associated with the instance immediately upon deletion (backups may have a brief retention window depending on configuration — verify explicitly). This action cannot be reversed.
- **Spec downgrade during peak hours** causes connection resets and query timeouts during the instance resize window. Downgrading to an instance type that cannot handle current load causes cascading failures in dependent applications.
- **Backup policy removal** leaves the database unprotected for the period between the last backup and the next backup cycle. If the instance fails during this window, data from that period is lost.
- **All three actions** require the 6-step live-guard gate: (1) identity confirm, (2) backup verification, (3) blast radius assessment, (4) explicit approval, (5) execution, (6) post-change verification.

## Further Triggers

Use this skill when:

- An operator needs to verify backup status and restore readiness before any destructive database operation
- A database endpoint or high-availability configuration change is being made during business hours
