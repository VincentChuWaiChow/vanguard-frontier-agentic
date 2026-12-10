---
name: nvidia-model-promotion-gatekeeper
description: Use this skill when an operator is about to promote an NVIDIA NIM container from staging to production and needs a runtime-evidence go/no-go decision. The skill executes a fixed allowlist of cosign/crane/oras/grype commands against the candidate image, then emits a signed attestation JSON whose verdict is one of promote, block, or manual-review. Trigger when the user asks "is this NIM safe to promote", "verify this container before deploy", or hands the agent a `nvcr.io/...` image reference and a current-prod digest. Live tier counterpart to `nvidia-ngc-nim-supply-chain-governor` (which is static-review only).
allowed-tools: Read Grep Glob Bash(cosign verify --certificate-identity=* --certificate-oidc-issuer=* nvcr.io/*) Bash(cosign verify-attestation --type=spdxjson nvcr.io/*) Bash(cosign verify-attestation --type=cyclonedx nvcr.io/*) Bash(cosign download attestation nvcr.io/*) Bash(crane digest nvcr.io/*) Bash(crane manifest nvcr.io/*) Bash(crane config nvcr.io/*) Bash(oras discover --format json nvcr.io/*) Bash(oras manifest fetch nvcr.io/*) Bash(grype nvcr.io/* --output json --fail-on never) Bash(grype sha256:* --output json --fail-on never)
# Security note — cosign identity wildcard: The harness tool-allowlist uses
# --certificate-identity=* and --certificate-oidc-issuer=* because the exact
# NVIDIA GitHub Actions identity URL (issuer) and signer identity vary per
# NIM image family and release pipeline. Runtime enforcement is LOAD-BEARING:
# the evaluate function in tests/validate-nvidia-promotion-gatekeeper.py
# compares the identity/issuer returned by cosign against operator-supplied
# expected_signer_identity and expected_oidc_issuer inputs; a mismatch adds
# wrong_identity / wrong_issuer to verdict_reasons and blocks promotion.
# Operators MUST supply non-empty expected_signer_identity / expected_oidc_issuer
# in runtime mode; missing values trigger inputs_incomplete → manual-review.
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-11"
  category: security
  lifecycle: experimental
  execution_tier: read-only-runtime
  required_egress:
    - nvcr.io
    - rekor.sigstore.dev
    - fulcio.sigstore.dev
    - tuf-repo-cdn.sigstore.dev
  requires_credentials:
    - NGC_API_KEY
  output_attestation:
    schema: schemas/attestation.schema.json
    signed_with: cosign-blob
  eval_fixtures: tests/fixtures/nvidia-model-promotion-gatekeeper/
---

# NVIDIA Model Promotion Gatekeeper

## Purpose

Before a NIM container moves from staging to production, prove four things with **runtime evidence**, then emit a tamper-evident attestation:

1. **Signature is valid and from the expected NVIDIA identity** — keyless cosign verify against the expected `--certificate-identity` and `--certificate-oidc-issuer`.
2. **Tag has not drifted** — `crane digest` resolution matches the operator-supplied `image_ref@sha256:...` pin.
3. **SBOM and model card are present and pinned** — SPDX or CycloneDX SBOM attestation present; model card present as a fetched OCI referrer with a recorded sha256. A documentation label alone is not enough.
4. **No CVE regression vs current-prod** — `grype` delta against the current production digest; new critical or high CVEs block promotion.

The skill never mutates: no `docker pull`, no `kubectl apply`, no registry write. It reads, verifies, and emits a JSON attestation the operator signs with `cosign sign-blob` and hands to audit.

## Default mode is dry-run

If the operator does not pass `--mode runtime`, the skill stays in `static` mode: it reads supplied fixture or sanitized JSON, runs the gate evaluator, but does not contact any registry or Sigstore endpoint. `evidence_level` is then `documentation-only` and `verdict` defaults to `manual-review`.

`--mode runtime` opt-in is per-session, never per-skill-default. The operator must hand the skill an explicit image reference plus a current-prod digest.

## Operating rules

- Verdict rules for digest pin, signer identity, expiry, SBOM, model card, CVE delta and unreachable Rekor or Fulcio: see [Verdict rules](references/verdict-rules.md); a missing or ambiguous rule means `verdict: block` or `manual-review`, never `promote`.
- Treat any registry prefix other than `nvcr.io/` as `verdict: block` with reason `unknown_registry`. The allowlist regex enforces this; the skill must also assert it explicitly so the failure mode is auditable.
- Never write credentials. Never echo `$NGC_API_KEY`. The attestation `provenance.executed_commands` array must scrub any flag values that resemble secrets (no equals-form value capture for `--password`, `--token`, `--auth`).

## References

- `references/allowlist-commands.md` — exact argv catalog with rationale per command
- `references/attestation-format.md` — attestation schema walk-through with a worked example
- [Verdict rules](references/verdict-rules.md) — load before issuing any verdict.
- [Required inputs](references/required-inputs.md) — load when collecting or validating inputs.
- [Response shape](references/response-shape.md) — load when composing the final answer.
