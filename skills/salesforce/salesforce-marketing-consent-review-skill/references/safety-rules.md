# Safety Rules

Load when: always, before any workflow step runs (live call, retrieval, mutation or review).

## Privilege / data handling rules
- This review may surface findings that have regulatory notification implications.
  Flag and route to privacy counsel before any public statement.
- Lawful basis assessments are not legal conclusions; all findings require
  verification by qualified privacy counsel.
- Regulated-data marketing flows (health, financial) escalate to compliance review.

## Security notes
- Read-only static review; never accesses live Marketing Cloud accounts or APIs.
- Lawful basis findings are not legal conclusions; they require verification by
  qualified privacy counsel.
- Unsubscribe failures are a regulatory risk in most jurisdictions; treat as High
  even when severity appears low.
- SPF, DKIM, and DMARC findings should be verified against current DNS records
  by the sending organization's technical team.
