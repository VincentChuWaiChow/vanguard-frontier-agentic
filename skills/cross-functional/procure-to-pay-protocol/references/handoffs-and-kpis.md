# Handoff rules and KPIs

Load when: preparing a handoff capsule or reporting process KPIs.

## Handoff rules
- Every handoff carries a structured capsule: matter_id, po_id, current_stage, gate_outcomes, sod_status, open_questions, do_not_do_list.
- Supply Chain owns requisition through goods receipt; Finance owns invoice processing through payment.
- d365-security-sod-governance-agent is invoked at PO approval and again at payment authorization if personnel assignments have changed.
- No agent releases a vendor payment — all payments require a human-authorized payment run.

## KPIs
- Purchase order cycle time (requisition to PO confirmation)
- Three-way match rate (first-pass match without manual intervention)
- Invoice processing time (receipt to posting)
- Payment on-time rate (payments within agreed vendor terms)
- SoD violation rate (conflicts detected per period)
