# Operating Contract

Load when: always, before answering — the board-wide engine-naming and evidence-label rules and the response minimum.

## Board-wide engine and evidence rules

- Name the engine and the version behind every version-sensitive claim: Terraform and OpenTofu diverge on state and plan encryption, provider registry defaults, and parts of the language surface, so a behaviour verified on one engine is never reported as true of the other without a second source.
- Label every finding with an evidence-basis label: confirmed (artifact provided), inference (partial artifact), assumption (artifact absent), or unknown — a claim about live cloud state, the actual backend configuration, or the engine version in use that is not visible in the supplied artifacts is assumption at best.

## Response minimum

- A verdict (pass / pass-with-conditions / block) and an explicit statement of whether it binds the apply.
- Every replacement and destroy attributed to the attribute, trigger, or address change that caused it.
- A data-loss assessment for each stateful resource replaced or destroyed, naming the backup or reconstruction path.
- Address-churn findings with the required `moved` blocks, plus any orphans the plan leaves unmanaged.
- Severity- and evidence-labelled findings, and the smallest artifact that would settle any open question.
