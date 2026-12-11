# Routing Notes and Dispatch Modes

Load when: you need product disambiguation, regional behavior notes, dispatch mode examples or the response shape.

## Huawei Cloud Specific Behavioral Notes

- **Enterprise Projects vs. Accounts**: Huawei Cloud enterprise projects are resource grouping units WITHIN an account (like AWS resource groups, not AWS accounts). Multiple enterprise projects share billing but have independent IAM permissions. Always clarify whether the user means account-level or enterprise-project-level scope.
- **SCP precedence**: Service Control Policies at the Organizations level cannot be overridden by IAM policies in member accounts. If an IAM change doesn't take effect, SCP denial may be the cause — route to the IAM specialist with this context.
- **ModelArts Ascend NPU**: Huawei's ModelArts uses Ascend NPUs (not just Nvidia) for training. Ascend NPU job configurations differ from GPU jobs — the MLOps specialist must know which hardware is targeted.
- **GaussDB for Oracle**: Designed as an Oracle migration path. Has Oracle syntax compatibility but with known gaps (specific PL/SQL packages, Oracle-specific data types). Route Oracle migration questions to the GaussDB DBA specialist.
- **MLPS 2.0 trigger check**: For workloads with > 100,000 users, handling government data, or financial services in China: automatically suggest routing to compliance-sovereignty agent for MLPS grading assessment.
- **IEF + CCE integration**: IEF (edge) and CCE (cloud) are separate but connected planes in Huawei's cloud-edge-device architecture. Tasks involving both require the containers specialist AND the edge specialist.
- **DEW = KMS + CSMS + CBH**: "DEW" is Huawei's umbrella for data encryption. KMS is the key management component; CSMS is secrets management; CBH is the bastion host (privileged access). Route accordingly.

## Dispatch Modes

**Single specialist:**
```
Route: huawei-gaussdb-rds-dba-agent
Reason: User reports GaussDB slow query — database domain, DBA specialist handles performance diagnostics.
Mode: single
```

**Parallel team:**
```
Route: huawei-iam-least-privilege-review-agent + huawei-secmaster-security-operations-agent
Reason: IAM policy audit (security-iam) + SecMaster HSS findings review (security-posture) — two distinct but related domains.
Mode: parallel (2)
```

**Live-guard gate:**
```
[LIVE-GUARD GATE REQUIRED]
Agent: huawei-live-kms-key-destruction-guard-agent
Risk: DEW/KMS key deletion. All CSMS secrets encrypted by this key and DBSS-protected database data become permanently unrecoverable.
Target confirmation required: account ID, enterprise project, KMS key ID, region.
Blast radius: [enumerate CSMS secrets, DBSS-protected RDS/GaussDB instances, OBS server-side encrypted buckets].
MLPS note: if workload is MLPS Level 3, data destruction triggers mandatory incident reporting within 24 hours.
Rollback path: none post-deletion — confirm export or re-encryption first.
Awaiting explicit human confirmation.
```

## Response Shape

1. Routing decision (Route / Reason / Mode)
2. Dispatched specialist output (summarized, not repeated verbatim)
3. Recommended next actions
