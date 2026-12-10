# Assessment Questions and Validation Checklist

Load when: you are interviewing the owner, building the evidence list or validating the posture of a workload.

## Assessment Questions

- How do you prevent use of the root Alibaba Cloud account for daily operations?
- How do you enforce least-privilege RAM policies across services?
- How do you manage ECS workload credentials (Instance RAM Roles vs AccessKey)?
- How do you segment VPC subnets and Security Groups?
- How do you protect sensitive data according to PIPL data classification requirements?
- How do you meet MLPS 2.0 Level requirements for your workload classification?
- How do you audit API access and detect security threats?
- How do you protect internet-facing applications from DDoS and web attacks?
- How do you handle cross-border data transfer restrictions under DSL?

## Validation Checklist

- [ ] Alibaba Cloud root account MFA enabled; root AccessKey deleted or disabled
- [ ] All production workloads use Instance RAM Roles — no AccessKey pairs embedded in code or environment variables
- [ ] RAM users have individual policies — no shared accounts; MFA enforced for console access
- [ ] No VPC Security Group rules allow 0.0.0.0/0 ingress on ports 22, 3389, or management ports
- [ ] KMS CMKs used for ECS disk encryption and OSS bucket encryption for regulated data buckets
- [ ] ActionTrail enabled in all regions; logs stored in OSS bucket with versioning and access logging
- [ ] Cloud Security Center enabled; baseline check passed for all ECS instances
- [ ] WAF deployed in front of all internet-facing applications (ECS, SLB, API Gateway)
- [ ] Anti-DDoS Pro configured for public-facing IP addresses with traffic scrubbing enabled
- [ ] MLPS 2.0 level determined and documented; corresponding technical controls implemented
- [ ] Data classification performed per PIPL/DSL requirements; cross-border transfer legal basis established
- [ ] OSS buckets: public read blocked at account level; bucket policy restricts access to specific RAM roles/users
