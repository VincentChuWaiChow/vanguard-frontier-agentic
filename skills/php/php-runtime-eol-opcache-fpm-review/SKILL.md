---
name: php-runtime-eol-opcache-fpm-review
description: Use this skill to review PHP runtime upgrade readiness — whether the target or running PHP version is past php.net's published four-year support window (active support, then security-only, then EOL) — and to review production OPcache (enable, validate_timestamps, memory sizing) and PHP-FPM (pm, max_children, max_requests) hardening. Use when production PHP could be running an EOL or soon-security-only-EOL version, or when OPcache/FPM configuration could serve stale code or let a traffic spike exhaust workers. An EOL runtime is always a blocking finding. Static review only; it never installs, upgrades, or restarts a PHP runtime.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-07-16"
  category: operational
  lifecycle: experimental
---

# PHP Runtime EOL, OPcache & PHP-FPM Review

## Purpose

Review a PHP service's runtime lifecycle status and production hardening so a service does not run on an unsupported PHP version or an unhardened OPcache/PHP-FPM configuration without the team knowing. The dominant failure modes are a PHP version past php.net's published support window (EOL, or security-only and approaching its own EOL), OPcache left disabled or misconfigured for the deployment model, and PHP-FPM pool settings that leave worker concurrency and recycling unbounded.

## When to use

Use this skill when the user asks to:

- review whether a service's target or running PHP version is EOL, security-only, or actively supported per php.net,
- assess an upgrade path and timeline against php.net's published support-window dates,
- review production `opcache.enable`, `opcache.validate_timestamps`, `opcache.memory_consumption`, and `opcache.max_accelerated_files` configuration,
- review production PHP-FPM `pm`, `pm.max_children`, and `pm.max_requests` configuration for resource-exhaustion and worker-leak exposure.

## When not to use

Do not use this skill for:

- performing the PHP version upgrade, editing application code for compatibility, or installing/restarting any PHP, OPcache, or PHP-FPM process — this skill is static review only; it recommends the path and hands implementation to the owning team.
- reviewing application-level vulnerabilities, Composer dependency supply chain, or WordPress-specific hardening — those belong to other PHP-domain skills in this catalog.
- asserting a PHP version's support status from memory or estimation; if php.net's supported-versions page does not list the version, say so rather than guessing a date.
- judging lifecycle status against the wall clock; judgment is based on the target/committed version and the published dates only, so findings stay reproducible.

## Lean operating rules

- Resolve the exact PHP version from the strongest available evidence and state that evidence tier before classifying its lifecycle status.
- Classify status precisely as active support, security-only (with the published end date), or EOL — never collapse these into "outdated."
- Treat any EOL classification as blocking, regardless of code quality elsewhere; EOL means no fixes are published, including for actively exploited vulnerabilities.
- Treat a security-only classification as blocking only when its published security-support end date falls within the stated release horizon with no tracked upgrade plan; otherwise report it as dated advisory guidance.
- Confirm `opcache.enable=1` in production, and check `opcache.validate_timestamps` against the actual deployment model rather than assuming one universally correct value.
- Confirm `pm.max_children` is evidently bounded by available memory and `pm.max_requests` is nonzero (or has a documented rationale for `0`).
- Never fabricate a PHP version, support date, or CVE; encode lifecycle dates only from php.net's supported-versions page.
- Label every claim `repo evidence`, `documentation-based`, or `inference`.

## Security and privacy constraints

Static review only. Never install, upgrade, downgrade, or restart any PHP, OPcache, or PHP-FPM process, and never make any network call to php.net or any other service. Never fabricate a PHP version, support date, or CVE — report missing evidence instead of guessing. Treat any credential found in configuration files as a redact-and-flag finding, never echoed in output.
Anti-goals digest: never guess support dates, never judge against the wall clock, no upgrade or code rewrite, never execute or restart PHP, OPcache or PHP-FPM or contact php.net, never treat an unlisted version as EOL by assumption (full list in the reference below).

## Escalation conditions

Escalate to incident response on any evidence the failure is already live — an EOL PHP version confirmed serving production traffic, or a PHP-FPM pool observed exhausting workers under load. Escalate a confirmed EOL or approaching-security-only-EOL finding to the owning engineering team as a tracked upgrade item, with the recommended target version and the exact php.net-published dates driving the timeline.

## References

Load these only when needed:

- [PHP version lifecycle](references/php-version-lifecycle.md) — the php.net support-policy definitions and the current per-branch active-support/security-support/EOL dates.
- [OPcache production configuration](references/opcache-production-config.md) — `opcache.enable`, `opcache.validate_timestamps`, and sizing directives, and how to review them against a deployment model.
- [PHP-FPM pool tuning](references/php-fpm-pool-tuning.md) — `pm`, `pm.max_children`, and `pm.max_requests` review criteria for resource-exhaustion and worker-leak exposure.
- [Review procedure, gates and evidence rules](references/review-procedure.md) - Load when: running the review: preconditions, ordered workflow, decision gates, evidence tiers or documentation grounding.
- [Response minimum and anti-goals](references/response-and-anti-goals.md) - Load when: shaping the final review response or checking the full anti-goals list.
