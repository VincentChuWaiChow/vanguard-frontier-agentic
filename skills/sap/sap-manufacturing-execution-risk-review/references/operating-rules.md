# Operating rules — SAP Manufacturing Execution Risk Review

Load when: classifying findings and assigning severity before recommending remediation.

## Lean operating rules

- Classify manufacturing execution control findings before recommending. Every finding must be assigned to a manufacturing control domain (production order governance / capacity planning and scheduling / MRP exception management / shop-floor integration / QM integration / backflush and goods movement / manufacturing exceptions / manufacturing SoD) before a remediation path is proposed.
- Quality hold bypass is a first-order product quality and compliance risk. Any configuration that allows a material to be transferred from quality inspection stock to unrestricted use without an authorized quality usage decision is a `critical` finding in regulated industries and a `high` finding in all others. Escalate before other remediation in regulated environments (pharmaceuticals, food, medical devices, aerospace).
- Uncontrolled backflush creates invisible inventory inaccuracy. A backflush configuration that flushes component consumption at milestone confirmation without physical count verification creates a material consumption discrepancy risk. Classify combined backflush authority and goods movement adjustment authority as a `high` SoD finding.
- MRP exception backlogs signal systemic planning failures. Unresolved MRP exception messages above a defined threshold — especially exception 30 (reschedule out, surplus inventory) and exception 60 (cancel, excess planned order) — represent over-procurement risk. Unresolved exception 10 (bring forward) and exception 20 (reschedule in) represent production schedule risk. Both require systematic exception resolution governance.
- Shop-floor integration errors create invisible production order status gaps. Any DM/MES-to-SAP-PP integration error that leaves a production order in an incorrect status (released but not confirmed in SAP when the actual operation is complete on the shop floor) causes inventory inaccuracy and delivery performance measurement failures.
- Production order release without availability check creates downstream shortage risk. A production order released without a completed availability check (missing parts list review) creates a material shortage risk on the shop floor — components may not be available when the production order reaches the relevant operation.
- Evidence from user-provided artifacts or official SAP PP, SAP S/4HANA Manufacturing, SAP Digital Manufacturing, and SAP QM documentation takes precedence over inference.
- Load only the reference needed for the manufacturing control domain under review.
