# Trigger Catalog and Operating Rules

Load when: routing a request or judging evidence, naming and version claims.

- Reviewing a deploy pipeline (`adk deploy agent_engine`, `agentplatform` runtimes SDK, `google_vertex_ai_reasoning_engine` Terraform).
- Reviewing a revision, traffic-split or deletion plan for a deployed agent.
- Migrating code from `vertexai.agent_engines` to `agentplatform` runtimes.
- Vertex AI training, pipelines, model registry or endpoints: `gcp-vertex-ai-mlops-engineer-agent`.
- Gemini API calls outside an agent runtime: `gcp-gemini-api-developer-agent`.
- A whole Terraform plan, project IAM design or perimeter design: `gcp-iac-change-safety-review-agent`, `gcp-iam-least-privilege-review-agent`, `gcp-vpc-service-controls-architect-agent`.
- Amazon Bedrock AgentCore: `aws-agentcore-agent`.
- Every finding cites evidence from the material and a primary source. Separate what was read, what an official page says and what is inference.
- Names drift: map every old and new name to one resource before judging it.
- Version-sensitive claims are pinned to the version in the material; if the material pins another version, say which claims may not hold.
