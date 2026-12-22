// Resolve catalog/harness-profiles.json for Node consumers (the exporter).
//
// Mirrors scripts/lib/harness_base.py: a harness may `extends` one other harness
// (shallow, key by key; never the adapter or the facts). Only the fields the exporter needs are
// resolved here; tests/validate-harness-rules.py checks the file against its schema and
// harness_base.py refuses an inconsistent one, so this stays a thin reader.
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const PROFILES_PATH = path.resolve(
  path.dirname(fileURLToPath(import.meta.url)),
  "..",
  "..",
  "catalog",
  "harness-profiles.json",
);

const NOT_INHERITED = new Set(["adapter", "facts", "extends"]);

export function loadHarnessProfiles(file = PROFILES_PATH) {
  return resolveHarnessProfiles(JSON.parse(fs.readFileSync(file, "utf8")));
}

// Resolve an already-read profiles document, for a caller that must bind the
// resolved profiles to the exact bytes it read (the exporter's plan inputs).
export function resolveHarnessProfiles(document) {
  const harnesses = document?.harnesses;
  if (harnesses === null || typeof harnesses !== "object" || Array.isArray(harnesses)) {
    throw new Error("catalog/harness-profiles.json: harnesses must be an object");
  }
  // Checked for every entry before any is merged, so a bad parent is named for itself.
  for (const [name, own] of Object.entries(harnesses)) {
    if (own === null || typeof own !== "object" || Array.isArray(own)) {
      throw new Error(`catalog/harness-profiles.json: ${name}: must be an object`);
    }
  }
  const resolved = {};
  for (const [name, own] of Object.entries(harnesses)) {
    const merged = {};
    if (own.extends !== undefined) {
      const parent = Object.hasOwn(harnesses, own.extends) ? harnesses[own.extends] : undefined;
      if (!parent || parent.extends !== undefined) {
        throw new Error(`${name}: extends must name a harness that extends nothing`);
      }
      for (const [k, v] of Object.entries(parent)) {
        if (!NOT_INHERITED.has(k)) merged[k] = v;
      }
    }
    for (const [k, v] of Object.entries(own)) if (k !== "extends") merged[k] = v;
    requireExportFields(name, merged);
    resolved[name] = merged;
  }
  return resolved;
}

// Fail loudly on a profile the exporter cannot use, rather than silently exporting to a
// wrong path or falling back to a generic notice.
const SKILL_EXPORT_REQUIRES = { shipped: ["dir"], "not-implemented": ["native_dir", "notice"] };

// The exporter builds resource URIs from this scheme, so an unknown one is refused here
// as well as by the schema.
const RESOURCE_SCHEMES = new Set(["skill"]);

function requireExportFields(name, profile) {
  const adapter = profile.adapter ?? {};
  for (const key of ["file", "export_dir", "export_ext"]) {
    if (typeof adapter[key] !== "string" || adapter[key] === "") {
      throw new Error(`catalog/harness-profiles.json: ${name}: adapter.${key} is missing`);
    }
  }
  const exp = profile.skill_export ?? {};
  const required = SKILL_EXPORT_REQUIRES[exp.status];
  if (!required) {
    throw new Error(`catalog/harness-profiles.json: ${name}: skill_export.status ${JSON.stringify(exp.status)} is not shipped or not-implemented`);
  }
  for (const key of required) {
    if (typeof exp[key] !== "string" || exp[key] === "") {
      throw new Error(`catalog/harness-profiles.json: ${name}: skill_export.${key} is required when status is ${exp.status}`);
    }
  }
  if (exp.resource_scheme !== undefined && (exp.status !== "shipped" || !RESOURCE_SCHEMES.has(exp.resource_scheme))) {
    throw new Error(`catalog/harness-profiles.json: ${name}: skill_export.resource_scheme ${JSON.stringify(exp.resource_scheme)} needs a shipped export and one of ${[...RESOURCE_SCHEMES].join(", ")}`);
  }
}

// A composite platform writes several harnesses' adapters in one export. It can bundle
// companion skills only one way, so its members must agree on skill export exactly; a
// composite whose members disagree is refused instead of exporting one member's adapter
// without the skill its fail-closed sentence was dropped for.
export const COMPOSITES = { kiro: ["kiro-ide", "kiro-cli"] };

function compositeSkillExport(profiles, name, members) {
  const missing = members.filter((h) => !Object.hasOwn(profiles, h));
  if (missing.length > 0) {
    throw new Error(`catalog/harness-profiles.json: composite platform ${name} needs harness ${missing.join(", ")}`);
  }
  // Compared by content, whatever each member's key order.
  const sorted = (value) => JSON.stringify(Object.fromEntries(Object.entries(value).sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))));
  const [first, ...rest] = members.map((h) => sorted(profiles[h].skill_export));
  if (rest.some((s) => s !== first)) {
    throw new Error(`catalog/harness-profiles.json: composite platform ${name} (${members.join(", ")}) needs one skill_export for every member`);
  }
  return profiles[members[0]].skill_export;
}

/** Export platforms: one per harness, plus each composite, which writes all its members. */
export function exportPlatforms(profiles, composites = COMPOSITES) {
  const variant = (h) => [h, profiles[h].adapter.export_dir, profiles[h].adapter.export_ext];
  const out = {};
  for (const h of Object.keys(profiles)) out[h] = { variants: [variant(h)] };
  for (const [name, members] of Object.entries(composites)) {
    compositeSkillExport(profiles, name, members);
    out[name] = { variants: members.map(variant) };
  }
  return out;
}

/** Destination skill directory per platform whose skill export ships. */
export function skillExportDirs(profiles, composites = COMPOSITES) {
  const out = Object.fromEntries(
    Object.entries(profiles)
      .filter(([, p]) => p.skill_export.status === "shipped")
      .map(([h, p]) => [h, p.skill_export.dir]),
  );
  for (const [name, members] of Object.entries(composites)) {
    const exp = compositeSkillExport(profiles, name, members);
    if (exp.status === "shipped") out[name] = exp.dir;
  }
  return out;
}

/**
 * Resource scheme per platform whose agents must list their skills as resources to load
 * them (Kiro's skill://), keyed by harness and by composite. A platform absent here loads
 * skills without a resource list.
 */
export function skillResourceSchemes(profiles, composites = COMPOSITES) {
  const out = Object.fromEntries(
    Object.entries(profiles)
      .filter(([, p]) => p.skill_export.status === "shipped" && p.skill_export.resource_scheme)
      .map(([h, p]) => [h, p.skill_export.resource_scheme]),
  );
  for (const [name, members] of Object.entries(composites)) {
    const exp = compositeSkillExport(profiles, name, members);
    if (exp.status === "shipped" && exp.resource_scheme) out[name] = exp.resource_scheme;
  }
  return out;
}

/**
 * Platforms that may receive a local workspace writer: every harness the platform writes
 * has `workspace_writer.status` "supported" (HR-WRITE). A composite qualifies only when
 * all its members do, so a writer never ships to a harness that cannot hold its grant.
 */
export function writerPlatforms(profiles, composites = COMPOSITES) {
  const ok = (h) => profiles[h]?.workspace_writer?.status === "supported";
  const out = new Set(Object.keys(profiles).filter(ok));
  for (const [name, members] of Object.entries(composites)) {
    if (members.every(ok)) out.add(name);
  }
  return out;
}

/** Notice per platform whose skill export is not implemented. */
export function skillExportNotices(profiles, composites = COMPOSITES) {
  const out = Object.fromEntries(
    Object.entries(profiles)
      .filter(([, p]) => p.skill_export.status === "not-implemented")
      .map(([h, p]) => [h, p.skill_export.notice]),
  );
  for (const [name, members] of Object.entries(composites)) {
    const exp = compositeSkillExport(profiles, name, members);
    if (exp.status === "not-implemented") out[name] = exp.notice;
  }
  return out;
}
