# Effort ladder

Load when: choosing or changing effort or model, or a fix keeps failing at the current effort.

Opus 5.5 defaults to `medium`, and well-scoped daily work belongs there. Raise effort only
when the work shows it needs more, and in this order:

1. **Give the model a way to check its work first.** A test, gate, or script with a clear
   endpoint (`npm run validate`, `cargo test`, a one-line negative probe) often catches at
   `medium` what you would otherwise need `high` to find. Add the check before touching the
   effort dial.
2. **`medium` stalls → `high`.** More thinking per turn catches what `medium` misses.
3. **`high` still cannot get there → `xhigh`.** Use this when each attempt makes progress but
   falls short.
4. **`high` hits the same problem twice → Fable 5.1 for that task.** An identical repeated
   failure means more thinking on the same model is not the fix. Switch that specific task to
   Fable 5.1, solve it, then switch back to Opus 5.5 at `medium`. Do not leave the session
   running on the escalated setting.
5. **`max` is for one hard task, never a standing default.** Claude Code applies `max` to the
   current session only unless it is forced through `CLAUDE_CODE_EFFORT_LEVEL`. The docs
   warn it can show diminishing returns and is prone to overthinking. Turn it on for the task,
   then lower it again.

Change effort or model at a break, such as after a commit or between tasks. Changing effort
invalidates the messages cache, and caches are model-scoped, so the next turn after a switch
pays full price for the whole conversation. Switching in the middle of a debugging loop pays
that cost at the worst time.

Effort for delegates:

- **Haiku 4.5 does not support effort.** Do not assign a Haiku delegate an effort level; it
  means nothing there.
- **Effort is calibrated per model.** `high` on Sonnet is not `high` on Opus. Choose the
  delegate's model first, then its effort.
- **Delegates inherit the session's effort** unless their subagent definition sets `effort:`
  or the Workflow `agent()` call passes one. A recon or gate-run delegate rarely needs more
  than the session level.
