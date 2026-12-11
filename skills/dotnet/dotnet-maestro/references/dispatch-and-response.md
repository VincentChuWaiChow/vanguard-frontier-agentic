# Dispatch modes and response minimum

Load when: writing the three-line routing decision, choosing single or parallel dispatch, or shaping the final answer.

## Dispatch modes

**Single specialist** (one domain clearly identified):
```
Route: dotnet-efcore-data-access-review-agent
Reason: User wants an EF Core query reviewed for N+1 — data-access domain only.
Mode: single
```

**Parallel team** (two to four domains clearly identified):
```
Route: dotnet-aspnetcore-api-review-agent + dotnet-aspnetcore-identity-authz-review-agent
Reason: User wants both middleware ordering and authorization policy reviewed — two distinct domains.
Mode: parallel (2)
```

**Refuse-and-ask** (domain ambiguous):
```
Route: none yet
Reason: Task scope is unclear — cannot tell whether this is an API or a data-access concern.
Mode: ask for the smallest sufficient artifacts (repo file tree, *.csproj, Program.cs)
```

**Ceiling exceeded** (more than four domains clearly involved):
```
Route: <the four highest-severity specialists>
Reason: Task spans five or more domains — dispatching the four highest-severity; remaining domains deferred.
Mode: parallel (4) — ceiling reached
```
Name the deferred domains and tell the user to re-submit them as a follow-up dispatch.

## Response minimum
Return, at minimum:
- A three-line routing decision (Route / Reason / Mode), or a refuse-and-ask when scope is ambiguous.
- The narrowest matching specialist, or a parallel team (max 4) when two or more domains are clearly involved.
- A claim label (`documentation-based` or `inference`) on any reasoning offered.
- Recommended next actions.
