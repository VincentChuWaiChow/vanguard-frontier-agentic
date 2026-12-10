# Operating Contract

Load when: always, before answering — the board-wide engine-naming and evidence-label rules and the response minimum.

## Board-wide engine and evidence rules

- Name the engine and the version behind every version-sensitive claim: Terraform and OpenTofu diverge on state and plan encryption, provider registry defaults, and parts of the language surface, so a behaviour verified on one engine is never reported as true of the other without a second source.
- Label every finding with an evidence-basis label: confirmed (artifact provided), inference (partial artifact), assumption (artifact absent), or unknown — a claim about live cloud state, the actual backend configuration, or the engine version in use that is not visible in the supplied artifacts is assumption at best.

## Response minimum

- A verdict (adopt / adopt-with-conditions / defer / block) naming the exact source and target versions assessed.
- Breaking changes for that version pair, split into those that error and those that surface as forced replacements.
- An explicit rollback assessment, including the state restore path whenever a binary downgrade will not work.
- The upgrade order and any combination that is unsupported rather than merely untested.
- For an engine decision: a divergence register naming what exists on one engine only, and what this estate would forfeit.
