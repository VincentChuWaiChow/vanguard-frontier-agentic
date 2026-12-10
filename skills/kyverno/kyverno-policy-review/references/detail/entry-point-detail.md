# Entry-point detail

Load when: the SKILL.md summary lines are not enough and the full triggers, inputs, rules, procedure steps or response contract are needed.

## Triggers (full text)

- "Which policy family and engine should implement this requirement on our release?" (Kyverno CEL, legacy ClusterPolicy, native ValidatingAdmissionPolicy).
- "Does this rule see UPDATE, DELETE, a subresource or the requesting identity?"
- "Does this ImageValidatingPolicy enforce our approved signer and the required attestation?"
- "Label says use-waypoint: does that policy prove mesh authorization?" (manifest part only).

## Minimum inputs (full text)

- The policy manifest(s) with apiVersion and kind, and the Kyverno and Kubernetes release that will evaluate them.
- The configured action (Deny, Audit, Warn) and, if not Deny, the rollout stage with owner, deadline and promotion criteria.

## Optional inputs (full text)

- Offline `kyverno test` output with the CLI version, installed policy and webhook configuration, PolicyReports for the scope.
- For image rules: the approved signer identity and issuer, the required attestation types, and registry credential arrangements.
- Exceptions that name the policy under review, and any mesh manifests when a mesh question is attached.

## Operating rules (full text)

- A signature check alone never satisfies an attestation or signer-restricted requirement [KYV-E18].
- Policy testing and a developer-readable denial message are part of every verdict.

## Decision procedure (full text)

1. Restate the control as one allowed operation and one prohibited operation, and classify intent as mandatory preventive, detective or advisory.
2. Identify the API group, kind and release; if legacy kyverno.io kinds are in play, check the release first (see the policy semantics reference).
3. Check what the rule sees: operations, subresources, object versus oldObject, identity variables and admission versus background evaluation (see the request matching reference).
4. Run the decision table: the legitimate operation must pass, the violation must fail, and adjacent out-of-scope objects must be skipped for the stated reason.
5. Compare the configured action to intent and stage using the action-intent table; assign severity with the reasoning visible.
6. For image rules, trace each requirement (image, signer identity, attestation type, predicate content) to an expression that checks it (see the artifact admission reference).
7. Select the engine: native ValidatingAdmissionPolicy where it suffices, Kyverno CEL where verification, generation, mutate-existing or reports are needed.
8. Check the denial message tells a developer what to change and whom to ask.
9. Separate what offline tests can show from what only admission or population evidence can show; name the smallest item that would settle each unknown.
10. Refer mesh runtime questions and trust-root design out with one return question each.

## Response minimum (full text)

- Board outcome (`supported`, `conditional`, `blocked`, `indeterminate`) and its repository verdict (`approved`, `needs-review`, `blocked`).
- Exact scope: API group, version and kind, Kyverno and Kubernetes release, cohort or namespace.
- Evidence types used, with what each omits.
- The decision table: legitimate operation, in-scope violation, configured action against intent and rollout stage, engine recommendation, and the developer-facing denial message.
- The falsifier: if the legitimate operation would be denied or the violation admitted under the supplied configuration, the verdict reopens.
- One counterexample, and the suggested action kept separate from authority to execute.
- Rollback limits, the evidence owner, and unknowns each with the smallest item that would settle it.
