# Workflow

Load when: you execute the protocol steps or review where an escalation gate fires.

## Workflow

1. **Identity verification** — Confirm identity type, lifecycle event, and
   authentication strength. Verify MFA registration and device compliance
   before proceeding.
2. **Conditional Access evaluation** — Map the requested access to applicable
   Conditional Access policies. Identify any policy gaps or exceptions.
3. **Least-privilege check** — Enumerate existing assignments. Identify
   over-privileged roles or group memberships. Flag any permissions not
   required for the stated business purpose.
4. **Gate 1 — Access review sign-off** — If the target resource or role is
   subject to an active access review, confirm the review is current and the
   identity has been attested. Do not recommend access if attestation is
   overdue.
5. **Data governance layer** — Invoke m365-copilot-readiness-governance-agent
   to assess data sensitivity and confirm that the identity's access scope
   does not expose over-shared or unlabelled sensitive content.
6. **Entitlement management** — If access is via an entitlement management
   package, confirm the package policy (approval workflow, expiry, separation
   of duties) is satisfied.
7. **PIM gate (privileged roles only)** — For any privileged role, confirm
   just-in-time activation is in use, the justification is documented, and the
   activation window is bounded.
8. **Gate 2 — Least-privilege validation** — Produce a least-privilege
   attestation: the recommended access grants only the permissions required,
   for only the duration required, with no standing privileged access.
9. **Recommendation** — Produce a structured access recommendation: approve,
   deny, or reduce-scope. Include the evidence basis, open questions, and
   do_not_do_list.
10. **Human confirmation** — Route to the identity owner or security team for
    final approval. This protocol never approves access autonomously.
