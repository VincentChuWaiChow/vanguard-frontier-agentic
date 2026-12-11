# Operating rules — SAP Release and Change Collision Review

Load when: classifying findings and assigning severity before recommending remediation.

## Lean operating rules

- Overtake risk requires object-level evidence. A claim that "transports are sequenced correctly" is not sufficient to dismiss overwrite risk. Object-level analysis confirming that no two parallel transports modify the same repository object is required to classify overtake risk as managed.
- Downgrade protection must be active in production. Any SAP production client without downgrade protection configured is a release governance gap regardless of the perceived need. Bypasses must be documented, authorized, and time-limited.
- Retrofit completeness is a dual landscape integrity requirement. In dual landscapes, every productive change must be retrofitted to the main development line before the next main release. A retrofit backlog is a collision-in-waiting for the next development cycle.
- Change record coverage must be 100% for production transports. Any transport imported into production without a linked, approved change record is an ungoverned change. Emergency changes are not exempt — they require post-change documentation and approval review.
- Parallel project collision detection must be proactive, not reactive. Discovering object conflicts at production import is too late. Collision detection must be embedded into the quality system import gate and resolved before production release.
- Do not fabricate transport object lists, import queue states, or ChaRM change record counts. Only classify findings the user has provided from their actual transport documentation or change management reports.
- Evidence from official SAP ChaRM, STMS, and Cloud ALM documentation takes precedence over memory or training data.
