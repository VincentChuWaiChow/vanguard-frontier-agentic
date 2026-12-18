#!/usr/bin/env node

import fs from "node:fs";
import path from "node:path";
import process from "node:process";
import { fileURLToPath, pathToFileURL } from "node:url";
import { parseArgs as utilParseArgs } from "node:util";

import {
  exportPlatforms,
  loadHarnessProfiles,
  skillExportDirs,
  skillResourceSchemes,
  skillExportNotices,
  writerPlatforms,
} from "./lib/harness-profiles.mjs";

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

// Per-harness export paths and skill-export status come from catalog/harness-profiles.json
// (the same profiles the generators and tests/validate-harness-rules.py extend); edit a
// harness there, never here.
const HARNESS_PROFILES = loadHarnessProfiles();
const PLATFORM_CONFIG = exportPlatforms(HARNESS_PROFILES);

// Security-critical validation patterns. These are exported so the
// property-based fuzz suite can exercise the *shipped* definitions instead of
// redeclaring its own copies, which silently drift from production.
export const AGENT_ID_PATTERN = /^[a-z0-9][a-z0-9-]*$/;

export const HARNESS_PATH_TRAVERSAL = /[\\/]\.\.[\\/]|^\.\.[\\/]|[\\/]\.\.$|^\.\.$/;

const PLATFORM_ALIASES = {
  claude: "claude-code",
  kiroide: "kiro-ide",
  kirocli: "kiro-cli",
};

const SKILLS_PLATFORM_CONFIG = skillExportDirs(HARNESS_PROFILES);

/** Platforms whose every harness supports local workspace writers (HR-WRITE). */
const WRITER_PLATFORMS = writerPlatforms(HARNESS_PROFILES);

/**
 * Platforms whose agents load a skill only when it is listed as a resource (Kiro custom
 * agents take skill:// URIs; the `skill-resources` fact in catalog/harness-profiles.json).
 */
const SKILL_RESOURCE_SCHEMES = skillResourceSchemes(HARNESS_PROFILES);

/**
 * Platforms whose skill export is not implemented. The value is an explicit notice that
 * replaces the generic "not yet supported" fallback; every current profile ships skills,
 * so this is empty until a profile says otherwise.
 */
const SKIP_SKILLS_PLATFORM_NOTICES = skillExportNotices(HARNESS_PROFILES);

function usage(exitCode = 0) {
  const message = `
Export selected marketplace agents into a consumer repository.

Usage:
  vfa-export-agents --platform <platform> --agents <agent-id[,agent-id...]> [--repo <path>] [--force]
  vfa-export-agents --platform <platform> --role <role-id> [--provider <provider>] [--repo <path>] [--force]
  vfa-export-agents --platform <platform> --provider <provider> [--repo <path>] [--force]
  vfa-export-agents --platform <platform> --all [--repo <path>] [--force]
  vfa-export-agents --list
  vfa-export-agents --list-roles
  vfa-export-agents --list-providers

Platforms:
  codex, copilot, claude-code, cursor, gemini, kiro, kiro-ide, kiro-cli

Roles:
  cloud-security-engineer, cloud-platform-engineer, cloud-dba,
  cloud-finops-analyst, cloud-solutions-architect, cloud-devops-engineer,
  cloud-ai-platform-engineer, plus kubernetes-* specialisations.

Selectors (mutually exclusive):
  --agents <ids>       Install one or more named agent ids (comma-separated).
  --role <role-id>     Install every agent in the role's bundled list.
  --provider <name>    Install every agent whose provider field equals <name>.
  --all                Install every agent in the catalog.

  --provider <p> --role <r>  → narrow the role to agents whose provider == p.
  --provider <p>             → standalone; equivalent to --all filtered to p.

Options:
  --repo <path>          Target repository path (default: cwd).
  --force                Overwrite existing files without prompting.
  --list-providers        List all providers with agent counts; then exit.
  --dry-run              Print the export plan without writing files.
  --no-skills            Skip companion skill bundling.

Companion skills:
  By default each agent's companion skills are also exported into the platform
  skill directory, and the exported agent files are rewritten to point at them:
${Object.entries(SKILLS_PLATFORM_CONFIG).map(([p, dir]) => `    ${p}: <repo>/${dir}/`).join("\n")}
  Kiro agents also list each bundled companion as a skill:// resource.
  Companions are the agent's companion_skills; without that field, agent id
  '<name>-agent' bundles skill '<name>' if it exists. A skill an agent's
  adapter names by catalog path (skills/<provider>/<name>/) is bundled too.
  With --provider, skills from other providers are left out, except those a
  selected agent declares or names: they ship with it and are listed on stderr.
  --role, --provider and --all skip agents that lack the platform's harness
  variant and name them on stderr; --agents fails on such an agent instead.
  Use --no-skills to export agents only.

Examples:
  vfa-export-agents --list
  vfa-export-agents --list-roles
  vfa-export-agents --list-providers
  vfa-export-agents --platform claude-code --agents azure-cosmosdb-platform-operator-agent
  vfa-export-agents --platform claude-code --role cloud-security-engineer
  vfa-export-agents --platform claude-code --role cloud-security-engineer --provider azure
  vfa-export-agents --platform claude-code --provider aws
  vfa-export-agents --platform claude-code --provider azure --dry-run
  vfa-export-agents --platform claude-code --all --no-skills --repo /path/to/project
  vfa-export-agents --platform kiro --agents azure-cosmosdb-platform-operator-agent --repo ../consumer-repo
  vfa-export-agents --platform copilot --all --repo /path/to/project --force
`.trim();
  console[exitCode === 0 ? "log" : "error"](message);
  process.exit(exitCode);
}

const CLI_OPTIONS = {
  help:             { type: "boolean", short: "h", default: false },
  list:             { type: "boolean", default: false },
  "list-roles":     { type: "boolean", default: false },
  "list-providers": { type: "boolean", default: false },
  force:            { type: "boolean", default: false },
  all:              { type: "boolean", default: false },
  "dry-run":        { type: "boolean", default: false },
  "no-skills":      { type: "boolean", default: false },
  platform:         { type: "string" },
  role:             { type: "string" },
  provider:         { type: "string" },
  repo:             { type: "string" },
  agents:           { type: "string" },
};
const KNOWN_FLAGS = Object.keys(CLI_OPTIONS);

/** The known flag within two edits of `name` (Levenshtein), or null. */
function closestFlag(name) {
  const distance = (a, b) => {
    const row = Array.from({ length: b.length + 1 }, (_, j) => j);
    for (let i = 1; i <= a.length; i += 1) {
      let prev = row[0];
      row[0] = i;
      for (let j = 1; j <= b.length; j += 1) {
        const cur = row[j];
        row[j] = Math.min(row[j] + 1, row[j - 1] + 1, prev + (a[i - 1] === b[j - 1] ? 0 : 1));
        prev = cur;
      }
    }
    return row[b.length];
  };
  let best = null;
  let bestDistance = 3;
  for (const flag of KNOWN_FLAGS) {
    const d = distance(name.toLowerCase(), flag);
    if (d < bestDistance) [best, bestDistance] = [flag, d];
  }
  return best;
}

function parseArgs(argv) {
  // Use Node.js built-in util.parseArgs (stable since v18.3, available in v22):
  // - handles --key=value inline form natively
  // - returns null-prototype values object (prototype pollution safe)
  // - strict mode throws a real Error for unknown flags (not a silent usage() exit)
  let parsed;
  try {
    parsed = utilParseArgs({
      args: argv,
      strict: true,
      allowPositionals: false,
      options: CLI_OPTIONS,
    });
  } catch (err) {
    // Unknown or mistyped flags surface here with a clear message, and a near miss of a
    // known flag (--jprovider, --platfrom) is named so the typo is obvious.
    console.error(err.message);
    const unknown = /^Unknown option '-{1,2}([^'=]+)/.exec(err.message)?.[1];
    const suggestion = unknown ? closestFlag(unknown) : null;
    if (suggestion) console.error(`Did you mean --${suggestion}?`);
    usage(1);
  }

  const v = parsed.values;
  if (v.help) usage(0);

  // Validate --provider: empty string and whitespace-only are rejected.
  // unicode zero-width chars (e.g. U+200B) pass trim() in some engines so
  // the downstream format regex /^[a-z0-9][a-z0-9-]*$/ acts as a second gate.
  const providerRaw = v.provider ?? null;
  if (providerRaw !== null) {
    const provVal = providerRaw.trim();
    if (!provVal) {
      throw new Error(
        "--provider requires a non-empty value. " +
        "Run 'vfa-export-agents --list-providers' for valid options."
      );
    }
  }

  return {
    repo:          v.repo ? path.resolve(v.repo) : process.cwd(),
    force:         v.force ?? false,
    list:          v.list ?? false,
    listRoles:     v["list-roles"] ?? false,
    listProviders: v["list-providers"] ?? false,
    all:           v.all ?? false,
    dryRun:        v["dry-run"] ?? false,
    noSkills:      v["no-skills"] ?? false,
    platform:      v.platform ?? null,
    role:          v.role ?? null,
    provider:      providerRaw !== null ? providerRaw.trim() : null,
    agents:        v.agents
      ? v.agents.split(",").map((s) => s.trim()).filter(Boolean)
      : [],
  };
}

function walk(dir, matcher, results = []) {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const fullPath = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      walk(fullPath, matcher, results);
      continue;
    }
    if (matcher(fullPath)) results.push(fullPath);
  }
  return results;
}

function loadAgents() {
  const metadataPaths = walk(path.join(repoRoot, "agents"), (fullPath) =>
    fullPath.endsWith(`${path.sep}metadata.json`)
  );

  const agents = metadataPaths.map((metadataPath) => {
    const raw = fs.readFileSync(metadataPath, "utf8");
    const metadata = JSON.parse(raw);
    return {
      id: metadata.id,
      name: metadata.name,
      provider: metadata.provider,
      summary: metadata.summary,
      // Carried into the `# VFA-EXPORT:` marker so the console can report the
      // installed version; without it every marker held only the id.
      version: metadata.version,
      harness_variants: metadata.harness_variants ?? {},
      companion_skills: Array.isArray(metadata.companion_skills) ? metadata.companion_skills : undefined,
      metadataPath,
    };
  });

  const byId = new Map(agents.map((agent) => [agent.id, agent]));
  return { agents, byId };
}

export function normalizePlatform(platform) {
  const lowered = platform.toLowerCase();
  return Object.hasOwn(PLATFORM_ALIASES, lowered) ? PLATFORM_ALIASES[lowered] : lowered;
}

function ensurePlatform(platform) {
  if (!platform) usage(1);
  const normalized = normalizePlatform(platform);
  if (!PLATFORM_CONFIG[normalized]) {
    console.error(`Unsupported platform: ${platform}`);
    usage(1);
  }
  return normalized;
}

/**
 * Build the `# VFA-EXPORT:` marker line the console looks for.
 *
 * `federation/scanner.rs` confirms an installed asset only when two independent
 * detection signals agree. Filename matching supplies one; this marker supplies
 * the second. Without it the only other candidate, ContentSignature, needs
 * canonical template content that the headless catalog never loads, so nothing
 * an export wrote could reach "confirmed" and `require_asset` reported
 * correctly installed agents as missing.
 *
 * The payload is deterministic on purpose: `ExportMeta` requires only `id` and
 * treats `version` and `installed_at` as optional, so the timestamp the original
 * spec mentioned is omitted. Two exports of the same catalog produce identical
 * bytes, which keeps content hashing and drift detection meaningful.
 */
export function exportMetadataLine(assetId, version) {
  const payload = version ? { id: assetId, version } : { id: assetId };
  return `# VFA-EXPORT: ${JSON.stringify(payload)}`;
}

/**
 * Insert the marker in a way each destination format actually tolerates.
 *
 * - `.json` is skipped: neither `#` nor `//` is legal JSON, and CLAUDE.md
 *   forbids inventing metadata fields in executable agent files.
 * - Markdown carries YAML frontmatter, where a `#` line is a valid comment and
 *   renders as nothing. Prepending above the opening `---` would instead break
 *   frontmatter parsing for every harness that reads it.
 * - TOML and other `#`-commentable formats take the line at the top.
 *
 * Idempotent: re-exporting over a previous export does not stack markers.
 */
export function injectExportMetadata(content, destination, assetId, version) {
  if (content.includes("VFA-EXPORT:")) return content;
  // `.json` is left untouched. CLAUDE.md's cross-platform rule forbids
  // inventing unsupported metadata fields in executable agent files, and a
  // kiro-cli agent document is executable. Confirming kiro-cli exports needs a
  // sidecar manifest or an officially supported field, not a key this repo
  // invented; until then those exports raise one detection signal and stay
  // unconfirmed.
  if (destination.endsWith(".json")) return content;

  const line = exportMetadataLine(assetId, version);
  if (destination.endsWith(".md")) {
    if (content.startsWith("---\n")) {
      return content.replace("---\n", `---\n${line}\n`);
    }
    return `${line}\n${content}`;
  }
  return `${line}\n${content}`;
}

export function assertWithin(parent, child, label) {
  const resolvedParent = path.resolve(parent);
  const resolvedChild = path.resolve(child);
  const sep = path.sep;
  const parentWithSep = resolvedParent.endsWith(sep) ? resolvedParent : resolvedParent + sep;
  if (resolvedChild !== resolvedParent && !resolvedChild.startsWith(parentWithSep)) {
    throw new Error(
      `Refusing to ${label}: path '${resolvedChild}' escapes '${resolvedParent}'. ` +
      `This indicates a malformed metadata.json or path traversal attempt.`
    );
  }
}

function assertNoSymlinkAncestor(parent, child, label) {
  assertWithin(parent, child, label);

  const resolvedParent = path.resolve(parent);
  const resolvedChild = path.resolve(child);
  const relativeParent = path.dirname(path.relative(resolvedParent, resolvedChild));
  if (!relativeParent || relativeParent === ".") return;

  let current = resolvedParent;
  for (const part of relativeParent.split(path.sep)) {
    current = path.join(current, part);
    let stat;
    try {
      stat = fs.lstatSync(current);
    } catch (err) {
      if (err && err.code === "ENOENT") return;
      throw err;
    }
    if (stat.isSymbolicLink()) {
      throw new Error(
        `Refusing to ${label}: symbolic link ancestor '${current}' would redirect writes outside '${resolvedParent}'. ` +
        `Remove the symlink and retry.`
      );
    }
    if (!stat.isDirectory()) {
      throw new Error(
        `Refusing to ${label}: path ancestor '${current}' is not a directory.`
      );
    }
  }
}

function assertSafeWriteDestination(parent, destination, label) {
  // Lexical containment blocks traversal strings and absolute-path metadata.
  // The ancestor walk then rejects pre-existing symlinks such as `.codex -> /x`
  // before mkdir/copy can follow them. Node does not expose fully race-proof
  // O_NOFOLLOW directory creation, so this intentionally closes the reachable
  // planted-symlink case without pretending to solve privileged TOCTOU races.
  assertNoSymlinkAncestor(parent, destination, label);
}

function loadSkills() {
  const skillsRoot = path.join(repoRoot, "skills");
  if (!fs.existsSync(skillsRoot)) return new Map();
  const byName = new Map();
  for (const provider of fs.readdirSync(skillsRoot, { withFileTypes: true })) {
    if (!provider.isDirectory()) continue;
    const providerDir = path.join(skillsRoot, provider.name);
    for (const skill of fs.readdirSync(providerDir, { withFileTypes: true })) {
      if (!skill.isDirectory()) continue;
      const skillDir = path.join(providerDir, skill.name);
      const metaFile = path.join(skillDir, "metadata.json");
      if (fs.existsSync(path.join(skillDir, "SKILL.md"))) {
        let skillProvider = provider.name;
        let workspaceWriter = false;
        if (fs.existsSync(metaFile)) {
          let meta;
          try {
            meta = JSON.parse(fs.readFileSync(metaFile, "utf8"));
          } catch (err) {
            // Fall back to directory name if metadata.json is invalid.
          }
          if (meta?.provider) {
            skillProvider = meta.provider;
          }
          workspaceWriter = meta?.workspace_writer === true;
        }
        // The writer marker counts only as the literal `true` the generator writes.
        byName.set(skill.name, { dir: skillDir, provider: skillProvider, workspaceWriter });
      }
    }
  }
  return byName;
}

function copySkillTree(sourceDir, destDir, force, targetRoot) {
  assertWithin(repoRoot, sourceDir, "read skill source");
  for (const entry of fs.readdirSync(sourceDir, { withFileTypes: true })) {
    const src = path.join(sourceDir, entry.name);
    const dst = path.join(destDir, entry.name);
    assertSafeWriteDestination(targetRoot, dst, "write skill tree destination");
    if (entry.isSymbolicLink()) {
      throw new Error(`Refusing to copy symbolic link in skill tree: ${src}`);
    }
    let dstLstat = null;
    try { dstLstat = fs.lstatSync(dst); } catch { /* dst does not exist – fine */ }
    if (dstLstat && dstLstat.isSymbolicLink()) {
      throw new Error(
        `Refusing to write to symbolic link destination in skill tree: ${dst}. ` +
        `Remove the symlink and retry.`
      );
    }
    if (entry.isDirectory()) {
      copySkillTree(src, dst, force, targetRoot);
      continue;
    }
    if (!entry.isFile()) continue;
    if (!force && fs.existsSync(dst)) {
      throw new Error(`Refusing to overwrite existing file without --force: ${dst}`);
    }
    fs.mkdirSync(path.dirname(dst), { recursive: true });
    fs.copyFileSync(src, dst);
  }
}

function pathExists(p) {
  try {
    fs.lstatSync(p);
    return true;
  } catch {
    return false;
  }
}

// The files copySkillTree would write for one skill, mirroring its walk.
function skillTreeDestinations(sourceDir, destDir, out = []) {
  for (const entry of fs.readdirSync(sourceDir, { withFileTypes: true })) {
    const src = path.join(sourceDir, entry.name);
    const dst = path.join(destDir, entry.name);
    if (entry.isSymbolicLink()) {
      throw new Error(`Refusing to copy symbolic link in skill tree: ${src}`);
    }
    if (entry.isDirectory()) skillTreeDestinations(src, dst, out);
    else if (entry.isFile()) out.push(dst);
  }
  return out;
}

/**
 * Every destination this run would write that already exists.
 *
 * Without --force, copyFile and copySkillTree refuse an existing destination,
 * but they do so one file at a time inside the copy loop, so a collision on a
 * late file left every earlier file already written: a partial install. The
 * run checks all destinations first and writes nothing if any collide. The
 * per-file refusal stays in place, so a file created between this check and
 * the write is still refused.
 */
function findCollisions(operations, skillPlan, skillsDestRoot, repo) {
  const targets = operations.map((operation) => operation.dest);
  if (skillPlan) {
    for (const skillName of skillPlan.skillNames) {
      const sourceDir = skillPlan.skillsByName.get(skillName)?.dir;
      if (!sourceDir) continue;
      skillTreeDestinations(sourceDir, path.join(repo, skillsDestRoot, skillName), targets);
    }
  }
  return targets.filter(pathExists);
}

/**
 * The skills an agent declares as its companions: its `companion_skills` when present (an
 * empty list means none), otherwise the '<name>-agent' -> '<name>' pairing convention.
 */
function agentCompanionSkills(agent) {
  if (Array.isArray(agent.companion_skills)) return agent.companion_skills;
  return [agent.id.endsWith("-agent") ? agent.id.slice(0, -"-agent".length) : agent.id];
}

/**
 * Skills an agent's adapters for this platform name by catalog path
 * (skills/<provider>/<name>/), keyed by agent id. An adapter that tells the agent to read a
 * skill depends on it as surely as a companion_skills entry does, so these ship with the
 * agent: shared protocols such as skills/cross-functional/legal-hr-case-capsule are named
 * this way by agents that declare companion_skills: [].
 */
function referencedSkills(agents, platform, skillsByName) {
  const byAgent = new Map();
  for (const agent of agents) {
    const names = new Set();
    for (const [variantKey] of PLATFORM_CONFIG[platform].variants) {
      const rel = agent.harness_variants?.[variantKey];
      if (typeof rel !== "string") continue;
      const source = path.join(repoRoot, rel);
      assertWithin(repoRoot, source, "read source");
      const text = fs.readFileSync(source, "utf8");
      for (const [, provider, name] of text.matchAll(CATALOG_SKILL_PATH)) {
        const dir = skillsByName.get(name)?.dir;
        if (dir && path.relative(repoRoot, dir).split(path.sep).join("/") === `skills/${provider}/${name}`) {
          names.add(name);
        }
      }
    }
    byAgent.set(agent.id, [...names].sort());
  }
  return byAgent;
}

function resolveCompanionSkills(selectedAgents, skillsByName, role, includeAll, selectedProvider, referenced = new Map()) {
  const skillNames = new Set();
  if (includeAll) {
    for (const [name, meta] of skillsByName.entries()) {
      if (!selectedProvider || meta.provider === selectedProvider || meta.provider === "shared") {
        skillNames.add(name);
      }
    }
  }
  if (role && Array.isArray(role.skills)) {
    for (const id of role.skills) {
      const meta = skillsByName.get(id);
      // Exclude skills not found on disk — do not promote undefined through the
      // provider gate (the old `!meta` branch made dry-run output lie about what
      // would actually be written, masking catalog rot).
      if (!meta) continue;
      if (!selectedProvider || meta.provider === selectedProvider || meta.provider === "shared") {
        skillNames.add(id);
      }
    }
  }
  const orphans = [];
  // Declared companions owned by another provider. They ship with their agent (an agent
  // cannot do its job without them), and are listed so the export says what crossed scope.
  const crossProvider = [];
  for (const agent of selectedAgents) {
    // Skills the agent's adapters name by catalog path are dependencies too, whatever the
    // companion declaration says (see referencedSkills).
    const named = referenced.get(agent.id) ?? [];
    for (const skillId of named) {
      const meta = skillsByName.get(skillId);
      skillNames.add(skillId);
      if (selectedProvider && ![selectedProvider, "shared", "generic"].includes(meta.provider)) {
        crossProvider.push(`${agent.id} -> ${skillId} (${meta.provider})`);
      }
    }
    // Prefer explicit companion_skills if declared (even if empty — that means intentional no-pair)
    if (Array.isArray(agent.companion_skills)) {
      for (const skillId of agent.companion_skills) {
        const meta = skillsByName.get(skillId);
        // A declared companion is the agent's own dependency, so it ships with the agent
        // whatever its provider. The provider scope gate keeps out skills nobody selected
        // (role.skills, the --all sweep and the name-stripping fallback below); an agent
        // exported without a skill it declares would name a path that does not exist,
        // so a declared companion missing from disk stops the export (fail closed).
        if (!meta) {
          throw new Error(
            `Agent ${agent.id} declares companion skill '${skillId}', which is not in skills/. ` +
            `Restore the skill, or export with --no-skills to install the agent without it ` +
            `(it then stops on its missing-skill sentence).`
          );
        }
        skillNames.add(skillId);
        if (selectedProvider && ![selectedProvider, "shared", "generic"].includes(meta.provider)) {
          crossProvider.push(`${agent.id} -> ${skillId} (${meta.provider})`);
        }
      }
      // companion_skills: [] is intentional no-pair — do NOT count as orphan
      continue;
    }
    // Fall back to name-stripping convention
    const skillName = agent.id.endsWith("-agent")
      ? agent.id.slice(0, -"-agent".length)
      : agent.id;
    const meta = skillsByName.get(skillName);
    if (meta && (!selectedProvider || meta.provider === selectedProvider || meta.provider === "shared")) {
      skillNames.add(skillName);
    } else if (!role && named.length === 0) {
      orphans.push(agent.id);
    }
  }
  return {
    skillNames: [...skillNames].sort(),
    orphans,
    crossProvider: [...new Set(crossProvider)].sort(),
  };
}

/** List each required skill a provider-scoped export ships from another provider. */
function reportCrossProvider(skillPlan, provider) {
  if (!skillPlan || skillPlan.crossProvider.length === 0) return;
  process.stderr.write(
    `[vfa] --provider ${provider}: bundling ${skillPlan.crossProvider.length} skill(s) owned ` +
    `by another provider, because their agents declare or name them:\n` +
    skillPlan.crossProvider.map((entry) => `  ${entry}\n`).join("")
  );
}

function copyFile(source, destination, force, targetRoot, metadata) {
  assertSafeWriteDestination(targetRoot, destination, "write file destination");
  fs.mkdirSync(path.dirname(destination), { recursive: true });

  // Read the source through one descriptor opened with O_NOFOLLOW, for the same
  // reason the destination is opened with it below: an lstatSync() that rejects
  // symlinks followed by a separate readFileSync() leaves a window in which the
  // path can be swapped for a symlink between the check and the read. Making
  // "not a symlink" a property of the open() closes it, so the bytes we copy are
  // provably the ones we vetted.
  //
  // O_NOFOLLOW does not exist on Windows; `|| 0` keeps the flag set valid there,
  // where this degrades to the previous semantics.
  let sourceBuffer;
  let sourceFd;
  try {
    sourceFd = fs.openSync(source, fs.constants.O_RDONLY | (fs.constants.O_NOFOLLOW || 0));
    sourceBuffer = fs.readFileSync(sourceFd);
  } catch (error) {
    if (error.code === "ELOOP") {
      throw new Error(`Refusing to copy symbolic link as harness source: ${source}`);
    }
    throw error;
  } finally {
    if (sourceFd !== undefined) fs.closeSync(sourceFd);
  }

  const payload =
    metadata && metadata.assetId
      ? Buffer.from(
          injectExportMetadata(
            metadata.transform
              ? metadata.transform(sourceBuffer.toString("utf8"))
              : sourceBuffer.toString("utf8"),
            destination,
            metadata.assetId,
            metadata.version
          ),
          "utf8"
        )
      : sourceBuffer;

  // Decide the destination's fate in the open() itself rather than checking it
  // first and writing afterwards. The previous shape — existsSync/lstatSync and
  // then a write — left a window in which the path could be swapped for a
  // symlink between the check and the write, which CodeQL flags as a file
  // system race and which is genuinely exploitable on a shared checkout.
  //
  //   O_EXCL     makes "refuse to overwrite" a property of the syscall.
  //   O_NOFOLLOW refuses a symlinked destination in the same syscall, so a
  //              symlink can never redirect the write outside the target root
  //              regardless of --force.
  //
  // O_NOFOLLOW does not exist on Windows; `|| 0` keeps the flag set valid
  // there, where this degrades to the ordinary overwrite semantics.
  const flags =
    fs.constants.O_WRONLY |
    fs.constants.O_CREAT |
    (force ? fs.constants.O_TRUNC : fs.constants.O_EXCL) |
    (fs.constants.O_NOFOLLOW || 0);

  let fd;
  try {
    fd = fs.openSync(destination, flags);
  } catch (error) {
    if (error.code === "EEXIST") {
      throw new Error(`Refusing to overwrite existing file without --force: ${destination}`);
    }
    if (error.code === "ELOOP") {
      throw new Error(
        `Refusing to write to symbolic link destination: ${destination}. ` +
        `Remove the symlink and retry.`
      );
    }
    throw error;
  }

  try {
    fs.writeFileSync(fd, payload);
  } finally {
    fs.closeSync(fd);
  }
}

// A catalog skill path as adapters spell it: skills/<provider>/<name>/. The lookbehind
// keeps a longer path that merely ends in "skills/" (for example .claude/skills/x/y/)
// from matching.
const CATALOG_SKILL_PATH = /(?<![\w./-])skills\/([a-z0-9][a-z0-9-]*)\/([a-z0-9][a-z0-9-]*)\//g;

/**
 * Point an exported agent's skill references at where this export installed each skill.
 *
 * Catalog adapters name the repository path skills/<provider>/<name>/, which does not
 * exist in a consumer repository; the export installs the skill at <destRoot>/<name>/.
 * Only skills this export bundles are rewritten, and only when the provider in the path
 * is the skill's own, so a reference to a skill that was not bundled stays unresolvable
 * and the adapter's fail-closed sentence still applies to it.
 *
 * @param {string} content adapter text
 * @param {Map<string,string>} bundled skill name -> catalog path "skills/<provider>/<name>"
 * @param {string} destRoot platform skill directory relative to the target, POSIX form
 * @returns {{content: string, skills: string[]}} the rewritten text and the skills it names
 */
export function rewriteSkillReferences(content, bundled, destRoot) {
  const skills = new Set();
  const rewritten = content.replace(CATALOG_SKILL_PATH, (match, provider, name) => {
    if (bundled.get(name) !== `skills/${provider}/${name}`) return match;
    skills.add(name);
    return `${destRoot}/${name}/`;
  });
  return { content: rewritten, skills: [...skills].sort() };
}

/**
 * List the skills an exported agent names as resources, for harnesses whose agents load
 * a skill only that way (Kiro: skill://<path>/SKILL.md). Markdown frontmatter gets a
 * `resources` list; a JSON agent gets a `resources` array. Existing resources are kept
 * and a URI already listed is not repeated.
 */
export function addSkillResources(content, format, scheme, destRoot, skills) {
  if (skills.length === 0) return content;
  const uris = skills.map((name) => `${scheme}://${destRoot}/${name}/SKILL.md`);
  if (format === "json") {
    const doc = JSON.parse(content);
    const existing = Array.isArray(doc.resources) ? doc.resources : [];
    doc.resources = [...existing, ...uris.filter((u) => !existing.includes(u))];
    return `${JSON.stringify(doc, null, 2)}\n`;
  }
  const match = /^---\n([\s\S]*?\n)---\n/.exec(content);
  if (!match) {
    throw new Error("Refusing to add skill resources: the agent has no YAML frontmatter");
  }
  if (/^resources:/m.test(match[1])) {
    throw new Error("Refusing to add skill resources: the agent already declares resources");
  }
  const block = `resources:\n${uris.map((u) => `  - ${JSON.stringify(u)}`).join("\n")}\n`;
  return `---\n${match[1]}${block}---\n${content.slice(match[0].length)}`;
}

// Codex reads a skill from the [[skills.config]] path, so that line gets the installed
// skill's absolute directory (the behaviour this exporter has always had; whether a
// relative path would resolve is the unverified `relative-skill-path` codex fact). It runs
// before rewriteSkillReferences, which then leaves the absolute path alone.
function rewriteCodexSkillConfigPaths(text, targetRoot, bundled) {
  return text.replace(
    /^path = "skills\/([^"\n/]+)\/([^/"\n]+)\/SKILL\.md"$/gm,
    (match, provider, skillName) => {
      // Only a skill this export installs gets the installed path; any other keeps its
      // catalog path rather than point at a directory that was never written.
      if (bundled.get(skillName) !== `skills/${provider}/${skillName}`) return match;
      const skillDir = path.join(targetRoot, SKILLS_PLATFORM_CONFIG.codex, skillName);
      return `path = ${JSON.stringify(skillDir)}`;
    }
  );
}

function loadRoles() {
  const rolesPath = path.join(repoRoot, "catalog", "install-roles.json");
  if (!fs.existsSync(rolesPath)) {
    throw new Error("catalog/install-roles.json not found. Ensure the package is correctly installed.");
  }
  return JSON.parse(fs.readFileSync(rolesPath, "utf8"));
}

function listAgents(agents) {
  for (const agent of agents.sort((a, b) => a.id.localeCompare(b.id))) {
    console.log(`${agent.id}\t${agent.provider}\t${agent.name}`);
  }
}

function listRoles(rolesData) {
  for (const [roleId, role] of Object.entries(rolesData.roles)) {
    const agentCount = role.agents.length;
    const skillCount = (role.skills ?? []).length;
    console.log(`${roleId}\t${role.label}\t${agentCount} agents, ${skillCount} skills`);
  }
}

function listProviders(agents) {
  const counts = new Map();
  for (const agent of agents) {
    counts.set(agent.provider, (counts.get(agent.provider) ?? 0) + 1);
  }
  const sorted = [...counts.entries()].sort(([a], [b]) => a.localeCompare(b));
  for (const [provider, count] of sorted) {
    console.log(`${provider}\t${count} agent(s)`);
  }
}

// A bulk selection (--role, --provider, --all) exports only the agents that declare every
// harness variant the platform needs; the rest (harnesses: ["other"] placeholders, or a
// board that does not ship this harness yet) are skipped and named on stderr, so one
// incomplete agent does not fail the whole install. --agents stays strict: an agent named
// on the command line that cannot be exported is an error.
function keepSupported(scope, platform, label) {
  const requiredVariants = PLATFORM_CONFIG[platform].variants.map(([variantKey]) => variantKey);
  const supports = (agent) =>
    requiredVariants.every((variantKey) => agent.harness_variants?.[variantKey]);
  const kept = scope.filter(supports);
  const skipped = scope.filter((agent) => !supports(agent)).map((agent) => agent.id);
  if (skipped.length > 0) {
    process.stderr.write(
      `[vfa] ${label} on platform '${platform}': skipped ${skipped.length} agent(s) ` +
      `without ${requiredVariants.join("+")} harness variant(s)` +
      (skipped.length <= 10 ? `: ${skipped.join(", ")}` : "") + `.\n`
    );
  }
  if (kept.length === 0) {
    throw new Error(
      `No agents selected by ${label} have a ${requiredVariants.join("+")} harness ` +
      `variant for platform '${platform}'.`
    );
  }
  return kept;
}

function buildDestinations(agent, platform) {
  const config = PLATFORM_CONFIG[platform];
  const destinations = [];

  for (const [variantKey, folder, extension] of config.variants) {
    const relativeSource = agent.harness_variants[variantKey];
    if (!relativeSource) {
      throw new Error(`Agent ${agent.id} does not have a ${variantKey} harness variant.`);
    }
    if (typeof relativeSource !== "string" || HARNESS_PATH_TRAVERSAL.test(relativeSource) || path.isAbsolute(relativeSource)) {
      throw new Error(
        `Agent ${agent.id} ${variantKey} harness path '${relativeSource}' is invalid: ` +
        `must be a relative path within the repository, no '..' traversal, no absolute paths.`
      );
    }
    if (!AGENT_ID_PATTERN.test(agent.id)) {
      throw new Error(
        `Agent id '${agent.id}' fails schema pattern ^[a-z0-9][a-z0-9-]*$. ` +
        `Cannot derive a safe destination filename.`
      );
    }
    const source = path.join(repoRoot, relativeSource);
    assertWithin(repoRoot, source, "read source");
    destinations.push({
      variantKey,
      source,
      destRelative: path.join(folder, `${agent.id}${extension}`),
    });
  }

  return destinations;
}

function main() {
  const args = parseArgs(process.argv.slice(2));

  const cwd = process.cwd();
  const cwdWithSep = cwd.endsWith(path.sep) ? cwd : cwd + path.sep;
  if (args.repo !== cwd && !args.repo.startsWith(cwdWithSep)) {
    process.stderr.write(
      `[vfa] Warning: --repo '${args.repo}' is outside the current working directory.\n` +
      `[vfa] Verify this is the intended target before continuing.\n`
    );
  }

  const { agents, byId } = loadAgents();
  const skillsByName = loadSkills();
  // A local workspace writer is the agent whose companion skill carries the generator's
  // writer marker; the marker lives on the skill so the catalog schema stays unchanged.
  const isWriter = (agent) =>
    agentCompanionSkills(agent).some((id) => skillsByName.get(id)?.workspaceWriter);

  if (args.list) {
    listAgents(agents);
    return;
  }

  if (args.listRoles) {
    const rolesData = loadRoles();
    listRoles(rolesData);
    return;
  }

  if (args.listProviders) {
    listProviders(agents);
    return;
  }

  const platform = ensurePlatform(args.platform);

  // Validate --provider early so the standalone path and the role-filter path
  // share the same error surface.
  if (args.provider && !AGENT_ID_PATTERN.test(args.provider)) {
    throw new Error(`Invalid --provider value '${args.provider}'. Must match /^[a-z0-9][a-z0-9-]*$/.`);
  }
  if (args.provider) {
    const providersInCatalog = new Set(agents.map((a) => a.provider));
    if (!providersInCatalog.has(args.provider)) {
      throw new Error(
        `Unknown --provider '${args.provider}'. Run 'vfa-export-agents --list-providers' for the list.`
      );
    }
  }

  let selectedAgents;
  let selectedRole = null;
  if (args.role) {
    const rolesData = loadRoles();
    const role = Object.hasOwn(rolesData.roles, args.role) ? rolesData.roles[args.role] : undefined;
    selectedRole = role;
    if (!role) {
      const validRoles = Object.keys(rolesData.roles).join(", ");
      throw new Error(`Unknown role: ${args.role}. Valid roles: ${validRoles}`);
    }
    let roleAgentIds = role.agents;
    if (args.provider) {
      roleAgentIds = roleAgentIds.filter((id) => {
        const agent = byId.get(id);
        return agent && agent.provider === args.provider;
      });
      if (roleAgentIds.length === 0) {
        throw new Error(`No agents found for role '${args.role}' with --provider '${args.provider}'.`);
      }
    }
    const roleAgents = roleAgentIds.map((agentId) => {
      const agent = byId.get(agentId);
      if (!agent) {
        throw new Error(`Role '${args.role}' references unknown agent id: ${agentId}. Run npm run validate to check catalog integrity.`);
      }
      return agent;
    });
    const label = `--role ${args.role}${args.provider ? ` --provider ${args.provider}` : ""}`;
    selectedAgents = keepSupported(roleAgents, platform, label);
  } else if (args.provider || args.all) {
    // --all targets every catalog agent, and standalone --provider is --all filtered to
    // that provider. A local workspace writer is never part of a bulk selection: it is
    // installed only when named with --agents or by a role that lists it.
    const inProvider = args.provider ? agents.filter((a) => a.provider === args.provider) : agents;
    if (args.provider && inProvider.length === 0) {
      throw new Error(`No agents found for --provider '${args.provider}'.`);
    }
    const label = args.provider ? `--provider ${args.provider}` : "--all";
    const writers = inProvider.filter(isWriter).map((a) => a.id);
    if (writers.length > 0) {
      process.stderr.write(
        `[vfa] ${label}: skipped ${writers.length} local workspace writer(s); name them with ` +
        `--agents to install: ${writers.join(", ")}.\n`
      );
    }
    selectedAgents = keepSupported(inProvider.filter((a) => !isWriter(a)), platform, label);
  } else {
    selectedAgents = args.agents.map((agentId) => {
      const agent = byId.get(agentId);
      if (!agent) {
        throw new Error(`Unknown agent id: ${agentId}`);
      }
      return agent;
    });
  }

  // A writer ships only where every harness of the platform supports writers (HR-WRITE),
  // whichever selection named it; refuse rather than skip, so nobody believes it installed.
  if (!WRITER_PLATFORMS.has(platform)) {
    const refused = selectedAgents.filter(isWriter).map((a) => a.id);
    if (refused.length > 0) {
      throw new Error(
        `Platform '${platform}' cannot enforce a local workspace writer's limits ` +
        `(catalog/harness-profiles.json workspace_writer); refusing: ${refused.join(", ")}. ` +
        `Supported: ${[...WRITER_PLATFORMS].join(", ") || "none"}.`
      );
    }
  }

  if (selectedAgents.length === 0) {
    throw new Error("No agents selected. Use --agents, --role, --provider, or --all.");
  }

  const operations = [];
  for (const agent of selectedAgents) {
    for (const destination of buildDestinations(agent, platform)) {
      operations.push({
        ...destination,
        dest: path.join(args.repo, destination.destRelative),
        agentId: agent.id,
        version: agent.version,
      });
    }
  }

  const skillsDestRoot = SKILLS_PLATFORM_CONFIG[platform];
  let skillPlan = null;
  if (!args.noSkills && skillsDestRoot) {
    // includeAll bundles every skill in the catalog. When --provider is set,
    // selectedAgents is already scoped to that provider — bundling every
    // skill would mix in hundreds of unrelated provider skills, violating
    // the documented "provider install" contract. Scope skills to the
    // selected agents' companion_skills in that case.
    const includeAllSkills = args.all && !args.provider;
    skillPlan = {
      skillsByName,
      ...resolveCompanionSkills(
        selectedAgents,
        skillsByName,
        selectedRole,
        includeAllSkills,
        args.provider ?? null,
        referencedSkills(selectedAgents, platform, skillsByName)
      ),
    };
    // A writer's skill carries its implementation contract and host policy; it never
    // ships where a writer cannot, and a sweep (--all, role.skills) does not carry it.
    const sweptWriterSkills = skillPlan.skillNames.filter((name) =>
      skillsByName.get(name)?.workspaceWriter &&
      !(WRITER_PLATFORMS.has(platform) && selectedAgents.some(
        (agent) => isWriter(agent) && agentCompanionSkills(agent).includes(name)))
    );
    if (sweptWriterSkills.length > 0) {
      skillPlan.skillNames = skillPlan.skillNames.filter((n) => !sweptWriterSkills.includes(n));
      process.stderr.write(
        `[vfa] Not bundling ${sweptWriterSkills.length} local workspace writer skill(s) ` +
        `without their writer agent on '${platform}': ${sweptWriterSkills.join(", ")}.\n`
      );
    }
  }

  // Skills this export bundles, by name, with the catalog path adapters spell. Empty
  // under --no-skills, so no reference is pointed at a skill that was not installed.
  const bundledSkills = new Map();
  for (const skillName of skillPlan ? skillPlan.skillNames : []) {
    const dir = skillPlan.skillsByName.get(skillName)?.dir;
    if (dir) bundledSkills.set(skillName, path.relative(repoRoot, dir).split(path.sep).join("/"));
  }
  const skillsDestPosix = skillsDestRoot ? skillsDestRoot.split(path.sep).join("/") : null;
  const resourceScheme = SKILL_RESOURCE_SCHEMES[platform];
  const agentsById = new Map(selectedAgents.map((agent) => [agent.id, agent]));

  if (skillsDestPosix) {
    for (const operation of operations) {
      const format = HARNESS_PROFILES[operation.variantKey]?.adapter?.format;
      // A resource-loading harness lists every bundled companion of the agent, whether
      // or not its adapter spells the catalog path, plus any other bundled skill it names.
      const companions = agentCompanionSkills(agentsById.get(operation.agentId))
        .filter((name) => bundledSkills.has(name));
      operation.transform = (raw) => {
        const text = platform === "codex" ? rewriteCodexSkillConfigPaths(raw, args.repo, bundledSkills) : raw;
        const { content, skills } = rewriteSkillReferences(text, bundledSkills, skillsDestPosix);
        if (!resourceScheme) return content;
        const listed = [...new Set([...companions, ...skills])].sort();
        return addSkillResources(content, format, resourceScheme, skillsDestPosix, listed);
      };
    }
    // Run every transform before anything is written, and before --dry-run reports, so a
    // refusal leaves the target untouched rather than half-installed.
    for (const operation of operations) {
      try {
        operation.transform(fs.readFileSync(operation.source, "utf8"));
      } catch (error) {
        throw new Error(
          `${operation.agentId} (${operation.variantKey}): ${error.message}. Nothing was written.`
        );
      }
    }
  }

  if (!args.force) {
    const collisions = findCollisions(operations, skillPlan, skillsDestRoot, args.repo);
    if (collisions.length > 0) {
      const shown = collisions.slice(0, 10).map((p) => `  ${path.relative(args.repo, p)}`);
      if (collisions.length > shown.length) {
        shown.push(`  ... and ${collisions.length - shown.length} more`);
      }
      throw new Error(
        `Refusing to install: ${collisions.length} destination(s) already exist and ` +
        `--force was not given. Nothing was written.\n${shown.join("\n")}`
      );
    }
  }

  reportCrossProvider(skillPlan, args.provider);

  if (args.dryRun) {
    for (const agent of selectedAgents) {
      console.log(`export agent: ${agent.id} [provider=${agent.provider}]`);
    }
    const dryRunSkillCount = skillPlan ? skillPlan.skillNames.length : 0;
    for (const skillName of skillPlan ? skillPlan.skillNames : []) {
      console.log(`export skill: ${skillName}`);
    }
    process.stderr.write(
      `[vfa] --dry-run: ${selectedAgents.length} agent(s)` +
      (dryRunSkillCount > 0 ? `, ${dryRunSkillCount} skill(s)` : "") +
      ` planned, no files written.\n`
    );
    return;
  }

  for (const operation of operations) {
    assertWithin(args.repo, operation.dest, "write destination");
    copyFile(operation.source, operation.dest, args.force, args.repo, {
      assetId: operation.agentId,
      version: operation.version,
      transform: operation.transform,
    });
    console.log(
      `installed\t${operation.agentId}\t${operation.variantKey}\t${path.relative(args.repo, operation.dest)}`
    );
  }

  if (args.noSkills) {
    process.stderr.write(`[vfa] --no-skills: companion skills not bundled.\n`);
  } else if (!skillsDestRoot) {
    const specificNotice = SKIP_SKILLS_PLATFORM_NOTICES[platform];
    if (specificNotice) {
      process.stderr.write(specificNotice);
    } else {
      process.stderr.write(
        `[vfa] Note: skills bundling is not yet supported on platform '${platform}'. ` +
        `Agents exported only. Pass --no-skills to silence.\n`
      );
    }
  } else {
    const { skillsByName, skillNames, orphans } = skillPlan;
    let bundled = 0;
    for (const skillName of skillNames) {
      const sourceDir = skillsByName.get(skillName)?.dir;
      if (!sourceDir) continue;
      const destDir = path.join(args.repo, skillsDestRoot, skillName);
      assertWithin(args.repo, destDir, "write skill destination");
      copySkillTree(sourceDir, destDir, args.force, args.repo);
      console.log(`installed\tskill:${skillName}\t${platform}\t${path.relative(args.repo, destDir)}`);
      bundled += 1;
    }
    process.stderr.write(
      `[vfa] Bundled ${bundled} companion skill(s) alongside ${selectedAgents.length} agent(s)` +
      (orphans.length ? ` (no-skill agents: ${orphans.length})` : "") +
      `. Use --no-skills to opt out.\n`
    );
    if (orphans.length && orphans.length <= 10) {
      process.stderr.write(`[vfa] Agents without companion skill: ${orphans.join(", ")}\n`);
    }
  }
}

// Run the CLI only when this file is the entry point. Without this guard the
// module could not be imported by tests without executing an export.
// npm installs the CLI as a symlink in node_modules/.bin, so process.argv[1] is
// the link while import.meta.url is the real file. Comparing them raw made the
// guard false for every packaged install, and `vfa-export-agents` silently
// produced no output. Resolve the link before comparing.
const invokedDirectly = (() => {
  if (!process.argv[1]) return false;
  try {
    return import.meta.url === pathToFileURL(fs.realpathSync(process.argv[1])).href;
  } catch {
    return false;
  }
})();

if (invokedDirectly) {
  try {
    main();
  } catch (error) {
    console.error(error.message);
    process.exit(1);
  }
}
