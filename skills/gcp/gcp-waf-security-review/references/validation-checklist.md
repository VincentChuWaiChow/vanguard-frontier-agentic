# Validation Checklist

Load when: validating a workload against checklist items.

## Validation Checklist

### Security by Design
- [ ] Threat model exists and is current for each workload
- [ ] Org policies enforce secure defaults (no public IPs, CMEK required, SA key creation disabled)
- [ ] Data classification applied to all data assets
- [ ] Security ADRs documented for major architectural decisions
- [ ] Defense-in-depth layers (network, identity, data, application) all addressed

### Zero Trust
- [ ] All service-to-service calls use Workload Identity or mTLS — no static credentials
- [ ] VPC Service Controls perimeters defined for all sensitive APIs
- [ ] IAP enforces identity verification for all internal web applications
- [ ] Data Access audit logs enabled on all projects handling sensitive data
- [ ] Cloud Armor WAF policy active on all externally exposed load balancers
- [ ] IAM bindings reviewed and rightsized within the last 90 days

### Shift-Left Security
- [ ] Binary Authorization policy enforced on all GKE clusters and Cloud Run services
- [ ] Container image scanning integrated into CI pipeline — no unscanned images deployed
- [ ] IaC security scanning integrated into pull request gates
- [ ] Secrets never committed to source control — secret detection tooling active
- [ ] SBOM generated for each release artifact

### Preemptive Defense
- [ ] SCC enabled at org level with all built-in detectors active
- [ ] Chronicle SIEM receiving logs from all critical GCP sources
- [ ] Incident response runbook documented and tested within last 12 months
- [ ] SCC findings have owners and SLA tracking
- [ ] Vulnerability management cadence defined and followed

### AI Governance
- [ ] AI model endpoints authenticated and authorized equivalent to any sensitive API
- [ ] Training data provenance tracked and access-controlled
- [ ] AI-specific risks included in threat model
- [ ] Model outputs inspected for sensitive data leakage
- [ ] AI supply chain inventory maintained
