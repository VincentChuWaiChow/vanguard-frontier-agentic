# Trigger Catalog and Delegation Routing

Load when: the request may belong to another skill or the full ownership list is needed.

## When This Skill Owns the Task

- "Retrieve the ContactTrigger Apex class"
- "Get the validation rules on Opportunity"
- "Pull the LWC bundle for accountCard from dev org"

### Explicit delegation routing (do not own these tasks)

| Request type | Delegate to |
|---|---|
| Live SOQL record queries | `salesforce-soql-explorer-skill` |
| Static review of already-pasted XML | `salesforce-metadata-review-skill` |
| Deploy or validate a deployment | `salesforce-deployment-validator-skill` (T2) |
| Full org posture assessment | `salesforce-org-assessment-skill` |
| Permission topology across profiles + PSGs | `salesforce-permission-model-review-skill` |
| Flow logic review (user has flow XML) | `salesforce-flow-automation-review-skill` |
| Apex code review (user has class code) | `salesforce-apex-lwc-code-review-skill` |
| Certificate lifecycle / Connected App review | `salesforce-integration-agent` + `salesforce-certificate-lifecycle-agent` |
