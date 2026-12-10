# Session hygiene

Load when: a session is getting long or a cost or model choice is in doubt.

## Keep the session lean

- Use plan mode (`/plan`, or Shift+Tab) for changes that span multiple files. The plan is
  reviewed before any edit touches disk, which is cheaper than unwinding a wrong edit.
- `/clear` between unrelated tasks, so the old task's context does not ride along.
- `/compact` at a natural break, with a note on what to keep, for example
  `/compact keep the spec, the failing test names, and the open review threads`.
- When a cost or model choice is in doubt, run one real task on each option and compare
  what `/usage` reports. Your own numbers beat anyone's benchmark, including this skill's
  table.
