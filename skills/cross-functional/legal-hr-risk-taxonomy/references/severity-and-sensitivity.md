# Severity scale and sensitivity labels

Load when: assigning a risk_rating or any sensitivity label.

## Severity scale
| Rating | Meaning |
|---|---|
| Critical | Immediate legal or regulatory exposure; do not proceed without counsel sign-off. |
| High | Material litigation, regulatory, or financial exposure; escalation strongly indicated. |
| Medium | Manageable with documented controls; monitor and document. |
| Low | Limited exposure on current evidence; note and monitor. |
| Unknown | Jurisdiction or material facts missing; cannot rate. Mandatory when documentation is incomplete. |

`Unknown` is mandatory, not a fallback. An agent never upgrades a matter to a
ratable severity to avoid an escalation.

## Sensitivity labels
- `privilege_sensitivity`: `none` / `possible` / `likely-privileged`.
- `privacy_sensitivity`: `low` / `moderate` / `high` / `special-category`.
- `retaliation_risk`, `discrimination_or_harassment_risk`, `regulatory_risk`:
  `none-observed` / `possible` / `elevated` / `unknown`.
- `litigation_hold_needed`: `no` / `recommended` / `yes` / `unknown`.
