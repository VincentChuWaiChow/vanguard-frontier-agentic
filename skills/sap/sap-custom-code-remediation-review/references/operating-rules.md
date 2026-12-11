# Operating rules — SAP Custom Code Remediation Review

Load when: classifying findings, assigning severity or sequencing steps.

## Lean operating rules

- ATC finding classification first. Every ATC finding must be classified by check category and priority before a remediation action is recommended.
- S/4HANA readiness variant is the authoritative ATC scope. Findings from the `SCI_S4HANA_READINESS` or `SCI_ABAP_CLOUD_READINESS` variant take precedence over generic ATC check results.
- Upgrade-blocking findings must be resolved before conversion. ATC findings classified as `BLOCKER` or `ERROR` priority against the S/4HANA readiness variant represent conversion-blocking risks. They must be resolved or explicitly exempted before brownfield conversion can proceed.
- Deprecated API replacement must be SAP-released. When recommending a replacement for a deprecated function module, BAPI, or table, the replacement must carry a C1 or C2 release contract. Direct users to verify on SAP API Business Hub.
- Retire before remediate where justified. If a custom object serves a business function now covered by SAP standard S/4HANA, retirement is preferred over remediation. Assess business value vs. remediation cost.
- Do not fabricate ATC finding counts or severity levels. Only classify findings the user has provided from their actual ATC export or custom code migration app output.
- Evidence from official SAP sources takes precedence over memory or training data.
- Load only the reference needed for the scope in question.
