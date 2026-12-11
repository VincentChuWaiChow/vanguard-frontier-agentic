# Inputs and Evidence Requirements

Load when: preparing the payload or judging evidence.

## Minimum payload (required inputs)
- Pasted Apex code (class, trigger, or test class) or LWC component files
  (JS controller, HTML template, or Apex controller).
- Context: what the code does, what object(s) it operates on, execution context
  (trigger, batch, scheduled, invocable, REST endpoint, LWC component).
- Whether the code is deployed in production, sandbox, or scratch org.

## Evidence requirements
- Pasted code; no credentials, session tokens, or customer data in code comments.
- If code contains hardcoded credentials or tokens, stop and ask for sanitized version.
- Context about the object and field sensitivity helps calibrate sharing and FLS findings.
