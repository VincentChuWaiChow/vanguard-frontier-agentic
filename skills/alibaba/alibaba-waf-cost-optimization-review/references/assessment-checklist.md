# Assessment Questions and Validation Checklist

Load when: you are interviewing the owner, building the evidence list or validating the posture of a workload.

## Assessment Questions

- How do you select and right-size ECS instance families for workload requirements?
- How do you use Savings Plans or Reserved Instances for steady-state compute?
- How do you leverage Preemptible Instances for fault-tolerant workloads?
- How do you track and attribute cloud costs to teams or projects?
- How do you act on rightsizing recommendations from Cloud Advisor?
- How do you manage OSS storage costs (storage class tiering)?
- How do you optimize MaxCompute or AnalyticDB query costs?
- How do you eliminate idle and underutilized resources?

## Validation Checklist

- [ ] ECS instance family selection reviewed quarterly via Instance Advisor — Arm (g8a) evaluated for x86-compatible workloads
- [ ] Alibaba Cloud Savings Plans covering ≥70% of steady-state ECS compute spend
- [ ] Preemptible Instances used for all interruptible workloads (batch, ML training, CI/CD runners)
- [ ] Cost Allocation Tags configured and enforced for all production resources (env, team, app, cost-center)
- [ ] Alibaba Cloud Budget alerts configured with email/DingTalk notification at 80% and 100% of monthly budget
- [ ] Cloud Advisor cost recommendations reviewed monthly; idle ECS instances (CPU <10% for 7 days) actioned
- [ ] OSS lifecycle rules configured: transition to IA after 30 days, Archive after 90 days for non-critical data
- [ ] Unused ECS disk snapshots older than 30 days and not tied to any active retention policy reviewed and deleted
- [ ] Dev/test ECS instances auto-stopped during non-business hours via scheduled tasks or OOS (Operation Orchestration Service)
- [ ] MaxCompute CU reservation vs On-Demand pricing evaluated for regular batch analytics workloads
