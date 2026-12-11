# Assessment Questions and Validation Checklist

Load when: you are interviewing the owner, building the evidence list or validating the posture of a workload.

## Assessment Questions

- How are ECS instances distributed across Availability Zones?
- What is the RTO/RPO target for each tier of the workload?
- How does database failover work and how is it triggered?
- How does Auto Scaling handle health check failures and instance replacement?
- How are backup restoration procedures tested?
- How is cross-region disaster recovery implemented for critical workloads?
- How is application performance monitored and what are the alerting thresholds?

## Validation Checklist

- [ ] ECS instances in production deployed across ≥2 AZs via SLB/ALB with cross-zone load balancing
- [ ] Auto Scaling (ESS) groups configured for all stateless tiers with health check replacement policy
- [ ] RDS multi-zone instance type selected (not single-zone) for all production databases
- [ ] RDS automated backups enabled with ≥7-day retention; point-in-time recovery tested
- [ ] PolarDB Cluster Edition evaluated for MySQL/PostgreSQL workloads requiring read scale-out
- [ ] OSS Cross-Region Replication enabled for critical object storage buckets
- [ ] Cloud Monitor alarms configured for CPU, disk, and application-level metrics with Notification contacts
- [ ] ARMS or Tracing Analysis enabled for distributed applications
- [ ] Global Traffic Manager (GTM) health checks configured for multi-region failover
- [ ] DR drill completed in the last 12 months with documented RTO/RPO validation
