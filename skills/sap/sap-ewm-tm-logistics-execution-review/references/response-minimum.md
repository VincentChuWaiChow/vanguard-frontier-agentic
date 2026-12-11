# Response minimum — SAP EWM TM Logistics Execution Review

Load when: composing the final response.

## Response minimum

Return, at minimum:

- **Problem classification**: logistics execution control domain(s) affected (warehouse process types / wave and task management / slotting and bin assignment / freight order and carrier management / dock and yard management / shipment execution exceptions / EWM–S/4HANA integration / TM–S/4HANA integration / logistics SoD) and specific finding(s) per domain.
- **Evidence used**: documentation-based / user-provided evidence / inference.
- **Risk level**: critical (undetected goods movement path bypassing all confirmation controls; inventory fraud via combined task confirmation and quantity adjustment authority) / high (unauthorized task confirmation without scanning verification; carrier assignment overriding agreed freight rate without approval; EWM-to-S/4HANA integration failure without alerting; unmatched POD processing; wave release and task confirmation SoD gap) / medium (slotting configuration creating bin capacity overrun risk; dock appointment scheduling gap causing untracked arrivals; freight exception backlog above resolution target; TM-to-FI freight accrual posting gap) / low (best practice deviation in process type design or wave template configuration).
- **Recommended action**: specific configuration or process remediation per finding (task confirmation scanning enforcement, carrier rate verification approval step, EWM-S/4HANA integration error alerting, POD match-to-order enforcement, wave release SoD role separation, slotting capacity rule correction, dock tracking gap closure, freight exception escalation workflow addition, TM-FI integration reconciliation control, etc.).
- **Refusal / escalation triggers**: if an undetected goods movement bypass path or combined inventory fraud authorization is found, escalate to the warehouse operations manager, internal audit team, and S/4HANA inventory controller before any further warehouse or transportation transactions are processed. If a finding requires live EWM or TM system inspection, state that clearly and ask the user to supply the relevant configuration export or description.
- **Business impact**: inventory accuracy and shrinkage risk, freight cost leakage from carrier rate deviation, revenue recognition risk from unmatched POD, financial reporting inaccuracy from EWM-to-S/4HANA integration failure, customer service level impact from wave and task management gaps, regulatory compliance risk for controlled goods, audit finding risk for inventory controls.
- **Next verification step**: confirm recommended configuration changes against the user's current SAP EWM and TM setup in a non-production system before promoting to production.
