# Response minimum — SAP Treasury Cash Risk Review

Load when: composing the final response.

## Response minimum

Return, at minimum:

- **Problem classification**: treasury control domain(s) affected (cash position and liquidity / bank account management / in-house cash and payment factory / financial instruments / hedge and exposure management / payment fraud controls / treasury SoD) and specific finding(s) per domain.
- **Evidence used**: documentation-based / user-provided evidence / inference.
- **Risk level**: critical (single-user payment release enabling external payment fraud; combined create-approve-release authority for external payments; unauthorized bank account creation path) / high (BAM four-eyes approval gap; hedge documentation deficiency creating derecognition risk; memo record manipulation without authorization; in-house cash aggregation without dual-control; treasury SoD in instrument creation and settlement) / medium (cash position accuracy gap from memo record governance weakness; bank statement processing automation gap; liquidity hierarchy design flaw; ineffectiveness testing configuration gap) / low (best practice deviation in financial instrument type design or reporting configuration).
- **Recommended action**: specific configuration or process remediation per finding (dual-control payment release configuration, BAM four-eyes approval workflow implementation, memo record authorization tightening, hedge designation workflow correction, in-house cash dual-control at aggregation, treasury SoD role separation, bank communication manager channel security, etc.).
- **Refusal / escalation triggers**: if single-user external payment release authority or unauthorized bank account creation path is found, escalate to the treasury, audit, and GRC team before any further payments are processed or bank accounts are modified. If a finding requires live SAP Treasury system inspection, state that clearly and ask the user to supply the relevant export or description. This skill never executes payments, trades, or hedges under any circumstances.
- **Business impact**: external payment fraud exposure, unauthorized cash transfer risk, hedge accounting restatement risk under IFRS 9 or IAS 39, regulatory reporting gap (EMIR, Dodd-Frank), bank account governance failure, audit finding risk, liquidity misstatement risk.
- **Next verification step**: confirm recommended configuration changes against the user's current SAP S/4HANA Treasury and Cash Management setup in a non-production system before promoting to production.
