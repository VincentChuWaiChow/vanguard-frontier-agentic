# Assessment Question Bank

Load when: running the structured assessment interview for a workload.

## Assessment Question Bank

### Cost in Design
1. Are cost estimates produced before architectural decisions are finalized, not after deployment?
2. Are managed and serverless services evaluated as the default before choosing self-managed VMs?
3. Are storage classes and lifecycle policies defined at design time for all object storage workloads?
4. Are development and staging environments sized smaller than production and shut down outside working hours?
5. Are cost constraints treated as non-functional requirements alongside performance and reliability?
6. Are Spot VMs or preemptible nodes used for batch, CI/CD, or other fault-tolerant workloads?

### Team Cost Culture
1. Do engineering teams have visibility into the costs of the resources they own?
2. Are per-team or per-product cost budgets defined and communicated?
3. Is cost included as a review criterion in architecture and code reviews?
4. Are team cost targets tracked and reported in team-level dashboards?
5. Is there a FinOps champion or cost optimization guild coordinating cross-team efforts?
6. Are engineers recognized or incentivized for cost reduction contributions?

### Cost Monitoring and Attribution
1. Are all GCP resources labeled with team, product, environment, and cost center tags?
2. Is BigQuery billing export enabled and used for detailed cost analysis?
3. Are per-project billing budgets and alerts configured to surface anomalous spend?
4. Is there a process for investigating and explaining billing anomalies within 24 hours?
5. Are cost trends reviewed on a weekly or bi-weekly cadence?
6. Are unit economics tracked (cost per user, cost per transaction, cost per GB processed)?

### Compute Optimization
1. Are Compute Engine rightsizing recommendations from Recommender reviewed and acted on monthly?
2. Are sustained use discounts (SUDs) and committed use discounts (CUDs) coverage monitored and maintained?
3. Are GKE workloads using bin-packing or Autopilot to eliminate wasted node capacity?
4. Are Cloud Run or Cloud Run Functions used for workloads with variable or unpredictable request patterns?
5. Are GPU and TPU resources released when not actively in use?
6. Are dev/test VMs shut down automatically outside business hours?

### Over-Provisioning Prevention
1. Are Cloud SQL instances sized to actual p95 CPU and memory utilization, not peak-of-peak estimates?
2. Are GKE resource requests and limits set accurately to reflect actual pod utilization?
3. Are memory-optimized or compute-optimized machine families used where appropriate rather than general-purpose?
4. Are autoscaling policies configured to scale in aggressively as well as scale out?
5. Are network egress costs understood and minimized through routing and caching strategy?

### Data-Driven Continuous Optimization
1. Is there a monthly cost review meeting with finance, engineering, and product stakeholders?
2. Are Active Assist and Recommender insights reviewed, accepted, or dismissed with documented rationale?
3. Are savings realized from optimization tracked against baselines and reported to leadership?
4. Is the CUD commitment strategy reviewed quarterly as workload patterns change?
5. Are unattached persistent disks, unused IP addresses, and idle load balancers identified and removed?
6. Are BigQuery slot reservations and on-demand spend reviewed against actual query patterns?
