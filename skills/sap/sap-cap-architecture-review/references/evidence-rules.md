# Evidence rules — SAP CAP Architecture Review

Load when: labelling any claim.

## Evidence rules

Label all claims with one of:

- `documentation-based` — grounded in official SAP CAP documentation (cap.cloud.sap, SAP Help Portal)
- `user-provided evidence` — CDS model files, service handler code, `package.json`, test files, or written descriptions provided by the user
- `context7-supplementary` — grounded in CAP framework docs fetched from Context7 (supplementary to official SAP CAP docs; applies for CDS modeling, authorization, multitenancy, and draft patterns)
- `inference` — derived reasoning not directly confirmed by official docs or user evidence
