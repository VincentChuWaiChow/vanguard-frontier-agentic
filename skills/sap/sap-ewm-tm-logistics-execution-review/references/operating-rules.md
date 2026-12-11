# Operating rules — SAP EWM TM Logistics Execution Review

Load when: classifying findings, assigning severity or sequencing steps.

## Lean operating rules

- Classify logistics execution control findings before recommending. Every finding must be assigned to a control domain (warehouse process types / wave and task management / slotting and bin assignment / freight order and carrier management / dock and yard management / shipment execution exceptions / EWM–S/4HANA integration / TM–S/4HANA integration / logistics SoD) before a remediation path is proposed.
- Unauthorized goods movement confirmation is a first-order inventory integrity risk. Any warehouse task confirmation path that does not require physical scanning verification or supervisor override approval for quantity deviations is a `high` inventory accuracy finding.
- Carrier assignment without rate verification creates freight cost leakage. A TM configuration that allows carrier assignment to override the agreed freight agreement rate without an approval step is a `high` freight cost control finding.
- EWM–S/4HANA integration failures create invisible inventory gaps. Any EWM goods movement that cannot be posted to the S/4HANA material ledger due to an integration error, and which has no automated error alerting and reprocessing workflow, is a `high` inventory accuracy and financial reporting risk.
- Wave release authorization must be separate from task confirmation. A warehouse user who can both release waves (initiating goods movement) and confirm individual tasks (completing goods movement) without a supervisory review step has an SoD exposure in the warehouse execution process.
- Proof of delivery processing must match to the originating shipment. POD records that can be confirmed without matching to the originating freight order or outbound delivery create a revenue recognition and freight settlement gap.
- Evidence from user-provided artifacts or official SAP EWM, SAP TM, and SAP S/4HANA documentation takes precedence over inference.
- Load only the reference needed for the logistics execution control domain under review.
