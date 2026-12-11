# Inputs and Evidence

Load when: checking the required inputs or the evidence needed to support a finding.

## Minimum payload (required inputs)
- Sanitized network access exports: trusted IP ranges, login IP ranges per profile.
- CSP Trusted Sites list (URLs and directive scope).
- Session settings export: timeout values, clickjack protection level, HTTPS enforcement flag, high-assurance session trigger configuration.
- Sandbox inventory: sandbox name, type (Developer, Developer Pro, Partial, Full), last refresh date, data masking configuration.
- Hyperforce configuration summary: deployment region, data residency scope, Infrastructure Access audit log status.
- Context: industry vertical, regulatory framework (e.g., HIPAA, PCI-DSS, GDPR), approximate user population.

## Evidence requirements
- Sanitized exports only; no credentials, session tokens, or customer records.
- Sandbox inventory must include type and data masking status to produce sandbox findings.
- Hyperforce region and data residency documentation are required for step 4.
- Session settings export is required for step 2; absence produces an "insufficient evidence" note.
