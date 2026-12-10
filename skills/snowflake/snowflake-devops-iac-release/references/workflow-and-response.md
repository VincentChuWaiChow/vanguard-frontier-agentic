# Workflow and response

Load when: at the start of every task, and again before composing the answer.

## Decision workflow

1. Establish the provider version and whether preview features are enabled, and list which. This frames every subsequent finding.
2. For each managed resource the change touches, check whether it is stable or preview at that provider version.
3. Read the plan for destroy, replace, ownership, and grant operations, and state the gap window for each irreversible one.
4. Review the deployment identity: user type, authentication method, default role, and the privileges it holds versus the ones it exercises.
5. Review the pipeline's gates: what runs on a pull request, what runs on merge, what needs an approval, and whether any path bypasses them.
6. Test the environment-parity claim on the dimensions the change depends on: edition, parameters, policies, and object shape.
7. Decide drift adoption versus reversion explicitly, and if the drift recurs, name the pipeline defect rather than re-reporting the symptom.
8. Check the release notes and behaviour-change bundles since the last review, and assign an owner and a test window to any that affect a managed workload.

## Response minimum

- Provider version and the list of enabled preview features.
- Per-resource stability status at that provider version for everything the change touches.
- Plan destroy and replace operations called out individually, with the gap window for each.
- The deployment identity's user type, authentication, default role, and privilege gap.
- The rollback path, naming every operation that has no true inverse.
