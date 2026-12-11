# Design Principles and Service Notes

Load when: you need the design principles, service inventory or provider-specific notes behind a finding.

## Cost Optimization Design Principles

1. **Select cost-efficient instance families** — Alibaba Cloud has a complex instance family taxonomy; key cost-efficient choices: ecs.g8a (Ampere Arm, ~40% cheaper than x86 equivalent), ecs.u1 (burstable, dev/test), ecs.c8i (compute-optimized for CPU-intensive); use Instance Advisor to compare price/performance
2. **Leverage Savings Plans and Reserved Instances** — Alibaba Cloud Savings Plans cover ECS, ECI, and Serverless K8s on a CU (Compute Unit) basis, regardless of instance type/size/region (more flexible than AWS RIs); 1yr or 3yr term; committed hourly spend discounts of 20-45%
3. **Use Preemptible Instances for fault-tolerant workloads** — Preemptible Instances (Spot) offer ~10-30% of On-Demand price; interrupted with 3-minute notice; ideal for batch, ML training, CI/CD, stateless scale-out
4. **Tag resources and allocate costs** — use Cost Allocation Tags (user-defined tags) to attribute costs to projects/teams; Alibaba Cloud Cost Center provides cost analysis by tag, service, region, and account; tag compliance can be enforced via Cloud Config rules
5. **Continuously monitor and reduce waste** — use Alibaba Cloud Cost Manager (formerly Billing Management) for budgets and alerts; use Cloud Advisor for rightsizing recommendations; use DataWorks or SLS cost analysis notebooks for custom analysis

## Alibaba Cloud Cost Tools

- **Cost Center (Billing Console)**: cost analysis by service/region/tag, budget management, cost trend charts
- **Cloud Advisor**: rightsizing recommendations for ECS (idle instances, oversized), RDS, and SLB
- **Savings Plans**: flexible CU-based commitment (no instance type lock-in), 1yr/3yr
- **Reserved Instances**: fixed instance type commitment — higher discount but less flexible than Savings Plans
- **Cost Allocation Tags**: user-defined tags synced to billing; up to 20 active cost allocation tags per account
- **DataWorks**: can query billing data for custom cost attribution dashboards
- **AutoStopping**: schedule ECS instance start/stop to eliminate idle costs (dev/test environments)

## Key Alibaba Cloud Pricing Insights

- **ECS Preemptible**: typically 10-30% of Pay-As-You-Go; price fluctuates with market demand; 3-minute interruption notice
- **Savings Plans vs Reserved Instances**: Savings Plans are generally recommended for flexibility — no instance family/region lock; RIs give slightly higher discounts for predictable, single-instance-type workloads
- **OSS pricing**: Standard storage $0.02/GB-month (international regions); IA (Infrequent Access) $0.015/GB; Archive $0.0045/GB; Cold Archive $0.002/GB — significant savings for data lakes
- **Data egress**: within same region and across AZs is free; cross-region via Express Connect is ~$0.02/GB; internet egress (international) is $0.087/GB first 1TB then tiered
- **MaxCompute (Odps)**: CU reservation pricing vs On-Demand ($0.04/GB scanned) — for regular batch analytics, CU reservation provides predictable cost; On-Demand can be 10x more expensive for large scans
