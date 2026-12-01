#!/usr/bin/env node
/**
 * Generate dynamic catalog counts for CHANGELOG.md and other versioning docs.
 * Called by release-prepare.mjs to keep counts current across releases.
 */

import path from "node:path";
import { fileURLToPath } from "node:url";
import { computeCatalogCounts } from "./lib/catalog-counts.mjs";

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

// Same on-disk count contract as the README and the docs site.
const { agents, skills, providers, roles } = computeCatalogCounts(repoRoot);

console.log(`${agents} agents · ${skills} skills · ${providers} providers · ${roles} roles`);
