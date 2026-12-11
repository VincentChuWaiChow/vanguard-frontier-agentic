# Assessment Question Bank

Load when: running the structured assessment interview for a workload.

## Assessment Question Bank

### SLO/SLI Definition and Error Budgets
1. Are SLIs defined based on user-observable outcomes (latency, availability, correctness) rather than infrastructure metrics?
2. Is an SLO set for each user-facing service with an associated error budget?
3. Is the error budget actively tracked and used to gate feature velocity vs. reliability investment?
4. Are SLOs documented in a service-level agreement (SLA) or internal reliability contract?
5. Are SLOs reviewed and updated when user expectations or product requirements change?
6. Is there a process for alerting when error budget burn rate is too high?

### Realistic Reliability Targets
1. Were SLO targets derived from user research, business requirements, or dependency constraints rather than set arbitrarily?
2. Is the cost of each additional nine (99.9% vs. 99.99%) understood and justified?
3. Are dependencies' reliability levels accounted for when setting the workload's own SLO?
4. Is there a tiering model distinguishing critical vs. non-critical services with different reliability targets?
5. Are error budget policies defined (e.g., freeze new features when budget is exhausted)?

### High Availability Topology
1. Are workloads deployed across at least two availability zones within a region?
2. Are stateful services (databases, caches) configured for multi-zone or multi-region replication?
3. Are managed instance groups or GKE deployments configured with anti-affinity rules to spread replicas across zones?
4. Is Cloud Load Balancing configured with health checks that remove unhealthy backends automatically?
5. Are DNS failover or routing policies used to redirect traffic during regional impairments?
6. Is there a documented recovery procedure for a full zone failure?
7. Are global load balancers used for latency-sensitive workloads requiring cross-region failover?

### Horizontal Scalability
1. Are workloads designed to scale out (add instances) rather than scale up (increase instance size)?
2. Are autoscaling policies configured and tested for all stateless compute tiers?
3. Is there capacity headroom available to absorb unexpected traffic spikes without manual intervention?
4. Are stateful components (databases, queues) able to scale horizontally or handle peak load without bottlenecks?
5. Are scaling decisions based on meaningful metrics (request latency, queue depth) rather than just CPU utilization?
6. Are scale-in operations safe — do they wait for in-flight requests to complete before terminating instances?

### Observability
1. Are the four golden signals (latency, traffic, errors, saturation) instrumented for each service?
2. Are SLI metrics available in Cloud Monitoring with SLO policies configured?
3. Is distributed tracing enabled to diagnose cross-service latency issues?
4. Are logs structured and indexed for efficient querying during incidents?
5. Are alerting policies calibrated to user-impacting events — not just infrastructure anomalies?
6. Is there an on-call runbook for every critical alert?
7. Is Managed Service for Prometheus used for workload-level metrics in GKE environments?
8. Are dashboards available that show SLO burn rate in real time?

### Graceful Degradation
1. Are circuit breakers implemented for calls to external dependencies and downstream services?
2. Are retries bounded with exponential backoff and jitter to prevent retry storms?
3. Are rate limits and concurrency controls applied to protect services from overload?
4. Are fallback paths defined — what does the system do when a non-critical dependency is unavailable?
5. Are bulkheads or resource pools used to isolate failures in one subsystem from others?
6. Are timeouts set on all synchronous outbound calls?
7. Is load shedding implemented to preserve core functionality under extreme load?

### Failure Recovery Testing
1. Are chaos engineering experiments (e.g., zone failure simulation, dependency injection) performed in pre-production?
2. Is a game day schedule maintained and followed at least annually for critical workloads?
3. Are failure scenarios documented with expected behavior and actual results compared?
4. Are runbooks validated by actually executing them during game days rather than just reviewing them?
5. Is the blast radius of each experiment scoped and approved before execution?

### Data Recovery Testing
1. Are backup procedures automated and scheduled for all stateful services?
2. Are backup restores tested on a scheduled cadence (e.g., monthly) — not just at setup time?
3. Are RTO and RPO targets defined and validated through restore tests?
4. Are backups stored in a separate project or region from the primary data to protect against account-level failures?
5. Is point-in-time recovery (PITR) enabled for databases where fine-grained recovery is required?
6. Are backup success/failure alerts configured and monitored?

### Postmortems
1. Is a blameless postmortem required for every P0 and P1 incident?
2. Are postmortems completed within a defined SLA (e.g., 5 business days after incident resolution)?
3. Are action items assigned owners and tracked to completion in a system of record?
4. Are postmortem findings shared across teams to prevent similar incidents?
5. Is there a process for identifying recurring themes across postmortems?
6. Are follow-up reliability improvements validated before the next incident review cycle closes?
