# Operating rules — SAP Treasury Cash Risk Review

Load when: classifying findings and assigning severity before recommending remediation.

## Lean operating rules

- Classify treasury control findings before recommending. Every finding must be assigned to a treasury control domain (cash position and liquidity / bank account management / in-house cash and payment factory / financial instruments / hedge and exposure management / payment fraud controls / treasury SoD) before a remediation path is proposed.
- Single-user payment release authority is a first-order fraud risk. Any configuration allowing one user to create, approve, and release a payment to an external bank account without a second authorized approver is a `critical` finding. Escalate before other remediation.
- Unauthorized bank account creation is a high-severity governance gap. A BAM configuration that allows bank account records to be created or modified without a documented four-eyes approval workflow exposes the entity to unauthorized external payment destination risk. Classify as `high`.
- Hedge documentation deficiency creates accounting and audit risk. Missing or incomplete hedge designation documentation under IFRS 9 or IAS 39 — including missing effectiveness testing results, incomplete hedge relationship designations, or undocumented risk component identification — is a `high` finding that may trigger derecognition or restatement.
- Cash position accuracy depends on memo record governance. Memo records that can be created or modified without authorization controls distort the cash position view and may support fraudulent cash concentration decisions. Assess memo record authorization as part of cash position review.
- Payment factory aggregation requires dual-control verification. In-house cash payment factories that aggregate and release external payments must enforce dual-control at the aggregation stage — not only at the individual payment request stage. A single approver at the aggregation level with no second reviewer is a fraud control gap.
- Treasury SoD must be enforced at the SAP authorization object level. Process-level SoD descriptions without corroborating SAP authorization object evidence (e.g., F_PAYR_BUK, F_REGU_BUK, TR_BANKI, TR_BANKA) are classified as `inference` and must be confirmed with user-provided role exports.
- Evidence from user-provided artifacts or official SAP S/4HANA Treasury and Cash Management documentation takes precedence over inference.
- Load only the reference needed for the treasury control domain under review.
