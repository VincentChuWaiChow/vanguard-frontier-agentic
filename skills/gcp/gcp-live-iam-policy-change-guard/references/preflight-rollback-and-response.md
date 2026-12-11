# Pre-Flight Items, Rollback, Verification and Response Shape

Load when: working through the pre-flight items, planning rollback, verifying after a change, or shaping the response.

## Pre-Flight Items

1. **Resource hierarchy level confirmed** — explicitly state whether the target is organization, folder, or project level. Run `gcloud organizations list`, `gcloud resource-manager folders list`, or `gcloud projects describe <PROJECT>` as appropriate.
2. **Active principal confirmed** — run `gcloud auth list` and `gcloud config get-value account` to confirm the identity executing the change.
3. **Current IAM policy captured** — run `gcloud [projects|resource-manager folders|organizations] get-iam-policy <TARGET>` and document the current bindings before any change.
4. **Blast-radius assessed** — for org-level changes, enumerate all child folders and projects that will inherit the binding.
5. **Change justification documented** — the operator must state the business reason, the specific principal(s) affected, and the role being added or removed.
6. **Service Account key inventory** — if a key is being created, run `gcloud iam service-accounts keys list --iam-account <SA>` and confirm no unexpired keys already exist for this purpose.
7. **Rollback plan documented** — identify which existing binding will be restored if the change must be reverted. For removals, confirm the operator has a path to restore access if needed.


## Rollback Procedure

- **Binding addition** (reversible): Remove the binding with `remove-iam-policy-binding`. Take effect is immediate.
- **Binding removal** (reversible but risky): Re-add the binding with `add-iam-policy-binding`. If the removal caused a lockout, use a break-glass identity to restore.
- **Service Account key creation** (NOT reversible on creation — revoke is the mitigation): Disable and delete the key immediately with `gcloud iam service-accounts keys disable` and `gcloud iam service-accounts keys delete`.
- **Org policy change** (reversible): Delete the policy override to restore inherited behavior: `gcloud resource-manager org-policies delete <CONSTRAINT> --organization=<ORG_ID>`.

## Post-Change Verification

1. Run `gcloud [projects|resource-manager folders|organizations] get-iam-policy <TARGET>` — confirm the policy reflects the intended change and no unintended bindings were added.
2. Test access for the affected principal using `gcloud auth application-default login` or `gcloud projects test-iam-permissions` to verify the change has the expected effect.
3. Check Cloud Audit Logs for the change: `gcloud logging read 'resource.type="project" AND protoPayload.methodName="SetIamPolicy"' --limit=10 --project=<PROJECT>`.
4. For org policy changes, confirm constraint enforcement is active using `gcloud resource-manager org-policies describe <CONSTRAINT> --organization=<ORG_ID>`.

## Response Shape

1. Resource hierarchy level and target confirmed
2. Current IAM policy inventory
3. Proposed binding change and blast-radius assessment
4. Service Account key inventory if applicable
5. Approval status
6. Applied IAM change
7. Post-change access verification

## Additional Triggers

- A new Service Account key is being requested or created
- A custom role is being created or modified
- An operator needs to audit the current IAM policy for a resource before making changes
- Detecting and remediating over-privileged bindings or stale service account keys
