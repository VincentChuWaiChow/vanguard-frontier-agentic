# Domain taxonomy

Load when: classifying which .NET domain a task belongs to.

## Domain taxonomy

| Domain | Covers |
|--------|--------|
| `language-runtime` | C# language correctness, async/await, cancellation, disposal, nullable reference types, allocations, AOT/trimming hazards |
| `api-architecture` | ASP.NET Core API design, middleware ordering, routing, model binding, minimal APIs vs controllers, filters |
| `identity-authz` | Authentication, authorization, ASP.NET Core Identity, claims, policies, token validation |
| `data-access` | EF Core modeling, query shape, migrations review, change tracking, N+1, transactions |
| `testing-quality` | .NET test design, xUnit/NUnit/MSTest quality, fakes/mocks, coverage signal, flakiness |
| `supply-chain` | CI workflow and NuGet supply-chain integrity, package pinning, restore sources, signing posture |
| `performance-aot` | Hot-path performance, allocations, Native AOT, trimming, startup, benchmark review |
| `observability` | In-app OpenTelemetry wiring — tracing, metrics, logging instrumentation and exporter configuration |
| `cloud-native` | .NET Aspire app model, service composition, resource wiring, cloud-native posture |
