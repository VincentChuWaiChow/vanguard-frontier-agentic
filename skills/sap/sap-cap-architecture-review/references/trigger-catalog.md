# Full trigger list — SAP CAP Architecture Review

Load when: the request may fit beyond the triggers listed in SKILL.md.

## Remaining triggers

- review draft handling design: draft-enabled entities, activation hooks, side effects, draft lock expiry, and cancel behavior,
- audit CAP test coverage: `cds.test` unit patterns, integration test setup, mock authentication usage, and CDS test environment teardown,
- identify CAP anti-patterns: direct database access bypassing the service layer, missing `@readonly` on projection fields, incorrect `up_` association exposure, or unguarded actions,
- assess CAP application readiness for SAP BTP production deployment: profile configuration, feature toggles, and `package.json` `cds` block correctness.
