# Model naming

Load when: spawning a subagent and you need the detail on why `model` must be named per call.

Pass `model` explicitly each time you spawn a subagent. Since Claude Code v2.1.198 the
built-in `Explore` agent inherits the main conversation's model instead of always running on
Haiku, so an `Explore` call without `model: "haiku"` runs the reconnaissance on Opus 5.5. That
defeats the point of delegating it. The per-invocation `model` parameter wins over the
subagent's frontmatter, over `CLAUDE_CODE_SUBAGENT_MODEL`, and over the session model. An
`opus` alias from an Opus 5.5 session resolves to Opus 5.5 itself, which is what you want for
parallel code-edit delegates.
