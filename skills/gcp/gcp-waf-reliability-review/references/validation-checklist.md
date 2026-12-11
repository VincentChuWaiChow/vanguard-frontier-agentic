# Validation Checklist

Load when: validating a workload against checklist items.

## Validation Checklist

### SLI/SLO Monitoring
- [ ] SLIs defined for all user-facing services based on user-observable outcomes
- [ ] SLO policies configured in Cloud Monitoring with error budget tracking
- [ ] Error budget burn rate alerts configured and tested
- [ ] Error budget policies documented (e.g., feature freeze when budget exhausted)

### Cross-Zone Redundancy
- [ ] All stateless compute tiers deployed across at least two zones
- [ ] Stateful services (Cloud SQL, Spanner, Memorystore) configured for multi-zone HA
- [ ] MIG or GKE anti-affinity rules preventing all replicas from landing in a single zone
- [ ] Load balancer health checks removing unhealthy backends automatically

### Autoscaling
- [ ] Autoscaling configured for all stateless compute (MIG autoscaler, HPA, Cloud Run concurrency)
- [ ] Scaling metrics reflect meaningful load signals (latency, queue depth) not just CPU
- [ ] Scale-in operations validated to complete in-flight requests before instance termination

### Health Checks
- [ ] HTTP(S) or gRPC health checks configured on all backend services
- [ ] Health check intervals and unhealthy thresholds tuned to detect failures quickly
- [ ] Health check failures trigger automated backend removal

### Backup Testing
- [ ] Backup restore tested within the last 30 days for all critical stateful services
- [ ] RTO and RPO targets documented and validated through restore tests
- [ ] Backups stored in a separate project or region from primary data

### Graceful Degradation Patterns
- [ ] Circuit breakers implemented for all external and downstream service calls
- [ ] Retries bounded with exponential backoff and jitter
- [ ] Rate limiting and concurrency controls applied to protect from overload
- [ ] Fallback paths defined and tested for all non-critical dependencies
- [ ] Timeouts set on all synchronous outbound calls

### Game Days and Chaos Engineering
- [ ] Game day conducted within the last 12 months for all critical workloads
- [ ] Chaos experiments scoped, approved, and results documented
- [ ] Runbooks validated by execution rather than review only

### Postmortem Process
- [ ] Blameless postmortem required for all P0 and P1 incidents
- [ ] Postmortem SLA defined (e.g., 5 business days) and met
- [ ] Action items tracked to completion in a system of record
