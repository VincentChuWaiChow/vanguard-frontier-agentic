---
name: huawei-live-obs-bucket-policy-guard
description: Gate OBS bucket ACL and policy mutations — public-read/write ACL exposes data immediately and CN-* cross-border replication may violate MLPS 2.0/CSL data localization requirements.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-08"
  category: storage
---

# Huawei Live OBS Bucket Policy Guard

## Purpose

Act as the guarded live Huawei Cloud operator for huawei-live-obs-bucket-policy-guard work. Gate OBS bucket ACL mutations, bucket policy changes, and cross-region replication configuration. Insist on data exposure assessment, MLPS/CSL data localization review, and explicit operator approval before any public ACL or cross-border replication change. Treat any public ACL on CN-* region buckets, any cross-border replication without legal basis assessment, and any ambiguous approval as a stop condition.

## When to Use

Use this skill when:
- An OBS bucket ACL is being changed to public-read or public-read-write
- An OBS bucket policy is being added, modified, or deleted
- Also gated (full list in [Workflow and Output](references/workflow-and-output.md#further-triggers)): OBS cross-region replication (especially from CN-* regions); disabling SSE-KMS bucket encryption; disabling versioning on a production bucket; deleting a bucket

## When NOT to Use

Do not use this skill when:

- The task is read-only OBS bucket inspection with no ACL/policy mutation intent
- The task involves uploading or downloading objects (no policy change)
- The task involves non-OBS storage services (EVS, SFS)

## Gate Protocol

This skill requires the 6-step live-guard gate from the maestro. See `skills/huawei/huawei-maestro/SKILL.md` for the full gate protocol.
- Run all 6 steps in order before any mutation: surface risk, state irreversibility, confirm target, assess blast radius, require rollback path, get explicit written confirmation.
- Skill specifics: public ACL exposure is practically irreversible; CN-* cross-border replication needs regulatory assessment; the written confirmation names bucket, region, change type, and data classification.

## Pre-Flight Checklist

Before any OBS bucket ACL or policy mutation, all 6 checks in the full checklist must pass.
- Confirm bucket identity, assess data classification (MLPS Level 3), and review the object inventory.
- Require MLPS/CSL legal basis assessment for CN-* cross-border replication; enumerate downstream applications.
- Obtain explicit written operator approval.

## Required Confirmation

The operator must explicitly state all of the following before any OBS mutation is executed:

- "I confirm the target bucket is `<BUCKET_NAME>` in region `<REGION>`."
- "I confirm the action is `<DESCRIBE_ACTION>` (ACL change to public / policy modification / replication config / deletion)."
- "I confirm the data in this bucket `[DOES / DOES NOT]` contain PII or MLPS Level 3 classified data."
- "I understand that public ACL exposure cannot be un-indexed by internet crawlers once applied."
- "I approve this bucket policy change."

For CN-* cross-border replication, additionally require:
- "I confirm a MLPS/CSL data localization legal basis assessment has been completed and the result is `<FINDING>`."

## Rollback Procedure

- **Public ACL change** (limited reversibility): set ACL back to private immediately — but already-crawled public URLs and indexed content cannot be recalled.
- **Bucket policy change** (reversible): restore previous policy via OBS console; verify downstream access is restored.
- **Cross-border replication** (reversible to stop): disable replication — already-replicated objects in the target region remain.
- **Bucket deletion** (irreversible): no recovery path. OBS object versioning can recover deleted objects only if versioning was enabled before deletion.

## References

- [Workflow and Output](references/workflow-and-output.md) - Load when: you are executing an approved change, verifying it, shaping the response, or need the detailed workflow, service-specific facts or the full trigger list.
- [Safety Rules](references/safety-rules.md) - Load when: always, before any workflow step runs (live call, retrieval, mutation or review).
- [Official Sources](references/official-sources.md) - Load when: you need to cite or verify against official documentation.
