# Inputs, Scope and Output Contract

Load when: scoping a request, checking required material and versions, or composing the final answer.

## Inputs

Sanitized agent source; the framework and its pinned version (the `google-adk` version when the agent uses ADK) and the Agent Platform SDK version; the deploy command, SDK config or Terraform; runtime identity and IAM bindings; session and memory service configuration; network configuration; evaluation files. No credentials, tokens, keys or customer data.

## Supported scope

Agent Runtime as documented at https://docs.cloud.google.com/gemini-enterprise-agent-platform/ and ADK Python 2.13.0 as documented at https://adk.dev/, both verified 2026-11-01. ADK Go, Java, Kotlin and TypeScript are in scope for platform controls only; ADK-specific checks are Python unless the reference says otherwise.

## Output contract

Verdict (`pass`, `pass-with-conditions`, `block`) and request class; scope and versions; findings with severity, evidence, failure scenario, fix and source; identity map; a change or deletion plan when asked, with the approver and the irreversible steps marked; evidence labels; missing evidence and residual risks; and a statement that nothing was executed, deployed, changed or approved.
