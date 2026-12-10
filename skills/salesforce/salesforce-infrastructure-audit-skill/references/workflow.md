# Workflow

Load when: performing the review steps in detail.

## Workflow

### 1. Network policy inventory
- List all configured trusted IP ranges (Network Access).
- List login IP ranges applied per profile.
- Flag: no IP restriction on profiles with `API Enabled` or `ModifyAllData`.
- Flag: overly broad CIDR ranges (e.g., /8 or wider) applied to sensitive profiles.
- Flag: CSP Trusted Sites entries using wildcard (`*`) domains or non-HTTPS origins.
- Flag: CSP Trusted Sites entries pointing to third-party origins not documented in vendor inventory.
- Record total trusted IP range count and CIDR surface area.

### 2. Session security review
- Review session timeout values per security zone (standard users, admins, privileged service accounts).
- Flag: session timeout > 2 hours for profiles with `Modify All Data`, `Manage Users`, or `View All Data`.
- Flag: `Lock sessions to the IP address from which they originated` disabled for privileged profiles.
- Flag: clickjack protection set below `Allow framing by same-origin pages only` in production.
- Flag: HTTPS-only enforcement not enabled at org level.
- Flag: high-assurance session triggers absent for sensitive operations (e.g., report export, data export).
- Record clickjack protection level and HTTPS enforcement status.

### 3. Sandbox isolation check
- Map each sandbox to its type and the data sensitivity of workloads it hosts.
- Flag: Full or Partial sandbox refreshed from production without data masking configuration present.
- Flag: Full sandbox type used for external vendor or contractor access without network restriction.
- Flag: sandbox refresh policy absent or refresh interval > 90 days for sandboxes handling regulated data.
- Flag: Developer sandbox used to test integrations that require production-equivalent PII volume.
- Record sandbox count by type, masking coverage, and refresh cadence.

### 4. Hyperforce posture review
- Confirm deployment region matches documented data residency commitments.
- Flag: Hyperforce region selection inconsistent with regulatory data-localization requirements.
- Flag: Infrastructure Access
not configured or audit log not enabled.
- Flag: data residency scope documentation absent or not reviewed within the last 12 months.
- Record region, residency commitment document reference, and Infrastructure Access status.

### 5. Risk register assembly
- Consolidate findings from steps 1–4.
- Assign risk_tier per finding: Critical | High | Medium | Low.
- Map each finding to its relevant control domain (network, session, sandbox, Hyperforce, CSP).
- Identify findings that meet escalation gates from salesforce-risk-taxonomy.
