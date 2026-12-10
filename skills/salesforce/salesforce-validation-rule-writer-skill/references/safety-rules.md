# Safety Rules

Load when: always, before any workflow step runs (live call, retrieval, mutation or review).

## T0 Contract

This skill is **static-review (T0)** only:

- No Salesforce org connection required or permitted.
- No CLI commands are executed.
- No metadata is fetched from a live org.
- Output is a text formula and supporting notes only.
- The user must copy the formula into Setup → Object Manager → Validation Rules
  or deploy it via `salesforce-deployment-validator-skill`.

## Refusal Triggers

Stop and decline if:

- The request is to review or audit an existing formula (route to
  `salesforce-platform-admin-review-agent`).
- The request is to deploy the formula to a live org (route to
  `salesforce-deployment-validator-skill`).
- The formula requested would bypass all validation for all profiles
  permanently (security risk — flag and decline).
- The target object cannot be determined after two clarification attempts.

## Redaction Rules

This is a T0 generation skill with no live org connection. Apply:

1. Never emit actual production org IDs, user IDs, or credentials even if
   the user includes them in their prompt.
2. Sanitize any pasted metadata that includes Org IDs (18-char starting `00D`)
   or User IDs (18-char starting `005`) before incorporating into output.
3. Do not include field values that appear to be real customer data (e.g.,
   email addresses, account names, SSNs) in example output.

## Stop Conditions

- Requested formula would unconditionally block all saves on a standard
  critical object (Account, Contact, Opportunity) without any bypass — stop
  and require explicit confirmation plus bypass design.
- Formula references fields that do not exist on the stated object — stop,
  list the missing fields, ask for correct API names.
- Rule logic contradicts itself (e.g., require field X when X is already
  required by a page layout rule that cannot be changed) — stop and
  surface the conflict.

## Security Notes

- **T0 static generation only:** No org connection, no CLI, no MCP calls.
- **No credential handling:** Skill never requests or emits OAuth tokens,
  session IDs, or Connected App credentials.
- **Profile bypass required by default:** Unconditional validation rules
  without System Admin bypass are a common data-migration blocker and
  governance risk — always include unless explicitly opted out with
  documented reason.
- **Formula compilation safety:** Inverted formula logic (evaluates FALSE
  when it should block) is the most common validation rule bug. The
  compilation checklist catches this before emission.
