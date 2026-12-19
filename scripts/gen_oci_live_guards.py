#!/usr/bin/env python3
"""Generator: six OCI live-guard agents + paired skills.

Renders, for every entry in AGENTS:

  agents/oci/<id>-agent/{AGENT.md,PERMISSIONS.md,PREFLIGHT.md,ROLLBACK.md,metadata.json}
  agents/oci/<id>-agent/harnesses/{codex.toml,copilot.agent.md,claude-code.agent.md,
                                   cursor.agent.md,gemini.agent.md,kiro-ide.agent.md,
                                   kiro-cli.agent.json}
  skills/oci/<id>/{SKILL.md,metadata.json}
  skills/oci/<id>/references/{<service>-operations.md,safety-checklist.md,
                              mcp-and-evidence.md,workflow-and-output.md,official-sources.md}

oci-live-network-security-rule-guard is not generated here.

Adapters render through the shared harness base (scripts/lib/harness_base.py), which owns
every per-harness fact. These agents declare no execution_tier, so the base writes a grant
only where COPILOT_GRANTS names capabilities; this generator never spells one (HR-BASE).

Run:  python3 scripts/gen_oci_live_guards.py
Then: npm run model-policy:apply && npm run manifest:write:all
      && npm run asset-integrity:write            # last, on its own
      && npm run validate

Determinism: no wall-clock reads; output changes only when the committed data changes.
model / model_reasoning_effort are policy-controlled and projected by
`npm run model-policy:apply`; this generator never emits them.
"""
from __future__ import annotations

import json
import os
import sys
import textwrap

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "scripts", "lib"))
from harness_base import AgentSpec, adapter, harness_variants, y  # noqa: E402

AGENTS = [
    {
        "id": "oci-live-resource-manager-stack-guard",
        "name": "OCI Live Resource Manager Stack Guard",
        "summary": "Guard OCI Resource Manager plan, apply, and destroy jobs with drift detection evidence, state-version audit, and stack-lock awareness before any mutation.",
        "focus": "Guard OCI Resource Manager stack plan/apply/destroy jobs by enforcing drift detection evidence, plan-job output review, state-version audit, and explicit approval before any apply or destroy.",
        "response_shape": [
            "OCI tenancy and compartment confirmation (oci iam region list + stack OCID evidence)",
            "Drift detection output (oci resource-manager stack detect-drift result)",
            "Plan job output review (create-plan-job logs before approve)",
            "Stack auto-lock status (only one job at a time — Resource Manager enforces this)",
            "Approval status for apply or destroy",
            "Proposed or executed Resource Manager job action",
            "Post-job state verification and open risks (state-version rollback path if apply fails)",
        ],
        "official_docs": [
            "https://docs.oracle.com/iaas/Content/ResourceManager/Concepts/resourcemanager.htm",
            "https://docs.oracle.com/iaas/Content/ResourceManager/Tasks/managingstacksandjobs.htm",
            "https://docs.oracle.com/en-us/iaas/Content/ResourceManager/Tasks/create-job.htm",
            "https://docs.oracle.com/en-us/iaas/Content/ResourceManager/Tasks/create-job-plan-rollback.htm",
        ],
        "security_notes": "OCI Resource Manager auto-locks a stack state during job execution. Never approve an apply or destroy job without a plan-job output review and drift detection evidence. Repo write access does not authorize live OCI infrastructure mutations.",
        "skill": {
            "description": "Guard OCI Resource Manager stack plan, apply, destroy, import-state, drift, and state-version decisions with plan review, state-lock awareness, approval, rollback, and blast-radius evidence.",
            "category": "delivery",
            "router": True,
            "uses": [
                "Resource Manager plan/apply/destroy review",
                "stack drift detection and remediation decisions",
                "state import or rollback planning",
                "Terraform execution-plan and job-log review",
                "live infrastructure mutation approval gates",
            ],
            "official_docs": [
                "https://docs.oracle.com/iaas/Content/ResourceManager/Concepts/resourcemanager.htm",
                "https://docs.oracle.com/en-us/iaas/Content/ResourceManager/Concepts/resource-manager-and-terraform.htm",
                "https://docs.oracle.com/iaas/Content/ResourceManager/Tasks/detect-drift.htm",
                "https://docs.oracle.com/en-us/iaas/Content/ResourceManager/Tasks/list-drift.htm",
            ],
            "operations_body": textwrap.dedent("""\
                # OCI Live Resource Manager Stack Guard Operations

                > Version note: OCI service behavior, catalog entries, and tooling change over time. Verify exact command syntax, permissions, regional availability, feature maturity, and catalog targets before production use. Do not paste secrets or sensitive identifiers into commands, files, or chat.

                Use this reference for current, source-grounded service behavior and the hard review gates that the lean `SKILL.md` intentionally does not carry.

                ## What people get wrong

                - Approving apply without reading the plan.
                - Treating drift detection as remediation.
                - Destroying because the stack is wrong without checking retained resources, dependencies, and state.
                - Assuming repo merge approval equals live infrastructure approval.

                ## Officially grounded service shape

                - Official OCI documentation describes Resource Manager as Terraform-backed IaC for OCI resources, with stacks, configuration, state, jobs, and drift detection.
                - Official OCI documentation says Resource Manager locks stack state so only one job can run on a stack at a time.
                - Official OCI documentation describes plan, apply, destroy, and import state jobs; destroy releases resources associated with a stack and can be destructive.
                - OCI API evidence through the user’s configured read-only OCI MCP shows stack listing can filter by compartment, stack, lifecycle state, display name, sorting, and pagination.
                - OCI API evidence through the user’s configured read-only OCI MCP shows job listing can filter by compartment, stack, job, lifecycle state, display name, sorting, and pagination.

                Documentation evidence proves documented OCI service behavior. OCI API evidence through the user's configured read-only OCI MCP can prove sampled API shape or observed configured-environment state. Neither proves broad tenancy posture, all-region availability, quota, or operational readiness.

                ## Non-negotiable design rules

                - Separate plan, apply, destroy, import-state, drift, state, and provider-version evidence.
                - Require explicit approval before apply, destroy, import state, or rollback state.
                - Block if the plan includes destructive replacement, IAM/network/security changes, secret exposure, or unknown values without owner review.
                - Do not expose Terraform variables, state secrets, private endpoints, customer data, or sensitive identifiers.

                ## Minimal safe implementation flow

                - Confirm stack, job type, environment, owner, plan source, drift status, and desired decision.
                - Use official docs for Resource Manager/Terraform behavior and sampled read-only evidence for API shape/current job state.
                - Review plan actions, drift, state, locks, variables, provider versions, and rollback path.
                - Return verdict, blockers, approval state, safe next actions, and post-job validation.

                ## High-risk assumptions to kill

                - “Plan succeeded, so apply is safe.”
                - “Drift means apply should run.”
                - “Destroy only affects test resources.”
                - “State rollback restores real infrastructure automatically.”

                Those are lazy assumptions.

                ## Safe command/code verification targets

                - Check stack lifecycle, latest jobs, drift status, and plan output from sanitized evidence.
                - Inspect destructive actions, IAM/network changes, replacements, unknowns, and variables.
                - Confirm state lock, backup/state-version path, and rollback limitations.
                - Validate live resources after apply/destroy and capture job logs.

                ## Safe verification targets

                - Scope is confirmed without exposing sensitive identifiers in chat or committed docs.
                - Required permissions are least-privilege and separated by read, use, manage, and destructive actions.
                - Current-state findings are labeled as sampled evidence, not broad proof.
                - Risky mutations or live-guard dispatch have explicit approval, blast-radius review, rollback, and validation.
                - Official-source claims are linked to service docs and not overstated as live posture.

                ## When to push back

                - The user asks to apply or destroy without plan output.
                - Drift was not detected or the drift scope is unknown.
                - The plan includes destructive or security-sensitive changes without explicit approval.
                """),
        },
        "permissions_body": textwrap.dedent("""\
            # OCI IAM policy guidance for Resource Manager stack guard

            ## Identity model preference

            1. Named group in target compartment — never `any-user` or `any-group`
            2. Dynamic group matching the CI/CD runner instance by compartment and tag
            3. Short-lived session token via Instance Principal for automation
            4. Never grant `manage all-resources in tenancy`

            ## OCI IAM verb hierarchy reminder

            `inspect` ⊂ `read` ⊂ `use` ⊂ `manage`

            - `inspect` — list-only (no content details)
            - `read` — get + list (read details, no mutation)
            - `use` — limited mutation (no create/terminate)
            - `manage` — full CRUD (create, update, delete)

            ## Baseline read policy (auditors — no mutation rights)

            ```
            Allow group <rms-auditors> to inspect orm-stacks in compartment <prod-compartment>
            Allow group <rms-auditors> to read orm-stacks in compartment <prod-compartment>
            Allow group <rms-auditors> to inspect orm-jobs in compartment <prod-compartment>
            Allow group <rms-auditors> to read orm-jobs in compartment <prod-compartment>
            ```

            ## Plan-only policy (can create plan jobs, cannot apply or destroy)

            ```
            Allow group <rms-planners> to use orm-stacks in compartment <prod-compartment>
            Allow group <rms-planners> to use orm-jobs in compartment <prod-compartment>
            ```

            ## Full operator policy (apply + destroy — gate with approval workflow)

            ```
            Allow group <rms-operators> to manage orm-stacks in compartment <prod-compartment>
            Allow group <rms-operators> to manage orm-jobs in compartment <prod-compartment>
            ```

            ## Dynamic group for CI/CD instance principal

            ```
            Any {instance.compartment.id = '<compartment_ocid>', tag.Operations.Role.value = 'rms-runner'}

            Allow dynamic-group <rms-runners> to manage orm-stacks in compartment <prod-compartment>
            Allow dynamic-group <rms-runners> to manage orm-jobs in compartment <prod-compartment>
            ```

            ## Service-principal policies (Resource Manager service itself)

            OCI is policy-based IAM: managed services must hold explicit `Allow service ...`
            grants to act on your tenancy. Without these, stack jobs fail with `NotAuthorized`
            even when the human operator is correctly scoped.

            ```
            Allow service ResourceManager to manage orm-stacks in compartment <prod-compartment>
            Allow service ResourceManager to read secret-family in compartment <prod-compartment>
            Allow service ResourceManager to use tag-namespaces in tenancy
            ```

            Add resource-type rights for whatever the stack provisions, e.g.
            `Allow service ResourceManager to manage instance-family in compartment <X>`
            for stacks that create compute. Do not grant `manage all-resources` even to the
            service principal — scope by resource family.

            ## Do not use

            ```
            # FORBIDDEN
            # Allow any-user to manage all-resources in tenancy  ← FORBIDDEN
            Allow group <rms-operators> to manage all-resources in compartment prod
            ```

            Stack auto-lock: Resource Manager allows **only one running job at a time per stack**.
            This is platform-enforced — no additional concurrency control needed.
        """),
        "preflight_body": textwrap.dedent("""\
            # Resource Manager Stack — Preflight Commands

            ## 1. Confirm identity and region

            ```bash
            oci iam region list --output table
            oci iam user get --user-id <OPERATOR_OCID> --query 'data.name'
            ```

            ## 2. Inspect current stack state

            ```bash
            oci resource-manager stack get \\
              --stack-id <STACK_OCID> \\
              --query 'data.{state:"lifecycle-state", updated:"time-updated", terraform:"terraform-version", compartment:"compartment-id"}'
            ```

            ## 3. Detect drift (always before apply or destroy)

            ```bash
            oci resource-manager stack detect-drift \\
              --stack-id <STACK_OCID>

            # List drift details once job completes
            oci resource-manager stack list-resource-drift-details \\
              --stack-id <STACK_OCID>
            ```

            ## 4. Create a plan job and review output before any apply

            ```bash
            oci resource-manager job create-plan-job \\
              --stack-id <STACK_OCID> \\
              --display-name "preflight-plan-$(date +%Y%m%dT%H%M%S)"

            # Retrieve plan logs
            oci resource-manager job get-job-logs \\
              --job-id <PLAN_JOB_OCID> --all
            ```

            Stop and escalate if plan output shows unexpected resource deletions or replacements.

            ## 5. Verify no other job is currently running

            ```bash
            oci resource-manager job list \\
              --compartment-id <COMPARTMENT_OCID> \\
              --stack-id <STACK_OCID> \\
              --lifecycle-state IN_PROGRESS \\
              --query 'data[].{id:id, op:"operation", started:"time-created"}'
            ```
        """),
        "rollback_body": textwrap.dedent("""\
            # Resource Manager Stack — Rollback Playbook

            Resource Manager auto-locks the stack during jobs — concurrent apply/destroy is
            physically prevented. Rollback options depend on how far the failed apply progressed.

            ## Option 1: Apply previous configuration (re-upload prior config zip)

            ```bash
            oci resource-manager stack update \\
              --stack-id <STACK_OCID> \\
              --config-source-zip-file previous-config.zip

            oci resource-manager job create-apply-job \\
              --stack-id <STACK_OCID> \\
              --execution-plan-strategy FROM_PLAN_JOB_ID \\
              --execution-plan-job-id <PRIOR_PLAN_JOB_OCID> \\
              --display-name "rollback-apply-$(date +%Y%m%dT%H%M%S)"
            ```

            ## Option 2: Import a known-good Terraform state file

            ```bash
            oci resource-manager job create-import-tf-state-job \\
              --stack-id <STACK_OCID> \\
              --tf-state-base64 "$(base64 -i previous.tfstate)"
            ```

            ## Option 3: Targeted destroy of newly-created resources only

            ```bash
            oci resource-manager job create-destroy-job \\
              --stack-id <STACK_OCID> \\
              --execution-plan-strategy AUTO_APPROVED \\
              --display-name "targeted-destroy-$(date +%Y%m%dT%H%M%S)"
            ```

            Only use AUTO_APPROVED if human has already reviewed the destroy plan separately.

            ## Monitor rollback job

            ```bash
            oci resource-manager job get \\
              --job-id <JOB_OCID> \\
              --query 'data."lifecycle-state"'
            ```
        """),
    },
    {
        "id": "oci-live-iam-policy-compartment-guard",
        "name": "OCI Live IAM Policy Compartment Guard",
        "summary": "Guard OCI IAM policy changes and dynamic group mutations using verb-hierarchy audit and tag-condition review before write.",
        "focus": "Guard OCI IAM policy changes and dynamic group mutations by auditing verb-hierarchy (inspect < read < use < manage), compartment scope, and tag conditions before any policy write.",
        "response_shape": [
            "Compartment and tenancy identity confirmation",
            "Current policy statement inventory (oci iam policy list)",
            "Dynamic group rule audit and matching-instance check",
            "Verb-hierarchy assessment of proposed change (inspect/read/use/manage)",
            "Approval status and anti-pattern scan result (any-user/any-group flag)",
            "Proposed or executed policy write action",
            "Post-write policy verification and open risks",
        ],
        "official_docs": [
            "https://docs.oracle.com/en-us/iaas/Content/Identity/policieshow/Policy_Attachment.htm",
            "https://docs.oracle.com/iaas/Content/Identity/compartments/To_delete_a_compartment.htm",
            "https://docs.oracle.com/en-us/iaas/tools/oci-cli/latest/oci_cli_docs/cmdref/iam/compartment.html",
        ],
        "security_notes": "Any-user and any-group policies in tenancy root are the most common OCI security misconfiguration. Never approve manage-verb policies at tenancy scope without compartment scoping. Policy deletes take effect immediately with no grace period.",
        "skill": {
            "description": "Guard live OCI IAM policy and dynamic-group changes with statement-level review, verb hierarchy, compartment scope, broad-principal detection, rollback capture, and explicit approval.",
            "category": "security",
            "router": False,
            "uses": [
                "IAM policy create, update, or delete review",
                "dynamic-group matching-rule change review",
                "compartment-scope and parent-policy blast-radius analysis",
                "broad-principal and broad-resource anti-pattern detection",
                "least-privilege rollback and approval planning",
            ],
            "official_docs": [
                "https://docs.oracle.com/en-us/iaas/Content/Identity/Concepts/policysyntax.htm",
                "https://docs.oracle.com/en-us/iaas/Content/Identity/Reference/policyreference.htm",
                "https://docs.oracle.com/iaas/Content/Identity/policyreference/policyreference_topic-Verbs.htm",
                "https://docs.oracle.com/en-us/iaas/Content/Identity/dynamicgroups/managingdynamicgroups.htm",
            ],
            "operations_body": textwrap.dedent("""\
                # OCI Live IAM Policy Compartment Guard Operations

                > Version note: OCI service behavior and tooling change over time. Verify exact command syntax, permissions, regional availability, and feature maturity against official OCI documentation before production use. Do not paste secrets or sensitive identifiers into commands, files, or chat.

                Use this reference for current, source-grounded service behavior and the hard review gates that the lean `SKILL.md` intentionally does not carry.

                ## What people get wrong

                - Approving policy names instead of policy statements.
                - Treating temporary broad access as harmless.
                - Ignoring parent-scope policies that still apply to child compartments.
                - Changing dynamic-group rules without checking resource-principal blast radius.

                ## Officially grounded service shape

                - Official OCI documentation defines policy statements as Allow subject to verb resource in location with optional conditions.
                - Official OCI documentation orders policy verbs from inspect to read to use to manage, with service-specific exceptions.
                - Official OCI documentation warns that broad subjects can include many principals; broad resource types can cover all resources in scope.
                - OCI API evidence through the user’s configured read-only OCI MCP shows policy listing is compartment-scoped and can filter by name and lifecycle state, but policy applicability requires reviewing individual statements.

                Documentation evidence proves documented OCI service behavior. OCI API evidence through the user's configured read-only OCI MCP can prove sampled API shape or observed configured-environment state. Neither proves broad tenancy posture, all-region availability, quota, or operational readiness.

                ## Non-negotiable design rules

                - Review statements, subject, verb, resource type, location, conditions, and dynamic-group matching rules.
                - Flag broad subjects, all-resources, tenancy-wide scope, and manage verbs as high risk until justified.
                - Capture current statements before write and require explicit approval and rollback plan.
                - Do not expose identity exports, group names tied to real users, sensitive identifiers, or customer data.

                ## Minimal safe implementation flow

                - Confirm requested access change, actor, scope, duration, owner, and rollback requirement.
                - Use official docs for policy syntax/verbs and sampled read-only evidence for policy list/API shape.
                - Compare proposed statements against least privilege and existing effective scope.
                - Return verdict, safer policy shape, blockers, rollback capture, and validation checks.

                ## High-risk assumptions to kill

                - “The policy name proves intent.”
                - “Manage at compartment scope is low risk.”
                - “Dynamic groups only affect one resource.”
                - “Delete and recreate is a safe rollback.”

                Those are lazy assumptions.

                ## Safe command/code verification targets

                - Review exact sanitized policy statements and dynamic-group matching rules.
                - Check policy lifecycle, compartment attachment, parent-scope effects, and broad-principal/resource patterns.
                - Map each requested operation to the least verb/resource type.
                - Validate rollback by restoring prior statements, not by memory.

                ## Safe verification targets

                - Scope is confirmed without exposing sensitive identifiers in chat or committed docs.
                - Required permissions are least-privilege and separated by read, use, manage, and destructive actions.
                - Current-state findings are labeled as sampled evidence, not broad proof.
                - Risky mutations have explicit approval, blast-radius review, rollback, and validation.
                - Official-source claims are linked to service docs and not overstated as live posture.

                ## When to push back

                - The user asks for broad manage access without a narrow operation.
                - The policy subject, scope, duration, or rollback is unclear.
                - The evidence includes unsanitized identity, group, principal, or customer data.
                """),
        },
        "permissions_body": textwrap.dedent("""\
            # OCI IAM policy for IAM policy compartment guard

            ## Identity model preference

            1. Named IAM-admin group scoped to an IAM-management compartment
            2. Dual-approval for tenancy-root policy changes (separate writer and approver)
            3. Never use `any-user` or `any-group` for policy management
            4. Tenancy-root policy changes require separate security-team sign-off

            ## Verb hierarchy reference

            ```
            inspect  = ListXxx APIs only. No resource content.
            read     = GetXxx + inspect. Can see resource details.
            use      = read + limited mutation (no create/terminate).
            manage   = full CRUD. Always scope to compartment, never tenancy for broad resources.
            ```

            ## Audit-only policy

            ```
            Allow group <iam-auditors> to inspect policies in tenancy
            Allow group <iam-auditors> to read policies in tenancy
            Allow group <iam-auditors> to inspect dynamic-groups in tenancy
            Allow group <iam-auditors> to read dynamic-groups in tenancy
            Allow group <iam-auditors> to inspect groups in tenancy
            Allow group <iam-auditors> to read users in tenancy
            ```

            ## Policy operator (compartment-scoped write, never tenancy root)

            ```
            Allow group <iam-operators> to manage policies in compartment <iam-compartment>
              where target.policy.name = /iam-managed-*/
            Allow group <iam-operators> to manage dynamic-groups in tenancy
              where target.dynamicGroup.name = /iam-managed-*/
            ```

            `dynamic-groups` are tenancy-scoped in OCI — they cannot be compartment-scoped.
            This is the minimum necessary `manage` at tenancy scope. The `where` name-pattern
            condition restricts which dynamic groups this role can create or modify, preventing
            privilege escalation through creation of an unrestricted dynamic group.

            **Critical syntax note**: OCI IAM uses **forward-slash regex pattern syntax** `= /pattern*/`
            for wildcard matching, **not** `= 'pattern-*'` (which is exact-string match for the
            literal `pattern-*`). Quoted-string equality in a `where` clause is a no-op security
            control if the operator can choose any name not matching the literal exact value.
            See [Oracle policy conditions docs](https://docs.oracle.com/en-us/iaas/Content/Identity/policysyntax/conditions.htm).

            ## Tag-condition for policy name pattern restriction

            ```
            Allow group <iam-operators> to manage policies in compartment <iam-compartment>
              where target.policy.name = /iam-managed-*/
            ```

            ## Tenancy-root admin (third tier — break-glass only)

            OCI policy-based IAM separates compartment-scoped operators from tenancy-root
            admins. The tenancy-root admin is a **break-glass** identity activated only for
            incidents that require touching tenancy-level policies (e.g., when an
            operator-managed policy would create a cycle or escalation path).

            ```
            Allow group <iam-tenancy-admins> to manage policies in tenancy
              where request.user.mfaTotpVerified = 'true'
            Allow group <iam-tenancy-admins> to manage groups in tenancy
              where target.group.name != 'Administrators'
            ```

            - MFA-TOTP gate enforced at policy-evaluation time (not just login).
            - Cannot modify the `Administrators` group from this role — that requires the
              bootstrap tenancy admin (no automation, no service principal).
            - Membership in `<iam-tenancy-admins>` should be empty by default; add only for
              the duration of an approved change window, then remove.

            ## Do not use

            ```
            # FORBIDDEN
            Allow any-group to manage policies in tenancy
            Allow group <iam-operators> to manage policies in tenancy
            Allow any-user to inspect all-resources in tenancy
            ```
        """),
        "preflight_body": textwrap.dedent("""\
            # IAM Policy Compartment — Preflight Commands

            ## 1. List all policies in target compartment

            ```bash
            oci iam policy list \\
              --compartment-id <COMPARTMENT_OCID> \\
              --all \\
              --query 'data[].{id:id, name:name, statements:statements}' \\
              --output json
            ```

            ## 2. Scan for any-user / any-group policies (red-flag detector)

            ```bash
            oci iam policy list \\
              --compartment-id <TENANCY_OCID> \\
              --all \\
              --query 'data[].statements[]' \\
              --output json | grep -i 'any-user\\|any-group'
            ```

            Zero results expected. Any hit is a required review item before proceeding.

            ## 3. List dynamic groups and current matching rules

            ```bash
            oci iam dynamic-group list \\
              --compartment-id <TENANCY_OCID> \\
              --all \\
              --query 'data[].{name:name, rule:"matching-rule", id:id}'
            ```

            ## 4. Review the specific policy to be changed

            ```bash
            oci iam policy get \\
              --policy-id <POLICY_OCID> \\
              --query 'data.{name:name, statements:statements, version:"version-date"}'
            ```

            ## 5. Export current statements as rollback backup (ALWAYS before write)

            ```bash
            oci iam policy get \\
              --policy-id <POLICY_OCID> \\
              --query 'data.statements' > /tmp/policy-backup-$(date +%Y%m%dT%H%M%S).json
            echo "Backup saved. Proceed only after confirming backup is complete."
            ```
        """),
        "rollback_body": textwrap.dedent("""\
            # IAM Policy Compartment — Rollback Playbook

            ## Restore previous policy statements

            ```bash
            # Read backup statements from file saved in preflight step
            PREV_STATEMENTS=$(cat /tmp/policy-backup-<TIMESTAMP>.json)

            oci iam policy update \\
              --policy-id <POLICY_OCID> \\
              --statements "${PREV_STATEMENTS}" \\
              --version-date $(date +%Y-%m-%d) \\
              --force
            ```

            ## Verify policy restored correctly

            ```bash
            oci iam policy get \\
              --policy-id <POLICY_OCID> \\
              --query 'data.{name:name, statements:statements, version:"version-date"}'
            ```

            ## Delete a newly-created incorrect policy immediately

            ```bash
            oci iam policy delete \\
              --policy-id <POLICY_OCID> \\
              --force
            ```

            WARNING: policy delete is **immediate and total** — all access granted by the policy
            is revoked the moment the delete completes. This can cause service outages if the policy
            granted runtime access to compute or database resources. Confirm blast radius before delete.

            ## Disable a dynamic group (remove matching rule to prevent new matches)

            ```bash
            oci iam dynamic-group update \\
              --dynamic-group-id <DG_OCID> \\
              --matching-rule "None {instance.id = 'ocid1.instance.oc1.PLACEHOLDER'}"
            ```

            This effectively empties the group without deleting it.
        """),
    },
    {
        "id": "oci-live-oke-rollout-guard",
        "name": "OCI Live OKE Rollout Guard",
        "summary": "Guard OKE deployment rollouts through DevOps Service pipeline approval stages with blue-green and canary evidence, and kubectl rollout pause or undo gate.",
        "focus": "Guard OCI Kubernetes Engine deployment rollouts through DevOps Service pipeline approval stages, enforcing blue-green or canary evidence, kubectl rollout health checks, and explicit undo or advance decision.",
        "response_shape": [
            "OKE cluster identity and DevOps pipeline confirmation",
            "Current rollout status and PDB health (kubectl rollout status + get pdb)",
            "DevOps pipeline stage and approval gate status",
            "Blue-green or canary traffic split evidence",
            "Approval status for advance, pause, or undo",
            "Proposed or executed rollout action",
            "Post-rollout pod health and service endpoint verification",
        ],
        "official_docs": [
            "https://docs.oracle.com/en-us/iaas/Content/ContEng/Concepts/contengoverview.htm",
            "https://docs.oracle.com/en-us/iaas/Content/ContEng/Tasks/update-node-pool.htm",
            "https://docs.oracle.com/en-us/iaas/Content/ContEng/Tasks/contengmodifyingnodepool.htm",
            "https://docs.oracle.com/en-us/iaas/Content/ContEng/Tasks/contengupgradingimageworkernode_topic-InPlace_Worker_Node_Upgrade_By_Cycling_and_Replacing_Nodes.htm",
        ],
        "security_notes": "Never advance an OKE rollout past an approval stage without rollout status and PDB health evidence. kubectl rollout undo is irreversible in the sense that the prior version may not be identical to the deployed artifact — confirm target revision before undo.",
        "skill": {
            "description": "Guard OCI OKE and DevOps deployment rollouts with approval-stage, canary, blue-green, workload health, rollback, and Kubernetes safety evidence before promotion or rollback.",
            "category": "delivery",
            "router": True,
            "uses": [
                "OKE rollout promotion or rollback decisions",
                "DevOps deployment approval-stage review",
                "canary and blue-green deployment safety checks",
                "Kubernetes workload health, PDB, and readiness-gate review",
                "post-rollout verification and rollback planning",
            ],
            "official_docs": [
                "https://docs.oracle.com/en-us/iaas/Content/devops/using/devops_overview.htm",
                "https://docs.oracle.com/en-us/iaas/Content/devops/using/deploy_oke.htm",
                "https://docs.oracle.com/en-us/iaas/Content/devops/using/bgoke_deploy.htm",
                "https://docs.oracle.com/en-us/iaas/Content/devops/using/canaryoke_deploy.htm",
                "https://docs.oracle.com/en-us/iaas/Content/ContEng/Concepts/contengoverview.htm",
            ],
            "operations_body": textwrap.dedent("""\
                # OCI Live OKE Rollout Guard Operations

                > Version note: OCI service behavior, catalog entries, and tooling change over time. Verify exact command syntax, permissions, regional availability, feature maturity, and catalog targets before production use. Do not paste secrets or sensitive identifiers into commands, files, or chat.

                Use this reference for current, source-grounded service behavior and the hard review gates that the lean `SKILL.md` intentionally does not carry.

                ## What people get wrong

                - Promoting because the deployment object succeeded while pods, PDBs, ingress, or metrics are unhealthy.
                - Treating canary or blue-green as safe without traffic-split and rollback evidence.
                - Running rollback without confirming target revision and artifact provenance.
                - Ignoring node capacity, image pull, secrets, network policy, and service health.

                ## Officially grounded service shape

                - Official OCI documentation describes DevOps as CI/CD for deployments to OCI platforms including OKE and supports blue-green and canary strategies.
                - Official OCI documentation describes OKE as managed Kubernetes infrastructure, but Kubernetes rollout health still depends on workload, node, network, and application evidence.
                - OCI API evidence through the user’s configured read-only OCI MCP shows cluster listing is compartment-scoped and can filter by lifecycle state and name.
                - OCI API evidence through the user’s configured read-only OCI MCP shows DevOps deployment listing can filter by compartment, project, pipeline, lifecycle state, display name, time, sorting, and pagination.

                Documentation evidence proves documented OCI service behavior. OCI API evidence through the user's configured read-only OCI MCP can prove sampled API shape or observed configured-environment state. Neither proves broad tenancy posture, all-region availability, quota, or operational readiness.

                ## Non-negotiable design rules

                - Separate DevOps control-plane status from Kubernetes workload health and application SLO evidence.
                - Require explicit approval before promote, rollback, resume, abort, or production traffic shift.
                - Validate readiness, liveness, PDBs, replicas, events, metrics, logs, ingress, backend health, and rollback revision.
                - Do not expose kubeconfigs, tokens, secrets, endpoint details, customer data, or sensitive identifiers.

                ## Minimal safe implementation flow

                - Confirm cluster, namespace, workload, pipeline, strategy, traffic path, and requested decision using sanitized labels.
                - Use official docs for DevOps/OKE behavior and sampled read-only evidence for API shape/current deployment state.
                - Assess canary/blue-green health, workload readiness, traffic routing, and rollback target.
                - Return verdict, blockers, approval state, safe next actions, and post-action validation checks.

                ## High-risk assumptions to kill

                - “Deployment SUCCEEDED means users are safe.”
                - “Canary passed because no one complained.”
                - “Rollout undo returns exactly to the previous production state.”
                - “Cluster ACTIVE means workload capacity is healthy.”

                Those are lazy assumptions.

                ## Safe command/code verification targets

                - Check cluster and deployment lifecycle without exposing identifiers.
                - Check pods, replicas, events, PDBs, services, ingress, metrics, logs, and backend health from sanitized evidence.
                - Confirm traffic split, artifact version, rollback revision, and approval gate.
                - Validate post-action SLOs and alert state before closing.

                ## Safe verification targets

                - Scope is confirmed without exposing sensitive identifiers in chat or committed docs.
                - Required permissions are least-privilege and separated by read, use, manage, and destructive actions.
                - Current-state findings are labeled as sampled evidence, not broad proof.
                - Risky mutations or live-guard dispatch have explicit approval, blast-radius review, rollback, and validation.
                - Official-source claims are linked to service docs and not overstated as live posture.

                ## When to push back

                - The user asks to promote or rollback without workload health evidence.
                - The rollback target or artifact provenance is unclear.
                - The evidence includes kubeconfig, tokens, secrets, endpoints, or customer data.
                """),
        },
        "permissions_body": textwrap.dedent("""\
            # OCI IAM policy for OKE rollout guard

            ## Identity model preference

            1. DevOps Service pipeline with explicit approval stage — human must approve before deploy
            2. OKE cluster RBAC (Kubernetes-native) for in-cluster operations, not IAM only
            3. Separate read-only and deploy-operator groups at compartment scope

            ## OKE cluster read (no deploy rights)

            ```
            Allow group <oke-auditors> to read clusters in compartment <prod-compartment>
            Allow group <oke-auditors> to read cluster-node-pools in compartment <prod-compartment>
            ```

            ## DevOps pipeline read + deployment use

            ```
            Allow group <oke-operators> to read devops-pipelines in compartment <prod-compartment>
            Allow group <oke-operators> to read devops-deployments in compartment <prod-compartment>
            Allow group <oke-operators> to use devops-deployments in compartment <prod-compartment>
            ```

            ## OKE admin for rollback (use, NOT manage — cannot delete clusters)

            ```
            Allow group <oke-admins> to use clusters in compartment <prod-compartment>
            Allow group <oke-admins> to manage cluster-node-pools in compartment <prod-compartment>
            ```

            ## DevOps service dynamic group (pipeline automation)

            ```
            Allow dynamic-group <devops-pipeline-runners> to use cluster in compartment <prod-compartment>
            Allow dynamic-group <devops-pipeline-runners> to manage cluster-node-pools in compartment <prod-compartment>
            ```

            `use cluster` (not `manage cluster`) for the pipeline dynamic group: `manage` grants
            cluster termination rights, which must never be automated. Node pool management
            (`manage cluster-node-pools`) covers rolling updates, scaling, and version upgrades
            without exposing cluster deletion.

            ## Service-principal policies (OKE + DevOps services)

            OCI is policy-based IAM: the OKE control plane and the DevOps pipeline service
            each need their own `Allow service ...` grants. Without these, node pool scaling
            and pipeline execution fail with `NotAuthorized` even when human operators are
            correctly scoped.

            ```
            Allow service OKE to manage cluster-node-pools in compartment <prod-compartment>
            Allow service OKE to use virtual-network-family in compartment <prod-compartment>
            Allow service OKE to manage instance-family in compartment <prod-compartment>
              where target.resource.tag.Operations.OkeManaged.value = 'true'

            Allow service devops to use ons-topics in compartment <prod-compartment>
            Allow service devops to manage repos in compartment <prod-compartment>
            Allow service devops to read secret-family in compartment <prod-compartment>
            ```

            The `OkeManaged = 'true'` tag condition prevents OKE from acting on instances
            that are not part of a managed node pool — an extra least-privilege guard on
            the service principal itself.

            ## Do not use

            ```
            # FORBIDDEN
            Allow group <oke-operators> to manage clusters in compartment prod
              # "manage" allows cluster termination — use "use" for operators
            Allow dynamic-group <all-instances> to manage all-resources in compartment prod
            ```

            ## Kubernetes RBAC (in-cluster)

            Bind the OKE operator's OCID to a namespace-scoped Role, not ClusterRole:

            ```yaml
            rules:
            - apiGroups: ["apps"]
              resources: ["deployments", "replicasets"]
              verbs: ["get", "list", "watch", "patch", "update"]
            - apiGroups: [""]
              resources: ["pods", "pods/log", "services"]
              verbs: ["get", "list", "watch"]
            - apiGroups: ["policy"]
              resources: ["poddisruptionbudgets"]
              verbs: ["get", "list"]
            ```
        """),
        "preflight_body": textwrap.dedent("""\
            # OKE Rollout — Preflight Commands

            ## 1. Confirm OKE cluster state

            ```bash
            oci ce cluster get \\
              --cluster-id <CLUSTER_OCID> \\
              --query 'data.{name:name, state:"lifecycle-state", version:"kubernetes-version", endpoint:endpoints}'
            ```

            ## 2. Check DevOps pipeline status

            ```bash
            oci devops deploy-pipeline get \\
              --pipeline-id <PIPELINE_OCID> \\
              --query 'data.{name:name, state:"lifecycle-state"}'

            # List deployment stages with types
            oci devops deploy-stage list \\
              --pipeline-id <PIPELINE_OCID> \\
              --query 'data.items[].{name:"display-name", type:"deploy-stage-type", id:id}'
            ```

            ## 3. Fetch kubeconfig and confirm context

            ```bash
            oci ce cluster create-kubeconfig \\
              --cluster-id <CLUSTER_OCID> \\
              --file $HOME/.kube/oci-prod-config \\
              --region <REGION> \\
              --token-version 2.0.0
            export KUBECONFIG=$HOME/.kube/oci-prod-config
            kubectl config current-context
            ```

            ## 4. Audit rollout strategy and PDB

            ```bash
            kubectl rollout status deployment/<DEPLOY_NAME> -n <NAMESPACE> --timeout=30s || true
            kubectl get pdb -n <NAMESPACE> -o wide
            kubectl describe deployment <DEPLOY_NAME> -n <NAMESPACE> | grep -A 5 "RollingUpdateStrategy"
            ```

            ## 5. Blue-green: confirm stable service selector before swap

            ```bash
            kubectl get svc <SERVICE_NAME> -n <NAMESPACE> \\
              -o jsonpath='{.spec.selector}' | python3 -m json.tool
            ```
        """),
        "rollback_body": textwrap.dedent("""\
            # OKE Rollout — Rollback Playbook

            ## Option 1: kubectl rollback (in-cluster, immediate)

            ```bash
            kubectl rollout undo deployment/<DEPLOY_NAME> -n <NAMESPACE>
            kubectl rollout status deployment/<DEPLOY_NAME> -n <NAMESPACE>
            ```

            ## Option 2: Blue-green — switch service selector back to stable

            ```bash
            kubectl patch service <SERVICE_NAME> -n <NAMESPACE> \\
              -p '{"spec":{"selector":{"version":"<STABLE_VERSION>"}}}'

            # Confirm traffic is on stable
            kubectl get svc <SERVICE_NAME> -n <NAMESPACE> -o jsonpath='{.spec.selector}'
            ```

            ## Option 3: OCI DevOps — re-run previous successful deployment

            ```bash
            # Find last successful deployment
            oci devops deployment list \\
              --pipeline-id <PIPELINE_OCID> \\
              --query 'data.items[?contains("lifecycle-state", `SUCCEEDED`)][0].id'

            oci devops deployment create-single-deploy-stage-deployment \\
              --deploy-pipeline-id <PIPELINE_OCID> \\
              --deploy-stage-id <STABLE_STAGE_OCID> \\
              --display-name "rollback-$(date +%Y%m%dT%H%M%S)"
            ```

            ## Option 4: Node pool scale-down (if node-level instability is the root cause)

            ```bash
            oci ce node-pool update \\
              --node-pool-id <NODE_POOL_OCID> \\
              --node-config-details '{"size": <PREVIOUS_SIZE>}'
            ```

            ## Verify

            ```bash
            kubectl get pods -n <NAMESPACE> -l app=<APP_LABEL>
            kubectl top pods -n <NAMESPACE>
            ```
        """),
    },
    {
        "id": "oci-live-autonomous-db-lifecycle-guard",
        "name": "OCI Live Autonomous DB Lifecycle Guard",
        "summary": "Guard Autonomous Database scale, start, stop, clone, and terminate operations with protection-tag check, wallet backup, and connection-string audit before any lifecycle mutation.",
        "focus": "Guard OCI Autonomous Database lifecycle operations (scale, start, stop, clone, terminate) by verifying protection tags, wallet and backup state, and connection-string impact before any mutation.",
        "response_shape": [
            "Autonomous Database identity and current lifecycle state",
            "Protection tag audit (defined tags and freeform tags for deletion guard)",
            "Backup inventory and most recent completed backup timestamp",
            "Connection string and consumer group impact assessment",
            "Approval status for the requested lifecycle operation",
            "Proposed or executed lifecycle action",
            "Post-operation state verification and open risks (non-reversible operations listed)",
        ],
        "official_docs": [
            "https://docs.oracle.com/en-us/iaas/autonomous-database/doc/start-stop-and-restart-dedicated-adb1.html",
            "https://docs.oracle.com/iaas/autonomous-database-serverless/doc/backup-restore-notes.html",
            "https://docs.oracle.com/en-us/iaas/autonomous-database-serverless/doc/backup-intro.html",
        ],
        "security_notes": "ADB termination is permanent — the database and all backups are deleted. Always verify protection tags before any terminate operation. ADB storage scale-up cannot be reversed. Termination blocked by defined-tag protection requires explicit tag removal approval.",
        "skill": {
            "description": "Guard Autonomous Database lifecycle changes such as scale, start, stop, clone, restore, wallet-impacting changes, and termination with backup, dependency, protection, approval, and rollback evidence.",
            "category": "data",
            "router": False,
            "uses": [
                "Autonomous Database scale, start, stop, clone, restore, or termination review",
                "backup, protection, wallet, and connection-impact checks",
                "lifecycle-state and Data Guard readiness triage",
                "production change approval for Autonomous Database operations",
                "rollback and post-change validation planning",
            ],
            "official_docs": [
                "https://docs.oracle.com/en-us/iaas/autonomous-database-serverless/doc/scale-autonomous-database.html",
                "https://docs.oracle.com/en-us/iaas/autonomous-database-serverless/doc/start-stop-autonomous-database.html",
                "https://docs.oracle.com/en-us/iaas/autonomous-database-serverless/doc/autonomous-clone.html",
                "https://docs.oracle.com/en-us/iaas/autonomous-database-serverless/doc/backup-recovery-autonomous.html",
            ],
            "operations_body": textwrap.dedent("""\
                # OCI Live Autonomous DB Lifecycle Guard Operations

                > Version note: OCI service behavior and tooling change over time. Verify exact command syntax, permissions, regional availability, and feature maturity against official OCI documentation before production use. Do not paste secrets or sensitive identifiers into commands, files, or chat.

                Use this reference for current, source-grounded service behavior and the hard review gates that the lean `SKILL.md` intentionally does not carry.

                ## What people get wrong

                - Stopping or scaling production without connection, batch, backup, and dependency evidence.
                - Treating AVAILABLE as proof the application can tolerate a lifecycle action.
                - Assuming storage scale, clone, restore, or termination has a clean rollback.
                - Ignoring wallet, connection-string, Data Guard, and backup-recency impact.

                ## Officially grounded service shape

                - Official OCI documentation describes Autonomous Database lifecycle operations including scaling, start/stop, cloning, backup, and recovery, but documentation does not prove a target database is safe to mutate.
                - OCI API evidence through the user’s configured read-only OCI MCP shows Autonomous Database listing is compartment-scoped and can filter by infrastructure type, lifecycle state, workload, version, free tier, display name, refreshable clone, Data Guard, and resource-pool fields. Treat this as API-shape evidence, not mutation approval.

                Documentation evidence proves documented OCI service behavior. OCI API evidence through the user's configured read-only OCI MCP can prove sampled API shape or observed configured-environment state. Neither proves broad tenancy posture, all-region availability, quota, or operational readiness.

                ## Non-negotiable design rules

                - Separate lifecycle state, backup state, application dependency, wallet/connectivity, Data Guard, and protection evidence.
                - Require explicit approval before scale, start, stop, clone, restore, refresh, or termination.
                - Treat termination, restore, and irreversible capacity changes as blocked until owner, backup, rollback, and validation are proven.
                - Do not expose database names, endpoints, wallets, credentials, customer data, or sensitive identifiers.

                ## Minimal safe implementation flow

                - Confirm target database, operation, criticality, owner, maintenance window, and rollback expectation using sanitized references.
                - Use official docs for lifecycle semantics and sampled read-only evidence for current lifecycle/API shape.
                - Check dependencies, backup/restore, connection impact, and protection controls before approval.
                - Return verdict, blockers, approval state, rollback posture, and post-change checks.

                ## High-risk assumptions to kill

                - “AVAILABLE means safe to change.”
                - “A backup exists and is restorable.”
                - “Clone or restore has no downstream impact.”
                - “Stopping a database only affects the database team.”

                Those are lazy assumptions.

                ## Safe command/code verification targets

                - List target database lifecycle and configuration without exposing identifiers.
                - Check backup recency, restore path, Data Guard state, wallet/connection impact, and dependent workload windows.
                - Capture pre-change state and owner approval before mutation.
                - Validate application connectivity, performance, backups, and alerts after change.

                ## Safe verification targets

                - Scope is confirmed without exposing sensitive identifiers in chat or committed docs.
                - Required permissions are least-privilege and separated by read, use, manage, and destructive actions.
                - Current-state findings are labeled as sampled evidence, not broad proof.
                - Risky mutations have explicit approval, blast-radius review, rollback, and validation.
                - Official-source claims are linked to service docs and not overstated as live posture.

                ## When to push back

                - The user asks to terminate, restore, stop, or scale without owner approval and rollback evidence.
                - The backup or dependency evidence is missing.
                - The request includes wallet, endpoint, credential, or customer data.
                """),
        },
        "permissions_body": textwrap.dedent("""\
            # OCI IAM policy for Autonomous DB lifecycle guard

            ## Identity model preference

            1. Separate groups for readers, operators (start/stop/scale), and admins (clone/terminate)
            2. `use` verb for operators — prevents terminate and clone
            3. `manage` with tag condition for admins — allows terminate only when protection tag is absent
            4. Defined-tag namespace for protection tagging (use a protected namespace, not freeform)

            ## Baseline read (no mutation)

            ```
            Allow group <adb-auditors> to inspect autonomous-databases in compartment <prod-db-compartment>
            Allow group <adb-auditors> to read autonomous-databases in compartment <prod-db-compartment>
            Allow group <adb-auditors> to read autonomous-database-backups in compartment <prod-db-compartment>
            ```

            ## Operations — start, stop, scale (use verb, no terminate/clone)

            ```
            Allow group <adb-operators> to use autonomous-databases in compartment <prod-db-compartment>
            ```

            With `use` the operator can: start, stop, scale CPU/storage, generate wallet.
            The operator CANNOT: terminate, clone to new, change network-access type.

            ## Admin — clone and terminate (manage + tag condition)

            ```
            Allow group <adb-admins> to manage autonomous-databases in compartment <prod-db-compartment>
              where target.resource.tag.Operations.Lifecycle.value != 'protected'
            ```

            Tag condition: `manage` verbs only succeed if the ADB's defined tag
            `Operations.Lifecycle` is NOT set to `protected`. Set this tag on all production ADBs
            in a protected tag namespace (so only tag-namespace admins can remove it).

            > **IRREVERSIBILITY WARNING — read before granting `manage`:**
            >
            > - **Termination** is permanent. OCI does not recover terminated ADB instances.
            >   The 60-day automatic backup retention window expires; after that, no recovery path exists.
            > - **Storage scale-up** (`ocpuCount` or `dataStorageSizeInTBs` increase) cannot be reversed.
            >   You can scale CPU down, but storage can only grow — never shrink.
            > - Both operations must require dual-sign-off and a confirmed maintenance window
            >   before this role is used. The tag-condition gate is a necessary but insufficient control.

            ## Do not use

            ```
            # FORBIDDEN
            Allow group <adb-operators> to manage autonomous-databases in tenancy
            Allow any-user to use autonomous-databases in compartment prod-db
            ```
        """),
        "preflight_body": textwrap.dedent("""\
            # Autonomous DB Lifecycle — Preflight Commands

            ## 1. Get ADB state and confirm target

            ```bash
            oci db autonomous-database get \\
              --autonomous-database-id <ADB_OCID> \\
              --query 'data.{name:"display-name", state:"lifecycle-state", cpu:"cpu-core-count", storage:"data-storage-size-in-tbs", version:"db-version", workload:"db-workload"}'
            ```

            ## 2. Audit protection tags (CRITICAL — check before any lifecycle op)

            ```bash
            oci db autonomous-database get \\
              --autonomous-database-id <ADB_OCID> \\
              --query 'data.{definedTags:"defined-tags", freeformTags:"freeform-tags"}'
            ```

            Stop if `Operations.Lifecycle = protected` is set on a defined-tag namespace.
            Do not proceed with terminate or clone without explicit tag-removal approval.

            ## 3. Confirm recent backup exists

            ```bash
            oci db autonomous-database-backup list \\
              --autonomous-database-id <ADB_OCID> \\
              --all \\
              --query 'data[0:5].{id:id, type:type, state:"lifecycle-state", ended:"time-ended"}' \\
              --output table
            ```

            Fail-fast if no ACTIVE backup exists within RPO window before scale or stop operations.

            ## 4. Audit connection strings and consumer groups

            ```bash
            oci db autonomous-database get \\
              --autonomous-database-id <ADB_OCID> \\
              --query 'data."connection-strings".{high:high, medium:medium, low:low}'
            ```

            ## 5. Check data guard and APEX linkage (termination blockers)

            ```bash
            oci db autonomous-database get \\
              --autonomous-database-id <ADB_OCID> \\
              --query 'data.{dataGuard:"is-data-guard-enabled", autoScaling:"is-auto-scaling-enabled", apex:"apex-details"}'
            ```
        """),
        "rollback_body": textwrap.dedent("""\
            # Autonomous DB Lifecycle — Rollback Playbook

            ## Start a stopped ADB (fastest recovery from accidental stop)

            ```bash
            oci db autonomous-database start \\
              --autonomous-database-id <ADB_OCID>

            # Wait for AVAILABLE state
            oci db autonomous-database get \\
              --autonomous-database-id <ADB_OCID> \\
              --query 'data."lifecycle-state"'
            ```

            ## Scale CPU back to previous count (scale-down is supported)

            ```bash
            oci db autonomous-database update \\
              --autonomous-database-id <ADB_OCID> \\
              --cpu-core-count <PREVIOUS_CPU_COUNT>
            ```

            WARNING: **Storage scale-up cannot be reversed on ADB.** Verify storage size before
            scaling up — there is no reduce path once committed.

            ## Restore from backup after data-level issue

            ```bash
            # Point-in-time recovery
            oci db autonomous-database restore \\
              --autonomous-database-id <ADB_OCID> \\
              --timestamp "2026-04-29T10:00:00.000Z"
            ```

            ## Clone-to-new for investigation (non-destructive)

            ```bash
            oci db autonomous-database create-from-clone \\
              --compartment-id <COMPARTMENT_OCID> \\
              --db-name "<CLONE_NAME>" \\
              --source-id <ADB_OCID> \\
              --clone-type FULL
            ```

            ## CANNOT ROLL BACK

            - **Terminated ADB**: database and all backups are permanently deleted.
              No OCI Support recovery path exists.
            - **Storage scale-up**: ADB storage can only grow, never shrink.
            - **Prevention**: always verify `Operations.Lifecycle = protected` tag is set on prod ADBs.
        """),
    },
    {
        "id": "oci-live-vault-key-destruction-guard",
        "name": "OCI Live Vault Key Destruction Guard",
        "summary": "Guard OCI Vault master encryption key scheduled-deletion and HSM key rotation, refusing deletion without reviewing data associations and confirming the destruction window.",
        "focus": "Guard OCI Vault master encryption key scheduled-deletion and HSM rotation by auditing all data associations, key-usage references, and confirming the deletion window before any destruction scheduling.",
        "response_shape": [
            "Vault and key identity confirmation (protection mode: HSM vs SOFTWARE)",
            "Key version inventory and current active version",
            "Data association audit (resources encrypted by this key version)",
            "Deletion window confirmation (minimum 7 days, default 30 days)",
            "Approval status for key rotation or deletion scheduling",
            "Proposed or executed vault key action",
            "Post-action state and irreversibility warning (point-of-no-return explicitly stated)",
        ],
        "official_docs": [
            "https://docs.oracle.com/en-us/iaas/Content/KeyManagement/Tasks/managingkeys_topic-To_delete_a_key.htm",
            "https://docs.oracle.com/en-us/iaas/Content/KeyManagement/Tasks/managingvaults_topic-To_delete_a_vault.htm",
            "https://docs.oracle.com/en-us/iaas/Content/KeyManagement/Concepts/keyoverview.htm",
        ],
        "security_notes": "After the scheduled deletion window expires, HSM-backed keys are cryptographically wiped. All data encrypted exclusively by that key version is permanently unrecoverable. Recovery SLA from OCI Support: NONE. Always use a 30-day window and audit data associations before scheduling.",
        "skill": {
            "description": "Guard OCI Vault key deletion, cancellation, disablement, rotation, and HSM/software key lifecycle decisions with usage, dependency, waiting-window, backup, and recovery-limit evidence.",
            "category": "security",
            "router": True,
            "uses": [
                "Vault key scheduled-deletion review",
                "scheduled key deletion cancellation review",
                "key rotation and key-version lifecycle planning",
                "data association and encrypted-resource dependency audit",
                "HSM/software/external key protection-mode risk review",
            ],
            "official_docs": [
                "https://docs.oracle.com/en-us/iaas/Content/KeyManagement/Concepts/keyoverview.htm",
                "https://docs.oracle.com/en-us/iaas/Content/KeyManagement/Tasks/managingkeys_topic-To_delete_a_key.htm",
                "https://docs.oracle.com/en-us/iaas/Content/KeyManagement/Tasks/managingvaults_topic-To_delete_a_vault.htm",
                "https://docs.oracle.com/en-us/iaas/Content/KeyManagement/Tasks/rotatingkeys.htm",
            ],
            "operations_body": textwrap.dedent("""\
                # OCI Live Vault Key Destruction Guard Operations

                > Version note: OCI service behavior, catalog entries, and tooling change over time. Verify exact command syntax, permissions, regional availability, feature maturity, and catalog targets before production use. Do not paste secrets or sensitive identifiers into commands, files, or chat.

                Use this reference for current, source-grounded service behavior and the hard review gates that the lean `SKILL.md` intentionally does not carry.

                ## What people get wrong

                - Deleting a key before proving every encrypted dependency is gone or rekeyed.
                - Assuming key deletion is reversible after the waiting period.
                - Rotating keys without validating consumers and older key-version dependencies.
                - Ignoring vault replication and regional blast radius.

                ## Officially grounded service shape

                - Official OCI documentation says deleting a key is destructive and can make data encrypted with that key inaccessible; OCI requires scheduling deletion with a waiting period.
                - Official OCI documentation says the key deletion wait period defaults to 30 days and can be shortened to a minimum of 7 days.
                - Official OCI documentation recommends backing up a key before scheduling deletion and using service log data to analyze key usage.
                - OCI API evidence through the user’s configured read-only OCI MCP shows key listing is compartment/vault scoped, requires a management endpoint, and can filter by protection mode, algorithm, length, curve, sorting, and pagination.
                - OCI API evidence through the user’s configured read-only OCI MCP shows schedule deletion sets lifecycle to pending deletion and cancel deletion restores the key lifecycle state.

                Documentation evidence proves documented OCI service behavior. OCI API evidence through the user's configured read-only OCI MCP can prove sampled API shape or observed configured-environment state. Neither proves broad tenancy posture, all-region availability, quota, or operational readiness.

                ## Non-negotiable design rules

                - Separate disable, rotate, schedule deletion, cancel deletion, vault deletion, and encrypted-data recovery evidence.
                - Require explicit owner and security approval before scheduling deletion or destructive key lifecycle actions.
                - Prefer disablement, dependency audit, backup, and maximum waiting window before deletion.
                - Do not expose key identifiers, vault endpoints, encrypted payloads, secrets, customer data, or sensitive identifiers.

                ## Minimal safe implementation flow

                - Confirm key/vault scope, operation, protection mode, encrypted-resource dependencies, owner, and compliance driver.
                - Use official docs for key lifecycle behavior and sampled read-only evidence for API shape/current lifecycle state.
                - Audit usage logs, associated resources, backups, replication, and cancellation window.
                - Return verdict, blockers, deletion-window stance, cancellation plan, and verification checks.

                ## High-risk assumptions to kill

                - “No recent usage means safe to delete.”
                - “Rotation removes dependency on old key versions.”
                - “Scheduled deletion can always be cancelled later.”
                - “Deleting a replicated vault/key only affects one location.”

                Those are lazy assumptions.

                ## Safe command/code verification targets

                - Check key lifecycle, protection mode, vault/replication context, and usage evidence without exposing identifiers.
                - Validate encrypted resources have been rekeyed, retired, or proven disposable.
                - Confirm backup/restore eligibility and cancellation window.
                - Capture explicit approval and post-action monitoring.

                ## Safe verification targets

                - Scope is confirmed without exposing sensitive identifiers in chat or committed docs.
                - Required permissions are least-privilege and separated by read, use, manage, and destructive actions.
                - Current-state findings are labeled as sampled evidence, not broad proof.
                - Risky mutations or live-guard dispatch have explicit approval, blast-radius review, rollback, and validation.
                - Official-source claims are linked to service docs and not overstated as live posture.

                ## When to push back

                - The user asks to delete a key without dependency and backup evidence.
                - The proposed deletion window is shorter than needed for audit and cancellation.
                - The evidence includes vault endpoints, key identifiers, secrets, or customer data.
                """),
        },
        "permissions_body": textwrap.dedent("""\
            # OCI IAM policy for Vault key destruction guard

            ## Identity model preference

            1. Separate groups for key auditors, key rotation operators, and key destruction admins
            2. `use` verb for rotation operators — creates new key versions, cannot schedule deletion
            3. `manage` for key destruction admins, restricted by tag condition (deletable tag required)
            4. Dual-control: key deletion requires a second approver group confirmation

            ## Key audit policy (read only, no mutation)

            ```
            Allow group <vault-auditors> to inspect vaults in compartment <prod-vault-compartment>
            Allow group <vault-auditors> to read vaults in compartment <prod-vault-compartment>
            Allow group <vault-auditors> to read keys in compartment <prod-vault-compartment>
            Allow group <vault-auditors> to inspect key-versions in compartment <prod-vault-compartment>
            ```

            ## Key rotation (use verb — new versions only, no deletion scheduling)

            ```
            Allow group <vault-key-operators> to use keys in compartment <prod-vault-compartment>
            Allow group <vault-key-operators> to use key-delegate in compartment <prod-vault-compartment>
            ```

            With `use` the operator can: create new key versions, enable/disable key versions.
            The operator CANNOT: schedule key deletion, delete the key, import key material.

            ## Key destruction (manage + tag condition — only for approved-deletable keys)

            ```
            Allow group <vault-key-admins> to manage keys in compartment <prod-vault-compartment>
              where target.resource.tag.Lifecycle.Deletable.value = 'approved'
            ```

            The `Lifecycle.Deletable = approved` tag must be set in a protected tag namespace.
            Production keys should never have this tag set unless they are actively being retired.

            ## CRITICAL timing note

            ```
            Minimum deletion window: 7 days
            Recommended deletion window: 30 days
            Cancel deadline: any time BEFORE time-of-deletion passes
            After deletion: PERMANENT. No recovery. No OCI Support escalation path.
            ```

            ## Do not use

            ```
            # FORBIDDEN
            Allow group <vault-operators> to manage all-resources in compartment prod-vault
            Allow any-user to manage keys in tenancy
            ```
        """),
        "preflight_body": textwrap.dedent("""\
            # Vault Key Destruction — Preflight Commands

            ## 1. Get key metadata and protection mode

            ```bash
            oci kms management key get \\
              --key-id <KEY_OCID> \\
              --endpoint <VAULT_MANAGEMENT_ENDPOINT> \\
              --query 'data.{name:"display-name", state:"lifecycle-state", protection:"protection-mode", algo:"key-shape".algorithm, scheduledDeletion:"time-of-deletion"}'
            ```

            **STOP** if `protection-mode = HSM` — HSM key destruction is irreversible.
            SOFTWARE keys can be re-imported; HSM keys cannot be recovered after destruction.

            ## 2. List all key versions (identify active and retired)

            ```bash
            oci kms management key-version list \\
              --key-id <KEY_OCID> \\
              --endpoint <VAULT_MANAGEMENT_ENDPOINT> \\
              --all \\
              --query 'data[].{version:"key-version-id", state:"lifecycle-state", created:"time-created"}' \\
              --output table
            ```

            ## 3. Audit data associations (resources encrypted by this key)

            ```bash
            # Note: OCI does not always provide a complete list via API.
            # Supplement with a resource search:
            oci resource search search-resources \\
              --query-text 'query all resources where freeformTags.EncryptionKeyId = '"'"'<KEY_OCID>'"'"'' \\
              --query 'data.items[].{type:"resource-type", name:"display-name", compartment:"compartment-id"}'
            ```

            If the association list is incomplete, perform a manual audit via tags before proceeding.

            ## 4. Check vault type (Virtual Private vs Shared HSM)

            ```bash
            oci kms vault get \\
              --vault-id <VAULT_OCID> \\
              --query 'data.{type:"vault-type", state:"lifecycle-state", endpoint:"management-endpoint"}'
            ```

            ## 5. Confirm the Lifecycle.Deletable tag is set (required by our IAM policy)

            ```bash
            oci kms management key get \\
              --key-id <KEY_OCID> \\
              --endpoint <VAULT_MANAGEMENT_ENDPOINT> \\
              --query 'data."defined-tags"'
            ```
        """),
        "rollback_body": textwrap.dedent("""\
            # Vault Key Destruction — Rollback Playbook

            ## Cancel a scheduled key deletion (before time-of-deletion)

            ```bash
            oci kms management key cancel-key-deletion \\
              --key-id <KEY_OCID> \\
              --endpoint <VAULT_MANAGEMENT_ENDPOINT>

            # Verify cancellation
            oci kms management key get \\
              --key-id <KEY_OCID> \\
              --endpoint <VAULT_MANAGEMENT_ENDPOINT> \\
              --query 'data.{state:"lifecycle-state", scheduledDeletion:"time-of-deletion"}'
            ```

            ## Re-enable the key after cancellation

            ```bash
            oci kms management key enable \\
              --key-id <KEY_OCID> \\
              --endpoint <VAULT_MANAGEMENT_ENDPOINT>
            ```

            ## Rotate to a new key version (non-destructive — old version remains available for decrypt)

            ```bash
            oci kms management key create-key-version \\
              --key-id <KEY_OCID> \\
              --endpoint <VAULT_MANAGEMENT_ENDPOINT>
            ```

            Old key versions remain ENABLED until explicitly disabled, allowing decryption of
            data encrypted by prior versions. This is the safe rotation pattern.

            ## POINT OF NO RETURN

            After `time-of-deletion` passes:

            - HSM key: cryptographic material is wiped from the HSM. **Permanent. No recovery.**
            - All data encrypted exclusively by this key version is **unrecoverable**.
            - OCI Support Recovery SLA: **NONE**.
            - Immediate escalation: open a P1 SR with OCI Support the moment accidental deletion is suspected.

            Prevention checklist before scheduling deletion:
            - [ ] All data encrypted by this key has been re-encrypted with the new key version
            - [ ] All services using this key version have been updated to the new version
            - [ ] A 30-day (not 7-day) deletion window was selected
            - [ ] A second approver has confirmed the data-association audit
        """),
    },
    {
        "id": "oci-live-cost-budget-runaway-guard",
        "name": "OCI Live Cost Budget Runaway Guard",
        "summary": "Gate OCI budget rule mutations, cost-tracking tag changes, and GPU or HPC shape provisioning against compartment spend limits before any cost-impacting mutation.",
        "focus": "Gate OCI budget rule mutations, cost-tracking tag changes, and GPU/HPC shape provisioning (BM.GPU4.8, A100, BM.HPC2.36) against compartment spend limits and approved quotas.",
        "response_shape": [
            "Tenancy and compartment identity confirmation",
            "Active budget inventory and current spend vs threshold (oci budgets budget list)",
            "GPU/HPC shape quota usage and running instance inventory",
            "Cost-tracking tag namespace audit",
            "Approval status for budget change or GPU/HPC provisioning",
            "Proposed or executed cost-governance action",
            "Post-change budget alert confirmation and monitoring state",
        ],
        "official_docs": [
            "https://docs.oracle.com/iaas/Content/Billing/Concepts/budgetsoverview.htm",
            "https://docs.oracle.com/en-us/iaas/Content/Billing/Concepts/costmanagementoverview.htm",
            "https://docs.oracle.com/en-us/iaas/Content/Billing/Tasks/list-cost-usage-report.htm",
            "https://docs.oracle.com/en-us/iaas/Content/CloudAdvisor/Concepts/recommendations-costmanagement.htm",
        ],
        "security_notes": "GPU/HPC shapes (BM.GPU4.8, A100, BM.HPC2.36) can generate six-figure monthly costs when left running. Never approve quota increases or budget threshold raises without explicit financial-authority approval. Emergency stop requires Compute operator rights — escalate if not held.",
        "skill": {
            "description": "Gate OCI budget, alert, quota, and high-cost compute actions with spend evidence, owner approval, financial authority, rollback, and emergency stop boundaries.",
            "category": "finops",
            "router": False,
            "uses": [
                "budget and alert threshold mutation review",
                "runaway spend triage and emergency containment",
                "GPU, HPC, or expensive shape provisioning review",
                "quota or limit change review for costly resources",
                "budget, usage, tag, and owner evidence checks",
            ],
            "official_docs": [
                "https://docs.oracle.com/iaas/Content/Billing/Concepts/budgetsoverview.htm",
                "https://docs.oracle.com/en-us/iaas/Content/Billing/Tasks/managingbudgets.htm",
                "https://docs.oracle.com/iaas/Content/Billing/Tasks/managingalertrules.htm",
                "https://docs.oracle.com/en-us/iaas/Content/General/Concepts/resourcequotas.htm",
            ],
            "operations_body": textwrap.dedent("""\
                # OCI Live Cost Budget Runaway Guard Operations

                > Version note: OCI service behavior and tooling change over time. Verify exact command syntax, permissions, regional availability, and feature maturity against official OCI documentation before production use. Do not paste secrets or sensitive identifiers into commands, files, or chat.

                Use this reference for current, source-grounded service behavior and the hard review gates that the lean `SKILL.md` intentionally does not carry.

                ## What people get wrong

                - Raising budget thresholds to silence alerts instead of investigating spend.
                - Treating budgets as hard quota enforcement.
                - Approving expensive shapes without owner, duration, quota, and shutdown evidence.
                - Stopping resources blindly without business criticality and rollback checks.

                ## Officially grounded service shape

                - Official OCI documentation describes budgets as soft spending controls with alert rules; they are not hard enforcement of spend.
                - Official OCI documentation says budget alerts can be based on percentage or absolute amount and actual or forecast spending.
                - OCI API evidence through the user’s configured read-only OCI MCP shows budget listing is compartment-scoped and can filter by lifecycle state, display name, target type, sorting, and pagination.
                - OCI API evidence through the user’s configured read-only OCI MCP shows summarized usage requests require tenant scope, time window, granularity, query type, grouping, tags, filters, and pagination. Treat that as API-shape evidence, not spend truth unless current state is sampled.

                Documentation evidence proves documented OCI service behavior. OCI API evidence through the user's configured read-only OCI MCP can prove sampled API shape or observed configured-environment state. Neither proves broad tenancy posture, all-region availability, quota, or operational readiness.

                ## Non-negotiable design rules

                - Separate budget alerts, quotas, usage, forecasts, resource inventory, and owner approval.
                - Require financial authority before raising thresholds, increasing quotas, or provisioning high-cost resources.
                - For emergency containment, prefer reversible stop/scale actions and preserve evidence before deletion.
                - Do not expose billing exports, resource names, customer data, or sensitive business identifiers.

                ## Minimal safe implementation flow

                - Confirm time window, scope, service, owner, cost signal, and requested action.
                - Use official docs for budget/quota behavior and sampled read-only evidence for usage or budget API shape.
                - Classify actions as observe, alert, stop, scale, quota, or budget mutation.
                - Return financial risk, blocker list, emergency safe actions, approvals, and verification plan.

                ## High-risk assumptions to kill

                - “Budget alerts prevent overspend.”
                - “Forecasted cost is exact.”
                - “Expensive equals waste.”
                - “Stopping the biggest item is always safe.”

                Those are lazy assumptions.

                ## Safe command/code verification targets

                - Check usage by service, region, tag, compartment, SKU, and resource for the confirmed window.
                - Check budget target type, alert rules, recipients, lifecycle state, and threshold basis.
                - Validate quota and high-cost shape requests against owner, duration, and shutdown automation.
                - Confirm emergency actions are reversible and approved.

                ## Safe verification targets

                - Scope is confirmed without exposing sensitive identifiers in chat or committed docs.
                - Required permissions are least-privilege and separated by read, use, manage, and destructive actions.
                - Current-state findings are labeled as sampled evidence, not broad proof.
                - Risky mutations have explicit approval, blast-radius review, rollback, and validation.
                - Official-source claims are linked to service docs and not overstated as live posture.

                ## When to push back

                - The user asks to raise thresholds or quotas without financial authority.
                - The request treats alert noise as the problem instead of spend cause.
                - Emergency stop/delete would affect unknown production dependencies.
                """),
        },
        "permissions_body": textwrap.dedent("""\
            # OCI IAM policy for cost budget runaway guard

            ## Identity model preference

            1. Named cost-governance group with tenancy-scoped budget management
            2. Separate cost-auditors (inspect/read only) from cost-admins (manage)
            3. GPU provisioning gates via compartment quota policies — not IAM `manage`
            4. Never grant `manage compute-instances in tenancy` to the cost-guard role

            ## Budget read (audit, no mutation)

            ```
            Allow group <cost-auditors> to inspect usage-budgets in tenancy
            Allow group <cost-auditors> to read usage-budgets in tenancy
            Allow group <cost-auditors> to inspect costs in tenancy
            Allow group <cost-auditors> to read costs in tenancy
            ```

            ## Budget write (manage — budgets are tenancy-scoped resources)

            ```
            Allow group <cost-admins> to manage usage-budgets in tenancy
            ```

            ## Quota inspection and resource search

            ```
            Allow group <cost-admins> to inspect quota in tenancy
            Allow group <cost-admins> to read quota in tenancy
            Allow group <cost-admins> to use resource-search in tenancy
            ```

            ## Cost operators (middle tier — adjust budgets, cannot delete)

            OCI policy-based IAM supports tier separation by verb. Cost operators can
            re-tune budget thresholds and notification rules without holding `manage`
            delete rights:

            ```
            Allow group <cost-operators> to use usage-budgets in tenancy
            Allow group <cost-operators> to read costs in tenancy
            Allow group <cost-operators> to use ons-topics in compartment <cost-alerts-compartment>
            ```

            `use usage-budgets` permits update + alert rule changes; it does NOT permit
            budget creation or deletion — those remain with `<cost-admins>`.

            ## Cost-tracking tag namespace management

            ```
            Allow group <cost-admins> to manage tag-namespaces in compartment <cost-tracking-compartment>
            Allow group <cost-admins> to use tag-namespaces in tenancy
            ```

            ## GPU/HPC shape gate via compartment quota (strongest control)

            Set a compartment-level quota to prevent GPU provisioning without explicit increase:

            ```
            set compute-core-count quota gpu-vm-count to 0 in compartment <default-compute>
            ```

            This physically prevents any GPU shape from being provisioned without a quota
            increase request — a harder gate than IAM deny policies.

            ## Do not use

            ```
            # FORBIDDEN
            # Allow group <cost-admins> to manage all-resources in tenancy  ← FORBIDDEN
            Allow any-group to manage compute-instances in tenancy
            Allow group <cost-admins> to manage compute-instances in tenancy
              # Cost guard should not have VM create/stop rights — escalate to compute operator
            ```
        """),
        "preflight_body": textwrap.dedent("""\
            # Cost Budget Runaway — Preflight Commands

            ## 1. List all budgets and current utilization

            ```bash
            oci budgets budget list \\
              --compartment-id <TENANCY_OCID> \\
              --all \\
              --query 'data[].{name:"display-name", amount:amount, spent:"actual-spend", forecast:"forecasted-spend", reset:"reset-period"}' \\
              --output table
            ```

            ## 2. Check compute GPU/HPC service limits

            ```bash
            oci limits value list \\
              --compartment-id <TENANCY_OCID> \\
              --service-name compute \\
              --all \\
              --query 'data[?contains(name, `gpu`) || contains(name, `hpc`)].{name:name, value:value, scope:"scope-type"}' \\
              --output table
            ```

            ## 3. Search for running GPU/HPC instances across tenancy

            ```bash
            oci resource search search-resources \\
              --query-text 'query instance resources where
                (shape = '"'"'BM.GPU4.8'"'"' ||
                 shape = '"'"'VM.GPU3.1'"'"' ||
                 shape = '"'"'BM.HPC2.36'"'"' ||
                 shape = '"'"'BM.GPU.H100.8'"'"') &&
                lifecycleState = '"'"'RUNNING'"'"'' \\
              --query 'data.items[].{id:"identifier", name:"display-name", compartment:"compartment-id"}'
            ```

            ## 4. Audit cost-tracking tag namespaces

            ```bash
            oci iam tag-namespace list \\
              --compartment-id <TENANCY_OCID> \\
              --all \\
              --query 'data[].{name:name, state:"lifecycle-state", isRetired:"is-retired"}' \\
              --output table
            ```

            ## 5. Check active budget alerts

            ```bash
            oci budgets alert list \\
              --compartment-id <TENANCY_OCID> \\
              --all \\
              --query 'data[].{budgetId:"budget-id", threshold:threshold, triggered:"time-first-triggered"}'
            ```
        """),
        "rollback_body": textwrap.dedent("""\
            # Cost Budget Runaway — Rollback Playbook

            ## Restore a raised budget threshold to previous value

            ```bash
            oci budgets budget update \\
              --budget-id <BUDGET_OCID> \\
              --amount <PREVIOUS_AMOUNT>

            # Verify
            oci budgets budget get \\
              --budget-id <BUDGET_OCID> \\
              --query 'data.{amount:amount, reset:"reset-period", spent:"actual-spend"}'
            ```

            ## Emergency: stop a runaway GPU instance (requires Compute operator — escalate if needed)

            ```bash
            # Soft stop (OCPU billing continues for stopped-but-preserved VMs until termination)
            oci compute instance action \\
              --instance-id <INSTANCE_OCID> \\
              --action STOP

            # For bare metal GPU (BM.GPU4.8) — billing stops only on TERMINATE
            # Escalate to Compute operator with appropriate compartment manage rights
            ```

            ## Lower a compartment GPU quota to prevent further provisioning

            ```bash
            oci limits quota create \\
              --compartment-id <COMPARTMENT_OCID> \\
              --name "emergency-gpu-cap-$(date +%Y%m%d)" \\
              --statements '["set compute-core-count quota gpu-count to 0 in compartment <COMPARTMENT>"]'
            ```

            ## Revert a budget alert threshold change

            ```bash
            oci budgets alert update \\
              --budget-id <BUDGET_OCID> \\
              --alert-id <ALERT_OCID> \\
              --threshold <PREVIOUS_THRESHOLD> \\
              --threshold-type ABSOLUTE
            ```

            ## Verify budget enforcement is restored

            ```bash
            oci budgets budget get \\
              --budget-id <BUDGET_OCID> \\
              --query 'data.{amount:amount, alerts:alerts[*].threshold}'
            ```
        """),
    },
]


AUTHOR = "github: VincentChuWaiChow"
PROVIDER = "oci"
AGENT_VERSION = "0.1.1"
AGENT_LAST_VERIFIED = "2026-06-06"
SKILL_VERSION = "0.1.1"
# Skill last_verified, SKILL.md `updated`, and the date official-sources.md says it checked.
SKILL_LAST_VERIFIED = "2026-06-05"
SKILL_SECURITY_NOTES = (
    "OCI skills must use official documentation and read-only discovery first, keep "
    "identifiers and secrets out of prompts and committed docs, and require explicit "
    "approval before mutations."
)

AGENT_HARNESSES = ["codex", "copilot", "claude-code", "cursor", "gemini", "kiro"]
SKILL_HARNESSES = ["codex", "claude-code", "cursor", "gemini", "kiro", "other"]
SKILL_ALLOWED = "Read Grep Glob"
# Adapter files, in metadata.json harness_variants order; names resolve through the base.
VARIANT_HARNESSES = ["codex", "claude-code", "copilot", "cursor", "gemini", "kiro-ide", "kiro-cli"]
# AGENT.md "Harness Variants" list, in its own order.
VARIANT_LABELS = [
    ("codex", "Codex native agent configuration."),
    ("copilot", "GitHub Copilot / VS Code custom agent definition."),
    ("claude-code", "Claude Code Markdown-family adapter."),
    ("cursor", "Cursor Markdown-family adapter."),
    ("gemini", "Gemini CLI Markdown-family adapter."),
    ("kiro-ide", "Kiro IDE Markdown-family adapter."),
    ("kiro-cli", "Kiro CLI JSON adapter."),
]
MARKDOWN_HARNESSES = ["claude-code", "cursor", "gemini", "kiro-ide", "copilot"]

# Copilot capabilities by name (catalog/harness-profiles.json copilot grant.capabilities).
# Copilot enables every tool when `tools` is omitted, so every guard carries this explicit
# list there; no other harness gets a grant for these untiered agents.
COPILOT_GRANTS = {"copilot": ("github-repo", "web-fetch", "terminal", "terminal-selection")}

# ---------------------------------------------------------------- board-wide text

OPERATING_RULES = [
    "Load and follow the bound OCI skill first; do not drift into generic cloud advice.",
    ("This role is for repos or sessions that may be connected to live OCI credentials, CLI "
    "profiles, or real environments."),
    ("Before any live OCI mutation, confirm tenancy, compartment, active principal, exact target "
    "resource, expected impact, and explicit human approval."),
    "Prefer plan, detect-drift, inspect, read, describe, and rollback evidence before mutation.",
    "If the target, approval state, or rollback posture is ambiguous, stop and say so.",
    ("Keep outputs short: target, approval status, evidence, action, rollback, verification, "
    "open risks."),
    ("Never ask for secrets, credentials, private keys, tenancy OCIDs, or raw config dumps unless "
    "already sanitized and required."),
]
CODEX_TOKEN_DISCIPLINE = [
    "Read only SKILL.md first; load references only when the task requires them.",
    ("Keep answers compact: target, approval status, evidence, action, rollback, verification, "
    "open risks."),
    ("Do not paste long docs, raw tool inventories, raw credential output, or full environment "
    "dumps."),
]
CODEX_SAFETY = OPERATING_RULES[:4] + [
    ("If approval, identity, target, or rollback posture is ambiguous, stop and explain the "
    "blocker."),
    OPERATING_RULES[6],
    ("Label facts as sampled OCI API evidence, user-provided sanitized evidence, "
    "documentation-based, or inference."),
]

SKILL_LEAN_RULES = [
    ("Prefer official OCI documentation, then OCI API evidence through the user's configured "
    "read-only OCI MCP when current-state or API-shape evidence is needed, then sanitized user "
    "evidence."),
    "Separate confirmed facts from inference. If state was not queried or shown, say so.",
    "Challenge broad scope, broad permissions, destructive shortcuts, {challenge}",
    ("Keep the answer scoped, reversible where possible, least-privilege, and explicit about "
    "blockers or unknowns."),
    ("Never ask the user to paste credentials, tokens, private keys, API keys, config files, "
    "tenancy identifiers, compartment identifiers, resource identifiers, customer data, "
    "wallets, kubeconfigs, connection strings, or secrets."),
]
SKILL_REFERENCES = [
    ("Safety checklist", "safety-checklist.md",
     ("use for evidence labels, risk gates, mutation boundaries, approval rules, credential "
     "boundaries, and current-state caveats.")),
    ("MCP and evidence path", "mcp-and-evidence.md",
     ("use when choosing documentation-based evidence, sampled read-only OCI API evidence, or "
     "sanitized user evidence.")),
    ("Workflow and output contract", "workflow-and-output.md",
     ("use when executing the full review, applying stress checks, or formatting the final "
     "answer.")),
    ("Official sources", "official-sources.md",
     "use when you need the detailed Oracle documentation list or source notes."),
]

# Wording that differs between a guard that may also route work (skill.router) and one
# that only guards, keyed by that flag.
SKILL_WORDING = {
    True: {
        "role": "guard or router",
        "broad": "broad routing",
        "challenge": "production claims, and live-guard dispatch without evidence.",
        "risks": "the main risks, control gaps, or routing decision,",
        "checklist_use": "requesting evidence, routing a task, or proposing changes.",
        "mutations": "deploying, applying, destroying, promoting, rolling back, deleting keys, "
                     "changing traffic, changing access, or changing production state.",
        "workflow_use": "full reviews, routing decisions, and live-guard decisions.",
        "answer_kinds": "a review, guardrail, route, or production-readiness answer:",
        "verdicts": "pass, pass-with-risk, blocked, needs-evidence, or routed.",
        "blockers": "missing proof, unsafe assumptions, approval gaps, or routing gaps.",
        "sources_use": "production recommendations or routing decisions.",
        "sampled_scope": "command/API surface shape only where applicable.",
        "not_proved": "data correctness, traffic safety, catalog correctness, or production "
                      "readiness.",
        "conflict": "documentation, catalog, and sampled API evidence",
    },
    False: {
        "role": "guard",
        "broad": "broad access",
        "challenge": "and production claims without evidence.",
        "risks": "the main risks or control gaps,",
        "checklist_use": "requesting evidence, or proposing changes.",
        "mutations": "refreshing, restoring, cutting over, opening network access, changing "
                     "quotas, changing budgets, or changing access.",
        "workflow_use": "full reviews and live-guard decisions.",
        "answer_kinds": "a review, guardrail, or production-readiness answer:",
        "verdicts": "pass, pass-with-risk, blocked, or needs-evidence.",
        "blockers": "missing proof, unsafe assumptions, or approval gaps.",
        "sources_use": "production recommendations.",
        "sampled_scope": "command/API surface shape only.",
        "not_proved": "data correctness, or production readiness.",
        "conflict": "documentation and sampled API evidence",
    },
}

SAFETY_CHECKLIST = """\
# Safety checklist

Use this checklist before producing guidance, {checklist_use}

## Evidence labels

- `documentation-based`: grounded in official OCI documentation only.
- `sampled-api-shape`: grounded in read-only command/API help or metadata evidence.
- `sampled-current-state`: grounded in read-only observations from the configured environment.
- `user-supplied`: grounded in sanitized user evidence.
- `inference`: reasoned from incomplete evidence; never present it as fact.

## Credential and identifier boundaries

- Do not ask for credentials, tokens, private keys, API keys, config files, wallets, kubeconfigs, connection strings, customer data, or sensitive identifiers.
- Do not commit environment-specific identifiers, internal tool names, local environment labels, connector IDs, or private endpoint details.
- If the task requires live context, ask for a sanitized export or use approved read-only evidence paths.

## Mutation boundary

Require explicit approval before creating, updating, deleting, moving, scaling, rotating, patching, enabling, disabling, {mutations}

## Approval gates

- Confirm scope, owner, environment criticality, maintenance window, rollback plan, and validation target.
- Separate read-only discovery from write actions.
- Prefer least privilege and reversible changes.
- Stop if evidence conflicts or if the blast radius is unknown.

## Final-answer minimum

- State evidence level and scope.
- List blockers and unsafe assumptions.
- Give safe next actions before risky actions.
- Name what was not proved.
"""

MCP_AND_EVIDENCE = """\
# MCP and evidence path

Use this reference to choose the right evidence path without leaking environment details.

## Evidence order

1. Official OCI documentation for documented service behavior, limits, security guidance, and operational concepts.
2. OCI API evidence through the user's configured read-only OCI MCP for API shape or sampled configured-environment observations.
3. Sanitized user-provided evidence when live read-only evidence is unavailable.
4. Explicit inference only when evidence is incomplete.

## What each evidence type proves

- Official documentation proves documented OCI behavior at the time checked.
- Sampled OCI API evidence can prove API/CLI surface shape or observed configured-environment state at the time sampled.
- User-provided evidence proves only what was provided and only if sanitized.
- Inference is not proof; label it and keep recommendations conditional.

## What evidence does not prove

- Documentation does not prove the user's tenancy, compartments, IAM policies, limits, resources, billing state, security posture, or production readiness.
- Sampled API evidence does not prove all regions, all compartments, all resources, future posture, or full operational readiness.
- Command help proves command/API surface shape; it does not prove permission, resource existence, or safe execution.

## Safe phrasing

- “Official OCI documentation says...”
- “OCI API evidence through the user's configured read-only OCI MCP shows...”
- “The current state was not queried, so this remains an assumption.”
- “This recommendation is documentation-based and needs environment validation before production change.”
"""

WORKFLOW_AND_OUTPUT = """\
# Workflow and output contract

Use this workflow for {workflow_use}

## Execution flow

1. Confirm the target service, scope, environment criticality, and desired decision.
2. Load official source guidance and this skill's operations reference.
3. Gather read-only OCI API evidence through the user's configured read-only OCI MCP only when current-state or API-shape evidence is needed.
4. Classify findings as fact, sampled evidence, inference, blocker, or recommendation.
5. Challenge broad permissions, destructive shortcuts, weak rollback, and unsupported production claims.
6. Return concise findings with safe next actions and explicit unknowns.

## Output contract

Return these fields when the user asks for {answer_kinds}

- `verdict`: {verdicts}
- `evidence_level`: documentation-based, sampled-api-shape, sampled-current-state, user-supplied, or inference.
- `blockers`: {blockers}
- `safe_next_actions`: least-risk steps the user can take next.
- `open_questions`: only questions that materially change the decision.

## Tone

Be blunt. Do not validate a weak plan. If the evidence is thin, say so and narrow the recommendation.
"""

OFFICIAL_SOURCES = """\
# Official sources

Use these sources to ground service behavior before making {sources_use}

## Oracle documentation checked on {checked}

{docs}

## Sampled read-only OCI API evidence checked on {checked}

- OCI API evidence through the user's configured read-only OCI MCP was used for {sampled_scope}
- Command-help evidence confirms available list/filter surfaces; it does not prove permissions, resource existence, regional availability, capacity, quota, {not_proved}

## Grounding rules

- Prefer the most specific Oracle documentation page for the service or feature being discussed.
- If {conflict} appear to conflict, report the conflict and avoid stronger claims until resolved.
- Do not cite internal tool names, local environment labels, connector identifiers, or environment-specific details in committed docs.
- Do not paste sensitive identifiers or customer data into examples.
"""


# ---------------------------------------------------------------- helpers


def bullets(items) -> str:
    return "\n".join(f"- {x}" for x in items)


def numbered(items) -> str:
    return "\n".join(f"{i}. {x}" for i, x in enumerate(items, 1))


def agent_dir(a: dict) -> str:
    return f"agents/{PROVIDER}/{a['id']}-agent"


def skill_dir(a: dict) -> str:
    return f"skills/{PROVIDER}/{a['id']}"


def operations_reference(a: dict) -> str:
    """`oci-live-oke-rollout-guard` -> `oke-rollout-operations.md`."""
    return f"{a['id'].removeprefix('oci-live-').removesuffix('-guard')}-operations.md"


def wording(a: dict) -> dict:
    return SKILL_WORDING[a["skill"]["router"]]


# ---------------------------------------------------------------- agent files


def agent_body(a: dict) -> str:
    """The canonical contract: AGENT.md's tail and every adapter's body."""
    return f"""# {a['name']}

Use this canonical agent only for `{a['id']}` work.

## Required Skill

Before answering, read and follow:

- `{skill_dir(a)}/SKILL.md`

Load files under `{skill_dir(a)}/references/` only when the task needs that reference. Do not dump reference text into the response.

## Focus

{a['focus']}

## Operating Rules

{bullets(OPERATING_RULES)}

## Response Shape

{numbered(a['response_shape'])}"""


def agent_md(a: dict) -> str:
    variants = bullets(f"`harnesses/{adapter(h).file}` — {label}" for h, label in VARIANT_LABELS)
    return f"""---
metadata:
  author: {y(AUTHOR)}
  version: {y(AGENT_VERSION)}
---

# {a['name']}

> Agent for `{a['id']}`. {a['summary']}

## Harness Variants

{variants}

## Canonical Contract

{agent_body(a)}
"""


def spec(a: dict) -> AgentSpec:
    # execution_tier is absent on these agents, so the base writes a grant only on the
    # harnesses COPILOT_GRANTS names.
    return AgentSpec(id=f"{a['id']}-agent", name=a["name"], summary=a["summary"],
                     body=agent_body(a), tier=a.get("execution_tier"), grants=COPILOT_GRANTS)


def codex_instructions(a: dict) -> str:
    return f"""Load and follow the bound `{a['id']}` skill first. This agent exists only for that guarded live-OCI role; do not drift into generic cloud advice.

Token discipline:
{bullets(CODEX_TOKEN_DISCIPLINE)}

Role focus: {a['focus']}

Safety contract:
{bullets(CODEX_SAFETY)}"""


def codex_toml(a: dict) -> str:
    tables = [
        f"[[skills.config]]\npath = {y(skill_dir(a) + '/SKILL.md')}\nenabled = true",
        f"[metadata]\nauthor = {y(AUTHOR)}",
    ]
    # This board names its Codex agents `<skill id>_agent` and leads the description with
    # the role; its Kiro CLI agents carry the display name.
    return adapter("codex").render(
        spec(a), instructions=codex_instructions(a), tables=tables, name=f"{a['id']}_agent",
        description=f"Specialized subagent for {a['id']}. {a['summary']}")


def metadata_json(a: dict) -> str:
    prefix = agent_dir(a)
    return json.dumps({
        "id": f"{a['id']}-agent",
        "name": a["name"],
        "type": "agent",
        "provider": PROVIDER,
        "harnesses": AGENT_HARNESSES,
        "summary": a["summary"],
        "source_type": "original",
        "official_docs": a["official_docs"],
        "security_notes": a["security_notes"],
        "last_verified": AGENT_LAST_VERIFIED,
        "path": prefix,
        "author": AUTHOR,
        "version": AGENT_VERSION,
        "harness_variants": harness_variants(prefix, VARIANT_HARNESSES),
    }, indent=2) + "\n"


# ---------------------------------------------------------------- skill files


def skill_md(a: dict) -> str:
    s, w = a["skill"], wording(a)
    refs = [(f"{a['name']} Operations", operations_reference(a),
             ("use for current service behavior, common failure modes, hard design rules, "
             "verification targets, and push-back conditions.")), *SKILL_REFERENCES]
    rules = [r.format(**w) for r in SKILL_LEAN_RULES]
    minimum = ["the scoped target and evidence level,", w["risks"], "the safest next actions,",
               "the assumptions or blockers that prevent stronger conclusions."]
    return f"""---
name: {a['id']}
description: {s['description']}
allowed-tools: {SKILL_ALLOWED}
metadata:
  author: {y(AUTHOR)}
  version: {SKILL_VERSION}
  updated: {y(SKILL_LAST_VERIFIED)}
  category: {s['category']}
---

# {a['name']}

## Purpose

Act as a blunt OCI {w['role']} for this domain. Kill unverified readiness claims, {w['broad']}, destructive shortcuts, weak rollback, and source-free operational advice.

Use this skill for:

{bullets(s['uses'])}

## Lean operating rules

{bullets(rules)}

## References

Load these only when needed:

{bullets(f"[{label}](references/{name}) — {note}" for label, name, note in refs)}

## Response minimum

Return, at minimum:

{bullets(minimum)}
"""


def skill_metadata_json(a: dict) -> str:
    s = a["skill"]
    return json.dumps({
        "id": a["id"],
        "name": a["name"],
        "type": "skill",
        "provider": PROVIDER,
        "harnesses": SKILL_HARNESSES,
        "summary": s["description"],
        "source_type": "original",
        "official_docs": s["official_docs"],
        "security_notes": SKILL_SECURITY_NOTES,
        "last_verified": SKILL_LAST_VERIFIED,
        "path": skill_dir(a),
        "author": AUTHOR,
        "version": SKILL_VERSION,
    }, indent=2) + "\n"


def skill_references(a: dict) -> dict[str, str]:
    w = wording(a)
    return {
        operations_reference(a): a["skill"]["operations_body"],
        "safety-checklist.md": SAFETY_CHECKLIST.format(**w),
        "mcp-and-evidence.md": MCP_AND_EVIDENCE,
        "workflow-and-output.md": WORKFLOW_AND_OUTPUT.format(**w),
        "official-sources.md": OFFICIAL_SOURCES.format(
            checked=SKILL_LAST_VERIFIED, docs=bullets(a["skill"]["official_docs"]), **w),
    }


# ---------------------------------------------------------------- build


def write(rel: str, content: str) -> None:
    path = os.path.join(ROOT, rel)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(content)
    print(f"  wrote {rel}")


def build() -> None:
    for a in AGENTS:
        print(f"\n[{a['id']}]")
        adir, sdir = agent_dir(a), skill_dir(a)
        write(f"{adir}/AGENT.md", agent_md(a))
        write(f"{adir}/PERMISSIONS.md", f"# Permissions: {a['name']}\n\n{a['permissions_body']}\n")
        write(f"{adir}/PREFLIGHT.md", a["preflight_body"])
        write(f"{adir}/ROLLBACK.md", a["rollback_body"])
        write(f"{adir}/metadata.json", metadata_json(a))
        for h in MARKDOWN_HARNESSES:
            write(f"{adir}/harnesses/{adapter(h).file}", adapter(h).render(spec(a)))
        write(f"{adir}/harnesses/{adapter('codex').file}", codex_toml(a))
        write(f"{adir}/harnesses/{adapter('kiro-cli').file}", adapter("kiro-cli").render(spec(a), name=a["name"]))
        write(f"{sdir}/SKILL.md", skill_md(a))
        write(f"{sdir}/metadata.json", skill_metadata_json(a))
        for name, text in skill_references(a).items():
            write(f"{sdir}/references/{name}", text)
    print("\nOCI live-guard agents + skills generated.")


if __name__ == "__main__":
    build()
