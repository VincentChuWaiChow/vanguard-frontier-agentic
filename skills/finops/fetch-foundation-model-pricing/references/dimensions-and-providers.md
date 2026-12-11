# Pricing dimensions and providers in scope

Load when: choosing which price dimensions or providers to cover.

## Pricing dimensions

| Dimension | Unit | Applies to |
|---|---|---|
| Input tokens | per 1M tokens | All text models |
| Output tokens | per 1M tokens | All text models |
| Cached input tokens | per 1M tokens | Models with context caching (Anthropic, Gemini, Bedrock) |
| Batch input tokens | per 1M tokens | Models with async batch mode (Anthropic, OpenAI, Bedrock) |
| Batch output tokens | per 1M tokens | Models with async batch mode |
| Images (input) | per image or per 1K images | Multimodal models |
| GPU-hour | per hour per GPU type | Self-hosted / dedicated endpoints (Vertex AI, Bedrock provisioned throughput, Azure PTU) |

## Providers in scope

| Provider | Deployment target | Reference |
|---|---|---|
| Anthropic | Direct API | references/providers.md |
| OpenAI | Direct API | references/providers.md |
| Google | Vertex AI | references/providers.md |
| AWS | Bedrock | references/providers.md |
| Azure | Azure OpenAI Service | references/providers.md |
| OCI | Generative AI Service | references/providers.md |
