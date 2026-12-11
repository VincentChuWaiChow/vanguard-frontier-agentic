# Inputs and Evidence

Load when: checking the required inputs or the evidence needed to support a finding.

## Minimum payload (required inputs)
- Description of the marketing data flow: source systems, destination (Marketing
  Cloud, Account Engagement, Data Cloud), data categories involved.
- Jurisdiction(s) where subscribers are located (or note that it is unknown).
- Consent model description: how consent is captured, what lawful basis is claimed.
- Preference center description (or note that it is absent).
- Sending domain(s) (sanitized, no live API keys or credentials).

## Evidence requirements
- Sanitized marketing data flow description; no credentials, API keys, or
  customer data.
- Jurisdiction(s) identified or noted as unknown.
- Consent model description; if absent, flag as a high-risk unknown.
