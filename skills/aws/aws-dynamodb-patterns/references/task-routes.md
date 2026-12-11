# Task routes

Load when: selecting which domain reference to read for a DynamoDB task.

## Task routes

| Task | Load only when needed |
|---|---|
| Broad data-access design/implementation and validation sequence | [Workflow](workflow.md), then selected domain detail |
| Keys, relationships, access patterns, single/multi-table choice | [Modeling](modeling.md) |
| LSI/GSI selection and constraints | [Indexes](lsi-vs-gsi.md) |
| Query/write correctness, cursors, retries, transactions, migration | [Runtime contract](runtime-contract.md) |
| Attribute types, native vector schemas/search | [Data types/vectors](data-types-and-vectors.md) |
| Embedding meaning/precision, Bedrock/S3/KB architecture | [Embedding integrations](embedding-integrations.md) |
| IAM, tags/ABAC, resource policies | [Access](iam-and-access.md) |
| Key ownership, encryption selection/lifecycle | [Encryption](encryption.md) |
| TTL/PITR, recovery, replicas | [Runtime TTL](runtime-contract.md) or [recovery](recovery-and-replicas.md), as selected |
| Stream consumers or DAX cache | [Streams/DAX](streams-and-dax.md) |
| Metrics/alarms | [Monitoring](monitoring.md) |
| Table CloudFormation/CLI provisioning | [Provisioning](provisioning.md), then selected asset |
| Language-specific SDK or optional Toolbox | [Adapters](language-adapters.md), matching section only |
| Core AWS or embedding CLI examples | [Core CLI](commands/aws-cli.md) or [embedding CLI](commands/embedding.md) |
| Current claims/source provenance | [Sources](sources.md) |
| Due review or skill edits | [Maintenance](maintenance.md) or [eval contract](../evals/eval.md) |
