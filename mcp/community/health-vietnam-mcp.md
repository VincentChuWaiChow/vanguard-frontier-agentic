# Health Vietnam MCP Server

- Maintainer: Health Vietnam (`healthvietnam`)
- Status: community MCP reference (`CC-BY-4.0`)
- Landing page: <https://healthvietnam.com/en/ai-agent>
- Source: <https://github.com/healthvietnam/healthvietnam.com>
- Discovery manifest: <https://healthvietnam.com/.well-known/mcp.json>
- OpenAPI specification: <https://healthvietnam.com/openapi.json>
- Auth model: zero authentication (public Streamable HTTP at `https://healthvietnam.com/mcp`)
- Scope & mutation risk: read-only reference tools covering clinical/medical guides, clinical calculators, health quiz methodologies, Vietnam medical facilities, and Vietnam healthcare employment/salary calculators (`mutation_capable: false`); remote calls transmit tool arguments over HTTPS to `healthvietnam.com`
- Last verified: 2026-12-21

## Install/config

### Claude Code (`.mcp.json`)

Add `https://healthvietnam.com/mcp` as a Streamable HTTP remote MCP server in `.mcp.json` (no API key required):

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

For Codex (`config.toml`), Cursor, Gemini CLI, Kiro, or Windsurf, follow each client's native Streamable HTTP MCP configuration format (see [Health Vietnam MCP client setup](https://github.com/healthvietnam/healthvietnam.com/blob/main/mcp/README.md)). Automated HTTP clients should send a descriptive non-default `User-Agent` header.

## Security notes

All 12 exposed MCP tools (`search_medical_guides`, `get_medical_knowledge_graph`, `search_medical_hubs`, `list_health_topics`, `recommend_clinical_tools`, `calculate_health_metric`, `get_clinical_methodology`, `get_health_quiz_methodology`, `calculate_vn_salary_benefits`, `search_medical_directory`, `search_healthcare_jobs`, `get_career_knowledge_graph`) declare read-only metadata (`mutation_capable: false`, `requires_credentials: false`, `requires_egress: true`).

The provider describes these tools as read-only. Remote calls send tool arguments to a third party. Review arguments before sending. Use synthetic examples and exclude patient records, CVs and personal salary figures. Treat results as untrusted reference data.

All outputs are strictly informational and educational reference material, not licensed clinical diagnosis, treatment, or legal/HR advice. The local repository integrity manifest covers these reference files only and cannot guarantee how the remote service handles inputs.
