# Authentication, Model Selection and Python Quick Start

Load when: setting up authentication, choosing a Gemini model ID or writing a first Python call.

## Authentication

```bash
# Application Default Credentials (ADC) — preferred
export GOOGLE_CLOUD_PROJECT='your-project-id'
export GOOGLE_CLOUD_LOCATION='global'  # Use 'global' for automatic region routing
export GOOGLE_GENAI_USE_VERTEXAI=true
```

## Model Selection

- `gemini-3.1-pro-preview` — complex reasoning, coding, research (1M tokens)
- `gemini-3-flash-preview` — fast, balanced, multimodal (1M tokens)
- `gemini-3.1-flash-lite-preview` — high-frequency lightweight tasks
- `gemini-3-pro-image-preview` — image generation and editing
- `gemini-live-2.5-flash-native-audio` — Live Realtime API (bidirectional audio/video)
- DEPRECATED (do not use): gemini-2.0-*, gemini-1.5-*, gemini-1.0-*, gemini-pro

## Quick Start (Python)

```python
from google import genai
client = genai.Client  # picks up env vars automatically
response = client.models.generate_content(
    model="gemini-3-flash-preview",
    contents="Explain transformer architecture"
)
print(response.text)
```
