# Validation Checklist

Load when: validating a workload against checklist items.

## Validation Checklist

### Cost Attribution
- [ ] 100% of billable GCP resources labeled with team, product, environment, and cost-center labels
- [ ] BigQuery billing export enabled on the billing account and queried regularly
- [ ] Per-project billing budgets configured with email and Pub/Sub alerts
- [ ] Unit economics defined and tracked (cost per user, cost per transaction)

### Visibility and Monitoring
- [ ] Looker Studio or equivalent cost dashboard available to all engineering teams
- [ ] Billing anomaly alerts configured to notify within 24 hours of unexpected spend
- [ ] Weekly or bi-weekly cost review cadence established

### Rightsizing
- [ ] Recommender rightsizing recommendations reviewed and acted on monthly for Compute Engine
- [ ] GKE resource requests and limits set based on VPA recommendations or actual utilization
- [ ] Cloud SQL instances sized to p95 CPU and memory utilization

### Commitment Strategy
- [ ] CUD coverage reviewed monthly against eligible committed workloads
- [ ] Spend-based CUDs used where resource-based CUDs do not apply
- [ ] SUDs and CUD coverage tracked in FinOps Hub or equivalent dashboard

### Idle Resource Elimination
- [ ] Unattached persistent disks identified and deleted or snapshotted
- [ ] Unused static IP addresses released
- [ ] Idle load balancers and forwarding rules removed
- [ ] Dev/test environments shut down automatically outside business hours

### Serverless and Managed Services
- [ ] Serverless-first evaluation performed for all new compute workloads
- [ ] Cloud Run or Cloud Run Functions used for variable-traffic services
- [ ] GKE Autopilot evaluated for container workloads without node-level requirements

### Storage Lifecycle
- [ ] Cloud Storage lifecycle policies active on all buckets, transitioning to Nearline/Coldline/Archive by access pattern
- [ ] BigQuery table partitioning and clustering applied to reduce query costs
- [ ] Snapshot and backup retention policies defined and enforced
