# Pre-Flight Items, Rollback, Verification and Response Shape

Load when: working through the pre-flight items, planning rollback, verifying after a change, or shaping the response.

## Pre-Flight Items

1. **Billing account identity confirmed** — run `gcloud billing accounts list` and confirm the billing account ID and display name match the intended target.
2. **Active principal confirmed** — run `gcloud auth list` and confirm the identity has `roles/billing.admin` (for mutations) or `roles/billing.viewer` (for reads).
3. **Current budget inventory captured** — list all budgets for the billing account and document current thresholds and alert rules before any change.
4. **CUD commitment inventory captured** — list all active committed-use discounts, their resource types, commitment amounts, and expiry dates.
5. **Quota usage vs. limits assessed** — for quota increase requests, document current usage, current limit, and the requested new limit; estimate the maximum spend impact at the requested limit.
6. **Financial authority confirmed** — the approver must have explicit financial authority (billing account owner, VP Engineering, CFO-delegate, or equivalent); document their identity and approval.
7. **Service suspension risk assessed** — for budget threshold reductions, confirm the new threshold is above the minimum operational spend to avoid unexpected service suspension.


## Rollback Procedure

- **Budget threshold change** (reversible): Update the budget back to the previous threshold using the same method.
- **CUD commitment purchase** (NOT reversible): CUD contracts cannot be cancelled. If a CUD was purchased in error, open a GCP Support P1 case immediately — Google may be able to reverse within a very short window, but this is not guaranteed.
- **Quota increase** (reversible): Quota increases can be reversed by submitting a quota decrease request. However, any spend incurred while the quota was elevated cannot be reversed.
- For budget alert reductions that caused service suspension: restore the threshold and check for suspended services in Cloud Console.

## Post-Change Verification

1. List budgets to confirm the change is reflected: verify via Cloud Billing console or API.
2. Confirm Cloud Monitoring budget alert notifications are still configured correctly.
3. For CUD purchases: confirm the new commitment appears in the CUD inventory with the correct resource type and term.
4. For quota increases: verify the new limit is visible via `gcloud compute project-info describe` or the Quotas page in Cloud Console.
5. Check Cloud Audit Logs for the billing action: `gcloud logging read 'resource.type="billing_account"' --limit=5`.

## Response Shape

1. Billing account and project identity confirmation
2. Current budget inventory and alert thresholds
3. CUD commitment inventory and expiry
4. Quota usage vs. limits for affected services
5. Financial authority approval status
6. Proposed or executed financial action
7. Post-change alert and monitoring confirmation

## Additional Triggers

- A service quota increase is being submitted to GCP Support
- An operator needs to audit current budgets, alert thresholds, and CUD commitments
- A budget anomaly or unexpected billing spike needs investigation and remediation
- Programmatic budget actions (Cloud Functions triggered by budget alerts) need to be reviewed
