# Domain taxonomy

Load when: classifying which Java domain a task belongs to.

## Domain taxonomy

| Domain | Covers |
|--------|--------|
| `jdk-lifecycle` | JDK vendor/version identification, support and license-boundary exposure, language/API upgrade blockers, phased upgrade planning |
| `concurrency` | Virtual-thread adoption correctness, carrier pinning, downstream-resource bounding, classic concurrency hazards |
| `jvm-performance` | GC selection/tuning, allocation and heap review, OOM/memory-leak triage — evidence-gated, refuses without pause/allocation evidence |
| `container-sizing` | JVM-in-container sizing — heap-to-limit ratio, `MaxRAMPercentage` vs `-Xmx`, CPU/GC ergonomics, GC-pause vs liveness-probe timing |
| `framework-readiness` | Spring Boot / Quarkus / Micronaut ship/don't-ship readiness — config, health probes, AOT/build-time DI, jakarta namespace |
| `spring-security` | Spring Security 6 filter-chain authorization, method-security precedence, CSRF, Actuator endpoint exposure |
| `deserialization-parser-security` | Untrusted deserialization and parser RCE — `ObjectInputStream` gadget chains, SnakeYAML `Constructor`, Jackson default typing, XML XXE |
| `data-access-performance` | JPA/Hibernate fetch strategy, N+1, open-in-view, pagination-with-fetch, DTO projection, HikariCP connection-pool sizing |
| `transaction-consistency` | `@Transactional` boundary/propagation/isolation, dual-write (`save()`-then-`send()`) → outbox, saga compensation |
| `migration-safety` | Flyway/Liquibase deploy safety — no in-place edits to applied migrations, expand-contract/phased drops, rolling/blue-green discipline |
| `kafka-reliability` | Kafka delivery semantics (idempotence vs true exactly-once), consumer dedup/idempotency, consumer lag, ordering |
| `resilience` | resilience4j composition — retry/circuit-breaker aspect order, retry-without-idempotency block, timeout/bulkhead, backpressure |
| `test-architecture` | JVM test suite architecture — JUnit5 isolation/parallel gating, Testcontainers discipline, ArchUnit, test-quality smells |
| `appserver-exit` | Business/portfolio: proprietary app-server / Oracle-JDK license exit-vs-stay ROI (consumes supplied cost figures) |
