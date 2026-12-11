# Assessment Questions and Validation Checklist

Load when: you are interviewing the owner, building the evidence list or validating the posture of a workload.

## Assessment Questions

- How are ECS instances distributed across Availability Zones?
- What is the RTO/RPO target for each database tier?
- How does ELB health check failure trigger instance replacement via Auto Scaling?
- How is GaussDB or RDS multi-AZ failover configured and tested?
- How are backup restoration procedures tested and how often?
- How is cross-region disaster recovery implemented?
- How are Cloud Eye alarms configured for application-level SLI metrics?

## Validation Checklist

- [ ] ECS instances deployed across ≥2 AZs; ELB configured with cross-AZ backend set
- [ ] AS (Auto Scaling) groups with health check replacement enabled for all stateless tiers
- [ ] RDS or GaussDB multi-AZ selected (not single-AZ) for all production databases
- [ ] CBR backup policy applied to all production ECS and EVS volumes (daily backup, ≥7-day retention)
- [ ] OBS Cross-Region Replication enabled for critical buckets
- [ ] DCS Redis configured in Cluster mode (≥3 nodes) or Sentinel mode with replica for production
- [ ] Cloud Eye alarms configured for CPU, memory, disk, ELB backend health with SMN notification
- [ ] AOM or LTS dashboards monitoring application error rate and latency SLIs
- [ ] Cloud DNS Health Check + failover routing configured for cross-region DR
- [ ] DR drill completed in the last 12 months; RTO/RPO validated through restore test
