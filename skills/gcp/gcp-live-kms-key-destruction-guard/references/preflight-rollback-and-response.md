# Pre-Flight Items, Rollback, Verification and Response Shape

Load when: working through the pre-flight items, planning rollback, verifying after a change, or shaping the response.

## Pre-Flight Items

1. **Project and key ring identity confirmed** — run `gcloud kms keyrings list --location=<LOCATION> --project=<PROJECT>` and confirm the key ring name and location match the intended target.
2. **Key version status confirmed** — run `gcloud kms keys versions list --key=<KEY> --keyring=<KEYRING> --location=<LOCATION> --project=<PROJECT>` and confirm the version state (ENABLED, DISABLED, or already DESTROY_SCHEDULED).
3. **CMEK dependency audit complete** — enumerate all resources using this key version: Cloud SQL, GCS buckets, BigQuery datasets, Compute Engine disks, Secret Manager secrets. No destruction may proceed if active resources are identified.
4. **Rotation vs. destruction decision confirmed** — explicitly state whether key rotation is sufficient (for compliance rotation requirements) or destruction is genuinely required (for decommissioning or legal hold release).
5. **Pending period acknowledged** — confirm the minimum 24-hour pending destruction period; note that the key can be restored during this window.
6. **Backup and export confirmed** — for any data encrypted by this key version, confirm that the data has been migrated to a new key version or exported before destruction is scheduled.
7. **Audit log retention confirmed** — confirm that Cloud Audit Logs for this key lifecycle event will be retained for the required compliance period.


## Rollback Procedure

- **During pending period** (reversible): Cancel destruction with `gcloud kms keys versions restore`. This must happen before the scheduled destruction date.
- **After destruction completes** (NOT reversible): Key version destruction is permanent. No recovery path exists. CMEK-encrypted resources become permanently inaccessible.
- If destruction was accidental, immediately open a GCP Support P1 case — Google cannot recover destroyed key material but can assist with understanding the impact scope.
- For data recovery, assess whether plaintext backups or alternative encryption paths exist.

## Post-Change Verification

1. Run `gcloud kms keys versions describe <VERSION> --key=<KEY> --keyring=<KEYRING> --location=<LOCATION>` — confirm the state is `DESTROY_SCHEDULED` with the expected destruction date, or `DESTROYED` if destruction completed.
2. Check Cloud Audit Logs for the destruction event: `gcloud logging read 'protoPayload.methodName="DestroyCryptoKeyVersion"' --limit=5 --project=<PROJECT>`.
3. If the destruction was cancelled, confirm the version state is back to `DISABLED` or `ENABLED`.
4. Monitor any CMEK-dependent services for access errors in the 24 hours following the scheduled destruction date.

## Response Shape

1. Project and key ring identity confirmation
2. Key version status and scheduled destruction date if pending
3. CMEK dependency audit — all resources encrypted by this key version
4. Rotation vs. destruction assessment
5. Approval status
6. Executed destruction schedule or cancellation
7. Post-action monitoring

## Additional Triggers

- A key ring deletion is being considered
- A CMEK dependency audit is needed before any key lifecycle change
- Evaluating whether key rotation (safe) vs. key version destruction (irreversible) is the appropriate action
- An operator needs to confirm which resources are encrypted by a specific key version
