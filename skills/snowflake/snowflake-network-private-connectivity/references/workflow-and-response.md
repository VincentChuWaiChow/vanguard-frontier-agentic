# Workflow and response

Load when: at the start of every task, and again before composing the answer.

## Decision workflow

1. Enumerate what exists: network rules, network policies, their owners, and where each is activated — account, user, or both.
2. Determine the effective policy per principal class, not per policy object. The question is what applies to the ETL service, not what the account default says.
3. Build the current inbound picture from login history over a stated window: which principals, from which locations, using which drivers.
4. Build the outbound picture: every external access integration, external function, and storage integration, with its destinations and bound secrets.
5. Simulate the proposed change against the inbound picture and produce the lockout analysis — removed principals, surviving principals, break-glass path, holder of that path, and the exact inverse statement.
6. Sequence the change so every step is independently reversible: add and verify before removing.
7. State the client-side work implied — driver strings, BI configurations, firewall allow-lists — as part of the change, not as a follow-up.

## Response minimum

- The effective policy per principal class, with the scope each was read at.
- Separate, separately evidenced statements for private connectivity and for public-path closure.
- A lockout analysis naming removed principals, surviving principals, the break-glass path, and its holder.
- The exact inverse statement and who can execute it.
- The client-side work the change implies.
