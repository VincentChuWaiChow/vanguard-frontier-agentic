# Inputs and Evidence

Load when: you prepare, scope or validate the inputs and evidence for a run.

## Participating agents
- `d365-customer-service-contact-center-agent` (primary — case intake, routing, SLA monitoring, resolution, knowledge capture)

## Inputs required
- Case description and channel of origin (email, chat, voice, social, web form)
- Customer or employee identity (authenticated or pending authentication)
- Priority signal or SLA entitlement reference
- Existing case history for this customer (if available)
- Knowledge base search results (Dynamics 365 Customer Service or SharePoint)

## Evidence required
- Unified routing configuration (queues, skills, capacity rules) is in place
- SLA definitions and entitlements are configured in Dynamics 365 Customer Service
- Knowledge base is seeded and publishing workflow is active
- CSAT survey mechanism (Dynamics 365 Customer Voice or equivalent) is configured
