# Assessment Questions and Validation Checklist

Load when: you are interviewing the owner, building the evidence list or validating the posture of a workload.

## Assessment Questions

- How do you select ECS flavors and evaluate Kunpeng Arm options?
- How do you use Yearly/Monthly vs Pay-Per-Use billing for different workload types?
- How do you leverage Spot ECS for interruptible batch or dev workloads?
- How do you attribute costs to teams or projects via Enterprise Projects?
- How do you monitor costs and act on Cloud Advisor recommendations?
- How do you manage OBS storage tiers and avoid unnecessary archive retrieval costs?
- How do you identify and eliminate idle resources (EVS, EIP, stopped ECS)?
- How do you manage EIP bandwidth billing vs traffic billing?

## Validation Checklist

- [ ] Kunpeng (Arm) ECS flavors evaluated for all stateless Linux workloads — x86-only justified by binary dependency
- [ ] Yearly/Monthly pricing used for ECS instances with stable, predictable workloads (uptime >60% monthly)
- [ ] Spot ECS used for interruptible workloads (MRS jobs, model training, CI/CD agents, dev/test)
- [ ] All resources assigned to an Enterprise Project at creation time; cost attribution 100% for production
- [ ] Cost Center budgets configured per Enterprise Project with email alerts at 80% and 100%
- [ ] Cloud Advisor cost recommendations reviewed monthly; idle ECS (CPU <10% for 7 days) actioned
- [ ] Unattached EVS volumes and unused EIPs identified and released monthly
- [ ] OBS lifecycle rules: transition to Infrequent Access after 30 days, Archive after 90 days for non-critical data
- [ ] EIP billing mode reviewed: Traffic billing for bursty workloads, Bandwidth billing for steady high-throughput
- [ ] Dev/test ECS instances scheduled to stop outside business hours via CTS-triggered automation
