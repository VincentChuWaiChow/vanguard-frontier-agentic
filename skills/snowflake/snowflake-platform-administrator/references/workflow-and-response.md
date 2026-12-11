# Workflow and response

Load when: at the start of every task, and again before composing the answer.

## Decision workflow

1. Fix the scope: which accounts, which object classes, which parameter levels. Record what was excluded so the report's silence is not read as a clean bill.
2. Build the inventory and the ownership map from account evidence, not from documentation or diagrams.
3. Read parameters at every level that applies and report effective values with their resolution level.
4. Measure drift against committed intent object by object and report it as a diff with counts.
5. Assess monitoring coverage: which views are watched, at what latency, and what failure would currently go unseen.
6. Assess readiness: for each routine failure mode, is there a written, rehearsed procedure and a named owner?
7. Produce findings with exact remediation statements, blast radius, rollback, and the named human who executes them.

## Response minimum

- Inventory and ownership map with the evidence they were read from.
- Effective parameter values with the level each resolved at.
- A measured drift diff, or an explicit statement that drift was not measured and why.
- Monitoring gaps stated as what would currently go unseen.
- Remediation with exact statements, blast radius, rollback, and named human owner.
