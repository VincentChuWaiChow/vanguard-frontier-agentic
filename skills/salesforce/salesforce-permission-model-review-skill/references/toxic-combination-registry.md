# Toxic Combination Registry

Load when: rating a finding against known toxic combinations.

## Toxic combination registry
These specific combinations always produce a Critical or High finding:

| Combination | Risk | Rating |
|---|---|---|
| `ModifyAllData` + broad assignment (> threshold users) | Mass data destruction or exfiltration | Critical |
| `ViewAllData` + PII object access + no IP restriction | PII exposure | Critical |
| `API Enabled` + no IP restriction + sensitive object access | API-based data exfiltration | High |
| `Customize Application` + non-admin profile | Privilege escalation via metadata change | High |
| `Manage Users` + no IP restriction | Account takeover / privilege escalation | High |
| Guest user + sharing set + PII object | Unauthenticated PII exposure | Critical |
| `ModifyAllData` + `Manage Users` on same profile | Full org compromise posture | Critical |
