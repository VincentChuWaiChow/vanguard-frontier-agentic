# Required Context

Load when: gathering inputs before running any validation.

## Required Context to Gather First

Before running any validation, confirm:

1. **Deployment package path or manifest** — local directory path containing
   `package.xml` and the `force-app/` tree, or a path to a bare `package.xml`
   manifest. Accept only local filesystem paths, not org-to-org migration paths.
2. **Target sandbox alias** — the `--target-org` value recognized by
   `sf org list`. Never accept a raw instance URL or session token as input.
3. **Expected test classes** — list of Apex test class API names to run with
   `--test-level RunSpecifiedTests`. If the deployment touches Apex, a test
   specification is mandatory.
4. **Change impact summary** (optional but preferred) — the output of
   `salesforce-change-impact-analyst-agent` if it has already run. This
   pre-populates the risk context in the audit envelope.
5. **Validation scope** — which metadata types are included? (Apex classes,
   triggers, flows, profiles, custom objects, etc.) Affects test selection
   strategy.

If any of these are missing, ask before proceeding. Do not guess the target
org alias — a wrong guess could validate against the wrong environment.

---
