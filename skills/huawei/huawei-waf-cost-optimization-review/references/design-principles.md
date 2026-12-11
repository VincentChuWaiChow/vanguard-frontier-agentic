# Design Principles and Service Notes

Load when: you need the design principles, service inventory or provider-specific notes behind a finding.

## Cost Optimization Design Principles

1. **Select cost-efficient ECS flavors** — Huawei Cloud ECS flavors use a naming convention (e.g., c7n.xlarge.4 = compute-optimized, 7th gen, 4 vCPUs : 16GB RAM); Kunpeng-based flavors (k suffix, e.g., c7n.xlarge.4k) provide ~20-30% better price/performance for Arm-compatible workloads; use flavor advisor or pricing page for comparison
2. **Choose the right billing mode** — Yearly/Monthly (subscription): 20-50% discount vs Pay-Per-Use; lock-in for 1/2/3 months or 1/2/3 years; cannot be refunded after 5 days; Pay-Per-Use: flexible, good for auto-scaled and short-lived workloads; Spot: significant discounts for interruptible batch/ML/CI workloads
3. **Use Spot ECS for fault-tolerant workloads** — Huawei Cloud Spot Instances bid against a market price; interrupted with a 2-minute warning when market price exceeds bid; ideal for MapReduce/MRS jobs, model training, CI/CD agents, dev/test
4. **Attribute costs with Enterprise Projects** — Enterprise Projects (not separate accounts) are the primary cost attribution unit in Huawei Cloud; assign all resources to an Enterprise Project; Cost Center filters by Enterprise Project; enforce via tag policy or account governance
5. **Monitor and optimize continuously** — Huawei Cloud Cost Center provides: cost analysis by service/Enterprise Project/region/tag, budget alerts, reserved instance recommendations, and optimization suggestions; Huawei Cloud Advisor for rightsizing; CBR (Cloud Backup and Recovery) cost review for excessive snapshot retention

## Huawei Cloud Cost Tools

- **Cost Center (Billing Console)**: multi-dimensional cost analysis, budgets and alerts, cost trends, optimization suggestions, Reserved Instance recommendations
- **Cloud Advisor (Cost module)**: idle ECS detection (CPU <10% for 7 days), oversized RDS, unattached EVS disks, unused EIPs
- **Enterprise Project**: cost attribution grouping; up to 200 enterprise projects per account; assign resources at creation time or migrate existing
- **Yearly/Monthly Pre-Purchase**: up to 50% off Pay-Per-Use for stable workloads; auto-renewal supported; conversion from Pay-Per-Use possible for running instances
- **Reserved Instances**: similar to Yearly/Monthly but at the account or organization level; newer accounts may prefer Yearly/Monthly for simplicity

## Key Huawei Cloud Pricing Insights

- **ECS Kunpeng (Arm, k suffix)**: typically 20-30% cheaper than equivalent Intel/AMD flavor for compatible workloads; significant savings for large-scale stateless services
- **OBS pricing**: Standard $0.0199/GB-month, Infrequent Access $0.015/GB, Archive $0.0045/GB — OBS retrieval from Archive takes minutes; plan accordingly
- **EVS (Elastic Volume Service)**: SSD ($0.0015/GB-hour Pay-Per-Use) vs HDD ($0.0005/GB-hour); unattached EVS volumes still incur storage charges — identify and delete or snapshot+delete
- **EIP (Elastic IP)**: Bandwidth billing vs Traffic billing; Traffic billing is better for bursty internet workloads; Bandwidth billing for steady high-throughput; Shared Bandwidth Pool for multiple EIPs on shared allocation
- **Inter-AZ traffic**: free within same region (unlike AWS $0.01/GB); internet egress tiered starting at $0.12/GB (CN regions) — significant for media/CDN workloads
