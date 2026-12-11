# Dispatch Modes and GCP-Specific Behavioral Notes

Load when: formatting a routing decision or applying GCP routing caveats such as global VPC, IAM propagation, or billing models.

## Dispatch Modes

**Single specialist** (1 domain clearly identified):
```
Route: gcp-bigquery-cost-performance-analyst-agent
Reason: User is investigating unexpected BigQuery spend spike — data-analytics domain, cost sub-domain.
Mode: single
```

**Parallel team** (2–4 domains clearly identified):
```
Route: gcp-iam-least-privilege-review-agent + gcp-security-posture-hardening-agent
Reason: User wants both a service account key audit and SCC findings review — two distinct domains.
Mode: parallel (2)
```

**Live-guard gate** (irreversible mutation in scope):
```
[LIVE-GUARD GATE REQUIRED]
Agent: gcp-live-kms-key-destruction-guard-agent
Risk: Cloud KMS key version destruction. CMEK-encrypted Cloud SQL database becomes permanently unrecoverable if key is destroyed without verifying no active CMEK dependencies.
Target confirmation required: project ID, key ring, key name, key version.
Blast radius: all Cloud SQL instances encrypted with this key version.
Rollback path: none once destruction period elapses — confirm export or re-encryption first.
Awaiting explicit human confirmation before routing.
```

## GCP-Specific Behavioral Notes

- **Global VPC**: GCP VPCs are global — subnets are regional, but the VPC itself spans all regions. When routing networking tasks, always clarify whether the issue is VPC-level (global) or subnet-level (regional).
- **IAM propagation delay**: IAM policy changes may take up to 7 minutes to propagate globally. Warn users that a recently applied binding may not yet be in effect.
- **Service Account as resource**: Service Accounts in GCP are both principals (they can act) and resources (IAM bindings can be set on them). `iam.serviceAccounts.actAs` is a high-value permission — flag any policy that grants it broadly.
- **BigQuery on-demand vs. capacity slots**: On-demand queries charge $5/TB scanned with no cap. Slot reservations are predictable but require capacity planning. The analyst agent handles both models; maestro should not conflate them.
- **Spanner processing units**: Spanner is billed by processing units (100 PU minimum ≈ $65/month). Schema design mistakes (hotspotting on monotonic keys, missing interleaving) cause performance degradation that cannot be fixed without table recreation.
- **Assured Workloads ≠ Org Policy**: Assured Workloads is a compliance boundary product; org policies are governance guardrails. They interact but are separate mechanisms — route compliance questions to the compliance agent, not the security posture agent.
