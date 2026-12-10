# Operating Contract

Load when: always, before answering; it holds this skill's scope, decision workflow, domain operating rules, production caveats and response minimum.

## Scope

- Metastore-per-region inventory and sufficiency for all operating regions.
- Workspace count, segmentation drivers, and alignment with Databricks guidance (50–100 recommendation).
- Serverless vs classic compute placement and trade-offs (network, cost, scaling, PII suitability).
- Catalog and schema organisation strategy: domain-based, environment-based, or hybrid.
- Cross-region and cross-organisation access: D2D OpenSharing, Clean Rooms, egress cost.
- Platform quota headroom: catalogs, schemas, tables, columns, warehouses, jobs.
- Well-Architected Framework alignment across seven pillars.

## Decision workflow

1. Establish the complete workspace inventory: how many workspaces, which regions, compute type (serverless/classic), data classification, business purpose.
2. Check the metastore-per-region mapping: one metastore per region, no gaps, no redundancy. Flag any region without a metastore.
3. Evaluate workspace segmentation: is the workspace count justified? Does each workspace map to a legitimate segregation driver (environment, regulated data, business unit, residency, capability)?
4. Assess compute placement: is serverless used for PII and sensitive workloads? Is classic appropriate for the data classification?
5. Determine catalog organisation: is it domain-based, environment-based, or mixed? Does it align with access-control design and cost allocation?
6. Identify cross-region and cross-org access patterns: D2D OpenSharing for metastore replication? Clean Rooms for external collaboration?
7. Calculate quota headroom and identify any load-bearing or deferrable workloads near limits.

## Lean operating rules

The safety rules for this skill stay in SKILL.md under Safety operating rules; the domain and evidence rules follow.

- CRITICAL — one and only one Unity Catalog metastore exists per region. Operating in multiple regions requires multiple metastores. A topology claiming to serve N regions but declaring only M metastores (M < N) is architecturally incomplete; flag it and name which regions lack a metastore before any other analysis.
- CRITICAL — Databricks recommends not exceeding roughly 50–100 workspaces per account without strong justification. Workspace segmentation exists for environment isolation, regulated-data isolation, complete business-unit isolation, data residency, or capability difference — never for each team or small project. A proposed workspace count exceeding 100 requires an explicit justification mapping each workspace (or each cluster of workspaces) to a legitimate segregation driver; absent that, the default recommendation is to consolidate under catalogs and schemas instead.
- CRITICAL — a workspace deployed with a Databricks-managed VPC CANNOT be migrated to a customer-managed VPC; it must be recreated entirely. An existing workspace with a managed VPC is locked into Databricks' networking; the migration path, if one exists at all, is re-deploy, not convert.
- HIGH — serverless compute runs in a Databricks-account serverless plane and connects over cloud backbone rather than the public internet, making it suitable for PII and regulated data. Classic compute runs in the customer's cloud account, directly consuming customer network and storage. Placement decisions must map to data classification and regulatory posture, not cost alone; a claim that classic compute is always cheaper is true in list-price terms but ignores security and operational cost.
- HIGH — cross-region sharing via D2D OpenSharing (Databricks-to-Databricks) is the recommended path for metastore replication and incurs no egress charges within the same region; same-region OpenSharing is free, but cross-region and cross-cloud OpenSharing incurs cloud vendor egress charges. A multi-region architecture must name which regions are primary and which are replicas, and quantify egress cost when replica access is frequent.
- HIGH — Clean Rooms use OpenSharing plus serverless compute; collaborators see column names and types and can run approved notebook code, but neither party sees the other's raw data. Clean Rooms are not applicable to internal-stakeholder collaboration within a single organisation — they exist for external collaboration, governed sharing, and regulation-aligned audit trails.
- MEDIUM — the control plane runs in the Databricks account and manages workspace metadata, policies, and cross-workspace coordination; the data plane is either customer-owned (classic compute) or Databricks-owned (serverless). This separation means that a workspace outage in one cloud region does not propagate to workspaces in another, but metadata shared across workspaces (such as Unity Catalog) does require coordinated recovery.
- MEDIUM — workspace auto-assignment can attach an existing metastore to new workspaces deployed in the same region, reducing metastore creation toil. A topology with N workspaces across M regions should leverage auto-assignment for the M − 1 metastores not being created by the first workspace.
- LOW — cluster, SQL warehouse, and job quotas are per-workspace. A workspace at or near its quota limits should declare which workload is load-bearing and which is deferrable; expanding quotas requires account-admin action and Databricks coordination.
- LOW — the Well-Architected Framework's seven pillars include Operational Excellence, Security/Privacy/Compliance, Reliability, Performance Efficiency, Cost Optimization, Data and AI Governance, and Interoperability/Usability. Account topology decisions should explicitly map to these pillars rather than treating them as independent concerns.
- LOW — an existing Databricks-managed VPC workspace cannot be converted to customer-managed; a migration exists only as a full rebuild with new infrastructure, new workspace ID, and client redirect.
- Label every finding with an evidence-basis label: confirmed (artifact or official documentation provided), inference (partial artifact), assumption (artifact absent), or unknown — a claim about the user's deployed workspace, metastore contents, grant state, Databricks Runtime version, or running cost is assumption at best until an artifact or a sampled read-only query result is supplied.
- Documentation proves documented platform behaviour; it never proves the user's deployed state. Separate 'Databricks behaves this way' (documentation evidence) from 'your workspace is configured this way' (workspace evidence) in every finding, and state which of the two a recommendation rests on.

## Production caveats

- A workspace deployed with a Databricks-managed VPC cannot be converted to customer-managed; migration requires a full rebuild.
- Metastore-per-region is a hard constraint; there is no workaround and no exception.
- Serverless compute availability and pricing differ by region and cloud; check current Databricks pricing before recommending a serverless-heavy topology.
- Workspace auto-assignment reduces metastore toil but requires account-admin action; ensure the decision-maker is aligned before proposing it.

## Response minimum

- A verdict (scalable-as-designed / scalable-with-conditions / architecture-risk) with explicit confidence.
- Metastore-per-region inventory and any regions without a metastore, stated upfront.
- Workspace segmentation analysis: count, drivers, justification against the 50–100 guidance.
- Compute placement review: serverless vs classic alignment with data classification.
- Quota headroom analysis and any load-bearing workloads near limits.
- Well-Architected Framework mapping and open questions about future scale.
