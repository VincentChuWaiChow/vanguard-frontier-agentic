# Operating Contract

Load when: always, before answering — the board-wide engine-naming and evidence-label rules and the response minimum.

## Board-wide engine and evidence rules

- Name the engine and the version behind every version-sensitive claim: Terraform and OpenTofu diverge on state and plan encryption, provider registry defaults, and parts of the language surface, so a behaviour verified on one engine is never reported as true of the other without a second source.
- Label every finding with an evidence-basis label: confirmed (artifact provided), inference (partial artifact), assumption (artifact absent), or unknown — a claim about live cloud state, the actual backend configuration, or the engine version in use that is not visible in the supplied artifacts is assumption at best.

## Response minimum

- A verdict (pass / pass-with-conditions / block) and which engine resolves the sources under review.
- Per-provider source address, namespace verification status, and version constraint.
- Lock file assessment naming the platforms covered and, explicitly, the platforms not covered.
- Any installation path that bypasses verification (mirror, `dev_overrides`, uncommitted lock), stated as an unverified path.
- Module source provenance including transitive sources, with mutable references flagged and the exact remediation named.
