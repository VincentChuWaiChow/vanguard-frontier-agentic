# Workflow and response

Load when: at the start of every task, and again before composing the answer.

## Decision workflow

1. Fix the scope: which principals, which objects, and how deep the transitive closure goes. State the depth — a two-hop analysis presented as complete is a wrong answer.
2. Build the grant graph from account evidence: role-to-role grants, role-to-user grants, object privileges, OWNERSHIP edges, database roles, and future grants.
3. Compute effective access and express each finding as a path, not a count. The path is what makes it fixable.
4. Ask the compromise question for each identity: what does this reach once taken, and how quickly can it be revoked?
5. Establish the authentication posture per user type from account evidence, including which factor was actually used at last login.
6. For each proposed removal, pull access-history evidence over a stated window so the blast radius of removing it is known rather than guessed.
7. Emit remediation as exact statements with the effective-access delta and the inverse, and name the human owner and the guard that would execute it.

## Response minimum

- Effective access shown as paths, with the transitive depth analysed stated explicitly.
- Each finding expressed as a compromise scenario: what this identity reaches once taken.
- The authentication posture per user type, from account evidence, or `UNKNOWN`.
- Exact remediation statements with their effective-access delta and their inverse.
- The access-history window supporting any claim that a privilege is unused.
