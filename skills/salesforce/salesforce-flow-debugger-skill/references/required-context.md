# Required Context

Load when: gathering inputs before diagnosing.

## Required Context to Gather First

Before diagnosing, gather:

1. **Error message text** — the exact error string from the flow failure
   notification, debug log, or Flow Interview log entry.
2. **Flow API name** — the developer name of the failing Flow, if known.
3. **Flow type** — Screen Flow, Auto-launched Flow, Record-Triggered Flow,
   Scheduled Flow, or Subflow.
4. **Trigger context** — what action or event triggered the Flow? User
   action, record save, scheduled batch, or REST API call?
5. **Failing node name** — the element name (if visible in the error or
   the Flow builder debug view).
6. **Org type** — sandbox or production. Production errors require stricter
   redaction.
7. **Recent changes** — was the Flow recently modified or deployed?
   What changed?

In T1 mode, additionally confirm:
- Target org alias recognized by `sf org list`
- Org is sandbox (T1 mode is restricted to sandbox for live log fetch)

---
