# Workflow and output contract

Use this reference only when executing the full live OSS bucket ACL and policy mutation gate.

## OSS bucket guard areas to check

- Bucket ACL: current setting (private/public-read/public-read-write); intended change; data sensitivity assessment
- Bucket policy: current policy document; intended change; affected principals and resources
- Cross-border replication: source region (CN-* or international); destination region; DSL Article 31 assessment status
- Blast radius: object count and sensitivity; dependent services and users; rollback baseline (prior ACL and policy captured)
- Operator authorization: identity confirmed; explicit written confirmation covering all required statements

## Safe workflow

1. **Frame scope** — confirm bucket identity, current ACL/policy, and the specific mutation requested
2. **Collect evidence** — capture current state before any change; label: `live evidence`, `user-provided`, `documentation-based`, `inference`
3. **Stress-test** — what data is exposed? what is the CN-* replication status? what is the rollback path?
4. **Gate** — require explicit written confirmation from the operator covering all required confirmation statements
5. **Execute and verify** — execute the minimum scoped change; confirm new state; monitor access logs

## Output contract

Return this structure:

```markdown
# Alibaba Cloud Live OSS Bucket Policy Guard: <scope>
## Bucket identity and current state
## Data sensitivity and blast radius assessment
## Cross-border replication check (if applicable)
## Confirmation received
## Execution result
## Post-change verification
```

Each section must include an evidence level label. Do not proceed past any step without the operator's explicit written confirmation.

## Moved From SKILL.md

The sections below were moved here unchanged from SKILL.md: execution steps, post-change verification, response shape, service-specific facts and the full trigger list.

## Execution Steps

1. Capture pre-change bucket state: `aliyun oss stat oss://<BUCKET>` and policy output.
2. Present the planned change, current ACL/policy, and blast radius to the operator for explicit approval.
3. Execute the mutation:
   - Set ACL: `aliyun oss set-acl oss://<BUCKET> <ACL>` or via OSS Console.
   - Set bucket policy: via OSS Console > Bucket > Permissions > Bucket Policy, or Alibaba Cloud OSS API.
   - Configure replication: via OSS Console > Bucket > Data Replication, with DSL assessment confirmed.
4. Confirm the new ACL and policy are in effect.

## Post-Change Verification

1. Confirm new ACL is in effect: `aliyun oss stat oss://<BUCKET>`.
2. Confirm bucket policy reflects the intended rules.
3. Test access from an unauthorized principal to verify the access model matches intent.
4. Check ActionTrail for the bucket mutation event.
5. For public exposure: monitor OSS access logs for unexpected crawler traffic.

## Response Shape

1. Bucket name, region, and account confirmed
2. Current ACL and policy captured
3. Data sensitivity and blast radius assessment
4. Cross-border replication DSL assessment status (if applicable)
5. Operator confirmation received
6. Execution confirmation
7. Post-change verification results

## Key Risk Facts

- **OSS ACL `public-read-write`** exposes all objects immediately to any internet user. Internet crawlers index publicly exposed OSS buckets within seconds to minutes. Reversing the ACL back to private cannot un-index data that was already crawled. This exposure is practically irreversible in its data-leak consequences.
- **OSS ACL `public-read`** makes all objects readable by the internet. Depending on object sensitivity, this may be acceptable for CDN use cases or catastrophic for PII/business data.
- **Cross-border replication from CN-* to international regions** requires a completed CAC Data Security Law (DSL) Article 31 security assessment. Initiating replication without a completed assessment violates Chinese law.
- **Bucket policy deletion** removes all fine-grained access controls, potentially expanding access to all authenticated Alibaba Cloud users depending on ACL settings.
- **All mutations** require the 6-step live-guard gate.

## Further Triggers

Use this skill when:

- Object ownership settings or CORS policies are being changed on production buckets
- A bucket lifecycle policy is being modified in ways that affect object access
- An operator needs to audit current bucket ACL and policy before a mutation
