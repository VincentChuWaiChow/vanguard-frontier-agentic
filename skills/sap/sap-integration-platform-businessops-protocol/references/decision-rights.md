# Decision rights and approvals — SAP Integration / Platform / Business Operations Protocol

Load when: naming approvers, escalation owners or approval forms.

## Decision rights

| Decision | Owner | Protocol role |
|----------|-------|---------------|
| Approve integration flow redeployment | Integration Platform Lead + Business Process Owner | Protocol produces recommendation; human approves |
| Approve iFlow undeploy (stopping an active flow) | Integration Platform Lead | Protocol produces risk assessment; human approves |
| Approve adapter configuration change | Integration Platform Lead + Security review if authentication scope changes | Protocol produces recommendation; human approves |
| Escalate to SAP support (incident ticket) | SAP Cloud ALM SRE lead | Protocol produces escalation brief; human opens ticket |
| Declare business-process outage resolved | Business Process Owner | Protocol confirms integration health signals; human declares resolution |
| Approve BTP entitlement change to restore service | Global Account Administrator + FinOps lead | Protocol produces recommendation; human approves via separate FinOps protocol if needed |
| Approve partner integration reconfiguration | Integration Platform Lead + Partner contact | Protocol produces change summary; human coordinates with partner |

## Escalation owners

- **Integration Platform Lead** — primary escalation point for iFlow failures, adapter configuration issues, and middleware instability.
- **SAP Cloud ALM SRE Lead** — escalation point for platform-level health degradation, incident management, and SRE runbook activation.
- **Business Process Owner** — escalation point for business-process outage declaration and resolution confirmation.
- **SAP Support** — escalation point for platform defects, known issues in SAP Integration Suite, and hyperscaler infrastructure events affecting the tenant.
- **Partner Integration Contact** — escalation point for B2B/EDI failures or third-party API integration breaks that require out-of-band coordination with the external party.
- **BTP Global Account Administrator** — escalation point when entitlement or environment provisioning is a contributing factor.

## Approval requirements

| Action type | Minimum approvers | Approval form |
|-------------|------------------|---------------|
| Integration flow redeployment | Integration Platform Lead | Written approval in change record with artifact version reference |
| iFlow undeploy | Integration Platform Lead + Business Process Owner | Written approval with business impact acknowledgment |
| Adapter credential rotation | Integration Platform Lead + Security lead | Written approval with credential rotation procedure attached |
| Event Mesh subscription change | Integration Platform Lead | Written approval with message-loss risk acknowledgment |
| BTP entitlement change (platform layer) | Global Account Admin + FinOps lead | Separate FinOps protocol handoff required |
| SAP support escalation (severity 1) | SAP Cloud ALM SRE Lead | Verbal or written authorization with incident reference |
