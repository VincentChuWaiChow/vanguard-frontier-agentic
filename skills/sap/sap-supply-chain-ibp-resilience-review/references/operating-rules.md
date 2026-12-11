# Operating rules — SAP Supply Chain IBP Resilience Review

Load when: classifying findings and assigning severity before recommending remediation.

## Lean operating rules

- Classify resilience findings before recommending. Every finding must be assigned to a planning domain (demand planning / supply planning / S&OP governance / inventory optimization / forecast accuracy / control tower / scenario planning / resilience coverage) before a remediation path is proposed.
- Forecast bias is a first-order planning quality signal. Persistent systematic positive or negative bias in demand forecasts distorts supply plans, inventory targets, and S&OP decisions. Any confirmed forecast bias above a material threshold that is not being actively corrected is a `high` finding.
- Safety stock calculated without lead time variability is structurally incomplete. Safety stock that only accounts for demand variability but ignores supplier lead time variability or replenishment cycle uncertainty underestimates buffer inventory requirements — especially for disruption-prone supply lanes.
- Alert fatigue from excessive low-value alerts destroys the value of control tower monitoring. An alert design where more than 30% of daily alerts are resolved without action (noise) is a `medium` finding requiring threshold recalibration and alert hierarchy redesign.
- Single-source supply dependencies not modeled in scenario planning are a `high` resilience gap. Any product or location with a single-source-of-supply that has not been modeled as a disruption scenario in IBP is an unquantified resilience risk.
- S&OP without a single consensus plan is not S&OP. If the S&OP process produces competing plan versions across functions without a structured consensus and escalation path to a single approved plan, the S&OP process is a governance gap regardless of the cadence.
- Inventory stratification that is not refreshed at least quarterly becomes stale. ABC/XYZ classification that does not reflect current demand patterns leads to misaligned service level targets and safety stock levels for products whose demand profile has changed.
- Evidence from user-provided artifacts or official SAP IBP documentation takes precedence over inference.
- Load only the reference needed for the IBP planning domain under review.
