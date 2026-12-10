# Principles and Relevant GCP Products

Load when: auditing against each WAF principle or naming GCP products that support it.

## Core Principles

### 1. Implement Security by Design
Ground every architecture decision in a security-first posture. Embed security requirements from the earliest design phase rather than retrofitting controls after the fact.
- Reference: https://cloud.google.com/architecture/framework/security/implement-security-by-design

### 2. Implement Zero Trust
Treat every request as untrusted by default regardless of network origin. Verify identity, device health, and context before granting access, and enforce least-privilege access to all resources.
- Reference: https://cloud.google.com/architecture/framework/security/implement-zero-trust

### 3. Implement Shift-Left Security
Integrate security checks, policy enforcement, and vulnerability scanning into CI/CD pipelines and developer workflows so defects are caught before reaching production.
- Reference: https://cloud.google.com/architecture/framework/security/implement-shift-left-security

### 4. Implement Preemptive Cyber Defense
Actively detect, hunt, and respond to threats before they materialize into incidents. Use threat intelligence, behavioral analytics, and automated response to shorten mean time to detect and respond.
- Reference: https://cloud.google.com/architecture/framework/security/implement-preemptive-cyber-defense

### 5. Use AI Securely and Responsibly
Apply security controls specifically to AI model pipelines, training data, inference endpoints, and model outputs. Address AI-specific attack surfaces including prompt injection, model inversion, and supply chain risks.
- Reference: https://cloud.google.com/architecture/framework/security/use-ai-securely-and-responsibly

### 6. Use AI for Security
Leverage AI and machine learning capabilities to enhance security operations — anomaly detection, alert triage, threat hunting, and automated response at scale.
- Reference: https://cloud.google.com/architecture/framework/security/use-ai-for-security

### 7. Meet Regulatory, Compliance, and Privacy Needs
Identify applicable regulatory requirements (GDPR, HIPAA, PCI-DSS, FedRAMP, SOC 2, etc.), map controls to obligations, and maintain continuous evidence for audits.
- Reference: https://cloud.google.com/architecture/framework/security/meet-regulatory-compliance-and-privacy-needs

## Relevant GCP Products

- **Identity & Access:** Cloud IAM, Identity-Aware Proxy (IAP), Chrome Enterprise Premium (BeyondCorp Enterprise)
- **Network Security:** Cloud Armor, VPC Service Controls, Cloud Next Generation Firewall (Cloud NGFW)
- **Data Protection:** Cloud Key Management Service (KMS), Sensitive Data Protection (formerly DLP), Confidential Computing
- **Threat Detection & Response:** Google SecOps (Chronicle), Security Command Center (SCC), Security Health Analytics
- **Supply Chain & Build Security:** Binary Authorization, Artifact Analysis, Artifact Registry
- **Compliance & Sovereignty:** Assured Workloads, Access Transparency, Access Approval
- **Secrets Management:** Secret Manager
