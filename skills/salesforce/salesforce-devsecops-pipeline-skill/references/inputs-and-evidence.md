# Inputs and Evidence

Load when: checking the required inputs or the evidence needed to support a finding.

## Minimum payload (required inputs)
- SCA output: PMD rule violations, ESLint issues, RetireJS CVEs, tool version, scan scope (full org vs. delta).
- Sandbox inventory relevant to the pipeline: sandbox type, data masking configuration, last refresh date.
- Change inventory: metadata types being deployed, destructive change manifest (if any), field type changes.
- CI/CD pipeline configuration summary: gate names, pass/fail criteria, tool integrations.
- Context: deployment target environment (sandbox, staging, production), release timeline, regulatory framework.

## Evidence requirements
- SCA output with rule IDs and finding counts is required for step 1; absence produces "insufficient evidence — assume all gates unverified".
- Sandbox inventory with masking configuration is required for step 3.
- Metadata deployment manifest is required for step 4; absence produces "change impact assessment not possible".
- CI/CD pipeline configuration or gate summary is required for step 5.
- Absence of any required input produces an "insufficient evidence" note with conservative (worst-case) rating for that domain.
