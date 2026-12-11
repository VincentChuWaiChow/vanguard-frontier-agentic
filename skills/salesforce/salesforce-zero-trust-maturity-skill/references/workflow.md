# Minimum Payload and Workflow

Load when: starting an assessment or checking required inputs.

## Minimum payload (required inputs)
- MFA configuration export: MFA enforcement status per profile, Always-On MFA status.
- OAuth token configuration: access token lifetime, refresh token lifetime, connected app policies.
- Session re-authentication configuration: high-assurance session triggers, re-auth timeout settings.
- Certificate inventory: certificate names, expiry dates, issuing CA (CA-signed vs. self-signed), rotation schedule.
- Named Credential configuration: auth protocol per credential (OAuth 2.0, certificate, password), mTLS flag.
- Transaction Security Policies: policy names, event types monitored, actions configured.
- Event Monitoring configuration: enabled log types, retention period, SIEM or alerting integration.
- Context: industry vertical, regulatory framework, approximate integration count.

## Workflow

### 1. Continuous verification inventory
- Review MFA enforcement status: confirm MFA is enforced for all internal users, not optional or waivable.
- Flag: MFA not enforced for any profile with `API Enabled`, `Modify All Data`, or `Manage Users`.
- Review Always-On MFA
configuration status.
- Flag: Always-On MFA not enabled in production for orgs with regulated-data classifications.
- Review OAuth access token lifetime: flag lifetimes > 2 hours for integrations with sensitive object access.
- Review OAuth refresh token lifetime: flag never-expiring refresh tokens on connected apps used in production.
- Review session re-authentication triggers: confirm high-assurance sessions are required for sensitive operations (e.g., report export, data download, user management).
- Flag: high-assurance session triggers absent or not mapped to sensitive operation types.

### 2. Certificate lifecycle health
- List all certificates in the certificate inventory.
- Flag: any certificate expiring within 90 days (High) or within 30 days (Critical).
- Flag: self-signed certificates used for external-facing integrations or Named Credentials.
- Flag: certificate rotation schedule absent or not documented.
- Flag: certificates issued by untrusted or internal-only CAs used in regulated integration paths.
- Record expiry date distribution, CA-signed vs. self-signed ratio, and rotation schedule coverage.

### 3. mTLS review for external integrations
- Review Named Credential auth protocols.
- Flag: Named Credentials using username-password auth for integrations that support certificate or OAuth 2.0.
- Flag: Named Credentials accessing regulated-data endpoints without mTLS configured.
- Review external service integrations (REST, SOAP, platform events) for mTLS enforcement.
- Flag: integrations with external payment, identity, or healthcare endpoints lacking mutual TLS.
- Record mTLS coverage rate across Named Credentials and external service definitions.

### 4. Adaptive access controls
- Review Transaction Security Policy inventory.
- Flag: no Transaction Security Policies configured (absence is a gap regardless of org size).
- Flag: Transaction Security Policies present but configured to notify-only without block or MFA-prompt action for Critical event types (e.g., ExportLeads, ReportExport, ApiAnomalousUsage).
- Review Event Monitoring configuration.
- Flag: Event Monitoring not enabled or licensed but not configured.
- Flag: Event Monitoring enabled but no SIEM, alerting integration, or retention > 30 days configured.
- Flag: anomaly detection for login, API usage, or report access not configured.
- Record Transaction Security Policy count, action types, and Event Monitoring log coverage.

### 5. NIST ZTA pillar scoring
Score each pillar 0–4 using the scale: 0 = Not Present, 1 = Initial, 2 = Developing, 3 = Defined, 4 = Optimized.

| Pillar | Key Controls Assessed |
|---|---|
| User (U) | MFA enforcement, Always-On MFA, session re-auth, OAuth token lifetimes |
| Device (D) | Certificate lifecycle, CA-signed posture, mTLS on Named Credentials |
| Network (N) | mTLS for external integrations, session IP locking (from infra audit if available) |
| Application (A) | Transaction Security Policies, Event Monitoring, anomaly detection |
| Automation (Au) | OAuth refresh token policy, connected app IP restrictions, named credential auth protocols |

- Produce a D/N/A/U/Au score tuple.
- Flag: any pillar scoring 0 or 1 as a maturity gap requiring remediation roadmap.

### 6. Risk register assembly
- Consolidate findings from steps 1–5.
- Assign risk_tier per finding: Critical | High | Medium | Low.
- Map each finding to its ZTA pillar and relevant NIST SP 800-207 control reference.
- Identify findings that meet escalation gates from salesforce-risk-taxonomy.

## Evidence requirements
- Certificate inventory with expiry dates and CA details is required for step 2.
- Named Credential auth protocol list is required for step 3.
- Transaction Security Policy and Event Monitoring configuration are required for step 4.
- Absence of any required input produces an "insufficient evidence" note with assumed worst-case scoring for that pillar.
