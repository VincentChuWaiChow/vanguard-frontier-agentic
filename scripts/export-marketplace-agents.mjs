#!/usr/bin/env node

import fs from "node:fs";
import path from "node:path";
import process from "node:process";
import { fileURLToPath, pathToFileURL } from "node:url";
import { parseArgs as utilParseArgs } from "node:util";
import { createHash } from "node:crypto";

import {
  exportPlatforms,
  resolveHarnessProfiles,
  skillExportDirs,
  skillResourceSchemes,
  skillExportNotices,
  writerPlatforms,
} from "./lib/harness-profiles.mjs";


const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const MAX_PLAN_BYTES = 8 * 1024 * 1024;
const MAX_RECORD_BYTES = 64 * 1024;
const MAX_PROTOCOL_BYTES = 8 * 1024 * 1024;
const MAX_FILE_BYTES = 64 * 1024 * 1024;
const MAX_RENDER_BYTES = 256 * 1024 * 1024;
const MAX_FILES = 10000;
const sourceInputs = new Map();
const validId = (value) => typeof value === "string" && /^[a-z0-9][a-z0-9-]*$/.test(value);
const sha256 = (bytes) => createHash("sha256").update(bytes).digest("hex");
const relativePath = (root, file) => path.relative(root, file).split(path.sep).join("/");

// Protocol canonicalization: recursive object-key UTF-16 ordering, array order
// retained, compact JSON UTF-8. The digest excludes only the top-level digest.
function canonicalJson(value) {
  if (Array.isArray(value)) return `[${value.map(canonicalJson).join(",")}]`;
  if (value !== null && typeof value === "object") {
    return `{${Object.keys(value).sort().map((key) => `${JSON.stringify(key)}:${canonicalJson(value[key])}`).join(",")}}`;
  }
  return JSON.stringify(value);
}

// Device and inode numbers are opaque unsigned 64-bit ids (libuv's uv_stat_t holds them as
// uint64_t, and Rust's MetadataExt::dev()/ino() return u64), but Node 18.7 and later fill
// bigint stats from a BigInt64Array (earlier releases used a BigUint64Array), so an id at or
// above 2^63 comes back negative. Serialize the unsigned value: one form whichever typed
// array Node uses, and the form the plan validators accept. The mapping is one-to-one on
// 64 bits, so identity equality is unchanged.
function identity(stat) {
  return {
    device: String(BigInt.asUintN(64, stat.dev)), inode: String(BigInt.asUintN(64, stat.ino)), size: String(stat.size),
    mode: Number(stat.mode & 0o7777n), mtime_ns: String(stat.mtimeNs), links: String(stat.nlink),
  };
}

// Inspect every existing component, including ancestors outside the selected
// root. Missing suffixes are valid; links and non-directory ancestors are not.
// This is preflight, not protection against a malicious same-user filesystem race.
// `refuse(reason, path, last)` may supply the refusal for a component ("symlink",
// "non-directory" or "non-regular"); without one, or when it returns null, the
// planner's own text is used.
function checkPath(file, kind, label, refuse = null) {
  const absolute = path.resolve(file);
  const root = path.parse(absolute).root;
  const parts = absolute.slice(root.length).split(path.sep).filter(Boolean);
  const fail = (reason, cursor, last, text) => refuse?.(reason, cursor, last) ?? new Error(text);
  let cursor = root;
  let anchor = { path: root, identity: identity(fs.lstatSync(root, { bigint: true })) };
  for (let index = 0; index < parts.length; index += 1) {
    cursor = path.join(cursor, parts[index]);
    let stat;
    try { stat = fs.lstatSync(cursor, { bigint: true }); }
    catch (error) {
      if (error.code !== "ENOENT") throw error;
      return { exists: false, identity: null, anchor, missing: parts.slice(index) };
    }
    const last = index === parts.length - 1;
    if (stat.isSymbolicLink()) {
      throw fail("symlink", cursor, last, last
        ? `Refusing to ${label}: symbolic link ${cursor}`
        : `Refusing to ${label}: symbolic link ancestor ${cursor}`);
    }
    if ((!last || kind === "directory") && !stat.isDirectory()) throw fail("non-directory", cursor, last, `Refusing to ${label}: non-directory path ${cursor}`);
    if (last && kind === "file" && !stat.isFile()) throw fail("non-regular", cursor, last, `Refusing to ${label}: non-regular file ${cursor}`);
    anchor = { path: cursor, identity: identity(stat) };
  }
  return { exists: true, identity: anchor.identity, anchor, missing: [] };
}

const isBelow = (parent, child) => {
  const relative = path.relative(parent, child);
  return relative !== "" && !relative.startsWith(`..${path.sep}`) && relative !== ".." && !path.isAbsolute(relative);
};

// The refusal texts and labels the direct-write exporter used for a path below the
// target root (develop's assertNoSymlinkAncestor, copyFile and copySkillTree), so a
// legacy run still names the link and says how to fix it. A component strictly below a
// skill's own directory was a copied tree entry there, refused as a skill-tree
// destination; the target root and its ancestors keep the planner's text.
function destinationRefusals(targetRoot, kind, skillDir = null) {
  const label = kind === "skill" ? "write skill tree destination" : "write file destination";
  return (reason, cursor, last) => {
    if (!isBelow(targetRoot, cursor)) return null;
    if (reason === "symlink") {
      if (kind === "skill" && skillDir !== null && isBelow(skillDir, cursor)) {
        return new Error(`Refusing to write to symbolic link destination in skill tree: ${cursor}. Remove the symlink and retry.`);
      }
      if (last) return new Error(`Refusing to write to symbolic link destination: ${cursor}. Remove the symlink and retry.`);
      return new Error(
        `Refusing to ${label}: symbolic link ancestor '${cursor}' would redirect writes outside '${targetRoot}'. ` +
        `Remove the symlink and retry.`
      );
    }
    if (reason === "non-directory" && !last) return new Error(`Refusing to ${label}: path ancestor '${cursor}' is not a directory.`);
    if (reason === "non-regular") return new Error(`Refusing to ${label}: non-regular file ${cursor}`);
    return null;
  };
}

// The destination root as the filesystem resolves it (R15.4: native path and symlink
// identity are resolved before the operation scope is accepted). The longest existing
// prefix of the requested path is resolved with realpath and the components that
// do not exist yet are appended, so a --repo reached through a symbolic link (on macOS
// /tmp and /var/folders are links into /private) is followed once, here, and every
// destination, plan field and message names the canonical root. checkPath then vets the
// result: no link remains in it by construction, so one inserted since is still refused,
// and below the root every link is refused as before. The approved plan's directory is
// resolved the same way, with its own label (readApprovedPlan).
//
// On Linux and macOS the C library's realpath (fs.realpathSync.native) follows the links
// in the kernel's order, so a target that climbs with ".." out of another link climbs from
// where that link led. fs.realpathSync applies ".." to the text and names another directory,
// or none, and it never returns where a link's target reads back as its own spelling (a
// name that is not valid UTF-8, whose U+FFFD spelling is a link to it). Windows keeps
// fs.realpathSync, unchanged. The root, the plan's directory and the working directory the
// outside-root warning compares with are all resolved with it.
const kernelRealpath = process.platform === "win32" ? fs.realpathSync : fs.realpathSync.native;

// Why a path value cannot be resolved and bound as given, or null. path.resolve leaves a
// drive-relative value ('C:foo') relative when that drive has no current directory in this
// process (no '=C:' variable and a working directory on a share or spelled as a verbatim
// or device path); Windows would then read it from the drive's root. A verbatim (\\?\) or device (\\.\) spelling is
// refused on Windows: fs.realpathSync fails on it (EISDIR), and the drive-letter or UNC
// spelling names the same directory.
function unsupportedPath(value) {
  const absolute = path.resolve(value);
  if (!path.isAbsolute(absolute)) {
    return `'${value}' is relative to drive ${path.parse(absolute).root}, which has no current directory in this process. ` +
      "Give its full path and retry.";
  }
  if (process.platform === "win32" && /^\\\\[?.]\\/.test(absolute)) {
    return `'${absolute}' is a verbatim (\\\\?\\) or device (\\\\.\\) path, which is not supported. ` +
      "Use its drive-letter or UNC form and retry.";
  }
  return null;
}

function resolveDestinationRoot(requested, label = "use destination root") {
  const unsupported = unsupportedPath(requested);
  if (unsupported) throw new Error(`Refusing to ${label}: ${unsupported}`);
  const absolute = path.resolve(requested);
  const { root } = path.parse(absolute);
  const parts = absolute.slice(root.length).split(path.sep).filter(Boolean);
  // The walk stops where the path cannot be followed: a component that does not exist, one
  // below a non-directory, or one below a link loop (ELOOP). stat below names the cause.
  let existing = 0;
  while (existing < parts.length) {
    try { fs.lstatSync(path.join(root, ...parts.slice(0, existing + 1))); }
    catch (error) {
      if (error.code === "ENOENT" || error.code === "ENOTDIR" || error.code === "ELOOP") break;
      throw error;
    }
    existing += 1;
  }
  const prefix = path.join(root, ...parts.slice(0, existing));
  // stat follows the links in the prefix in the kernel, byte for byte. lstat found the
  // prefix, so a failure here is its own link not resolving: dangling, a loop, or a target
  // through a non-directory. Nothing has been read or written yet.
  let reached;
  try { reached = fs.statSync(prefix, { bigint: true }); }
  catch (error) {
    const detail = { ENOENT: "is a dangling symbolic link (its target does not exist)", ELOOP: "is a symbolic link loop", ENOTDIR: "is a symbolic link through a non-directory" }[error.code];
    if (detail) throw new Error(`Refusing to ${label}: '${prefix}' ${detail}. Remove or fix the symlink and retry.`);
    throw error;
  }
  // kernelRealpath's result is decoded as UTF-8, so a name that is not valid UTF-8 (Linux
  // allows one) comes back with U+FFFD in place of its bytes: a spelling that names nothing,
  // or names another directory. Use the result only when it is the directory the kernel
  // reached.
  let resolved = null;
  let named = null;
  try {
    resolved = kernelRealpath(prefix);
    named = fs.lstatSync(resolved, { bigint: true });
  } catch (error) {
    // The kernel reaches the directory one link at a time, but its full path is longer than
    // the system allows, so the planner has no absolute path to bind and write through.
    if (error.code === "ENAMETOOLONG") {
      throw new Error(`Refusing to ${label}: '${prefix}' leads to a directory whose full path is longer than ` +
        "this system allows. Use a shorter path and retry.");
    }
    // Any other failure is refused below, as a spelling that names another directory is.
  }
  if (named === null || named.dev !== reached.dev || named.ino !== reached.ino) {
    throw new Error(`Refusing to ${label}: '${prefix}' leads to a directory whose path cannot be ` +
      "spelled as UTF-8 text, or it changed while it was resolved. Rename that directory or retry.");
  }
  // A name that is not valid UTF-8 reaches the exporter with U+FFFD in its place (Node
  // decodes the arguments and the working directory as UTF-8), so a missing component
  // that holds U+FFFD most likely stands for a directory that exists under other bytes,
  // and creating that spelling would write beside it.
  const missing = parts.slice(existing);
  if (missing.some((part) => part.includes("\uFFFD"))) {
    throw new Error(`Refusing to ${label}: '${path.join(resolved, ...missing)}' does not exist and holds U+FFFD, ` +
      "which stands for a name that is not valid UTF-8. Rename that directory or retry.");
  }
  return path.join(resolved, ...missing);
}

// process.cwd() decodes the kernel's bytes as UTF-8, so a working directory whose name is
// not valid UTF-8 reads back with U+FFFD in its place: a spelling that names nothing, or
// another directory. Use that spelling only when it names the directory the process is in.
// A directory on the spelling the runner cannot search (EACCES) fails every use of it
// alike, so that error is left to the caller, which reports it raw as develop did.
function workingDirectorySpelled() {
  let here;
  try { here = fs.statSync(".", { bigint: true }); } catch { return false; }
  try {
    const named = fs.statSync(process.cwd(), { bigint: true });
    return named.dev === here.dev && named.ino === here.ino;
  } catch (error) {
    return error.code === "EACCES";
  }
}

// The default root and a relative --repo are spelled through the working directory.
function resolveRequestedRoot(args) {
  if (args.repoFromCwd && !workingDirectorySpelled()) {
    throw new Error(`Refusing to use destination root: '${process.cwd()}' leads to a directory whose path cannot be ` +
      "spelled as UTF-8 text, or it changed while it was resolved. Rename that directory or retry.");
  }
  return resolveDestinationRoot(args.repo);
}

// O_NOFOLLOW on a symbolic link fails with ELOOP on Linux and macOS, EMLINK on
// FreeBSD and EFTYPE on NetBSD (open(2) on each); all three are the same refusal.
const NOFOLLOW_REFUSALS = new Set(["ELOOP", "EMLINK", "EFTYPE"]);

// O_NONBLOCK has a second effect on Linux: while another process holds a
// conflicting file lease (Samba oplocks, NFS delegations, F_SETLEASE), open()
// starts the lease break and fails at once with EWOULDBLOCK instead of waiting
// for it (fcntl(2), "Leases"). A blocking open waited for the holder to release,
// so retry on a fixed schedule until the kernel's default lease-break-time
// (45 s) has passed, when the kernel breaks the lease itself. The schedule is a
// sum of sleeps, not a clock reading, so the bound does not depend on the time
// of day.
const LEASE_RETRY_LIMIT_MS = 46_000;
const LEASE_RETRY_MAX_DELAY_MS = 500;
const leaseWait = new Int32Array(new SharedArrayBuffer(4));
function openVetted(file, label) {
  const flags = fs.constants.O_RDONLY | (fs.constants.O_NOFOLLOW ?? 0) | (fs.constants.O_NONBLOCK ?? 0);
  let waited = 0;
  for (let delay = 10; ; delay = Math.min(delay * 2, LEASE_RETRY_MAX_DELAY_MS)) {
    try {
      return fs.openSync(file, flags);
    } catch (error) {
      if (NOFOLLOW_REFUSALS.has(error.code)) throw new Error(`Refusing to ${label}: symbolic link ${file}`);
      if (error.code !== "EAGAIN" && error.code !== "EWOULDBLOCK") throw error;
      if (waited >= LEASE_RETRY_LIMIT_MS) {
        throw new Error(`Cannot ${label}: another process kept a file lease on ${file} for ${LEASE_RETRY_LIMIT_MS / 1000} s`);
      }
      Atomics.wait(leaseWait, 0, 0, delay);
      waited += delay;
    }
  }
}

// Read a file that checkPath vetted through ONE descriptor, and prove with fstat
// that the descriptor is the vetted inode, unchanged before and after the read.
// A second lookup by path (readFileSync(file)) can be redirected between check
// and use by a rename plus a symlink, then renamed back so that a later lstat
// identity comparison still matches (master 21f6d9e0, CodeQL file-system-race).
// O_NOFOLLOW makes "not a symlink" a property of the open itself and O_NONBLOCK
// stops a substituted FIFO from blocking it; both are absent on Windows, where
// the fstat identity proof still binds the bytes to the vetted inode.
function readVetted(file, vetted, label, changed) {
  const descriptor = openVetted(file, label);
  try {
    const opened = fs.fstatSync(descriptor, { bigint: true });
    if (!opened.isFile() || canonicalJson(identity(opened)) !== canonicalJson(vetted)) throw new Error(`${changed}: ${file}`);
    const size = Number(opened.size);
    const buffer = Buffer.alloc(size + 1);
    let count = 0;
    for (;;) {
      const read = fs.readSync(descriptor, buffer, count, buffer.length - count, null);
      if (read === 0) break;
      count += read;
      if (count > size) throw new Error(`${changed}: ${file}`);
    }
    const after = fs.fstatSync(descriptor, { bigint: true });
    if (count !== size || canonicalJson(identity(after)) !== canonicalJson(vetted)) throw new Error(`${changed}: ${file}`);
    return buffer.subarray(0, count);
  } finally {
    fs.closeSync(descriptor);
  }
}

function readSource(file, input = false) {
  assertWithin(repoRoot, file, "read source");
  const state = checkPath(file, "file", "read source");
  if (!state.exists) throw new Error(`Missing source file: ${file}`);
  if (Number(state.identity.size) > MAX_FILE_BYTES) throw new Error(`PLAN_LIMIT: source file exceeds 64 MiB: ${file}`);
  const bytes = readVetted(file, state.identity, "read source", "Source changed while reading");
  const record = { path: relativePath(repoRoot, file), identity: state.identity, sha256: sha256(bytes) };
  if (input) recordInput(record);
  return { bytes, record };
}

// Bind a source read to the plan, within the manifest bound.
function recordInput(record) {
  sourceInputs.set(record.path, record);
  if (sourceInputs.size > MAX_FILES) throw new Error(`PLAN_LIMIT: source manifest exceeds ${MAX_FILES} inputs.`);
}

function destinationState(file, refuse) {
  const state = checkPath(file, "file", "write destination", refuse);
  // Truncating a multiply-linked file also changes paths outside this plan,
  // including source metadata/executables or unrelated external sentinels.
  if (state.exists && state.identity.links !== "1") {
    throw new Error(`Destination collision: aliased hard-link file ${file}`);
  }
  // An existing destination is usually this exporter's own earlier output, which may
  // exceed the source bound by what rendering adds; bound it by what rendering may produce.
  if (state.exists && Number(state.identity.size) > MAX_RENDER_BYTES) throw new Error(`PLAN_LIMIT: destination file exceeds 256 MiB: ${file}`);
  const digest = state.exists
    ? sha256(readVetted(file, state.identity, "inspect destination", "Destination changed while reading"))
    : null;
  return { exists: state.exists, identity: state.identity, sha256: digest };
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
// relative path would resolve is the unverified `relative-skill-path` codex fact).
// rewriteSkillReferences then runs on the text around each line rewritten here, never on
// the line itself: the absolute path contains the target directory, whose own name can
// spell skills/<provider>/<name>/ (a target such as "/work @skills/aws/alpha/x"), and a
// second rewrite there would point Codex at a directory this export never created. A
// catalog reference never spans a line break, so splitting the text at those lines
// rewrites every other reference exactly as one pass over the whole text would.
// Returns rewriteSkillReferences' {content, skills}.
function rewriteCodexSkillConfigPaths(text, targetRoot, bundled, destRoot) {
  const skills = new Set();
  const rewriteReferences = (segment) => {
    const rewritten = rewriteSkillReferences(segment, bundled, destRoot);
    for (const name of rewritten.skills) skills.add(name);
    return rewritten.content;
  };
  let content = "";
  let last = 0;
  for (const match of text.matchAll(/^path = "skills\/([^"\n/]+)\/([^/"\n]+)\/SKILL\.md"$/gm)) {
    const [line, provider, skillName] = match;
    // Only a skill this export installs gets the installed path; any other keeps its
    // catalog path rather than point at a directory that was never written.
    if (bundled.get(skillName) !== `skills/${provider}/${skillName}`) continue;
    const skillDir = path.join(targetRoot, harness().skillDirs.codex, skillName);
    content += `${rewriteReferences(text.slice(last, match.index))}path = ${JSON.stringify(skillDir)}`;
    last = match.index + line.length;
  }
  content += rewriteReferences(text.slice(last));
  return { content, skills: [...skills].sort() };
}

// The rewrite steps an agent artifact can take, in the order they are applied, with the
// transformation options each one records. A plan names the steps that changed or
// stamped the artifact as "<step>+<step>/v1" ("identity/v1" for none), so a preview
// states every rewrite and --apply-plan refuses a step it does not know.
const TRANSFORMATION_STEPS = [
  ["codex-skill-paths", ["targetRoot", "skillsDirectory"]],
  ["skill-references", ["skillsDirectory", "referencedSkills"]],
  ["skill-resources", ["skillsDirectory", "resourceScheme", "resourceSkills"]],
  ["vfa-export-marker", ["assetId", "version"]],
];

// Render the exact final buffer once. Identity artifacts remain binary-safe; an
// agent adapter is rewritten as UTF-8 text only when a step changes it, without an
// intermediate unrewritten destination file. copyFile historically drops
// setuid/setgid bits.
//
// An agent artifact takes the TRANSFORMATION_STEPS in order: Codex [[skills.config]]
// paths to the installed skill (every Codex agent, as before) and catalog skill paths to
// the installed skill directory (one pass for Codex, which leaves its rewritten lines alone), the bundled skills a resource-loading harness must
// list, and the `# VFA-EXPORT:` marker (never `.json`) the scanner uses to confirm the
// install (see injectExportMetadata). `agent` is null for skill files.
function renderArtifact(source, kind, destination, agent = null) {
  const { bytes, record } = readSource(source);
  let content = bytes;
  const steps = [];
  const options = {};
  if (kind === "agent" && agent !== null) {
    const original = content.toString("utf8");
    let text = original;
    if (agent.skillsDirectory !== null) {
      if (agent.platform === "codex") {
        steps.push("codex-skill-paths");
        Object.assign(options, { targetRoot: agent.targetRoot, skillsDirectory: harness().skillDirs.codex });
      }
      const referenced = agent.platform === "codex"
        ? rewriteCodexSkillConfigPaths(text, agent.targetRoot, agent.bundled, agent.skillsDirectory)
        : rewriteSkillReferences(text, agent.bundled, agent.skillsDirectory);
      text = referenced.content;
      if (referenced.skills.length > 0) {
        steps.push("skill-references");
        Object.assign(options, { skillsDirectory: agent.skillsDirectory, referencedSkills: referenced.skills });
      }
      if (agent.resourceScheme) {
        // A resource-loading harness lists every bundled companion of the agent, whether
        // or not its adapter spells the catalog path, plus any other bundled skill it names.
        const listed = [...new Set([...agent.companions, ...referenced.skills])].sort();
        try {
          text = addSkillResources(text, agent.format, agent.resourceScheme, agent.skillsDirectory, listed);
        } catch (error) {
          // Rendering precedes every write and every preview, so a refusal leaves the
          // target untouched rather than half-installed.
          throw new Error(`${agent.label}: ${error.message}. Nothing was written.`);
        }
        if (listed.length > 0) {
          steps.push("skill-resources");
          Object.assign(options, { skillsDirectory: agent.skillsDirectory, resourceScheme: agent.resourceScheme, resourceSkills: listed });
        }
      }
    }
    if (!destination.endsWith(".json")) {
      text = injectExportMetadata(text, destination, agent.assetId, agent.version ?? undefined);
      steps.push("vfa-export-marker");
      Object.assign(options, { assetId: agent.assetId, version: agent.version });
    }
    if (text !== original) content = Buffer.from(text, "utf8");
  }
  const transformation = steps.length > 0 ? { id: `${steps.join("+")}/v1`, options } : { id: "identity/v1", options: {} };
  return {
    content, source: record, transformation,
    // A skill file keeps its source mode (copyFileSync). finalMode() decides an agent's.
    final: { sha256: sha256(content), size: content.length, mode: record.identity.mode & 0o1777 },
  };
}

// The mode a newly created agent file gets, as develop's open(dest, flags) with no mode
// gave it: 0o666 less the process umask. process.umask() with no argument is the
// documentation-only deprecation DEP0139 because it writes the process-wide mask twice,
// racing other threads that create files; Node documents no safe cross-platform
// alternative. Here it is read once, synchronously, while planning, when this CLI has no
// Worker and no asynchronous file operation in flight. The value is recorded in the plan
// (final.mode), so --apply-plan writes the recorded mode under any umask of its own, and
// refuses a new file that a directory's default ACL keeps narrower; a legacy run lets the
// kernel decide (writeArtifact).
let agentCreateModeValue = null;
function agentCreateMode() {
  agentCreateModeValue ??= 0o666 & ~process.umask();
  return agentCreateModeValue;
}

// An agent artifact's final mode follows develop's direct write: a new file is created
// under the umask, and an overwrite (O_TRUNC, no chmod) keeps the existing file's
// permission bits. Skill files keep their source mode on create and overwrite, as
// fs.copyFileSync gave them. Windows keeps the source mode for every artifact.
function finalMode(kind, rendered, destination, createMode) {
  if (kind !== "agent" || process.platform === "win32") return rendered.final.mode;
  return destination.exists ? destination.identity.mode & 0o1777 : createMode ?? agentCreateMode();
}

function writeArtifact(artifact, prepareParents = null) {
  const file = artifact.file;
  const source = path.join(repoRoot, file.source.path);
  const currentSource = readSource(source).record;
  if (canonicalJson(currentSource) !== canonicalJson(file.source)) throw new Error(`Source changed before write: ${source}`);
  const destination = file.destination.path;
  const currentDestination = destinationState(destination, artifact.refuse);
  const expected = file.destination;
  if (canonicalJson(currentDestination) !== canonicalJson({ exists: expected.exists, identity: expected.identity, sha256: expected.sha256 })) {
    throw new Error(`Destination changed before write: ${destination}`);
  }
  const octal = (mode) => `0o${mode.toString(8).padStart(3, "0")}`;
  // An approved plan never widens an existing file: a skill overwrite records its source's
  // mode, and an fchmod that adds a bit would also set an access ACL's mask and other entry
  // from the mode, widening named users, groups and others. Such an overwrite is refused
  // before the file is opened, so its bytes, mode and ACL stay as they were. Narrowing and
  // keeping a mode are not refused, and a legacy run keeps develop's copyFileSync modes.
  if (artifact.recordedMode && file.action !== "create" && process.platform !== "win32") {
    const added = file.final.mode & 0o777 & ~expected.identity.mode;
    if (added !== 0) {
      throw new Error(`Refusing to widen permissions: ${destination} has mode ${octal(expected.identity.mode & 0o777)}; ` +
        `the approved ${octal(file.final.mode & 0o777)} would add ${octal(added)}. Nothing was written to it.`);
    }
  }
  if (prepareParents) prepareParents(destination);
  else fs.mkdirSync(path.dirname(destination), { recursive: true });
  checkPath(destination, "file", "write destination", artifact.refuse);
  const flags = fs.constants.O_WRONLY | fs.constants.O_CREAT |
    (file.action === "create" ? fs.constants.O_EXCL : fs.constants.O_TRUNC) |
    (fs.constants.O_NOFOLLOW ?? 0);
  // A legacy run creates a new agent file as develop's open() did: mode 0o666, narrowed by
  // the umask or, where the directory has one, by its default ACL (which then replaces the
  // umask), and never chmodded, so the kernel's mode stands. Without a default ACL that is
  // the 0o666 less the umask that the plan recorded. An approved plan's artifact carries
  // `recordedMode`: its file must end with the recorded mode, which the outcome record
  // reports (R8.9).
  const asCreated = !artifact.recordedMode && file.kind === "agent" && file.action === "create" && process.platform !== "win32";
  // A file an approved plan creates is opened with its recorded mode under umask 0, so the
  // umask never narrows it (the cross-umask contract) and no fchmod has to widen it. Only a
  // directory's default ACL can then narrow it: the kernel caps the new file at the ACL,
  // which replaces the umask (acl(5)). Reaching the recorded mode would then take an fchmod
  // that sets the ACL mask and other entry from the mode, widening named users, groups and
  // others beyond what the ACL gave. So the run refuses before writing any content, and
  // leaves the empty file it created in place, named on stderr, as R8.7 bars rollback.
  const approvedCreate = artifact.recordedMode && file.action === "create" && process.platform !== "win32";
  let descriptor;
  if (approvedCreate) {
    const umask = process.umask(0);
    try { descriptor = fs.openSync(destination, flags, file.final.mode); }
    finally { process.umask(umask); }
  } else descriptor = fs.openSync(destination, flags, asCreated ? 0o666 : file.final.mode);
  try {
    if (approvedCreate) {
      const created = Number(fs.fstatSync(descriptor, { bigint: true }).mode & 0o777n);
      if (created !== (file.final.mode & 0o777)) {
        throw new Error(`Refusing to widen permissions: ${destination} was created empty with mode ${octal(created)}, ` +
          `narrower than the approved ${octal(file.final.mode & 0o777)}, likely by the directory's default ACL; ` +
          "nothing was written to it and it was left in place.");
      }
    }
    fs.writeFileSync(descriptor, artifact.content);
    // Set the recorded mode only where the written file lacks it: a legacy run's new skill
    // file whose source mode the umask or a default ACL masked (as copyFileSync restored
    // it), an approved skill overwrite's narrower source mode, an approved file's sticky
    // bit, or a bit the write left. fchmod
    // needs ownership, and an overwrite usually changes no bit: an agent file keeps its
    // own, and an unprivileged write has already dropped setuid (and setgid with
    // group-execute). So a file the runner may write but does not own is overwritten as
    // develop's O_TRUNC write overwrote it.
    if (!asCreated && Number(fs.fstatSync(descriptor, { bigint: true }).mode & 0o7777n) !== file.final.mode) {
      fs.fchmodSync(descriptor, file.final.mode);
    }
  } finally {
    fs.closeSync(descriptor);
  }
}


// Per-harness export paths and skill-export status come from catalog/harness-profiles.json
// (the same profiles the generators and tests/validate-harness-rules.py extend); edit a
// harness there, never here. The file is read once, through the same vetted reader as
// every other source, the first time it is needed: the plan records the bytes that were
// resolved, a FIFO or symlink is refused instead of followed or blocked on, and a bad file
// fails where the caller classifies errors (PLAN_INVALID under --apply-plan), not at import.
let harnessState = null;
function harness() {
  if (harnessState === null) {
    const { bytes, record } = readSource(path.join(repoRoot, "catalog", "harness-profiles.json"));
    // Every failure names the file, so a CLI user sees which input to fix.
    const prefix = "catalog/harness-profiles.json: ";
    try {
      const profiles = resolveHarnessProfiles(JSON.parse(bytes.toString("utf8")));
      harnessState = {
        record,
        profiles,
        platforms: exportPlatforms(profiles),
        skillDirs: skillExportDirs(profiles),
        // Platforms whose agents load a skill only when it is listed as a resource (Kiro
        // custom agents take skill:// URIs; the `skill-resources` fact).
        schemes: skillResourceSchemes(profiles),
        // Platforms whose skill export is not implemented, each with an explicit notice that
        // replaces the generic "not yet supported" fallback; every current profile ships
        // skills, so this is empty until a profile says otherwise.
        notices: skillExportNotices(profiles),
        // Platforms whose every harness supports local workspace writers (HR-WRITE).
        writers: writerPlatforms(profiles),
      };
    } catch (error) {
      const detail = error instanceof SyntaxError ? `not valid JSON (${error.message})` : error.message;
      throw new Error(detail.startsWith(prefix) ? detail : prefix + detail, { cause: error });
    }
  }
  return harnessState;
}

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

function usage(exitCode = 0) {
  const message = `
Export selected marketplace agents into a consumer repository.

Usage:
  vfa-export-agents --platform <platform> --agents <agent-id[,agent-id...]> [--repo <path>] [--force]
  vfa-export-agents --platform <platform> --role <role-id> [--provider <provider>] [--repo <path>] [--force]
  vfa-export-agents --platform <platform> --provider <provider> [--repo <path>] [--force]
  vfa-export-agents --platform <platform> --all [--repo <path>] [--force]
  vfa-export-agents --apply-plan <file>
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
  --plan-json             Emit a bounded vfa-export/1 plan; never write targets.
  --no-skills            Skip companion skill bundling.

Companion skills:
  By default each agent's companion skills are also exported into the platform
  skill directory, and the exported agent files are rewritten to point at them:
${Object.entries(harness().skillDirs).map(([p, dir]) => `    ${p}: <repo>/${dir}/`).join("\n")}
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
  "plan-json":      { type: "boolean", default: false },
  "no-skills":      { type: "boolean", default: false },
  platform:         { type: "string" },
  role:             { type: "string" },
  provider:         { type: "string" },
  repo:             { type: "string" },
  agents:           { type: "string" },
};
// --apply-plan is parsed before util.parseArgs (it must be the sole option), so it is
// named here for the near-miss suggestion only.
const KNOWN_FLAGS = [...Object.keys(CLI_OPTIONS), "apply-plan"];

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
  if (argv.some((arg) => arg === "--apply-plan" || arg.startsWith("--apply-plan="))) {
    const inline = argv.length === 1 && argv[0].startsWith("--apply-plan=");
    const separate = argv.length === 2 && argv[0] === "--apply-plan";
    const file = inline ? argv[0].slice("--apply-plan=".length) : separate ? argv[1] : "";
    if (!file || file.startsWith("--") || !(inline || separate)) {
      throw applyError("PLAN_INVALID", "--apply-plan must be the sole option with one file value.");
    }
    // A relative plan path is spelled through the working directory, as a relative --repo is.
    if (!path.isAbsolute(file) && !workingDirectorySpelled()) {
      throw applyError("PLAN_INVALID", `Refusing to read approved plan: '${process.cwd()}' leads to a directory whose path ` +
        "cannot be spelled as UTF-8 text, or it changed while it was resolved. Give the plan's absolute path or rename that directory.");
    }
    // Refused here, in its own words: applyPlan reports a failure to read the plan as invalid.
    const unsupported = unsupportedPath(file);
    if (unsupported) throw applyError("PLAN_INVALID", `Refusing to read approved plan: ${unsupported}`);
    return { applyPlan: path.resolve(file) };
  }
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
    writeStderr(`${err.message}\n`);
    const unknown = /^Unknown option '-{1,2}([^'=]+)/.exec(err.message)?.[1];
    const suggestion = unknown ? closestFlag(unknown) : null;
    if (suggestion) writeStderr(`Did you mean --${suggestion}?\n`);
    usage(1);
  }

  const v = parsed.values;
  if (v["plan-json"] && v.help) {
    throw new Error("--plan-json cannot be combined with --help.");
  }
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

  if (v["plan-json"] && (v["dry-run"] || v.list || v["list-roles"] || v["list-providers"])) {
    throw new Error("--plan-json cannot be combined with --dry-run or listing modes.");
  }
  // A given --role counts even when empty, so `--role "$UNSET"` cannot widen or be
  // ignored by another selector; alone or with --provider it is an unknown role.
  if ((v.role !== undefined && (v.agents !== undefined || v.all)) || (v.agents !== undefined && (v.provider !== undefined || v.all))) {
    throw new Error("Ambiguous selection: use --agents, --role [--provider], --provider [--all], or --all.");
  }
  if (v.agents !== undefined && (!v.agents.trim() || v.agents.split(",").some((id) => !id.trim()) || new Set(v.agents.split(",").map((id) => id.trim())).size !== v.agents.split(",").length)) {
    throw new Error("--agents requires non-empty, unique comma-separated agent ids.");
  }
  // Before any planning or warning: a drive-relative --repo would otherwise be planned, and
  // written, at the drive's root.
  const unsupported = v.repo ? unsupportedPath(v.repo) : null;
  if (unsupported) throw new Error(`Refusing to use destination root: ${unsupported}`);

  return {
    repo:          v.repo ? path.resolve(v.repo) : process.cwd(),
    repoFromCwd:   !v.repo || !path.isAbsolute(v.repo),
    force:         v.force ?? false,
    list:          v.list ?? false,
    listRoles:     v["list-roles"] ?? false,
    listProviders: v["list-providers"] ?? false,
    all:           v.all ?? false,
    dryRun:        v["dry-run"] ?? false,
    planJson:      v["plan-json"] ?? false,
    noSkills:      v["no-skills"] ?? false,
    platform:      v.platform ?? null,
    // Every given value is looked up, the empty one included; one that is not a role id
    // is reported as an unknown role.
    role:          v.role ?? null,
    provider:      providerRaw !== null ? providerRaw.trim() : null,
    agents:        v.agents
      ? v.agents.split(",").map((s) => s.trim()).filter(Boolean)
      : [],
  };
}

// A command-line value echoed in a message. A role id is printed as typed; anything else
// is quoted as a JSON string with every character outside printable ASCII escaped, so
// control bytes (ESC, C1, bidirectional overrides) cannot reach the terminal.
function displayValue(value) {
  if (validId(value)) return value;
  return JSON.stringify(value).replace(/[^\x20-\x7e]/g, (character) => `\\u${character.charCodeAt(0).toString(16).padStart(4, "0")}`);
}

// Every message this CLI writes to stderr passes through here; only the usage text, which
// holds no path or value from the command line, is printed directly. A path in a message
// can come from a link target the user never typed (the resolved --repo), so each control
// character other than tab and newline (C0, DEL, C1) and each bidirectional formatting
// character is shown as \uXXXX: none reaches the terminal as an escape sequence or
// reorders the line. Text without one is written byte for byte as before.
const UNSAFE_DISPLAY = /[\u0000-\u0008\u000b-\u001f\u007f-\u009f\u061c\u200e\u200f\u202a-\u202e\u2066-\u2069]/g;
function writeStderr(text) {
  process.stderr.write(text.replace(UNSAFE_DISPLAY, (character) => `\\u${character.charCodeAt(0).toString(16).padStart(4, "0")}`));
}

function walk(dir, matcher, results = []) {
  checkPath(dir, "directory", "read source directory");
  for (const entry of fs.readdirSync(dir, { withFileTypes: true }).sort((a, b) => a.name < b.name ? -1 : a.name > b.name ? 1 : 0)) {
    const fullPath = path.join(dir, entry.name);
    if (entry.isSymbolicLink()) throw new Error(`Refusing symbolic link in source tree: ${fullPath}`);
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
    const metadata = JSON.parse(readSource(metadataPath, true).bytes.toString("utf8"));
    if (!metadata || !validId(metadata.id) || !validId(metadata.provider) ||
        (metadata.harness_variants !== undefined && (metadata.harness_variants === null || typeof metadata.harness_variants !== "object" || Array.isArray(metadata.harness_variants))) ||
        (metadata.companion_skills !== undefined && (!Array.isArray(metadata.companion_skills) || metadata.companion_skills.some((id) => !validId(id))))) {
      throw new Error(`Malformed agent metadata: ${metadataPath}`);
    }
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
  if (byId.size !== agents.length) throw new Error("Duplicate agent id in metadata.");
  return { agents, byId };
}

export function normalizePlatform(platform) {
  const lowered = platform.toLowerCase();
  return Object.hasOwn(PLATFORM_ALIASES, lowered) ? PLATFORM_ALIASES[lowered] : lowered;
}

function ensurePlatform(platform) {
  if (!platform) usage(1);
  const normalized = normalizePlatform(platform);
  if (!Object.hasOwn(harness().platforms, normalized)) {
    writeStderr(`Unsupported platform: ${platform}\n`);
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
  // Lexical containment complements checkPath's ancestor inspection; neither
  // promises atomicity against concurrent malicious same-user modifications.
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

// A legacy run skips a linked provider or skill directory, as develop's isDirectory() test
// did (D6 records develop's refusal only for a link inside a skill tree); a plan refuses it.
function loadSkills(refuseLinks) {
  const skillsRoot = path.join(repoRoot, "skills");
  const rootState = checkPath(skillsRoot, "directory", "read skill directory");
  if (!rootState.exists) return new Map();
  const byName = new Map();
  for (const provider of fs.readdirSync(skillsRoot, { withFileTypes: true })) {
    const providerDir = path.join(skillsRoot, provider.name);
    if (provider.isSymbolicLink() && refuseLinks) throw new Error(`Refusing symbolic link in skill source: ${providerDir}`);
    if (!provider.isDirectory()) continue;
    for (const skill of fs.readdirSync(providerDir, { withFileTypes: true })) {
      const skillDir = path.join(providerDir, skill.name);
      if (skill.isSymbolicLink() && refuseLinks) throw new Error(`Refusing symbolic link in skill source: ${skillDir}`);
      if (!skill.isDirectory()) continue;
      const skillFile = path.join(skillDir, "SKILL.md");
      if (!checkPath(skillFile, "file", "read skill source").exists) continue;
      if (!validId(skill.name)) throw new Error(`Malformed skill directory name: ${skill.name}`);
      const metaFile = path.join(skillDir, "metadata.json");
      let skillProvider = provider.name;
      let workspaceWriter = false;
      if (checkPath(metaFile, "file", "read skill metadata").exists) {
        const text = readSource(metaFile, true).bytes.toString("utf8");
        let meta = null;
        try { meta = JSON.parse(text); } catch { /* refused below, naming the file */ }
        if (!meta || typeof meta !== "object" || Array.isArray(meta) || (meta.provider !== undefined && !validId(meta.provider))) throw new Error(`Malformed skill metadata: ${metaFile}`);
        skillProvider = meta.provider || provider.name;
        // The writer marker counts only as the literal `true` the generator writes.
        workspaceWriter = meta.workspace_writer === true;
      }
      if (byName.has(skill.name)) throw new Error(`Duplicate skill name: ${skill.name}`);
      byName.set(skill.name, { dir: skillDir, provider: skillProvider, workspaceWriter });
    }
  }
  return byName;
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
 *
 * Adapters are read through readSource, like every other export input: one
 * O_NOFOLLOW descriptor proven by fstat to be the inode checkPath vetted.
 */
function referencedSkills(agents, platform, skillsByName) {
  const byAgent = new Map();
  for (const agent of agents) {
    const names = new Set();
    for (const [variantKey] of harness().platforms[platform].variants) {
      const rel = agent.harness_variants?.[variantKey];
      if (typeof rel !== "string") continue;
      const text = readSource(path.join(repoRoot, rel)).bytes.toString("utf8");
      for (const [, provider, name] of text.matchAll(CATALOG_SKILL_PATH)) {
        const dir = skillsByName.get(name)?.dir;
        if (dir && relativePath(repoRoot, dir) === `skills/${provider}/${name}`) {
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

/** The notice naming each required skill a provider-scoped export ships from another provider. */
function crossProviderNotices(crossProvider, provider) {
  if (crossProvider.length === 0) return [];
  return [
    `[vfa] --provider ${provider}: bundling ${crossProvider.length} skill(s) owned ` +
    `by another provider, because their agents declare or name them:\n` +
    crossProvider.map((entry) => `  ${entry}\n`).join(""),
  ];
}

function loadRoles() {
  const rolesPath = path.join(repoRoot, "catalog", "install-roles.json");
  if (!checkPath(rolesPath, "file", "read roles metadata").exists) {
    throw new Error("catalog/install-roles.json not found. Ensure the package is correctly installed.");
  }
  const data = JSON.parse(readSource(rolesPath, true).bytes.toString("utf8"));
  if (!data || !data.roles || typeof data.roles !== "object" || Array.isArray(data.roles)) throw new Error("Malformed install roles metadata.");
  return data;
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
function keepSupported(scope, platform, label, notices) {
  const requiredVariants = harness().platforms[platform].variants.map(([variantKey]) => variantKey);
  const supports = (agent) =>
    requiredVariants.every((variantKey) => agent.harness_variants?.[variantKey]);
  const kept = scope.filter(supports);
  const skipped = scope.filter((agent) => !supports(agent)).map((agent) => agent.id);
  if (skipped.length > 0) {
    notices.push(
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
  const config = harness().platforms[platform];
  const destinations = [];

  for (const [variantKey, folder, extension] of config.variants) {
    const relativeSource = agent.harness_variants[variantKey];
    if (!relativeSource) {
      throw new Error(`Agent ${agent.id} does not have a ${variantKey} harness variant.`);
    }
    if (typeof relativeSource !== "string" || HARNESS_PATH_TRAVERSAL.test(relativeSource) || path.isAbsolute(relativeSource) || path.win32.isAbsolute(relativeSource)) {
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

function planExport(args, agents, byId, platform) {
  const notices = [];
  try {
    return buildPlan(args, agents, byId, platform, notices);
  } catch (error) {
    // Selection notices (skipped agents) say what was dropped before the failure; they
    // travel with the error, as the direct-write exporter printed them before failing.
    error.notices = notices;
    throw error;
  }
}

function buildPlan(args, agents, byId, platform, notices) {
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

  // Skills are loaded before selection, whatever --no-skills says: a local workspace writer
  // is the agent whose companion skill carries the generator's writer marker (the marker
  // lives on the skill so the catalog schema stays unchanged), so selection reads it.
  const skillsByName = loadSkills(args.planJson || args.applying === true);
  const isWriter = (agent) =>
    agentCompanionSkills(agent).some((id) => skillsByName.get(id)?.workspaceWriter);
  const writerPlatformSet = harness().writers;

  let selectedAgents;
  let selectedRole = null;
  if (args.role !== null) {
    const rolesData = loadRoles();
    // Only an own key that is a role id selects a role: never a prototype key such as
    // __proto__ or constructor, and never a key the role id pattern rejects.
    const role = validId(args.role) && Object.hasOwn(rolesData.roles, args.role) ? rolesData.roles[args.role] : undefined;
    selectedRole = role;
    if (!role) {
      const validRoles = Object.keys(rolesData.roles).join(", ");
      throw new Error(`Unknown role: ${displayValue(args.role)}. Valid roles: ${validRoles}`);
    }
    if (!Array.isArray(role.agents) || role.agents.some((id) => !validId(id)) || new Set(role.agents).size !== role.agents.length ||
        (role.skills !== undefined && (!Array.isArray(role.skills) || role.skills.some((id) => !validId(id))))) {
      throw new Error(`Malformed role metadata: ${args.role}`);
    }
    // A plan refuses a role naming an agent missing from the catalog; a legacy run, as
    // develop did, refuses only an id that survives the --provider filter (below).
    if (args.planJson || args.applying === true) {
      for (const id of role.agents) {
        if (!byId.has(id)) throw new Error(`Role '${args.role}' references unknown agent id: ${id}. Run npm run validate to check catalog integrity.`);
      }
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
    selectedAgents = keepSupported(roleAgents, platform, label, notices);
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
      notices.push(
        `[vfa] ${label}: skipped ${writers.length} local workspace writer(s); name them with ` +
        `--agents to install: ${writers.join(", ")}.\n`
      );
    }
    selectedAgents = keepSupported(inProvider.filter((a) => !isWriter(a)), platform, label, notices);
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
  // The refusal is part of planning, so --dry-run and --plan-json refuse it as a real run does.
  if (!writerPlatformSet.has(platform)) {
    const refused = selectedAgents.filter(isWriter).map((a) => a.id);
    if (refused.length > 0) {
      throw new Error(
        `Platform '${platform}' cannot enforce a local workspace writer's limits ` +
        `(catalog/harness-profiles.json workspace_writer); refusing: ${refused.join(", ")}. ` +
        `Supported: ${[...writerPlatformSet].join(", ") || "none"}.`
      );
    }
  }

  if (selectedAgents.length === 0) {
    throw new Error("No agents selected. Use --agents, --role, --provider, or --all.");
  }

  // A legacy run resolved --repo once, in main(), for its warning too; --apply-plan
  // resolves the recorded request again here.
  const targetRoot = args.root ?? resolveRequestedRoot(args);
  const rootState = checkPath(targetRoot, "directory", "use destination root");
  // Every adapter path is validated here, before referencedSkills reads any adapter.
  const operations = selectedAgents.flatMap((agent) =>
    buildDestinations(agent, platform).map((operation) => ({ ...operation, agent })));
  const skillsDestRoot = harness().skillDirs[platform];
  let skillNames = [];
  let orphans = [];
  let crossProvider = [];
  if (!args.noSkills && skillsDestRoot) {
    ({ skillNames, orphans, crossProvider } = resolveCompanionSkills(
      selectedAgents, skillsByName, selectedRole, args.all && !args.provider, args.provider ?? null,
      referencedSkills(selectedAgents, platform, skillsByName)
    ));
    // A writer's skill carries its implementation contract and host policy; it never
    // ships where a writer cannot, and a sweep (--all, role.skills) does not carry it.
    const sweptWriterSkills = skillNames.filter((name) =>
      skillsByName.get(name)?.workspaceWriter &&
      !(writerPlatformSet.has(platform) && selectedAgents.some(
        (agent) => isWriter(agent) && agentCompanionSkills(agent).includes(name)))
    );
    if (sweptWriterSkills.length > 0) {
      skillNames = skillNames.filter((name) => !sweptWriterSkills.includes(name));
      notices.push(
        `[vfa] Not bundling ${sweptWriterSkills.length} local workspace writer skill(s) ` +
        `without their writer agent on '${platform}': ${sweptWriterSkills.join(", ")}.\n`
      );
    }
  }
  // Skills this export bundles, by name, with the catalog path adapters spell. Empty
  // under --no-skills, so no reference is pointed at a skill that was not installed.
  const bundledSkills = new Map();
  for (const skillName of skillNames) {
    const dir = skillsByName.get(skillName)?.dir;
    if (dir) bundledSkills.set(skillName, relativePath(repoRoot, dir));
  }
  const skillsDirectory = skillsDestRoot ? skillsDestRoot.split(path.sep).join("/") : null;
  const resourceScheme = harness().schemes[platform] ?? null;

  const files = [];
  const groups = [];
  const conflicts = [];
  const destinations = new Set();
  // The directory table's bindings, one lstat per distinct destination ancestor for the
  // whole plan (destinationState still walks each destination's own path): path -> stable
  // directory identity, or MISSING_DIRECTORY for a destination's first absent component.
  const directoryMemo = new Map();
  let renderedBytes = 0;
  function addArtifact(source, destRelative, kind, id, variant, group, render = null, skillDir = null) {
    const dest = path.join(targetRoot, destRelative);
    assertWithin(targetRoot, dest, "write destination");
    const collisionKey = process.platform === "win32" ? dest.toLowerCase() : dest;
    if (destinations.has(collisionKey)) throw new Error(`Destination collision: ${dest}`);
    destinations.add(collisionKey);
    if (files.length >= MAX_FILES) throw new Error(`PLAN_LIMIT: export exceeds ${MAX_FILES} files.`);
    const rendered = renderArtifact(source, kind, dest, render);
    renderedBytes += rendered.content.length;
    if (renderedBytes > MAX_RENDER_BYTES) throw new Error("PLAN_LIMIT: rendered artifacts exceed 256 MiB.");
    const refuse = destinationRefusals(targetRoot, kind, skillDir);
    const destination = { path: dest, relative: relativePath(targetRoot, dest), ...destinationState(dest, refuse) };
    bindDirectories(dest, directoryMemo);
    const action = destination.exists ? (args.force ? "overwrite" : "conflict") : "create";
    if (action === "conflict") conflicts.push({
      code: "EXISTS_WITHOUT_FORCE", path: destination.relative,
      message: `Refusing to overwrite existing file without --force: ${dest}`,
    });
    const file = {
      kind, id, variant, source: rendered.source, destination, action,
      transformation: rendered.transformation,
      final: { ...rendered.final, mode: finalMode(kind, rendered, destination, args.agentCreateMode) },
    };
    files.push(file);
    group.artifacts.push({ file, content: rendered.content, refuse, recordedMode: args.applying === true });
  }
  for (const { agent, ...operation } of operations) {
    const group = { kind: "agent", artifacts: [], message: `installed\t${agent.id}\t${operation.variantKey}\t${operation.destRelative}` };
    addArtifact(operation.source, operation.destRelative, "agent", agent.id, operation.variantKey, group, {
      label: `${agent.id} (${operation.variantKey})`,
      platform, targetRoot, bundled: bundledSkills, skillsDirectory, resourceScheme,
      format: harness().profiles[operation.variantKey]?.adapter?.format,
      companions: agentCompanionSkills(agent).filter((name) => bundledSkills.has(name)),
      assetId: agent.id,
      version: typeof agent.version === "string" ? agent.version : null,
    });
    groups.push(group);
  }
  for (const skillName of skillNames) {
    const sourceDir = skillsByName.get(skillName).dir;
    const destRelative = path.join(skillsDestRoot, skillName);
    const group = { kind: "skill", artifacts: [], message: `installed\tskill:${skillName}\t${platform}\t${destRelative}` };
    const skillDir = path.join(targetRoot, destRelative);
    function visit(dir) {
      checkPath(dir, "directory", "read skill source");
      for (const entry of fs.readdirSync(dir, { withFileTypes: true }).sort((a, b) => a.name < b.name ? -1 : a.name > b.name ? 1 : 0)) {
        const source = path.join(dir, entry.name);
        if (entry.isSymbolicLink()) throw new Error(`Refusing to copy symbolic link in skill tree: ${source}`);
        if (entry.isDirectory()) visit(source);
        else if (entry.isFile()) addArtifact(source, path.join(destRelative, path.relative(sourceDir, source)), "skill", skillName, platform, group, null, skillDir);
        else throw new Error(`Refusing non-regular file in skill tree: ${source}`);
      }
    }
    visit(sourceDir);
    groups.push(group);
  }
  const sourceIdentities = new Set(files.map((file) => `${file.source.identity.device}:${file.source.identity.inode}`));
  const existingDestinations = new Set();
  for (const file of files.filter((item) => item.destination.exists)) {
    const key = `${file.destination.identity.device}:${file.destination.identity.inode}`;
    if (sourceIdentities.has(key) || existingDestinations.has(key)) {
      throw new Error(`Destination collision through an aliased file: ${file.destination.path}`);
    }
    existingDestinations.add(key);
  }

  const skillNoticesBefore = [];
  const skillNoticesAfter = [];
  if (args.noSkills) skillNoticesBefore.push(`[vfa] --no-skills: companion skills not bundled.\n`);
  else if (!skillsDestRoot) skillNoticesBefore.push(harness().notices[platform] ??
    `[vfa] Note: skills bundling is not yet supported on platform '${platform}'. Agents exported only. Pass --no-skills to silence.\n`);
  else {
    skillNoticesAfter.push(
      `[vfa] Bundled ${skillNames.length} companion skill(s) alongside ${selectedAgents.length} agent(s)` +
      (orphans.length ? ` (no-skill agents: ${orphans.length})` : "") + `. Use --no-skills to opt out.\n`
    );
    if (orphans.length && orphans.length <= 10) skillNoticesAfter.push(`[vfa] Agents without companion skill: ${orphans.join(", ")}\n`);
  }

  // Bind the actual package/catalog and metadata used by selection, not a Git
  // branch label. Absent optional manifests are recorded rather than invented.
  readSource(fileURLToPath(import.meta.url), true);
  // Export paths, skill directories and resource schemes come from the harness profiles,
  // so the profiles and their reader are inputs too. The profiles' record is the one
  // harness() took from the bytes it resolved, not a second read that could differ.
  readSource(fileURLToPath(new URL("./lib/harness-profiles.mjs", import.meta.url)), true);
  recordInput(harness().record);
  const catalogs = [];
  for (const name of ["agents.json", "skills.json", "install-roles.json", "skill-manifest.json"]) {
    const file = path.join(repoRoot, "catalog", name);
    try {
      if (checkPath(file, "file", "read catalog").exists) {
        const record = readSource(file, true).record;
        catalogs.push({ ...record, exists: true });
        continue;
      }
    } catch (error) {
      // Develop never opened these files, and a legacy run emits no plan to bind them in.
      if (args.planJson || args.applying === true) throw error;
    }
    catalogs.push({ path: `catalog/${name}`, exists: false });
  }
  const inputs = [...sourceInputs.values()].sort((a, b) => a.path < b.path ? -1 : a.path > b.path ? 1 : 0);
  const selection = {
    kind: args.role !== null ? "role" : args.provider ? "provider" : args.all ? "all" : "agents",
    role: args.role, provider: args.provider, all: args.all,
    agents: selectedAgents.map((agent) => agent.id), skills: skillNames,
  };
  const options = { platform, force: args.force, noSkills: args.noSkills };
  const source = { root: fs.realpathSync(repoRoot), catalogs, inputs, sha256: sha256(canonicalJson(inputs)) };
  const plan = {
    protocol: "vfa-export/1", type: "export-plan", canonicalization: "sorted-keys-json/v1",
    source, selection, selection_sha256: sha256(canonicalJson(selection)),
    options, options_sha256: sha256(canonicalJson(options)),
    destination: {
      // `requested` is --repo as given; --apply-plan resolves it again, so a link in it
      // that now leads elsewhere yields a different plan (PLAN_STALE), never a write.
      root: targetRoot, requested: args.repo, ...rootState,
      identity: rootState.exists ? stableDirectoryIdentity(rootState.identity) : null,
      anchor: { path: rootState.anchor.path, identity: stableDirectoryIdentity(rootState.anchor.identity) },
      directories: directoryTable(directoryMemo),
    },
    files, conflicts, confirmable: conflicts.length === 0,
  };
  plan.digest = sha256(canonicalJson(plan));
  return {
    plan, groups, selectedAgents, skillNames, notices, skillNoticesBefore, skillNoticesAfter,
    crossProviderNotices: crossProviderNotices(crossProvider, args.provider),
  };
}

// Directory bindings deliberately exclude mutable times/size/link counts:
// writing children (or unrelated sibling activity) must not invalidate them.
// They are only as unique as the volume's file ids. FAT and exFAT ids are neither
// stable nor unique, and ReFS reports an id with no 64-bit form as all ones
// (MS-FSCC Appendix B, note 10), so there a replaced parent with the same mode can
// go unnoticed. Like checkPath, this is a staleness check, not protection against a
// malicious same-user filesystem race.
function stableDirectoryIdentity(value) {
  return { device: value.device, inode: value.inode, type: "directory", mode: value.mode };
}

function directoryIdentity(stat) {
  if (!stat.isDirectory() || stat.isSymbolicLink()) throw applyError("PLAN_STALE", "A destination parent is not a regular directory.");
  return stableDirectoryIdentity(identity(stat));
}

// A destination's ancestors, from the filesystem root down. Each is built only when the
// caller takes it, so a caller that stops at the first missing component never builds the
// rest: a string per level for every level would be quadratic in the depth of a re-signed
// root, enough to exhaust the heap in the re-plan before its comparison refuses the plan.
function* parentPaths(file) {
  const parent = path.dirname(path.resolve(file));
  const root = path.parse(parent).root;
  let current = root;
  yield current;
  for (const part of parent.slice(root.length).split(path.sep)) {
    if (part === "") continue;
    current = path.join(current, part);
    yield current;
  }
}

const MISSING_DIRECTORY = "missing";

// Record a destination's existing ancestors, from the filesystem root down to the first
// missing component, in the plan-wide memo. This pass inspects each distinct directory once
// per plan, so files that share parents share one binding instead of repeating the chain.
function bindDirectories(file, memo) {
  for (const directory of parentPaths(file)) {
    let binding = memo.get(directory);
    if (binding === undefined) {
      try { binding = directoryIdentity(fs.lstatSync(directory, { bigint: true })); }
      catch (error) { if (error.code !== "ENOENT") throw error; binding = MISSING_DIRECTORY; }
      memo.set(directory, binding);
    }
    if (binding === MISSING_DIRECTORY) return;
  }
}

// plan.destination.directories: every existing destination ancestor once, ordered by
// UTF-16 code unit comparison of its path (the order validateApprovedPlan requires).
function directoryTable(memo) {
  return [...memo]
    .filter(([, binding]) => binding !== MISSING_DIRECTORY)
    .map(([directory, binding]) => ({ path: directory, identity: binding }))
    .sort((a, b) => a.path < b.path ? -1 : a.path > b.path ? 1 : 0);
}

function applyDirectories(plan) {
  // validateApprovedPlan guarantees one entry per path, so the table is the map.
  const known = new Map(plan.destination.directories.map((binding) => [binding.path, binding.identity]));
  return (destination) => {
    // Earlier successful paths depend on their owned/bound parents too. Detect
    // their replacement before recording any further effects.
    for (const [directory, expected] of known) {
      const current = directoryIdentity(fs.lstatSync(directory, { bigint: true }));
      if (canonicalJson(current) !== canonicalJson(expected)) throw applyError("PLAN_STALE", "A bound destination parent changed before write.");
    }
    for (const directory of parentPaths(destination)) {
      const expected = known.get(directory);
      if (expected) {
        const current = directoryIdentity(fs.lstatSync(directory, { bigint: true }));
        if (canonicalJson(current) !== canonicalJson(expected)) throw applyError("PLAN_STALE", "A bound destination parent changed before write.");
      } else {
        // EEXIST is external/unexpected creation, never an identity to adopt.
        // Only a successful exclusive component mkdir becomes apply-owned.
        fs.mkdirSync(directory);
        known.set(directory, directoryIdentity(fs.lstatSync(directory, { bigint: true })));
      }
    }
  };
}

function applyError(code, message) {
  const error = new Error(`[vfa] ${code}: ${message}`);
  error.code = code;
  return error;
}

function planCheck(condition, message = "Invalid export plan shape.") {
  if (!condition) throw applyError("PLAN_INVALID", message);
}

function exactFields(value, fields) {
  planCheck(value !== null && typeof value === "object" && !Array.isArray(value));
  planCheck(canonicalJson(Object.keys(value).sort()) === canonicalJson([...fields].sort()));
}

function validateIdentity(value) {
  exactFields(value, ["device", "inode", "size", "mode", "mtime_ns", "links"]);
  for (const field of ["device", "inode", "size", "links"]) planCheck(typeof value[field] === "string" && /^\d+$/.test(value[field]));
  planCheck(typeof value.mtime_ns === "string" && /^-?\d+$/.test(value.mtime_ns));
  planCheck(Number.isSafeInteger(value.mode) && value.mode >= 0 && value.mode <= 0o7777);
}

function validateDirectoryIdentity(value) {
  exactFields(value, ["device", "inode", "type", "mode"]);
  planCheck(value.type === "directory" && typeof value.device === "string" && /^\d+$/.test(value.device) && typeof value.inode === "string" && /^\d+$/.test(value.inode));
  planCheck(Number.isSafeInteger(value.mode) && value.mode >= 0 && value.mode <= 0o7777);
}

// Path components of a plan field, split by the separators of the platform that plans and
// applies it: on Windows both "\\" and "/" separate; elsewhere only "/" does, and a
// backslash is an ordinary filename character (checkPath, relativePath and parentPaths
// all split by path.sep). A component is never empty, ".", ".." or NUL-bearing.
const PATH_SEPARATORS = process.platform === "win32" ? /[\\/]/ : /\//;
function validComponent(part) {
  return typeof part === "string" && part !== "" && part !== "." && part !== ".." && !part.includes("\0") && !PATH_SEPARATORS.test(part);
}

// A source record path is relativePath(repoRoot, file): repository-relative, "/"-joined.
// Absoluteness is the platform's own (path.isAbsolute is path.win32.isAbsolute on Windows).
// On POSIX "C:/codex.toml" and "\\codex.toml" are ordinary relative names, which the planner
// records for an adapter path such as "./C:/codex.toml", so refusing them here would reject
// a plan --plan-json printed as confirmable.
function validateSourceRecord(value) {
  exactFields(value, ["path", "identity", "sha256"]);
  planCheck(typeof value.path === "string" && !path.isAbsolute(value.path) && value.path.split(PATH_SEPARATORS).every(validComponent));
  validateIdentity(value.identity);
  planCheck(typeof value.sha256 === "string" && /^[a-f0-9]{64}$/.test(value.sha256));
}

// A transformation names the TRANSFORMATION_STEPS it applied, each at most once and in
// application order, and carries exactly the options those steps record.
function validateTransformation(file) {
  const transformation = file.transformation;
  exactFields(transformation, ["id", "options"]);
  planCheck(typeof transformation.id === "string");
  if (transformation.id === "identity/v1") {
    exactFields(transformation.options, []);
    return;
  }
  planCheck(file.kind === "agent" && transformation.id.endsWith("/v1"));
  const order = TRANSFORMATION_STEPS.map(([step]) => step);
  const steps = transformation.id.slice(0, -"/v1".length).split("+");
  planCheck(steps.every((step, index) => order.includes(step) && (index === 0 || order.indexOf(steps[index - 1]) < order.indexOf(step))));
  const fields = new Set(TRANSFORMATION_STEPS.filter(([step]) => steps.includes(step)).flatMap(([, keys]) => keys));
  exactFields(transformation.options, [...fields]);
  const options = transformation.options;
  if (fields.has("assetId")) {
    planCheck(options.assetId === file.id);
    planCheck(options.version === null || typeof options.version === "string");
  }
  if (fields.has("targetRoot")) planCheck(typeof options.targetRoot === "string" && path.isAbsolute(options.targetRoot));
  if (fields.has("skillsDirectory")) planCheck(typeof options.skillsDirectory === "string" && options.skillsDirectory.length > 0);
  if (fields.has("resourceScheme")) planCheck(typeof options.resourceScheme === "string" && /^[a-z][a-z0-9+.-]*$/.test(options.resourceScheme));
  for (const list of ["referencedSkills", "resourceSkills"]) {
    if (fields.has(list)) {
      planCheck(Array.isArray(options[list]) && options[list].length > 0 && options[list].every(validId));
      planCheck(canonicalJson(options[list]) === canonicalJson([...new Set(options[list])].sort()));
    }
  }
}

function validateApprovedPlan(plan) {
  exactFields(plan, ["protocol", "type", "canonicalization", "source", "selection", "selection_sha256", "options", "options_sha256", "destination", "files", "conflicts", "confirmable", "digest"]);
  planCheck(plan.protocol === "vfa-export/1" && plan.type === "export-plan" && plan.canonicalization === "sorted-keys-json/v1");
  planCheck(plan.confirmable === true && Array.isArray(plan.conflicts) && plan.conflicts.length === 0, "Plan is not confirmable.");
  planCheck(typeof plan.digest === "string" && /^[a-f0-9]{64}$/.test(plan.digest));
  const { digest, ...body } = plan;
  planCheck(sha256(canonicalJson(body)) === digest, "Plan digest mismatch.");
  exactFields(plan.options, ["platform", "force", "noSkills"]);
  planCheck(typeof plan.options.platform === "string" && Object.hasOwn(harness().platforms, plan.options.platform) && typeof plan.options.force === "boolean" && typeof plan.options.noSkills === "boolean");
  planCheck(sha256(canonicalJson(plan.options)) === plan.options_sha256);
  const selection = plan.selection;
  exactFields(selection, ["kind", "role", "provider", "all", "agents", "skills"]);
  planCheck(["agents", "role", "provider", "all"].includes(selection.kind));
  planCheck(selection.role === null || validId(selection.role));
  planCheck(selection.provider === null || validId(selection.provider));
  planCheck(typeof selection.all === "boolean");
  for (const field of ["agents", "skills"]) {
    planCheck(Array.isArray(selection[field]) && selection[field].length <= MAX_FILES && selection[field].every(validId));
    planCheck(new Set(selection[field]).size === selection[field].length);
  }
  planCheck(selection.agents.length > 0);
  planCheck(selection.kind === "role" ? selection.role !== null && !selection.all : selection.role === null);
  planCheck(selection.kind === "provider" ? selection.provider !== null : selection.kind === "role" || selection.provider === null);
  planCheck(selection.kind === "all" ? selection.all : selection.kind === "provider" || !selection.all);
  planCheck(sha256(canonicalJson(selection)) === plan.selection_sha256);
  exactFields(plan.source, ["root", "catalogs", "inputs", "sha256"]);
  planCheck(plan.source.root === fs.realpathSync(repoRoot), "Plan belongs to another source package.");
  planCheck(Array.isArray(plan.source.inputs) && plan.source.inputs.length <= MAX_FILES);
  for (const input of plan.source.inputs) validateSourceRecord(input);
  planCheck(sha256(canonicalJson(plan.source.inputs)) === plan.source.sha256);
  planCheck(Array.isArray(plan.source.catalogs) && plan.source.catalogs.length === 4);
  for (const catalog of plan.source.catalogs) {
    planCheck(catalog && typeof catalog.exists === "boolean");
    if (catalog.exists) {
      const { exists: _exists, ...record } = catalog;
      validateSourceRecord(record);
    } else exactFields(catalog, ["path", "exists"]);
  }
  exactFields(plan.destination, ["root", "requested", "exists", "identity", "anchor", "missing", "directories"]);
  planCheck(typeof plan.destination.root === "string" && path.isAbsolute(plan.destination.root));
  planCheck(typeof plan.destination.requested === "string" && path.isAbsolute(plan.destination.requested));
  planCheck(typeof plan.destination.exists === "boolean");
  if (plan.destination.exists) validateDirectoryIdentity(plan.destination.identity);
  else planCheck(plan.destination.identity === null);
  exactFields(plan.destination.anchor, ["path", "identity"]);
  planCheck(typeof plan.destination.anchor.path === "string" && path.isAbsolute(plan.destination.anchor.path));
  validateDirectoryIdentity(plan.destination.anchor.identity);
  planCheck(Array.isArray(plan.destination.missing) && plan.destination.missing.every(validComponent));
  planCheck(Array.isArray(plan.files) && plan.files.length > 0 && plan.files.length <= MAX_FILES);
  for (const file of plan.files) {
    exactFields(file, ["kind", "id", "variant", "source", "destination", "action", "transformation", "final"]);
    planCheck(["agent", "skill"].includes(file.kind) && validId(file.id) && typeof file.variant === "string");
    validateSourceRecord(file.source);
    exactFields(file.destination, ["path", "relative", "exists", "identity", "sha256"]);
    planCheck(typeof file.destination.path === "string" && typeof file.destination.relative === "string" && typeof file.destination.exists === "boolean");
    if (file.destination.exists) {
      validateIdentity(file.destination.identity);
      planCheck(typeof file.destination.sha256 === "string" && /^[a-f0-9]{64}$/.test(file.destination.sha256));
    } else planCheck(file.destination.identity === null && file.destination.sha256 === null);
    planCheck(["create", "overwrite"].includes(file.action));
    validateTransformation(file);
    exactFields(file.final, ["sha256", "size", "mode"]);
    planCheck(typeof file.final.sha256 === "string" && /^[a-f0-9]{64}$/.test(file.final.sha256));
    planCheck(Number.isSafeInteger(file.final.size) && file.final.size >= 0 && file.final.size <= MAX_RENDER_BYTES);
    planCheck(Number.isSafeInteger(file.final.mode) && file.final.mode >= 0 && file.final.mode <= 0o1777);
  }
  validateDirectoryTable(plan.destination.directories, plan.files);
}

// plan.destination.directories binds each existing destination ancestor once. It must be
// what the planner emits: normalized absolute paths in strictly ascending order (so each
// path once), closed under parent, every entry an ancestor of some destination, and every
// destination's filesystem root bound. Sets, one sort and binary searches keep this
// n log n in the plan's size, however deep a re-signed destination path is. It is not
// cross-checked against destination.identity or anchor: the re-plan comparison binds those.
function validateDirectoryTable(directories, files) {
  planCheck(Array.isArray(directories) && directories.length > 0);
  const paths = new Set();
  let previous = null;
  for (const entry of directories) {
    exactFields(entry, ["path", "identity"]);
    // Normalized: path.resolve is the identity on it. path.resolve drops the trailing
    // separator of a Windows namespace root such as \\?\C:\, which parentPaths emits as
    // path.parse gives it, so a path that is its own root is accepted as it stands.
    planCheck(typeof entry.path === "string" && path.isAbsolute(entry.path) && (path.resolve(entry.path) === entry.path || path.parse(entry.path).root === entry.path));
    validateDirectoryIdentity(entry.identity);
    planCheck(previous === null || previous < entry.path);
    previous = entry.path;
    paths.add(entry.path);
  }
  for (const directory of paths) {
    const parent = path.dirname(directory);
    planCheck(parent === directory || paths.has(parent));
  }
  // An entry is an ancestor of a destination when it is that destination's parent, or a
  // prefix of the parent that ends at a separator. The distinct parents are sorted once and
  // each entry is found by binary search. Building every ancestor of every parent instead
  // costs a string per level: quadratic in the depth of a re-signed path, enough to exhaust
  // the heap before the re-plan comparison could refuse the plan.
  const parents = new Set();
  for (const file of files) {
    const destination = file.destination.path;
    planCheck(paths.has(path.parse(destination).root));
    parents.add(path.dirname(path.resolve(destination)));
  }
  const sorted = [...parents].sort((a, b) => a < b ? -1 : a > b ? 1 : 0);
  const firstAtOrAfter = (value) => {
    let low = 0;
    let high = sorted.length;
    while (low < high) {
      const middle = (low + high) >>> 1;
      if (sorted[middle] < value) low = middle + 1;
      else high = middle;
    }
    return sorted[low];
  };
  for (const directory of paths) {
    if (firstAtOrAfter(directory) === directory) continue;
    // A filesystem root already ends with its separator.
    const prefix = directory.endsWith(path.sep) ? directory : directory + path.sep;
    planCheck(firstAtOrAfter(prefix)?.startsWith(prefix) === true);
  }
}

// The create mode the approved plan recorded for new agent files (0o666 less the
// previewing process's umask), so the plan is recomputed, and written, with that mode
// whatever this process's umask is. Every new agent file shares it, and it can hold no
// bit outside 0o666, as a mode a umask produced.
function approvedCreateMode(plan) {
  if (process.platform === "win32") return undefined;
  const modes = new Set(plan.files.filter((file) => file.kind === "agent" && file.action === "create").map((file) => file.final.mode));
  planCheck(modes.size <= 1, "New agent files must share one create mode.");
  planCheck([...modes].every((mode) => (mode & ~0o666) === 0), "A new agent file's create mode must be within 0o666.");
  return modes.size === 1 ? [...modes][0] : undefined;
}

// The directory and the name of a plan file's absolute path, or null when the path names no
// file in a directory: a filesystem root, or on Windows a share (\\server\share), whose
// basename is the share's name, so dirname and basename would name a file inside the share.
// The path module is a parameter so that the Windows rule is tested on every platform.
export function planFileLocation(absolute, api = path) {
  const directory = api.dirname(absolute);
  const name = api.basename(absolute);
  return name !== "" && api.join(directory, name) === absolute ? { directory, name } : null;
}

function readApprovedPlan(file) {
  // parseArgs made the path absolute as text (path.resolve), so a ".." in it is applied to
  // the text, as it is for --repo. The links in its directory's path (on macOS /tmp and
  // /var/folders are links into /private) are then followed once, here, as the destination
  // root's are (R15.4). checkPath refuses any link it finds in the result, so a link put in
  // before it looks is refused; a same-user race after that is out of scope, as it is for
  // every path checkPath vets. The plan file is opened without following a link or waiting
  // for a FIFO's writer, and must be the regular, non-aliased file checkPath saw.
  const location = planFileLocation(path.resolve(file));
  planCheck(location !== null, "Plan must be a regular, non-aliased file.");
  const resolved = path.join(resolveDestinationRoot(location.directory, "read approved plan"), location.name);
  const before = checkPath(resolved, "file", "read approved plan");
  planCheck(before.exists && before.identity.links === "1", "Plan must be a regular, non-aliased file.");
  if (Number(before.identity.size) > MAX_PLAN_BYTES) throw applyError("PLAN_LIMIT", "Approved plan exceeds 8 MiB.");
  const descriptor = openVetted(resolved, "read approved plan");
  try {
    const stat = fs.fstatSync(descriptor, { bigint: true });
    planCheck(stat.isFile() && stat.nlink === 1n && canonicalJson(identity(stat)) === canonicalJson(before.identity), "Plan identity changed while opening.");
    const buffer = Buffer.alloc(Number(stat.size) + 1);
    let count = 0;
    for (;;) {
      const read = fs.readSync(descriptor, buffer, count, buffer.length - count, null);
      if (read === 0) break;
      count += read;
      if (count > MAX_PLAN_BYTES) throw applyError("PLAN_LIMIT", "Approved plan exceeds 8 MiB.");
      planCheck(count < buffer.length, "Plan grew while reading.");
    }
    const after = fs.fstatSync(descriptor, { bigint: true });
    planCheck(canonicalJson(identity(stat)) === canonicalJson(identity(after)) && count === Number(stat.size), "Plan changed while reading.");
    return JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(buffer.subarray(0, count)));
  } finally {
    fs.closeSync(descriptor);
  }
}

function applyRecord(digest, seq, type, fields) {
  return { protocol: "vfa-export/1", plan_digest: digest, seq, type, ...fields };
}

function outcomeRecord(plan, index) {
  const file = plan.files[index];
  return applyRecord(plan.digest, index + 2, "file-outcome", {
    file_index: index, path: file.destination.relative, status: "WRITTEN", final: file.final,
  });
}

function encodeRecord(record) {
  const line = JSON.stringify(record) + "\n";
  const size = Buffer.byteLength(line);
  if (size > MAX_RECORD_BYTES) throw applyError("PROTOCOL_LIMIT", "Protocol record exceeds 64 KiB.");
  return { line, size };
}

function protocolPreflight(plan) {
  let bytes = encodeRecord(applyRecord(plan.digest, 1, "apply-start", { file_count: plan.files.length })).size;
  for (let index = 0; index < plan.files.length; index += 1) bytes += encodeRecord(outcomeRecord(plan, index)).size;
  // Reserve a full record for the one terminal outcome; never retain all lines.
  if (bytes + MAX_RECORD_BYTES > MAX_PROTOCOL_BYTES) throw applyError("PROTOCOL_LIMIT", "Protocol plus terminal reserve exceeds 8 MiB.");
}

function protocolOutput() {
  const stream = process.stdout;
  let failure = null;
  let pending = null;
  let bytes = 0;
  const fail = () => {
    failure ??= applyError("OUTPUT_FAILED", "Protocol stdout is unavailable.");
    pending?.(failure);
  };
  // Node invokes a failed write callback before emitting error. Keep these
  // listeners for the CLI lifetime, including after a rejected callback.
  stream.on("error", fail);
  stream.on("close", fail);
  return {
    usable: () => !failure && !stream.destroyed && !stream.writableEnded,
    async emit(record) {
      if (failure || stream.destroyed || stream.writableEnded) throw failure ?? applyError("OUTPUT_FAILED", "Protocol stdout is unavailable.");
      const { line, size } = encodeRecord(record);
      if (bytes + size > MAX_PROTOCOL_BYTES) throw applyError("PROTOCOL_LIMIT", "Protocol exceeds 8 MiB.");
      await new Promise((resolve, reject) => {
        let callbackDone = false;
        let drainDone = false;
        let returned = false;
        let settled = false;
        const cleanup = () => { stream.off("drain", onDrain); pending = null; };
        const rejectWrite = (error) => { if (!settled) { settled = true; cleanup(); reject(error); } };
        const finish = () => {
          if (!settled && returned && callbackDone && drainDone) {
            settled = true; cleanup(); bytes += size; resolve();
          }
        };
        const onDrain = () => { drainDone = true; finish(); };
        pending = rejectWrite;
        stream.once("drain", onDrain);
        try {
          const accepted = stream.write(line, "utf8", (error) => {
            if (error) { fail(); return; }
            callbackDone = true; finish();
          });
          returned = true;
          if (accepted) drainDone = true;
          finish();
        } catch {
          fail();
        }
      });
    },
  };
}

async function applyPlan(file) {
  let approved;
  let result;
  try {
    approved = readApprovedPlan(file);
    validateApprovedPlan(approved);
    const selected = approved.selection;
    const args = {
      repo: approved.destination.requested, ...approved.options,
      role: selected.role, provider: selected.provider, all: selected.all,
      agents: selected.kind === "agents" ? selected.agents : [],
      agentCreateMode: approvedCreateMode(approved), applying: true,
    };
    const { agents, byId } = loadAgents();
    result = planExport(args, agents, byId, approved.options.platform);
    if (canonicalJson(result.plan) !== canonicalJson(approved)) throw applyError("PLAN_STALE", "Current export plan differs from the approved plan.");
    protocolPreflight(approved);
  } catch (error) {
    if (["PLAN_INVALID", "PLAN_STALE", "PLAN_LIMIT", "PROTOCOL_LIMIT"].includes(error.code)) throw error;
    // The planner's size and count refusals carry their code as a message prefix.
    if (error.code === undefined && error.message?.startsWith("PLAN_LIMIT: ")) throw applyError("PLAN_LIMIT", error.message.slice("PLAN_LIMIT: ".length));
    throw applyError("PLAN_INVALID", "Cannot validate the approved export plan.");
  }
  const output = protocolOutput();
  const artifacts = result.groups.flatMap((group) => group.artifacts);
  const prepareParents = applyDirectories(approved);
  let written = 0;
  let attempted = null;
  let uncertain = false;
  let failure = null;
  try {
    await output.emit(applyRecord(approved.digest, 1, "apply-start", { file_count: artifacts.length }));
    for (let index = 0; index < artifacts.length; index += 1) {
      attempted = index;
      uncertain = true;
      writeArtifact(artifacts[index], prepareParents);
      await output.emit(outcomeRecord(approved, index));
      written += 1;
      uncertain = false;
      attempted = null;
    }
  } catch (error) {
    failure = ["OUTPUT_FAILED", "PROTOCOL_LIMIT"].includes(error.code) ? error.code : "WRITE_FAILED";
    // The cause is an unstructured diagnostic: redacted stderr, never protocol stdout (D6).
    if (failure === "WRITE_FAILED") writeStderr(`${error.message}\n`);
  }
  if (output.usable()) {
    const summary = applyRecord(approved.digest, written + 2, "apply-summary", {
      status: failure ? "FAILED" : "SUCCEEDED", planned: artifacts.length, written,
      failed_index: attempted, unattempted: artifacts.length - written - (attempted === null ? 0 : 1),
      uncertain, code: failure,
    });
    try { await output.emit(summary); }
    catch (error) { failure = error.code === "PROTOCOL_LIMIT" ? "PROTOCOL_LIMIT" : "OUTPUT_FAILED"; }
  } else failure ??= "OUTPUT_FAILED";
  if (failure) throw applyError(failure, "Export apply did not finish with a flushed success summary; effects may be partial.");
}

// The legacy refusal for an unconfirmable plan. Existing destinations without --force
// are reported together, as develop's collision check did: their count, then up to ten
// paths relative to the target root in write order. Any other conflict keeps its own text.
function conflictMessage(plan) {
  if (!plan.conflicts.every((conflict) => conflict.code === "EXISTS_WITHOUT_FORCE")) return plan.conflicts[0].message;
  const collisions = plan.files.filter((file) => file.action === "conflict").map((file) => path.relative(plan.destination.root, file.destination.path));
  const shown = collisions.slice(0, 10).map((relative) => `  ${relative}`);
  if (collisions.length > shown.length) shown.push(`  ... and ${collisions.length - shown.length} more`);
  return `Refusing to install: ${collisions.length} destination(s) already exist and ` +
    `--force was not given. Nothing was written.\n${shown.join("\n")}`;
}

async function main() {
  const args = parseArgs(process.argv.slice(2));
  if (args.applyPlan) return applyPlan(args.applyPlan);

  // --repo is resolved once, here (R15.4): the plan binds this root, and the warning
  // tests and names it against the physical working directory, so a link inside the
  // working directory that leads outside it is reported and a link spelling of a
  // directory inside it is not. A root that does not resolve is left to the planner,
  // which refuses it in its own words; until then the warning tests --repo as given.
  // A working directory whose spelling does not name it (a name that is not valid
  // UTF-8 reads back with U+FFFD) is compared as reported, as develop compared it.
  try { args.root = resolveRequestedRoot(args); } catch { args.root = null; }
  const root = args.root ?? args.repo;
  let cwd = process.cwd();
  if (workingDirectorySpelled()) {
    try { cwd = kernelRealpath(cwd); } catch { /* compare with the working directory as reported */ }
  }
  const cwdWithSep = cwd.endsWith(path.sep) ? cwd : cwd + path.sep;
  if (root !== cwd && !root.startsWith(cwdWithSep)) {
    writeStderr(
      `[vfa] Warning: --repo '${root}' is outside the current working directory.\n` +
      `[vfa] Verify this is the intended target before continuing.\n`
    );
  }

  const { agents, byId } = loadAgents();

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

  let result;
  try {
    result = planExport(args, agents, byId, platform);
  } catch (error) {
    for (const notice of error.notices ?? []) writeStderr(notice);
    throw error;
  }
  for (const notice of result.notices) writeStderr(notice);
  if (args.planJson) {
    for (const notice of result.crossProviderNotices) writeStderr(notice);
    const output = canonicalJson(result.plan);
    if (Buffer.byteLength(output + "\n") > MAX_PLAN_BYTES) throw new Error("PLAN_LIMIT: export plan exceeds 8 MiB.");
    process.stdout.write(output + "\n");
    if (!result.plan.confirmable) {
      writeStderr(result.plan.conflicts.map((conflict) => conflict.message).join("\n") + "\n");
      process.exitCode = 1;
    }
    return;
  }
  // Refuse before previewing: --dry-run runs the same collision check as a
  // real run, so a preview never reports success for an install that would be
  // refused. scripts/install-codex-home.mjs uses --dry-run as its preflight
  // and depends on this to leave marketplace state untouched on a collision.
  if (!result.plan.confirmable) throw new Error(conflictMessage(result.plan));
  for (const notice of result.crossProviderNotices) writeStderr(notice);
  if (args.dryRun) {
    for (const agent of result.selectedAgents) console.log(`export agent: ${agent.id} [provider=${agent.provider}]`);
    for (const skillName of result.skillNames) console.log(`export skill: ${skillName}`);
    writeStderr(
      `[vfa] --dry-run: ${result.selectedAgents.length} agent(s)` +
      (result.skillNames.length > 0 ? `, ${result.skillNames.length} skill(s)` : "") +
      ` planned, no files written.\n`
    );
    return;
  }
  const lastAgentGroup = result.groups.findLast((group) => group.kind === "agent");
  for (const group of result.groups) {
    for (const artifact of group.artifacts) writeArtifact(artifact);
    console.log(group.message);
    if (group === lastAgentGroup) {
      for (const notice of result.skillNoticesBefore) writeStderr(notice);
    }
  }
  for (const notice of result.skillNoticesAfter) writeStderr(notice);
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
    await main();
  } catch (error) {
    writeStderr(`${error.message}\n`);
    process.exitCode = 1;
  }
}
