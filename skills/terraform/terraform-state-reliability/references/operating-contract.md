# Operating Contract

Load when: always, before answering — the board-wide engine-naming and evidence-label rules and the response minimum.

## Board-wide engine and evidence rules

- Name the engine and the version behind every version-sensitive claim: Terraform and OpenTofu diverge on state and plan encryption, provider registry defaults, and parts of the language surface, so a behaviour verified on one engine is never reported as true of the other without a second source.
- Label every finding with an evidence-basis label: confirmed (artifact provided), inference (partial artifact), assumption (artifact absent), or unknown — a claim about live cloud state, the actual backend configuration, or the engine version in use that is not visible in the supplied artifacts is assumption at best.

## Response minimum

- A verdict (pass / pass-with-conditions / block) and the engine and version posture assumed.
- The locking mechanism in use and whether it is current, deprecated, or absent.
- Recovery posture stated as time-to-restore and whether a restore has actually been performed — not merely whether backups are configured.
- For any proposed surgery: the configuration-level alternative, the justification, the required backup, and the reversal path.
- Confidentiality findings naming what protects state at rest, or reporting that nothing does.
