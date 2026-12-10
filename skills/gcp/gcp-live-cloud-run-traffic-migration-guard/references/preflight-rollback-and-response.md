# Pre-Flight Items, Rollback, Verification and Response Shape

Load when: working through the pre-flight items, planning rollback, verifying after a change, or shaping the response.

## Pre-Flight Items

1. **Service identity confirmed** — run `gcloud run services describe <SERVICE> --region=<REGION> --project=<PROJECT>` and confirm the service name, region, and current traffic allocation match the intended target.
2. **Revision inventory captured** — list all revisions with their traffic allocations and creation timestamps.
3. **Target revision health assessed** — confirm the target revision has an acceptable error rate (typically < 1%) and latency p99 below the SLO threshold. If the revision is new, check container startup logs for errors.
4. **Current traffic split documented** — record the exact current traffic percentages for all revisions before any change; this is the rollback target if needed.
5. **Min-instances impact assessed** — if changing min-instances, document the cost impact and cold-start behavior change before proceeding.
6. **Revision deletion safety confirmed** — if deleting a revision, confirm it holds no traffic allocation and is not the only known-good revision available for rollback.
7. **Canary strategy agreed** — for untested revisions, confirm the operator agrees to start at ≤10% traffic rather than an immediate 100% cut-over.


## Rollback Procedure

- **Traffic migration rollback** (always possible while the prior revision still exists): Re-split traffic back to the previous revision:
  ```
  gcloud run services update-traffic <SERVICE> --region=<REGION> \
    --to-revisions=<PRIOR_REVISION>=100 --project=<PROJECT>
  ```
- **If prior revision was deleted**: Deploy a new revision from the last-known-good container image and migrate traffic to it.
- **Min-instances rollback**: Revert to previous min-instances value with the same update command.
- After rollback, investigate the failed revision's startup logs and error metrics before attempting another migration.

## Post-Change Verification

1. Run `gcloud run services describe <SERVICE> --region=<REGION>` — confirm traffic allocation shows the expected percentages.
2. Check Cloud Run request logs in Cloud Logging for error rates in the 15 minutes following migration:
   ```
   gcloud logging read \
     'resource.type="cloud_run_revision" AND resource.labels.service_name="<SERVICE>"' \
     --limit=50 --project=<PROJECT>
   ```
3. Check Cloud Monitoring for the service's error rate and latency p99 metrics.
4. For min-instances changes, confirm new instance count is reflected in the Cloud Run console.
5. Confirm the rollback revision still exists (has not been deleted) and is available if needed.

## Response Shape

1. Service and region identity confirmation
2. Current revision inventory and traffic splits
3. Target revision health (error rate, latency p99)
4. Min-instances and concurrency settings
5. Approval status
6. Proposed or executed traffic migration
7. Post-migration health check and rollback verification

## Additional Triggers

- Min-instances settings are being changed for a production service
- An immediate rollback of a broken traffic migration is needed
- A traffic split between two revisions needs to be configured or modified
- An operator needs to audit the current revision inventory and health before any change
