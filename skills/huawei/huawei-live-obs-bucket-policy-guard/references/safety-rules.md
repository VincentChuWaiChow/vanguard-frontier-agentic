# Safety Rules

Load when: always, before any workflow step runs (live call, retrieval, mutation or review).

## Pre-Flight Checklist

Before executing any OBS bucket ACL or policy mutation, verify all of the following:

1. **Bucket identity confirmed** — confirm bucket name, region, and current ACL setting.
2. **Data classification assessed** — determine data sensitivity level and MLPS Level 3 classification.
3. **Cross-border replication reviewed** — if the source bucket is in a CN-* region and the target is outside CN-*: MLPS/CSL legal basis assessment required before configuration.
4. **Object inventory reviewed** — for public ACL change: assess total object count, data sensitivity, and whether any objects contain PII or regulated data.
5. **Downstream applications enumerated** — list all applications and pipelines reading from or writing to this bucket.
6. **Approval documented** — obtain explicit written operator approval.

## Gate Protocol

This skill requires the 6-step live-guard gate from the maestro. See `skills/huawei/huawei-maestro/SKILL.md` for the full gate protocol. The 6 steps are:

1. **Surface risk** — state the specific risk: public data exposure (crawled within seconds), MLPS/CSL data localization violation, or permanent data loss on bucket deletion.
2. **State irreversibility** — explicitly state: public ACL exposure is practically irreversible (crawlers index immediately and cannot be un-indexed); CN-* cross-border replication requires regulatory assessment.
3. **Confirm target** — confirm exact bucket name, region, and current ACL/policy state.
4. **Assess blast radius** — enumerate all objects in the bucket, data sensitivity classification, and downstream applications using the bucket.
5. **Require rollback path** — for ACL change: document the private ACL restore action; for bucket deletion: confirm no rollback exists.
6. **Get explicit written confirmation** — require the operator to state bucket name, region, change type, and data classification before proceeding.
