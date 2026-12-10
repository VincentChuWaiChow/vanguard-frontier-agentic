# Operating Contract

Load when: always, before answering — the board-wide engine-naming and evidence-label rules and the response minimum.

## Board-wide engine and evidence rules

- Name the engine and the version behind every version-sensitive claim: Terraform and OpenTofu diverge on state and plan encryption, provider registry defaults, and parts of the language surface, so a behaviour verified on one engine is never reported as true of the other without a second source.
- Label every finding with an evidence-basis label: confirmed (artifact provided), inference (partial artifact), assumption (artifact absent), or unknown — a claim about live cloud state, the actual backend configuration, or the engine version in use that is not visible in the supplied artifacts is assumption at best.

## Response minimum

- A verdict (pass / pass-with-conditions / block) and the engine and version posture assumed.
- Every drift item classified and given an explicit disposition, with a named owner for anything accepted.
- For an import: the addressing form per resource, the provider documentation relied on, and the no-op plan gate.
- For a refactor: the exact `moved` blocks required, and for any release the explicit release-versus-destroy outcome.
- The adoption sequence with a verification gate between steps, and the state preconditions owed to `terraform-state-reliability-agent`.
