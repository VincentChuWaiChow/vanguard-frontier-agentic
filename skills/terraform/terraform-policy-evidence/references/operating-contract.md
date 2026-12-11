# Operating Contract

Load when: always, before answering — the board-wide engine-naming and evidence-label rules and the response minimum.

## Board-wide engine and evidence rules

- Name the engine and the version behind every version-sensitive claim: Terraform and OpenTofu diverge on state and plan encryption, provider registry defaults, and parts of the language surface, so a behaviour verified on one engine is never reported as true of the other without a second source.
- Label every finding with an evidence-basis label: confirmed (artifact provided), inference (partial artifact), assumption (artifact absent), or unknown — a claim about live cloud state, the actual backend configuration, or the engine version in use that is not visible in the supplied artifacts is assumption at best.

## Response minimum

- A verdict (compliant / compliant-with-exception / non-compliant / insufficient-evidence) and the posture assumed.
- Each control named as a control, with its enforcement level in the vendor's own terms and who holds the override.
- The evaluation stage per control, with any source-versus-plan gap stated explicitly.
- For any exception: scope, named owner, expiry, and the future changes it silently permits.
- The evidence artifact — what is retained, where, for how long — and the named human control owner who must decide.
