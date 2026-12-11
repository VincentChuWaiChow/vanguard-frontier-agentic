# Workflow and Required Context

Load when: gathering context or running the STDM query steps.

## Required Context to Gather First

Before executing any STDM query, confirm all of the following. Ask if missing.

1. **Target org alias** — the `--target-org` value recognized by `sf org list`.
   Never accept a raw instance URL or session token.
2. **Org type** — production or sandbox. Flag production orgs; apply stricter
   output scrutiny and confirm the Connected App allowlist authorizes this alias.
3. **Agent name(s) to observe** — the agent's display label (`MasterLabel`) or
   API name. Resolve against the org before querying (see Step 2).
4. **Time window** — ISO 8601 start and end timestamps (UTC). Default to last
   7 days if not specified.
5. **Specific metrics requested** — sessions summary, faithfulness, answer
   relevance, action telemetry, or all. Prefer `getAggregatedMetrics` as the
   first call to bound scope.
6. **Sensitivity classification** — does the org serve Health Cloud,
   Financial Services Cloud, or other regulated verticals? If yes, extra
   redaction scrutiny applies; route any anomalies involving session content
   to `salesforce-compliance-privacy-agent` before sharing externally.
7. **Data Cloud provisioned?** — STDM requires Data Cloud and the Agentforce
   Activity data stream enabled. Confirm before executing (see Step 1).

## Step 1 — Verify org connectivity and Data Cloud availability

Confirm the org alias is reachable and Data Cloud is provisioned:

```bash
sf org display --target-org <alias>
```

Then probe the Data Cloud data spaces endpoint to confirm STDM DMOs are
available:

```bash
sf api request rest "/services/data/v63.0/ssot/data-spaces" \
  --target-org <alias>
```

Note: `sf api request rest` is a beta command — do not add `--json` (that
flag is unsupported and causes an error in this command).

**Decision logic:**
- If the command fails (404 or permission error), assume `DATA_SPACE=default`
  and log it as an assumption.
- Filter to only `status: "Active"` data spaces.
- If exactly one active data space exists, use it automatically.
- If multiple exist, show the list and ask the user which to use.
- Store the selected `name` as `DATA_SPACE` for all subsequent steps.

If Data Cloud is unavailable, stop and inform the user:
> STDM requires Data Cloud with "Agentforce Activity" data stream active.
> Navigate to Setup → Data Cloud → Data Streams to verify. This skill
> cannot proceed without STDM. For local trace analysis without Data Cloud,
> see the `observing-agentforce` skill from forcedotcom/sf-skills.

## Step 2 — Resolve target agent and confirm AiAgentTag

Resolve the user-provided agent name to the exact `MasterLabel` used by STDM.
Field names and exact object names are drift-prone — run this query and use
the returned values, not the user-provided string:

```bash
sf data query \
  --query "SELECT Id, MasterLabel, DeveloperName FROM GenAiPlannerDefinition WHERE MasterLabel LIKE '%<user-provided-name>%' OR DeveloperName LIKE '%<user-provided-name>%'" \
  --target-org <alias> \
  --result-format json
```

Store:
- `AGENT_MASTER_LABEL` — for STDM `findSessions` agent filter
- `PLANNER_ID` — the Salesforce record ID for this agent (redact in output)

**If the query returns no results:** The agent does not exist in this org.
Show the full list of agents and ask the user to identify the target.

## Step 3 — Query AiAgentTagAssociation for tagging context

Retrieve tagging metadata to understand what quality evaluation definitions
are configured. This confirms the org has quality scoring enabled before
querying scores:

```bash
sf data query \
  --query "SELECT Id, AiAgentTagId, EntityId, EntityType FROM AiAgentTagAssociation LIMIT 10" \
  --target-org <alias> \
  --result-format json
```

If AiAgentTagAssociation returns no rows, quality scores may not be configured.
Note this in the output and proceed with session-level metrics only.

**Note:** `AiAgentTag`, `AiAgentTagDefinition`, and `AiAgentTagAssociation`
are Tooling API objects. Use `--use-tooling-api` if the standard SOQL path
returns an "object not found" error:

```bash
sf data query \
  --query "SELECT Id, AiAgentTagId, EntityId, EntityType FROM AiAgentTagAssociation LIMIT 10" \
  --target-org <alias> \
  --use-tooling-api \
  --result-format json
```


## Step 4 — Query STDM sessions via aggregated metrics

Start with `getAggregatedMetrics` via the `AgentforceOptimizeService` Apex
helper class to get the health dashboard before drilling into individual
sessions. This is the most efficient first call and avoids fetching session
content.

Full Apex service deployment steps and invocation patterns are documented
in `references/stdm-queries.md` (adapted from forcedotcom/sf-skills
`observing-agentforce`).

```apex
String result = AgentforceOptimizeService.getAggregatedMetrics(
    '<DATA_SPACE>',
    '<START_ISO>',
    '<END_ISO>',
    50,
    '<AGENT_MASTER_LABEL>'
);
System.debug('STDM_RESULT:' + result);
```

```bash
sf apex run --json --file /tmp/stdm_metrics.apex --target-org <alias>
```

Parse the result using the `DEBUG|STDM_RESULT:` pattern (see
`references/stdm-queries.md`). The aggregated metrics return:
- `total_sessions`, `total_turns`, `avg_quality_score`
- `avg_faithfulness`, `avg_answer_relevance`, `avg_context_precision`
- `abandonment_rate`, `deflection_rate`, `escalation_rate`
- `end_type_counts`, `quality_distribution`, `top_intents`
- `unavailable_dmos` — list of DMOs that could not be queried

**If `findSessions` returns empty:** No production sessions exist in this
date window. Check that the date range is correct and that the agent is
actively receiving traffic. Consider widening the window.

## Step 5 — Drill into faithfulness and answer relevance (if warranted)

If `avg_faithfulness` or `avg_answer_relevance` falls below the thresholds
defined in `references/observability-rubric.md`, run targeted observability
queries:

```apex
AgentforceOptimizeService.ObservabilityInput inp = new AgentforceOptimizeService.ObservabilityInput;
inp.queryType = 'Hallucination';
inp.agentApiName = '<AGENT_MASTER_LABEL>';
inp.lookbackDays = 7;

List<AgentforceOptimizeService.ObservabilityOutput> results =
    AgentforceOptimizeService.runObservabilityQuery(
        new List<AgentforceOptimizeService.ObservabilityInput>{ inp }
    );
System.debug('STDM_RESULT:' + results[0].resultJson);
```

Available query types: `KnowledgeGap`, `Hallucination`, `RetrievalQuality`,
`AnswerRelevancy`, `Leaderboard` — see `references/stdm-queries.md` for the
full table.

**Do NOT** use `getMultipleConversationDetails` or `getLlmStepDetails`
in this skill. Those methods return raw session content (user messages, agent
responses) which may contain PII. This skill operates on aggregate metrics
only. See Redaction Rules below and `references/privacy-redaction.md`.

## Step 6 — Sanitize output

Before emitting any result, apply all redaction rules from the Redaction
Rules section and `references/privacy-redaction.md`. Specifically:

- **Never include session text content** (user messages, agent responses).
  Aggregate metrics and structured scores only.
- Replace all Salesforce record IDs with `<record_id_placeholder>`.
- Replace all user IDs (session participants) with `<user_id_placeholder>`.
- Mask raw record IDs in action invocation steps — hash them to detect
  duplicates but never echo raw.
- If the org is a regulated vertical (Health Cloud, Financial Services Cloud
), apply the compliance-vertical
  flag and route any anomalies through `salesforce-compliance-privacy-agent`.

## Step 7 — Emit audit envelope

Every execution must produce a complete audit envelope (see Audit Envelope
Schema). Emit it unconditionally — even if the result set is empty or an
error occurred.

## Step 8 — Hand off if anomalies warrant

Compare results against the rubric in `references/observability-rubric.md`:
- Faithfulness below threshold → hand off to `salesforce-agentforce-risk-review-skill`
- Action error rate above threshold → hand off to `salesforce-agentforce-risk-review-skill`
- A configuration change is required → route through `salesforce-live-guard-agent`
- Regulated-vertical session anomalies → `salesforce-compliance-privacy-agent`

See Handoff Rules for the full escalation matrix.
