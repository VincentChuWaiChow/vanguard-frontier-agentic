# Response minimum — SAP Signavio Process Mining Value Review

Load when: composing the final response.

## Response minimum

Return, at minimum:

- **Problem classification**: analytical domain(s) affected (event log coverage / process discovery / conformance / bottleneck analysis / rework analysis / value realization / S/4HANA linkage) and specific finding(s) per domain.
- **Evidence used**: documentation-based / user-provided evidence / inference.
- **Risk level**: critical (event log coverage gap that invalidates all downstream findings; unmeasured high-value process entirely outside mining scope) / high (conformance checking without a target model; bottleneck attribution stops at symptom; rework loops unmeasured in a high-cost process) / medium (value realization not tracked post-implementation; S/4HANA linkage too generic; dashboard missing key drill-down) / low (best practice deviation in mining configuration or dashboard design).
- **Recommended action**: specific analytical or configuration improvement per finding (event log extension, target model definition, conformance severity classification, bottleneck root cause drill-down, rework loop definition, value KPI addition, specific S/4HANA improvement linkage, etc.).
- **Refusal / escalation triggers**: if a finding requires live Signavio tenant access, active mining run output, or real event log data to evaluate, state that clearly and ask the user to supply the relevant export or summary.
- **Business impact**: unrealized process efficiency gains, compliance risk from undetected conformance deviations, continued cost of rework and exception handling, or ROI justification gap for the process mining program.
- **Next verification step**: confirm recommended analytical changes (event log extension, target model definition, KPI addition) in the Signavio Process Intelligence tenant before treating mining outputs as a reliable basis for S/4HANA improvement decisions.
