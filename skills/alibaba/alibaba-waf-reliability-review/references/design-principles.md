# Design Principles and Service Notes

Load when: you need the design principles, service inventory or provider-specific notes behind a finding.

## Reliability Design Principles

1. **Deploy across Availability Zones** — each Alibaba Cloud region has 3-4 AZs; deploy ECS instances across AZs using Server Load Balancer (SLB) or Application Load Balancer (ALB) with cross-zone load balancing; use ApsaraDB RDS multi-zone (primary in one AZ, standby in another with automatic failover)
2. **Implement Auto Scaling for stateless tiers** — use Auto Scaling (ESS) groups with health check policies, scaling rules (step/target tracking), and preemptible instance fallback for cost-efficient bursting; integrate with SLB/ALB for automatic backend registration
3. **Use managed HA services** — ApsaraDB RDS MySQL/PostgreSQL multi-zone provides automatic failover with <30s RTO; PolarDB Cluster Edition provides 3-node (1 primary + 2 read replicas) with shared distributed storage; use DTS (Data Transmission Service) for cross-region replication
4. **Protect data with backup and DR** — RDS automated backups (retention 7-730 days), OSS Cross-Region Replication for object storage, ECS snapshot policies for disk backup; use DBS (Database Backup Service) for granular database point-in-time recovery
5. **Monitor proactively** — Cloud Monitor for metrics and alarms (CPU, memory, disk, network, custom metrics); Application Real-Time Monitoring Service (ARMS) for application performance and distributed tracing; SLS for log-based alerting

## Alibaba Cloud Reliability Service Areas

- **Compute HA**: Auto Scaling (ESS) with multi-AZ VSwitch configuration; ECS managed instances with health check replacement; Function Compute (serverless, inherently multi-AZ)
- **Load balancing**: SLB (Classic Load Balancer, L4+L7); ALB (Application Load Balancer, L7, HTTP/2, QUIC); NLB (Network Load Balancer, L4, ultra-low latency); CLB (deprecated naming)
- **Alibaba Load Balancer disambiguation** (important):
  - CLB = Classic Load Balancer (legacy, L4+simple L7)
  - SLB = umbrella term for all LB products (sometimes used synonymously with CLB)
  - ALB = Application Load Balancer (modern L7, recommended for HTTP/HTTPS)
  - NLB = Network Load Balancer (L4, ultra-high performance, replaces CLB for L4)
- **Database HA**: RDS multi-zone (automatic failover), PolarDB Cluster (shared storage, <5min recovery), AnalyticDB (MPP analytics), Redis Cluster (hash slot sharding)
- **DNS and traffic**: Alibaba Cloud DNS + Global Traffic Manager (GTM) for failover and geo-routing across regions and ISPs; DCDN for CDN + edge failover
- **Messaging**: RocketMQ (exactly-once, ordered messaging), Kafka (via Confluent-compatible MSE); both support cross-zone deployment
- **Monitoring**: Cloud Monitor (metrics, events, alarms), ARMS APM (distributed tracing, application topology), Log Service SLS (log-based alerting)
