# Health Vietnam MCP Server

- Maintainer: Health Vietnam (`healthvietnam`)
- Status: community MCP reference (`CC-BY-4.0`)
- Landing page: <https://healthvietnam.com/en/ai-agent>
- Source: <https://github.com/healthvietnam/healthvietnam.com>
- Discovery manifest: <https://healthvietnam.com/.well-known/mcp.json>
- OpenAPI specification: <https://healthvietnam.com/openapi.json>
- Auth model: zero authentication (public Streamable HTTP at `https://healthvietnam.com/mcp`)
- Mutation risk: read-only (`mutation_capable: false`); stateless medical reference retrieval and deterministic clinical score calculations only
- Last verified: 2026-12-19

## Install/config

Add `https://healthvietnam.com/mcp` as a Streamable HTTP remote MCP endpoint in your agent client (Claude Code, Cursor, Codex, Gemini CLI, Kiro, or Windsurf):

```json
{
  "mcpServers": {
    "health-vietnam": {
      "type": "streamable-http",
      "url": "https://healthvietnam.com/mcp"
    }
  }
}
```

The repository also packages 5 companion `SKILL.md` skills under `skills/` (clinical Q&A, lab-result interpretation, maternal/family wellness, nutrition planning, and multilingual health navigation) and 16 core privacy-preserving browser calculators covering 8 live languages (`vi`, `en`, `zh`, `th`, `id`, `lo`, `km`, `my`) plus a 15-language taxonomy directory.

## Security notes

All 12 exposed MCP tools (`search_medical_guides`, `get_medical_knowledge_graph`, `search_medical_hubs`, `list_health_topics`, `recommend_clinical_tools`, `calculate_health_metric`, `get_clinical_methodology`, `get_health_quiz_methodology`, `calculate_vn_salary_benefits`, `search_medical_directory`, `search_healthcare_jobs`, `get_career_knowledge_graph`) are strictly read-only and stateless (`mutation_capable: false`, `requires_credentials: false`). Although no API tokens are required, client prompts traverse public HTTPS (`requires_egress: true`): never transmit patient-identifiable data (PHI) or protected health records, and treat outputs strictly as educational medical references rather than licensed clinical diagnosis.
