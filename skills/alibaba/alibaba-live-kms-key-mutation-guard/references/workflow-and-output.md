# Workflow and Output — Alibaba Cloud Live KMS Key Mutation Guard

## Step-by-Step Workflow

### Phase 1: Key Identity and State Confirmation

1. Describe the target key to confirm identity and current state:
   ```
   aliyun kms DescribeKey --KeyId <KEY_ID>
   ```
2. Confirm region and account ID match the intended target.
3. Note the key state: `Enabled`, `Disabled`, or `PendingDeletion`.

### Phase 2: CMK Dependency Audit

4. Identify OSS buckets using SSE-KMS with this key ID (check bucket encryption config in OSS console or via API).
5. Identify ECS disks encrypted with this key:
   - Query ECS disk list filtered by KMS key ID in the console or via:
     ```
     aliyun ecs DescribeDisks --Encrypted true --KMSKeyId <KEY_ID>
     ```
6. Identify RDS instances with TDE using this key (check RDS console TDE settings).
7. Identify PolarDB clusters with TDE using this key (check PolarDB console TDE settings).
8. Identify SSM secrets encrypted with this key:
   ```
   aliyun kms ListSecrets
   ```
   Filter results for secrets using the target key ID.

### Phase 3: Disable vs. Delete Assessment

9. If any CMK dependencies are found: recommend **disable** first, not deletion.
10. If the operator proceeds to deletion: confirm all dependent data has been migrated or is confirmed non-critical.
11. Confirm the deletion window (7–30 days, default 30 days).

### Phase 4: Approval Gate

12. Present all evidence to the operator: key ID, current state, dependency audit results, disable vs. delete recommendation, deletion window.
13. Require explicit written approval including acknowledgment that deletion is permanent.
14. Do not proceed until approval is received.

### Phase 5: Execution

15. Execute the approved operation:
    - Disable key:
      ```
      aliyun kms DisableKey --KeyId <KEY_ID>
      ```
    - Schedule deletion:
      ```
      aliyun kms ScheduleKeyDeletion --KeyId <KEY_ID> --PendingWindowInDays 30
      ```
    - Cancel deletion (if reversing):
      ```
      aliyun kms CancelKeyDeletion --KeyId <KEY_ID>
      ```
    - Re-enable key:
      ```
      aliyun kms EnableKey --KeyId <KEY_ID>
      ```

### Phase 6: Post-Action Verification

16. Confirm new key state:
    ```
    aliyun kms DescribeKey --KeyId <KEY_ID>
    ```
17. Check ActionTrail for the mutation event.
18. Monitor CloudMonitor for application-level errors indicating CMK access failures.

## Expected Output Format

The agent response for a KMS key mutation operation must include:

```
KEY IDENTITY
  Key ID:         <key-id>
  Key Alias:      <alias or NONE>
  Region:         <region>
  Account ID:     <account-id>
  Current State:  <Enabled / Disabled / PendingDeletion>

CMK DEPENDENCY AUDIT
  OSS SSE-KMS Buckets:    [NONE | <bucket names>]
  ECS Encrypted Disks:    [NONE | <disk IDs>]
  RDS TDE Instances:      [NONE | <instance IDs>]
  PolarDB TDE Clusters:   [NONE | <cluster IDs>]
  SSM Secrets:            [NONE | <secret names>]

DISABLE vs. DELETE
  Recommendation:   [DISABLE FIRST | PROCEED TO DELETION]
  Reason:           <dependency status or operator decision>

DELETION WINDOW
  Window:           <N days (if deletion selected)>
  Deletion Date:    <date or N/A>

APPROVAL STATUS
  Operator:         <identity>
  Approved:         [YES / NO / PENDING]
  Permanent loss acknowledged: [YES / NO]

ACTION
  [BLOCKED — reason] OR [EXECUTING] OR [COMPLETE]

ROLLBACK POSTURE
  [REVERSIBLE — re-enable key or cancel deletion before <date>]
  OR
  [NOT REVERSIBLE — deletion window expired; data permanently inaccessible]

VERIFICATION
  Key State Post-Action:  <Enabled / Disabled / PendingDeletion>
  ActionTrail Event:      [logged / not yet confirmed]
  Application Errors:     <none detected / <description>>
```

## Moved From SKILL.md

The sections below were moved here unchanged from SKILL.md: execution steps, post-change verification, response shape, service-specific facts and the full trigger list.

## Execution Steps

1. Capture pre-change key state: `aliyun kms DescribeKey --KeyId <KEY_ID>`.
2. Enumerate CMK dependencies (see CMK Dependency Categories above).
3. Present the planned change, dependency audit results, and deletion window to the operator for explicit approval.
4. Execute the mutation:
   - Disable key: `aliyun kms DisableKey --KeyId <KEY_ID>`
   - Schedule deletion: `aliyun kms ScheduleKeyDeletion --KeyId <KEY_ID> --PendingWindowInDays <7-30>`
   - Cancel deletion: `aliyun kms CancelKeyDeletion --KeyId <KEY_ID>`
   - Re-enable key: `aliyun kms EnableKey --KeyId <KEY_ID>`
5. Confirm new key state: `aliyun kms DescribeKey --KeyId <KEY_ID>`.

## Post-Change Verification

1. Confirm key state matches expected state: `aliyun kms DescribeKey --KeyId <KEY_ID>`.
2. For disable: verify that applications dependent on this key are gracefully handling the disable state.
3. For scheduled deletion: confirm deletion date and set a reminder to cancel if needed.
4. Check ActionTrail for the key mutation event.
5. Monitor CloudMonitor for any application-level errors indicating unexpected CMK access failures.

## Response Shape

1. Key ID and region confirmed
2. Key status (enabled/disabled/pending-deletion)
3. CMK dependency audit (OSS, ECS, RDS, PolarDB using this key)
4. Disable vs. delete assessment
5. Scheduled deletion window
6. Approval status
7. Post-action dependency verification

## Key State Model

Alibaba Cloud KMS keys have the following states:

- **Enabled**: Key is active and can be used for encryption/decryption.
- **Disabled**: Key cannot be used for new encryption or decryption operations. **This is reversible** — re-enable restores full functionality. Existing encrypted data remains accessible once re-enabled.
- **PendingDeletion**: Key is scheduled for deletion. The deletion window is 7–30 days (default: 30 days). **This can be cancelled** during the pending window.
- **Deleted**: Key has been permanently destroyed. **All encrypted data is irrecoverable.**

Always recommend disable over deletion when the operator is uncertain about CMK dependencies.

## CMK Dependency Categories

Before any key deletion or disable, audit ALL of the following:

- **OSS SSE-KMS**: Buckets using this CMK for server-side encryption. Objects become inaccessible if the key is deleted.
- **ECS Encrypted Disks**: System and data disks encrypted with this CMK. Instances cannot decrypt disk data.
- **ECS Snapshot Encryption**: Snapshots created from encrypted disks using this CMK.
- **RDS Transparent Data Encryption (TDE)**: RDS instances with TDE enabled using this CMK.
- **PolarDB TDE**: PolarDB clusters with TDE using this CMK.
- **SLB/ALB HTTPS Certificates**: Certificates stored in KMS used by load balancers.
- **Secrets Manager (SSM)**: Secrets encrypted with this CMK.

## Further Triggers

Use this skill when:

- A key rotation is being configured or triggered
- An operator needs to audit CMK-dependent resources before a key operation
- A key is being re-enabled after a disable operation
