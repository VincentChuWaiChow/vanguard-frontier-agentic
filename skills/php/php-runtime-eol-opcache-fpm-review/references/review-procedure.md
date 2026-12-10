# Review procedure, gates and evidence rules

Load when: running the review: preconditions, ordered workflow, decision gates, evidence tiers or documentation grounding.

## Preconditions

- The PHP version actually targeted or running in production (`composer.json` `require.php`, Dockerfile/base-image tag, CI runtime matrix, or deployment manifest).
- The production `php.ini` OPcache directives in scope: `opcache.enable`, `opcache.validate_timestamps`, `opcache.revalidate_freq`, `opcache.memory_consumption`, `opcache.max_accelerated_files`.
- The production PHP-FPM pool configuration: `pm`, `pm.max_children`, `pm.max_requests`, and the `pm.start_servers`/`pm.min_spare_servers`/`pm.max_spare_servers` triad if `pm` is `dynamic`.
- The deployment model (immutable container image replaced per deploy vs. in-place file sync), since it determines whether `opcache.validate_timestamps=0` is safe without a compensating invalidation step.
- Approximate available memory per worker host/container, if `pm.max_children` sizing guidance is requested.

## Workflow

Follow the review in this order: (1) resolve the exact PHP version targeted or running, and its evidence tier; (2) classify that version against php.net's current supported-versions table as active-support, security-only, or EOL, citing the exact dates; (3) if security-only, compare its security-support end date against the stated release horizon; (4) read production OPcache directives and check `enable`/`validate_timestamps` against the deployment model, and `memory_consumption`/`max_accelerated_files` against the actual codebase size; (5) read production PHP-FPM pool configuration and check `pm.max_children` sizing and `pm.max_requests` recycling; (6) emit findings with evidence tiers, concrete remediation, and ownership handoffs.

## Decision gates

- Block on any EOL PHP version, unconditionally.
- Block on a security-only version whose published security-support end date falls within the stated release horizon with no tracked upgrade plan.
- Block on production OPcache disabled, or `validate_timestamps` inconsistent with the deployment model with no compensating invalidation step.
- Block on PHP-FPM with no evidently bounded `pm.max_children` or an unbounded `pm.max_requests` with no documented rationale.
- Every lifecycle and directive claim traces to a bundled reference file or explicit repository evidence, never memory.
- The PHP version upgrade and any application-code compatibility work are handed to the owning engineering team, never performed here.

## Evidence classification

Label each finding `repo evidence` (seen directly in `php.ini`, FPM pool config, Dockerfile, CI, or a version banner), `documentation-based` (a php.net-published support date or directive default from the bundled references), or `inference` (a reasonable conclusion not directly observed, e.g. estimated memory footprint per worker). A documented default never proves what a specific deployment's actual configuration is — check the file before asserting it.

## Context7 documentation protocol

This skill's allowed tools are Read, Grep, and Glob only — it does not call Context7 or any live documentation lookup at review time. Every PHP-lifecycle, OPcache, or PHP-FPM behavioral claim must instead be grounded in the bundled reference files, which are sourced directly from php.net and dated at authoring time. If a claim cannot be traced to a bundled reference or to evidence in the repository, label it an assumption rather than asserting it as documented behavior. See [PHP version lifecycle](php-version-lifecycle.md), [OPcache production configuration](opcache-production-config.md), and [PHP-FPM pool tuning](php-fpm-pool-tuning.md).
