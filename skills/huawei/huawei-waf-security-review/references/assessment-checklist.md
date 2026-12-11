# Assessment Questions and Validation Checklist

Load when: you are interviewing the owner, building the evidence list or validating the posture of a workload.

## Assessment Questions

- How do you prevent use of root account credentials for daily operations?
- How do you enforce least-privilege through IAM Policies and SCPs?
- How do you manage ECS workload identities (Agency vs AccessKey)?
- How do you segment VPCs, Security Groups, and Network ACLs?
- How do you protect sensitive data per MLPS 2.0 and personal data per PIPL?
- How do you detect host intrusions and web application attacks?
- How do you audit API access and privileged operations via CTS?
- How do you manage MLPS 2.0 technical control compliance evidence?
- How do you manage encryption keys and secret rotation via DEW?

## Validation Checklist

- [ ] Root account MFA enabled; root AccessKey deleted; not used for daily operations
- [ ] SCPs configured at Organization level to block dangerous actions (disable CTS, public OBS, root usage)
- [ ] All ECS production workloads use Agency (ECS Agency) — no AK/SK in code or environment variables
- [ ] IAM Users have individual policies; MFA enforced for console access; password policy configured
- [ ] No VPC Security Group rules allowing 0.0.0.0/0 ingress on ports 22, 3389, or management interfaces
- [ ] DEW KMS CMKs used for EVS disk encryption, OBS SSE-KMS, and RDS TDE for regulated data
- [ ] CSMS used for all application secrets (database passwords, API keys) with rotation enabled
- [ ] CTS enabled in all regions; audit logs stored in OBS with versioning and access protection
- [ ] HSS Pro installed on all production ECS instances; baseline check passing; intrusion detection enabled
- [ ] SecMaster connected to CTS, LTS, and HSS for centralized threat correlation
- [ ] WAF deployed in front of all internet-facing applications
- [ ] MLPS 2.0 level determined; technical controls mapped to Huawei Cloud services and documented
