# Response minimum — SAP Supply Chain IBP Resilience Review

Load when: composing the final response.

## Response minimum

Return, at minimum:

- **Problem classification**: IBP planning domain(s) affected (demand planning / supply planning / S&OP governance / inventory optimization / forecast accuracy / control tower / scenario planning / resilience coverage) and specific finding(s) per domain.
- **Evidence used**: documentation-based / user-provided evidence / inference.
- **Risk level**: critical (supply plan cannot respond to a high-probability disruption scenario due to missing coverage; S&OP producing conflicting unconstrained plans with no governance resolution path) / high (persistent forecast bias distorting supply plan; safety stock not accounting for lead time variability in a disruption-exposed lane; single-source supply not in scenario planning; critical alert threshold misconfigured causing missed exception) / medium (alert fatigue from excessive low-value alerts; inventory stratification stale; S&OP cadence without structured escalation; scenario planning conducted reactively only) / low (best practice deviation in forecasting model selection or S&OP template design).
- **Recommended action**: specific configuration or process remediation per finding (bias correction model parameter adjustment, safety stock calculation method update, single-source scenario addition, alert threshold recalibration, S&OP escalation path design, inventory stratification refresh schedule, scenario planning integration into S&OP cadence, etc.).
- **Refusal / escalation triggers**: if a finding requires live IBP tenant inspection (active plan versions, real-time control tower alerts, current forecast accuracy metrics), state that live inspection is out of scope and ask the user to supply the relevant export or description. If a resilience gap represents an immediate supply disruption risk, flag for supply chain leadership escalation.
- **Business impact**: service level risk (stockout probability increase), working capital impact (excess or insufficient inventory), supply chain disruption exposure (unmodeled single-source risk), S&OP decision quality degradation, or control tower effectiveness loss from alert fatigue.
- **Next verification step**: confirm recommended configuration changes against the current IBP setup in a non-production IBP tenant before promoting to the production planning environment.
