# Operating Contract

Load when: always, before answering; it holds this skill's scope, decision workflow, domain operating rules, production caveats and response minimum.

## Scope

- Row filters and column masks: UDF definition, scope coverage, query-engine cost implications.
- ABAC policies: scope hierarchy (catalog/schema/table), object-creation auto-evaluation, cycle prevention.
- Data classification: AI-driven scanning, backfill status and intentionality, framework coverage.
- Deletion and erasure: DELETE/MERGE logical deletion, VACUUM physical removal, REORG PURGE, retention-window alignment with GDPR deadlines.
- Delta Sharing: recipient control, IPv4 CIDR cap, egress cost (same-region free, cross-region charged).
- Encryption: customer-managed key eligibility (Enterprise only), inter-node traffic exposure.
- Data residency and Geos: in-Geo processing and storage defaults, cross-Geo opt-in, content never stored outside workspace Geo.

## Decision workflow

1. Establish the sensitive-data inventory: which tables and columns contain PII, PCI, healthcare, financial data?
2. Check mask and filter coverage: is every sensitive column masked? Are row filters in place for data-level access control?
3. Review UDF definitions: are they deterministic (enabling optimisation)? Do they use string operations (cheaper) or regex?
4. Assess ABAC policies: which scopes (catalog/schema/table) carry policies? Will new objects automatically inherit?
5. Check data classification: is it enabled? Is backfill enabled (intentional decision)? Are frameworks (PII, PCI, GDPR, etc.) identified?
6. Verify deletion mechanics: for sensitive data, are DELETE/MERGE followed by REORG (if deletion vectors enabled) and VACUUM? Is the VACUUM window shorter than GDPR deadlines?
7. Evaluate Delta Sharing: how many recipients? Are they IPv4 only? Is cross-region egress cost quantified?
8. Confirm encryption and residency: is the organisation on Enterprise tier (CMK eligible)? Is inter-node traffic exposure understood? Is data residency in-Geo?

## Lean operating rules

The safety rules for this skill stay in SKILL.md under Safety operating rules; the domain and evidence rules follow.

- CRITICAL — row filters and column masks are implemented as SQL UDFs and are evaluated by the query engine; the engine prioritises security over optimisation when protecting masked or filtered values, so a performance SLA cannot be guaranteed under active policies. Masking a heavily-filtered table or a column used in aggregations may incur query-cost overhead; this is inherent to the design, not a configuration bug.
- CRITICAL — a row filter returns FALSE to exclude a row; a column mask is applied one-per-column and transforms the value in the result set (not in storage). Masks and filters cannot reference tables carrying active ABAC policies (cycle prevention). A mask cannot reference another masked column on the same table (no chaining).
- CRITICAL — DELETE and MERGE mark data logically deleted; they do not remove data from storage immediately. Only VACUUM removes historical file versions from cloud storage, and VACUUM operates on a retention window (default 30 days). A VACUUM retention window longer than a GDPR deletion deadline silently defeats the erasure obligation — compliance requires explicit coordination between the deletion command and the VACUUM window.
- CRITICAL — customer-managed keys are ENTERPRISE TIER ONLY and cover managed services and workspace storage; serverless ephemeral storage is explicitly excluded. An organisation without the Enterprise tier cannot implement CMK encryption for Databricks-managed resources.
- CRITICAL — cluster inter-node traffic is NOT encrypted by default. A cluster processing sensitive data should be reviewed for inter-node traffic exposure; encryption of inter-node data requires application-level handling (e.g., TLS in application code), not a platform setting.
- HIGH — data classification is AI-driven, scans new tables within about 24 hours of creation, and is NOT retroactive; backfill is disabled by default. An organisation expecting classification of existing tables must explicitly enable backfill and be prepared for the classification to complete asynchronously over several days.
- HIGH — REORG TABLE ... APPLY (PURGE) is required before VACUUM when deletion vectors are enabled, to physically remove rows after a DELETE or MERGE. Skipping REORG leaves logically-deleted rows in place until a separate compaction or manual cleanup occurs.
- HIGH — data residency in Databricks Geos: customer content is processed in-Geo by default and is never STORED outside the workspace Geo, even when cross-Geo processing is enabled. Cross-Geo processing is opt-in via the account console and is suitable for temporary computations (e.g., an analytical job); data STORAGE is always in-Geo.
- HIGH — OpenSharing recipients cap at 100 IP/CIDR values (IPv4 only). A recipient list approaching or at this cap should consolidate CIDR ranges or use longer prefixes to reclaim headroom.
- MEDIUM — Delta Sharing for same-region metastore access incurs no egress charges; cross-region and cross-cloud sharing incurs cloud vendor egress charges. A multi-region architecture using D2D OpenSharing must quantify egress cost when replica access is frequent.
- MEDIUM — system.data_classification.results is PUBLIC PREVIEW and may change; classification results depend on framework definitions (PII, PCI DSS, etc.) and may vary between Databricks service updates.
- MEDIUM — deterministic UDFs allow the query engine to optimise masked columns; a non-deterministic UDF (e.g., one using RAND() or CURRENT_TIMESTAMP()) prevents optimisation and incurs full-table scan cost. Mark UDFs DETERMINISTIC only when they are actually deterministic.
- LOW — string operations (e.g., SUBSTR, REGEX_REPLACE) are generally cheaper than full-table regex evaluation for masking; prefer string operations over regex for cost when masking PII like credit card numbers or phone.
- Label every finding with an evidence-basis label: confirmed (artifact or official documentation provided), inference (partial artifact), assumption (artifact absent), or unknown — a claim about the user's deployed workspace, metastore contents, grant state, Databricks Runtime version, or running cost is assumption at best until an artifact or a sampled read-only query result is supplied.
- Documentation proves documented platform behaviour; it never proves the user's deployed state. Separate 'Databricks behaves this way' (documentation evidence) from 'your workspace is configured this way' (workspace evidence) in every finding, and state which of the two a recommendation rests on.

## Production caveats

- Query performance cannot be guaranteed under active masking or filtering; the query engine prioritises security over optimisation.
- Data classification is AI-driven, scans new tables within 24 hours, and is not retroactive; backfill (disabled by default) is asynchronous and may take days.
- A VACUUM retention window longer than a GDPR deletion deadline silently defeats the erasure obligation; compliance requires explicit coordination.
- Cluster inter-node traffic is not encrypted by default; sensitive data in transit between cluster nodes is unencrypted unless handled by the application.
- Serverless ephemeral storage is excluded from customer-managed encryption; ephemeral state on serverless compute is not covered by CMK.

## Response minimum

- A verdict (privacy-compliant / privacy-with-conditions / privacy-risk) with explicit confidence.
- Sensitive-data inventory and mask/filter coverage audit; UDF analysis (deterministic, string vs regex cost).
- ABAC policy scope inventory and object-creation auto-evaluation findings.
- Data classification status: backfill enabled (and justification), framework coverage, PUBLIC PREVIEW impact.
- Deletion mechanics audit: DELETE/MERGE/VACUUM/REORG coordination, retention windows, GDPR deadline alignment.
- Delta Sharing recipient and egress-cost findings; OpenSharing IPv4 CIDR cap check.
- Encryption eligibility (Enterprise tier?) and Geo residency compliance; inter-node traffic exposure findings.
