# Design Principles and Service Notes

Load when: you need the design principles, service inventory or provider-specific notes behind a finding.

## Security Design Principles

1. **Implement least-privilege RAM** — use RAM users, roles, and policies; never use the Alibaba Cloud account root (Aliyun account) for daily operations; use RAM role assumption with STS tokens instead of long-term AccessKey pairs; use Instance RAM Roles for ECS workloads
2. **Isolate workloads with VPC and Security Groups** — design VPC CIDR hierarchies with public/private/intra-zone subnets; use Security Groups as the primary east-west control (stateful); use ACL for stateless subnet-level rules; use PrivateLink for PaaS service access without internet exposure
3. **Encrypt data at rest and in transit** — use Alibaba Cloud KMS (Key Management Service) with CMK for ECS disk encryption, OSS server-side encryption, RDS TDE; use HSM (Hardware Security Module) for MLPS Level 3+ requirements; enforce TLS 1.2+ for all data in transit
4. **Enable audit and threat detection** — enable ActionTrail for all regions (API audit log); use Cloud Security Center (Security Center) for threat intelligence, vulnerability scanning, baseline check, and intrusion detection; enable OSS access logging and SLB access logging
5. **Meet Chinese regulatory requirements** — MLPS 2.0 Level 2/3 requirements include: network isolation, access control, security audit, intrusion prevention, and data backup. DSL (Data Security Law) and PIPL (Personal Information Protection Law) require data classification, cross-border transfer controls, and privacy impact assessments
6. **Protect against web application threats** — deploy WAF (Web Application Firewall) in front of all internet-facing applications; use Anti-DDoS Pro for volumetric attack protection; use Alibaba Cloud Shield for gaming and high-traffic applications

## Alibaba Cloud Security Services

- **IAM**: RAM Users, RAM Roles (for ECS Instance Roles, cross-account), STS (Security Token Service), RAM Policies (System + Custom), Permission Policies
- **Network security**: VPC Security Groups, Network ACL, Alibaba Cloud WAF, Anti-DDoS Pro, Cloud Firewall (NGFW), PrivateLink
- **Data protection**: KMS (symmetric/asymmetric CMK), HSM (dedicated/shared), OSS Server-Side Encryption (SSE-KMS, SSE-OSS), RDS TDE, Sensitive Data Discovery and Protection (SDDP)
- **Threat detection**: Cloud Security Center (CSC) — vulnerability scan, baseline check, intrusion detection, threat intelligence; ActionTrail (API audit); Security Center CSPM; Container Security
- **Compliance**: MLPS 2.0 (Multi-Level Protection Scheme), DSL (Data Security Law), PIPL (Personal Information Protection Law), Alibaba Cloud Compliance Center
- **Logging**: SLS (Simple Log Service) for centralized log aggregation; Cloud Monitor for metrics; ActionTrail for API events

## Important Alibaba Cloud IAM Notes

- **Alibaba Cloud Account (root/Aliyun account)**: analogous to AWS root — never use for daily operations; protect with MFA and hardware token
- **RAM Users**: analogous to IAM users — use for humans with console/API access; enforce MFA
- **RAM Roles with STS**: analogous to IAM roles — preferred for ECS workloads (Instance RAM Role), cross-account access, and programmatic access; STS tokens are short-lived (maximum 1 hour to 12 hours)
- **AccessKey Pairs**: long-term static credentials — avoid for production workloads; rotate quarterly at minimum; use Instance RAM Roles instead
