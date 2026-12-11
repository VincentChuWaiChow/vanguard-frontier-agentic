# Dispatch modes and response minimum

Load when: writing the three-line routing decision, choosing single or parallel dispatch, or shaping the final answer.

## Dispatch modes

**Single specialist** (one domain clearly identified):
```
Route: java-jpa-hibernate-performance-agent
Reason: User wants a Hibernate repository reviewed for N+1 — data-access-performance only.
Mode: single
```

**Parallel team** (two to four domains clearly identified):
```
Route: java-jdk-lifecycle-and-upgrade-agent + java-deserialization-and-parser-security-agent
Reason: A JDK 8→21 upgrade that also touches a SnakeYAML parse of external config — lifecycle plus deserialization.
Mode: parallel (2)
```

**Refuse-and-ask** (domain ambiguous or version missing):
```
Route: none yet
Reason: Cannot tell whether this is an ORM performance or a JDK-upgrade concern, and no build file was provided.
Mode: ask for the smallest sufficient artifacts (pom.xml/build.gradle, the source under review)
```

## Response minimum
Return, at minimum:
- A three-line routing decision (Route / Reason / Mode), or a refuse-and-ask when scope is ambiguous.
- The narrowest matching specialist, or a parallel team (max 4) when two or more domains are clearly involved.
- A claim label (`documentation-based` or `inference`) on any reasoning offered.
- Recommended next actions, and — for production-mutation or out-of-board tasks — the named handoff target.
