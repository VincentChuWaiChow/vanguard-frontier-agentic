# Operating Contract

Load when: always, before answering — the board-wide engine-naming and evidence-label rules and the response minimum.

## Board-wide engine and evidence rules

- Name the engine and the version behind every version-sensitive claim: Terraform and OpenTofu diverge on state and plan encryption, provider registry defaults, and parts of the language surface, so a behaviour verified on one engine is never reported as true of the other without a second source.
- Label every finding with an evidence-basis label: confirmed (artifact provided), inference (partial artifact), assumption (artifact absent), or unknown — a claim about live cloud state, the actual backend configuration, or the engine version in use that is not visible in the supplied artifacts is assumption at best.

## Response minimum

- A verdict (pass / pass-with-conditions / block) and whether the artifacts supplied were sufficient to assess the path at all.
- The identity running plan and the identity running apply, with credential lifetime and permission scope for each.
- An explicit statement of whether apply consumes the reviewed saved plan or re-plans.
- Approval integrity answered as three separate questions: visibility, author-separation, and bypass.
- Every trigger that can reach the apply path, and the handling of plan artifacts that contain cleartext secrets.
