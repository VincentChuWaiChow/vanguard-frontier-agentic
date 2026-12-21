#!/usr/bin/env python3
"""Gate: per-harness agent rules and the skill size limit, enforced as a ratchet.

The rules themselves, with their documentation sources, live in
docs/harness-authoring-rules.md. This gate enforces the mechanically checkable ones:

  HR-SIZE      Every SKILL.md under skills/, .claude/skills/, plugins/ and templates/ is
               at most 70 lines, whole file, frontmatter included. Detail belongs in
               references/.
  HR-TIER      Every agent declares ``execution_tier``. HR-GRANT keys off the tier, so an
               agent without one would escape it.
  HR-GRANT     A static-review agent carries an explicit read-only grant in every shipped
               adapter whose grant this repo controls: Claude Code ``tools``, Gemini
               ``tools``, Cursor ``readonly: true``, Kiro ``tools`` (IDE Markdown and CLI
               JSON), and Codex ``[features] shell_tool = false``. An omitted grant
               inherits every tool on Claude Code and Gemini, so omission is a violation.
               Keys that add tools or run commands outside the grant (hooks, MCP servers,
               permission modes, Claude Code agent memory, tool aliases) are violations
               too, and so are Kiro's MCP and Powers inclusion switches unless false.
               Copilot ``tools`` are checked against its exact allowlist the same way.
  HR-GRANT-RUNTIME  An agent with a declared runtime tier (any tier but static-review)
               names an explicit, well-formed tool list in every shipped adapter whose
               harness grant is a tool list (Claude Code, Gemini, Kiro IDE and CLI,
               Copilot), because an omitted list inherits every tool there. A list that
               names a selector from the profile's ``grant.wildcards``, or any other ``*``
               name outside one server's ``grant.server_groups``, is no explicit list. No
               adapter of a runtime agent carries a grant-widening forbidden key. What the list
               holds is a review item, except that HR-WRITE rejects an edit tool outside a
               writer. Cursor's ``readonly`` and Codex's ``shell_tool`` are single switches
               that an explicit value would not narrow for a runtime agent, so they stay
               review items. An untiered agent is HR-TIER debt and gains this rule when it
               declares a tier.
  HR-DISPATCH  A maestro (``*-maestro-agent``) holds no dispatch tool, whatever its tier:
               it returns a dispatch plan and the caller dispatches (ADR 0006, D-2). On
               Claude Code that means an explicit ``tools`` without ``Agent``/``Task``.
               A maestro is ``static-review``: it classifies from the task and the artifacts
               it is given, so HR-GRANT holds it to the read-only grant everywhere. Its
               AGENT.md and every adapter body also carry the base's dispatch-plan
               sentence, so no maestro reads as if it dispatched itself. Neither part is
               ever baselined.
  HR-SKILL     An agent with a companion skill carries the full fail-closed sentence in the
               body of every shipped adapter whose harness profile does not ship skills
               (none today: scripts/export-marketplace-agents.mjs bundles them for every
               platform unless --no-skills).
  HR-PARSE     Every shipped adapter parses with the parser its harness uses (YAML with
               1.2 core booleans and no duplicate keys, TOML, JSON), is UTF-8 without a
               BOM, and is the file metadata.json ``harness_variants`` names. These are
               never baselined: a broken adapter fails until it is fixed.
  HR-BASE      A board generator renders through scripts/lib/harness_base.py and spells
               no grant of its own. A source scan, so a drift check, not a boundary: the
               grant a shipped adapter carries is what HR-GRANT parses and checks. Never
               baselined: every legacy generator has moved onto the base.
  HR-PROFILE   catalog/harness-profiles.json matches its schema and the base's checks,
               and the generated block in the rules page is current. Never baselined.
  HR-WRITE     A tool of a supported harness's ``workspace_writer.marks`` capability (an
               edit tool) in a shipped grant marks a local workspace writer. The agent then declares
               ``mutating-runtime``, is no maestro, names every writer capability of that
               harness, carries none of its forbidden keys, and ships no adapter for a
               harness whose profile marks writers unsupported. Never baselined.
  HR-RULE      .agents/rules/harness-authoring.md cites exactly the rule ids the rules
               page defines, its ``paths`` globs each match a file, and it is a regular
               file; .claude/rules/ and .codex/rules/ hold committed symlinks to it, never
               copies. Never baselined.

Adapters are resolved the way the exporter resolves them, through metadata.json
``harness_variants``; companion skills the way it pairs them (explicit
``companion_skills``, else the ``<id minus -agent>`` skill directory under skills/).

Ratchet: violations that existed when the gate landed are listed, problem by problem, in
tests/fixtures/harness-rules-baseline.json. The gate fails on

  * a violation, or a problem within a baselined file, that is not in the baseline,
  * a baselined SKILL.md that grew past its recorded line count,
  * a baseline entry that is fixed or gone (stale: run --prune),
  * a baseline entry whose rule no longer applies to an agent that still exists (it was
    re-tiered or unpaired). --prune keeps those: debt is never laundered by relabelling.

``--prune`` only removes fixed entries and lowers recorded line counts. Nothing in this
script adds to the baseline; adding debt is a reviewed hand edit, never a side effect.
The gate reads only committed files and never consults the clock.

Usage:
    python3 tests/validate-harness-rules.py           # check (CI)
    python3 tests/validate-harness-rules.py --prune   # shrink the baseline after fixes
    python3 tests/validate-harness-rules.py --report  # counts per rule, always exit 0
"""

from __future__ import annotations

import argparse
import ast
import json
import os
import re
import subprocess
import sys
import tomllib
import warnings
from pathlib import Path

import yaml

REPO = Path(__file__).resolve().parent.parent
BASELINE = REPO / "tests" / "fixtures" / "harness-rules-baseline.json"
SKILL_ROOTS = ("skills", ".claude/skills", "plugins", "templates")
MAX_SKILL_LINES = 70
STATIC = "static-review"


def profile_schema_errors(repo: Path = REPO) -> list[str]:
    """HR-PROFILE: catalog/harness-profiles.json against its schema. Never baselined."""
    import jsonschema  # tests/requirements-ci.txt

    schema = json.loads((repo / "schemas" / "harness-profiles.schema.json").read_text())
    try:
        data = json.loads((repo / "catalog" / "harness-profiles.json").read_text())
    except json.JSONDecodeError as exc:
        return [f"HR-PROFILE catalog/harness-profiles.json: not valid JSON: {exc}"]
    validator = jsonschema.Draft202012Validator(schema)
    return [f"HR-PROFILE catalog/harness-profiles.json: {'/'.join(map(str, e.absolute_path))}"
            f": {e.message}" for e in sorted(validator.iter_errors(data), key=str)]


# The schema runs before the base loads, so a malformed profile fails as HR-PROFILE lines,
# never as a traceback from the resolver or the doc renderer.
if __name__ == "__main__" and (_SCHEMA_ERRORS := profile_schema_errors()):
    sys.exit("FAIL: harness rules (docs/harness-authoring-rules.md)\n"
             + "\n".join(f"  {e}" for e in _SCHEMA_ERRORS))

sys.path.insert(0, str(REPO / "scripts" / "lib"))
try:
    from harness_base import (BASE, PROFILES, by_file, doc_block_problem,  # noqa: E402
                              is_wildcard, toml_feature)
except ValueError as exc:  # ProfileError, raised while the profiles load at import
    sys.exit(f"FAIL: HR-PROFILE catalog/harness-profiles.json: {exc}")

# Every per-harness fact below comes from catalog/harness-profiles.json, resolved by
# scripts/lib/harness_base.py: the same base the generators render adapters from, so a
# generator and this gate cannot disagree about a grant. Add or change a harness fact
# there, never here. docs/harness-authoring-rules.md cites the evidence for each.

# The sentence every adapter of an agent with a companion skill must carry where the
# skill is not exported (Cursor, Kiro), matched whole (whitespace-normalised) in the
# adapter body, never in frontmatter or an HTML comment.
MISSING_SKILL_SENTENCE = BASE["missing_skill_sentence"]
# The sentence every maestro's AGENT.md and adapter bodies carry (HR-DISPATCH), matched
# whitespace-normalised and case-insensitively, so it may open a list item mid-sentence.
MAESTRO_PLAN_SENTENCE = BASE["maestro_plan_sentence"]
PROFILE_BY_FILE = by_file()
NO_SKILL_EXPORT = tuple(f for f, p in PROFILE_BY_FILE.items()
                        if p["skill_export"]["status"] == "not-implemented")

# harness_variants key -> the only file name it may point at. Every file in an agent's
# harnesses/ directory must be named here: an unmapped adapter is never gated, yet it
# still ships in the package and the plugin bundles.
VARIANT_FILES = {k: p["adapter"]["file"] for p in PROFILES.values()
                 for k in p["adapter"]["variant_keys"]}

# Keys that add tools, run commands or lift permission checks outside the grant, and Kiro
# switches allowed only when explicitly false. Codex is exempt from the base list: its
# docs say session settings in a custom agent file do not override the parent.
FORBIDDEN_KEYS = {f: tuple(p["forbidden_keys"]) for f, p in PROFILE_BY_FILE.items()}
FORBIDDEN_UNLESS_FALSE = {f: tuple(p["forbidden_unless_false"])
                          for f, p in PROFILE_BY_FILE.items()}
CLAUDE_DISPATCH = set(PROFILES["claude-code"]["dispatch_tools"])

# Every harness's static-review grant is checked here, against its own profile.
GRANT_HARNESSES = tuple(PROFILE_BY_FILE)

# HR-WRITE: adapter file -> (the tools that mark a writer: its workspace_writer ``marks``
# capability, every tool a writer must hold there). Only a supported harness has an entry.
WRITER_TIER = "mutating-runtime"
WRITE_TOOLS = {f: (set(p["grant"]["capabilities"][p["workspace_writer"]["marks"]]),
                   {t for c in p["workspace_writer"]["capabilities"]
                    for t in p["grant"]["capabilities"][c]})
               for f, p in PROFILE_BY_FILE.items()
               if p["workspace_writer"]["status"] == "supported"}

# HR-RULE: the rule our own agents load must cite exactly the rule ids the rules page
# defines (HR-GRANT-* count as one family), so neither can drift from the other. It lives
# once in .agents/rules/, which package.json `files` excludes; rules/ is the consumer
# catalog. Its `paths:` globs must each match a file in the repository (a
# rename would silently stop it loading), `paths` is its only frontmatter key (Claude Code
# ignores any other without an error) and a YAML list (a house rule: the documented
# comma-separated string is ambiguous beside brace globs), and it is a regular UTF-8 file
# without a BOM: a symlink checked out with core.symlinks=false becomes a file holding a path.
RULE_FILE = REPO / ".agents" / "rules" / "harness-authoring.md"
# Each harness folder links to the one file, so the rule is written once (DRY). Claude Code
# loads .claude/rules/ and follows symlinks there; Codex reads only regular *.rules files in
# .codex/rules/ (execpolicy) and skips symlinks, so that link is a pointer, not a loader.
RULE_LINKS = (REPO / ".claude" / "rules" / "harness-authoring.md",
              REPO / ".codex" / "rules" / "harness-authoring.md")
RULES_DOC = REPO / "docs" / "harness-authoring-rules.md"
DOC_RULE_ID = re.compile(r"^\| (HR-[A-Z-]+) \||\*\*(HR-[A-Z-]+)\*\*", re.M)
CITED_RULE_ID = re.compile(r"\bHR-[A-Z]+(?:-[A-Z]+)*\b")


def _family(rule_id: str) -> str:
    return "HR-GRANT" if rule_id.startswith("HR-GRANT") else rule_id


def _expand_braces(pattern: str) -> list[str]:
    """`{a,b}` alternatives, nested or several, as Claude Code documents brace expansion. A
    brace with no comma at its level, or with no closing brace, stays literal."""
    depth, start = 0, None
    for i, ch in enumerate(pattern):
        if ch == "{":
            if depth == 0:
                start = i
            depth += 1
        elif ch == "}" and depth:
            depth -= 1
            if depth == 0:
                parts, level, last = [], 0, start + 1
                for j in range(start + 1, i):
                    level += {"{": 1, "}": -1}.get(pattern[j], 0)
                    if pattern[j] == "," and level == 0:
                        parts.append(pattern[last:j]); last = j + 1
                if not parts:
                    continue
                parts.append(pattern[last:i])
                return [x for part in parts
                        for x in _expand_braces(pattern[:start] + part + pattern[i + 1:])]
    return [pattern]


def _glob_unsupported(glob: str) -> str | None:
    """Why one brace-expanded glob is outside the subset this gate models, or None."""
    if any(c in glob for c in "[]\\"):
        return "uses a bracket expression or a backslash, which this gate does not model"
    segments = glob.lstrip("/").split("/")
    if any(s in (".", "..") for s in segments) or glob.startswith("//"):
        return "must stay inside the repository (no . or .. segment)"
    if any("**" in s and s != "**" for s in segments):
        return "uses `**` inside a segment; write it as a whole segment, as in `dir/**`"
    if glob.endswith("/") or "" in segments:
        return "has an empty segment or a trailing /"
    return None


def _glob_regex(glob: str) -> re.Pattern:
    """One brace-expanded, supported glob as Claude Code's memory docs describe `paths`: a
    whole-segment `**` spans directories, dot directories too; `*` and `?` stay within one
    segment; a glob with no `/` matches at any depth (`*.md`); a leading `/` anchors it to
    the repository root (`/*.md`). Python's own glob differs across versions."""
    anchored, body = glob.startswith("/"), glob.lstrip("/")
    out = [] if anchored or "/" in body else ["(?:.*/)?"]
    for k, seg in enumerate(body.split("/")):
        last = k == len(body.split("/")) - 1
        if seg == "**":
            out.append(".*" if last else "(?:.*/)?")
            continue
        out.append("".join("[^/]*" if c == "*" else "[^/]" if c == "?" else re.escape(c)
                           for c in seg) + ("" if last else "/"))
    return re.compile("".join(out) + r"\Z")


def repo_files(repo: Path = REPO) -> list[str]:
    """Tracked files plus untracked ones git does not ignore, as posix paths. Ignored build
    output never counts, so a glob passes or fails on committed data alone."""
    out = subprocess.run(["git", "-C", str(repo), "ls-files", "-z", "--cached", "--others",
                          "--exclude-standard"], capture_output=True, check=True).stdout
    return sorted({f for f in out.decode("utf-8").split("\0") if f})


def glob_problems(glob: str, files: list[str]) -> list[str]:
    """Problems with one `paths` glob, worded for the HR-RULE line that reports them."""
    expanded = _expand_braces(glob)
    for one in expanded:
        if reason := _glob_unsupported(one):
            return [f"paths glob {glob!r} {reason}"]
    if not any(_glob_regex(one).match(f) for one in expanded for f in files):
        return [f"paths glob {glob!r} matches no file"]
    return []


def rule_link_problems(links: tuple[Path, ...] = RULE_LINKS, target: Path = RULE_FILE,
                       repo: Path = REPO) -> list[str]:
    """HR-RULE: every harness folder holds one relative symlink to the one rule file,
    tracked in git as a symlink (mode 120000), and no other copy or link of it."""
    problems, body = [], target.read_bytes() if target.is_file() else None
    for link in links:
        rel = link.relative_to(repo).as_posix()
        want = Path(os.path.relpath(target, link.parent)).as_posix()
        folder = link.parent
        if folder.is_symlink():
            problems.append(f"HR-RULE {rel}: its folder is a symlink; keep the folder real "
                            "and link the file")
            continue
        if not link.is_symlink():
            problems.append(
                f"HR-RULE {rel}: missing" if not link.exists() else
                f"HR-RULE {rel}: is a regular file, not a symlink to "
                f"{target.relative_to(repo).as_posix()}; a checkout with core.symlinks=false "
                "writes links as text files (set core.symlinks true and check out again)")
        else:
            # Windows keeps the separator a link was written with: Git writes "\", most
            # other tools "/". Both are separators there, and nowhere else.
            found = os.readlink(link)
            if ((found.replace(os.sep, "/") if os.altsep else found) != want
                    or link.resolve() != target.resolve()):
                problems.append(f"HR-RULE {rel}: must link to {want!r}, found {found!r}")
            index = subprocess.run(["git", "-C", str(repo), "ls-files", "-s", "--", rel],
                                   capture_output=True, text=True)
            if index.returncode == 0 and not index.stdout:
                problems.append(f"HR-RULE {rel}: is not tracked by git; add the link")
            elif index.returncode == 0 and not index.stdout.startswith("120000 "):
                problems.append(f"HR-RULE {rel}: is tracked in git as a regular file, not a "
                                "symlink")
        for other in sorted(folder.iterdir()) if folder.is_dir() else []:
            if other == link:
                continue
            same = (other.resolve() == target.resolve() if other.is_symlink() else
                    other.is_file() and body is not None and other.read_bytes() == body)
            if same:
                problems.append(f"HR-RULE {other.relative_to(repo).as_posix()}: a second copy "
                                f"or link of the rule; keep only {rel}")
    return problems


def rule_sync_problems(rule_file: Path = RULE_FILE, doc: Path = RULES_DOC,
                       files: list[str] | None = None) -> list[str]:
    """HR-RULE: the path-scoped rule versus the rules page, and its `paths` globs."""
    rel = rule_file.relative_to(REPO).as_posix()
    if rule_file.is_symlink():
        return [f"HR-RULE {rel}: is a symlink; keep the rule a regular file"]
    if not rule_file.is_file():
        return [f"HR-RULE {rel}: missing"]
    raw = rule_file.read_bytes()
    if raw.startswith(b"\xef\xbb\xbf"):
        return [f"HR-RULE {rel}: starts with a byte-order mark; save it as UTF-8 without one"]
    text = raw.decode("utf-8")
    problems = []
    match = re.match(r"---\n(.*?)\n---\n", text, re.S)
    try:
        front = yaml.safe_load(match.group(1)) if match else None
    except yaml.YAMLError as exc:
        return [f"HR-RULE {rel}: malformed frontmatter: {exc}"]
    body = text[match.end():] if match else text
    if not isinstance(front, dict) or set(front) != {"paths"}:
        problems.append(f"HR-RULE {rel}: frontmatter must hold `paths` and nothing else")
    else:
        globs = front["paths"]
        if not (isinstance(globs, list) and globs and all(isinstance(g, str) and g
                                                          for g in globs)):
            problems.append(f"HR-RULE {rel}: `paths` must be a non-empty YAML list of globs")
        else:
            files = repo_files() if files is None else files
            problems += [f"HR-RULE {rel}: {p}" for g in globs for p in glob_problems(g, files)]
    # Only a bullet cites a rule: an id in a comment or in prose does not count.
    body = re.sub(r"<!--.*?-->", "", body, flags=re.S)
    bullets = "\n".join(l for l in body.splitlines() if l.lstrip().startswith("- ")
                        or (l.startswith("  ") and l.strip()))
    defined = {_family(a or b) for a, b in DOC_RULE_ID.findall(doc.read_text(encoding="utf-8"))}
    cited = {_family(m) for m in CITED_RULE_ID.findall(bullets)}
    return (problems
            + [f"HR-RULE {rel}: does not cite {i}, which {doc.name} defines"
               for i in sorted(defined - cited)]
            + [f"HR-RULE {rel}: cites {i}, which {doc.name} does not define"
               for i in sorted(cited - defined)])


RULES = ("skill_size", "untiered", "static_grants", "maestro_dispatch",
         "missing_skill_fail_closed", "implicit_grants")
# Rules whose baseline maps agent id -> adapter file -> problem codes.
FILE_PROBLEM_RULES = ("static_grants", "implicit_grants")

# HR-BASE. A board generator is any script under scripts/ (outside scripts/lib/) that
# spells an adapter file name from the profiles. It must import harness_base, render
# through adapter(...), and spell no grant of its own. This is a source scan, so it is a
# drift check, not a security boundary: a determined author can always hide a grant from
# it. The boundary is HR-GRANT, which checks every shipped static-review adapter whatever
# wrote it. HR-GRANT-RUNTIME requires a runtime agent to name its tool list where the
# harness grant is one; what that list holds is a review item.
ADAPTER_FILES = tuple(PROFILE_BY_FILE)


def _grant_spelling() -> tuple[frozenset, re.Pattern]:
    """Grant field names and their hand-written spellings, from the profiles."""
    lists, bools, toml = set(), set(), set()
    for prof in PROFILES.values():
        grant = prof["grant"]
        if grant["check"] == "tool_list":
            lists.add(grant["field"])
        elif grant["check"] == "bool_true":
            bools.add(grant["field"])
        else:
            toml.add(toml_feature(grant["field"])[1])

    def key(names):
        return r"[\"']?(?:" + "|".join(sorted(map(re.escape, names))) + r")[\"']?"
    # YAML/JSON keys open a line or a quoted string; a TOML key may also sit in a dotted
    # key or an inline table.
    return frozenset(lists | bools | toml), re.compile(
        rf"(?im)(?:^|[\"'`])\s*(?:{key(lists)}\s*:|{key(bools)}\s*:\s*true\b)"
        rf"|(?:^|[\s.{{,])\s*{key(toml)}\s*=\s*false\b")


GRANT_KEYS, GRANT_LITERAL = _grant_spelling()


class ParseError(ValueError):
    """An adapter the harness could not read the way this gate reads it."""


class StrictLoader(yaml.SafeLoader):
    """YAML 1.2 core booleans only (``yes``/``on`` stay strings) and no duplicate keys."""


StrictLoader.yaml_implicit_resolvers = {
    ch: [(tag, rx) for tag, rx in resolvers if tag != "tag:yaml.org,2002:bool"]
    for ch, resolvers in yaml.SafeLoader.yaml_implicit_resolvers.items()
}
StrictLoader.add_implicit_resolver(
    "tag:yaml.org,2002:bool", re.compile(r"^(?:true|True|TRUE|false|False|FALSE)$"),
    list("tTfF"))


def _no_duplicate_keys(loader, node, deep=False):
    seen = set()
    for key_node, _ in node.value:
        key = loader.construct_object(key_node, deep=deep)
        try:
            duplicate = key in seen
        except TypeError as exc:
            raise yaml.constructor.ConstructorError(
                None, None, "unhashable mapping key", key_node.start_mark) from exc
        if duplicate:
            raise yaml.constructor.ConstructorError(
                None, None, f"duplicate key {key!r}", key_node.start_mark)
        seen.add(key)
    return loader.construct_mapping(node, deep=deep)


StrictLoader.add_constructor("tag:yaml.org,2002:map", _no_duplicate_keys)


def read_text(path: Path) -> str:
    """A file's text: UTF-8, no BOM. Raises ParseError otherwise."""
    if path.is_symlink():
        raise ParseError("is a symlink")
    if not path.is_file():
        raise ParseError("is not a regular file")
    try:
        text = path.read_bytes().decode("utf-8")
    except (OSError, UnicodeDecodeError) as exc:
        raise ParseError(f"unreadable as UTF-8: {exc}") from exc
    if text.startswith("﻿"):
        raise ParseError("starts with a UTF-8 byte-order mark")
    return text


def split_frontmatter(text: str) -> tuple[dict, str]:
    """(frontmatter mapping, body). Raises ParseError when either is malformed."""
    lines = text.splitlines(keepends=True)
    if not lines or lines[0].rstrip("\r\n") != "---":
        raise ParseError("no YAML frontmatter")
    for i in range(1, len(lines)):
        if lines[i].rstrip() == "---":
            break
    else:
        raise ParseError("unterminated YAML frontmatter")
    try:
        data = yaml.load("".join(lines[1:i]), Loader=StrictLoader)  # noqa: S506 - SafeLoader subclass
    except yaml.YAMLError as exc:
        raise ParseError("malformed YAML frontmatter: "
                         + str(exc).replace("\n", " ")) from exc
    if not isinstance(data, dict):
        raise ParseError("frontmatter is not a mapping")
    return data, "".join(lines[i + 1:])


def parse_adapter(fname: str, text: str) -> tuple[dict, str]:
    """(config mapping, instruction body) for an adapter. Raises ParseError."""
    if fname.endswith(".json"):
        try:
            data = json.loads(text)
        except json.JSONDecodeError as exc:
            raise ParseError(f"unparsable JSON: {exc}") from exc
        if not isinstance(data, dict):
            raise ParseError("JSON is not an object")
        prompt = data.get("prompt")
        return data, prompt if isinstance(prompt, str) else ""
    if fname.endswith(".toml"):
        try:
            data = tomllib.loads(text)
        except tomllib.TOMLDecodeError as exc:
            raise ParseError(f"unparsable TOML: {exc}") from exc
        body = data.get("developer_instructions")
        return data, body if isinstance(body, str) else ""
    return split_frontmatter(text)


def tool_list(tools):
    """A tools value as a list of names: comma string or list of strings; else None."""
    if isinstance(tools, str):
        names = [t.strip() for t in tools.split(",")]
        return names if all(names) else None
    if isinstance(tools, list) and tools and all(isinstance(t, str) and t.strip()
                                                 for t in tools):
        return [t.strip() for t in tools]
    return None


BASE_MODULES = ("harness_base", "lib.harness_base", "scripts.lib.harness_base")


def _base_bindings(tree: ast.Module) -> tuple[set[str], set[str]]:
    """Names bound to harness_base.adapter, and names bound to the harness_base module.

    A name the script binds any other way (def, class, assignment of any shape, loop or
    with target, walrus, except or match capture, parameter, another import) is dropped.
    A patch of the module's ``adapter`` attribute drops every binding, since a later
    ``from harness_base import adapter`` picks the patch up, and so does any dynamic
    rebinding the AST cannot follow: ``globals()``, ``vars()``, ``locals()``, ``exec``,
    ``eval``, ``__import__``, ``sys.modules`` or ``setattr`` on anything but a name.
    """
    if _dynamic_rebinding(tree):
        return set(), set()
    funcs, modules, other = set(), set(), set()
    for n in ast.walk(tree):
        if isinstance(n, ast.ImportFrom):
            if n.module in BASE_MODULES:
                funcs |= {a.asname or a.name for a in n.names if a.name == "adapter"}
                other |= {a.asname or a.name for a in n.names if a.name != "adapter"}
            elif n.module in ("lib", "scripts.lib"):
                modules |= {a.asname or a.name for a in n.names if a.name == "harness_base"}
            else:
                other |= {a.asname or a.name for a in n.names}
        elif isinstance(n, ast.Import):
            for a in n.names:
                bound = a.asname or a.name.split(".")[0]
                (modules if a.name in BASE_MODULES and a.asname else other).add(bound)
                if a.name == "harness_base" and not a.asname:
                    modules.add(bound); other.discard(bound)
    rebound = {n.name for n in ast.walk(tree)
               if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef))}
    rebound |= {n.id for n in ast.walk(tree) if isinstance(n, ast.Name)
                and isinstance(n.ctx, (ast.Store, ast.Del))}
    rebound |= {n.arg for n in ast.walk(tree) if isinstance(n, ast.arg)}
    rebound |= {n.name for n in ast.walk(tree)
                if isinstance(n, (ast.ExceptHandler, ast.MatchAs, ast.MatchStar)) and n.name}
    patched = {n.value.id for n in ast.walk(tree)
               if isinstance(n, ast.Attribute) and isinstance(n.ctx, ast.Store)
               and n.attr == "adapter" and isinstance(n.value, ast.Name)}
    patched |= {n.args[0].id for n in ast.walk(tree)
                if isinstance(n, ast.Call) and isinstance(n.func, ast.Name)
                and n.func.id == "setattr" and n.args and isinstance(n.args[0], ast.Name)}
    if patched & modules:
        return set(), set()
    return funcs - rebound - other, modules - rebound - other - patched


DYNAMIC_CALLS = frozenset({"globals", "vars", "locals", "exec", "eval", "__import__"})


def _dynamic_rebinding(tree: ast.Module) -> bool:
    """True when the script can rebind a name in a way the AST cannot follow."""
    for n in ast.walk(tree):
        if (isinstance(n, ast.Call) and isinstance(n.func, ast.Name)
                and n.func.id in DYNAMIC_CALLS):
            return True
        if (isinstance(n, ast.Call) and isinstance(n.func, ast.Name) and n.func.id == "setattr"
                and n.args and not isinstance(n.args[0], ast.Name)):
            return True
        if (isinstance(n, ast.Attribute) and isinstance(n.ctx, ast.Store)
                and n.attr == "adapter" and not isinstance(n.value, ast.Name)):
            return True
        if isinstance(n, ast.Attribute) and n.attr == "modules" and isinstance(
                n.value, ast.Name) and n.value.id == "sys":
            return True
    return False


def _grant_key(node: ast.AST) -> bool:
    """A grant field set by key: a dict literal, a keyword, a subscript store or setdefault."""
    if isinstance(node, ast.Dict):
        return any(isinstance(k, ast.Constant) and k.value in GRANT_KEYS for k in node.keys)
    if isinstance(node, ast.keyword):
        return node.arg in GRANT_KEYS
    if isinstance(node, ast.Subscript) and isinstance(node.ctx, ast.Store):
        return isinstance(node.slice, ast.Constant) and node.slice.value in GRANT_KEYS
    if (isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute)
            and node.func.attr in ("setdefault", "__setitem__") and node.args):
        return isinstance(node.args[0], ast.Constant) and node.args[0].value in GRANT_KEYS
    return False


def _docstrings(tree: ast.Module) -> set[int]:
    """ids of string statements (docstrings and bare strings): prose, not output."""
    return {id(n.value) for n in ast.walk(tree)
            if isinstance(n, ast.Expr) and isinstance(n.value, ast.Constant)
            and isinstance(n.value.value, str)}


def generator_problems(source: str) -> list[str]:
    """HR-BASE problem codes for one board generator's source; empty when it is on the base."""
    with warnings.catch_warnings():  # a legacy generator's own escape warnings are noise
        warnings.simplefilter("ignore", SyntaxWarning)
        tree = ast.parse(source)
    funcs, modules = _base_bindings(tree)
    imported = any(
        (isinstance(n, ast.ImportFrom) and (n.module in BASE_MODULES or (
            n.module in ("lib", "scripts.lib") and any(a.name == "harness_base" for a in n.names))))
        or (isinstance(n, ast.Import) and any(a.name in BASE_MODULES for a in n.names))
        for n in ast.walk(tree))
    renders = any(
        isinstance(n, ast.Call) and (
            (isinstance(n.func, ast.Name) and n.func.id in funcs)
            or (isinstance(n.func, ast.Attribute) and n.func.attr == "adapter"
                and isinstance(n.func.value, ast.Name) and n.func.value.id in modules))
        for n in ast.walk(tree))
    prose = _docstrings(tree)
    literal = any((isinstance(n, ast.Constant) and isinstance(n.value, str)
                   and id(n) not in prose and GRANT_LITERAL.search(n.value))
                  or _grant_key(n) for n in ast.walk(tree))
    return ([] if imported else ["base:not-imported"]) + \
        ([] if renders else ["base:not-rendering"]) + (["grant:literal"] if literal else [])


def generators_off_base(repo: Path = REPO, errors: list | None = None) -> dict[str, list[str]]:
    """HR-BASE: board generators that render adapters or grants outside the shared base.

    A script that names an adapter file, or imports the base and so names its files
    through adapter(h).file, is a board generator. A Python script is read through the
    AST; one that imports the base but names no adapter file writes none of its own, so
    only a grant literal counts against it. A non-Python script cannot import the base,
    so one that names an adapter file is checked for a grant literal only, in its text
    and with string escapes such as \\n read as newlines; review must ask why it writes
    adapters at all. A script that is not UTF-8 is an HR-PARSE error, never skipped.
    """
    out: dict[str, list[str]] = {}
    scripts = repo / "scripts"
    for path in sorted(p for p in scripts.rglob("*") if p.is_file()):
        parts = path.relative_to(scripts).parts
        # scripts/lib holds the base itself; __pycache__ holds Python's compiled output.
        if parts[0] == "lib" or "__pycache__" in parts:
            continue
        rel = path.relative_to(repo).as_posix()
        try:
            source = path.read_text(encoding="utf-8")
        except UnicodeDecodeError as exc:
            # A script that is not UTF-8 cannot be scanned, so it is not let through.
            if errors is not None:
                errors.append(f"HR-PARSE {rel}: not UTF-8 ({exc.reason}); a generator "
                              "under scripts/ is scanned as UTF-8")
            continue
        # A generator on the base names its files through adapter(h).file, so importing
        # the base makes it a board generator as surely as spelling an adapter file name.
        names_file = any(f in source for f in ADAPTER_FILES)
        if not names_file and "harness_base" not in source:
            continue
        if path.suffix != ".py":
            if GRANT_LITERAL.search(source) or GRANT_LITERAL.search(
                    source.replace("\\n", "\n").replace("\\t", "\t")):
                out[rel] = ["grant:literal"]
            continue
        try:
            problems = generator_problems(source)
        except SyntaxError as exc:
            if errors is not None:
                errors.append(f"HR-PARSE {rel}: {exc}")
            continue
        if not names_file:
            # It uses the base without writing an adapter of its own (a doc block, say):
            # only a grant it spells itself is drift.
            problems = [p for p in problems if p == "grant:literal"]
        if problems:
            out[rel] = problems
    return out


def widening_keys(fname: str, data: dict) -> list[str]:
    """Keys the profile forbids because they widen a grant past its list (memory, MCP...)."""
    problems = [f"key:{k}" for k in FORBIDDEN_KEYS[fname] if k in data]
    return problems + [f"key:{k}" for k in FORBIDDEN_UNLESS_FALSE[fname]
                       if k in data and data[k] is not False]


def grant_problems(fname: str, data: dict) -> list[str]:
    """Problem codes for a static-review adapter's grant; empty when it is read-only."""
    grant = PROFILE_BY_FILE[fname]["grant"]
    problems = widening_keys(fname, data)
    if grant["check"] == "toml_feature_false":
        table, key = toml_feature(grant["field"])
        section = data.get(table)
        if not isinstance(section, dict) or section.get(key) is not False:
            problems.append(f"{key}:not-false")
        return problems
    if grant["check"] == "bool_true":
        if data.get(grant["field"]) is not True:
            problems.append(f"{grant['field']}:not-true")
        return problems
    if grant["check"] != "tool_list":
        raise ValueError(f"{fname}: grant check {grant['check']!r} is not handled here")
    field, allowed = grant["field"], set(grant["read_only_allowlist"])
    if field not in data:
        return problems + [f"{field}:omitted"]
    tools = tool_list(data[field])
    if tools is None:
        return problems + [f"{field}:malformed"]
    return problems + [f"tool:{t}" for t in sorted(set(tools) - allowed)]


# HR-GRANT-RUNTIME: adapter files whose grant is a tool list, where omission inherits every
# tool (or, on Kiro, grants what no source states). Cursor and Codex grant by one switch.
TOOL_LIST_FILES = tuple(f for f, p in PROFILE_BY_FILE.items()
                        if p["grant"]["check"] == "tool_list")


def implicit_grant_problems(fname: str, data: dict) -> list[str]:
    """HR-GRANT-RUNTIME codes for a runtime agent's adapter; empty when its grant is explicit
    and nothing in the adapter widens it. Every adapter is checked for widening keys; a
    tool-list adapter must also name a list without a wildcard."""
    problems = widening_keys(fname, data)
    if fname not in TOOL_LIST_FILES:
        return problems
    grant = PROFILE_BY_FILE[fname]["grant"]
    field = grant["field"]
    if field not in data:
        return problems + [f"{field}:omitted"]
    names = tool_list(data[field])
    if names is None:
        return problems + [f"{field}:malformed"]
    # A recorded wildcard, or any other glob that is not one server's group, is no explicit list.
    return problems + ([f"{field}:wildcard"] if any(is_wildcard(grant, n) for n in names)
                       else [])


def writer_problems(tier, maestro: bool, adapters: dict) -> list[str]:
    """HR-WRITE problems for one agent's parsed adapters; empty unless it holds a write tool."""
    held = {}
    for fname, (data, _body) in adapters.items():
        if fname in WRITE_TOOLS:
            field = PROFILE_BY_FILE[fname]["grant"]["field"]
            tools = tool_list(data[field]) if field in data else None
            if tools is not None and set(tools) & WRITE_TOOLS[fname][0]:
                held[fname] = set(tools)
    if not held:
        return []
    out = []
    if tier != WRITER_TIER:
        out.append(f"a write grant in {', '.join(sorted(held))} needs execution_tier "
                   f"{WRITER_TIER!r}, not {tier!r}")
    if maestro:
        out.append("a maestro never holds a write grant")
    for fname in sorted(adapters):
        if fname not in WRITE_TOOLS:
            out.append(f"{fname}: a writer ships no adapter for a harness whose profile "
                       "marks workspace writers unsupported")
        elif fname not in held:
            out.append(f"{fname}: a writer names its write grant explicitly here")
        else:
            missing = sorted(WRITE_TOOLS[fname][1] - held[fname])
            if missing:
                out.append(f"{fname}: a writer names every writer capability; missing "
                           f"{', '.join(missing)}")
            data = adapters[fname][0]
            out += [f"{fname}: key:{k}" for k in FORBIDDEN_KEYS[fname] if k in data]
    return out


def dispatch_problems(data: dict) -> list[str]:
    """Problem codes for a maestro's Claude Code adapter; empty when it cannot dispatch."""
    if "tools" not in data:
        return ["tools:omitted"]
    tools = tool_list(data["tools"])
    if tools is None:
        return ["tools:malformed"]
    return sorted({f"tool:{t.split('(')[0].strip()}" for t in tools
                   if t.split("(")[0].strip() in CLAUDE_DISPATCH})


def carries_plan_sentence(fname: str, body: str) -> bool:
    if fname.endswith(".md"):
        body = re.sub(r"<!--.*?-->", " ", body, flags=re.S)
    return " ".join(MAESTRO_PLAN_SENTENCE.split()).casefold() in " ".join(body.split()).casefold()


def carries_missing_skill_sentence(fname: str, body: str) -> bool:
    if fname.endswith(".md"):
        body = re.sub(r"<!--.*?-->", " ", body, flags=re.S)
    return " ".join(MISSING_SKILL_SENTENCE.split()) in " ".join(body.split())


def _skill_files(repo: Path, errors: list[str]):
    for root in SKILL_ROOTS:
        base = repo / root
        if not base.is_dir():
            continue
        for dirpath, dirnames, filenames in os.walk(base, followlinks=False):
            here = Path(dirpath)
            for name in sorted(dirnames + filenames):
                if (here / name).is_symlink():
                    errors.append(f"HR-PARSE {(here / name).relative_to(repo).as_posix()}: "
                                  "symlink under a skill root (the gate cannot see past it)")
            dirnames[:] = sorted(d for d in dirnames
                                 if not (here / d).is_symlink() and d != "node_modules")
            if "SKILL.md" in dirnames:
                errors.append(f"HR-PARSE {(here / 'SKILL.md').relative_to(repo).as_posix()}"
                              ": is a directory")
            if "SKILL.md" in filenames and not (here / "SKILL.md").is_symlink():
                yield here / "SKILL.md"


def collect(repo: Path = REPO) -> dict:
    """Every current violation, keyed by rule, in a deterministic shape.

    ``errors`` holds HR-PARSE failures, which are never baselined. ``agents`` maps each
    agent id to what decides which rules apply to it, so that an entry whose rule stopped
    applying to a live agent is reported rather than pruned.
    """
    found: dict = {"skill_size": {}, "untiered": [], "static_grants": {},
                   "maestro_dispatch": {}, "missing_skill_fail_closed": {},
                   "implicit_grants": {}, "generator_base": {}, "errors": [], "agents": {}}
    errors = found["errors"]
    errors += profile_schema_errors(repo)
    found["generator_base"] = generators_off_base(repo, errors)
    for path in _skill_files(repo, errors):
        rel = path.relative_to(repo).as_posix()
        try:
            lines = len(read_text(path).splitlines())
        except ParseError as exc:
            errors.append(f"HR-PARSE {rel}: {exc}")
            continue
        if lines > MAX_SKILL_LINES:
            found["skill_size"][rel] = lines
    skill_dirs = {p.name for p in (repo / "skills").glob("*/*")
                  if p.is_dir() and (p / "SKILL.md").is_file()}

    for meta_path in sorted((repo / "agents").glob("*/*/metadata.json")):
        adir = meta_path.parent
        rel_dir = adir.relative_to(repo).as_posix()
        try:
            meta = json.loads(read_text(meta_path))
        except (ParseError, json.JSONDecodeError) as exc:
            errors.append(f"HR-PARSE {rel_dir}/metadata.json: {exc}")
            continue
        if not isinstance(meta, dict):
            errors.append(f"HR-PARSE {rel_dir}/metadata.json: not a JSON object")
            continue
        agent_id = adir.name
        if meta.get("id") != agent_id:
            errors.append(f"HR-PARSE {rel_dir}/metadata.json: id {meta.get('id')!r} does "
                          "not match its directory")
            continue
        tier = meta.get("execution_tier")
        companions = meta.get("companion_skills")
        if isinstance(companions, list):
            paired = bool(companions)
        else:
            stem = agent_id[:-len("-agent")] if agent_id.endswith("-agent") else agent_id
            paired = stem in skill_dirs
        maestro = agent_id.endswith("-maestro-agent")
        found["agents"][agent_id] = {"tier": tier, "companion": paired, "maestro": maestro}
        if tier is None:
            found["untiered"].append(agent_id)

        variants = meta.get("harness_variants")
        if not isinstance(variants, dict):
            errors.append(f"HR-PARSE {rel_dir}/metadata.json: harness_variants is not an "
                          "object")
            continue
        adapters: dict[str, tuple[dict, str]] = {}
        for key, rel in sorted(variants.items()):
            fname = VARIANT_FILES.get(key)
            if fname is None:
                errors.append(f"HR-PARSE {rel_dir}: unknown harness_variants key {key!r}")
                continue
            expected = f"{rel_dir}/harnesses/{fname}"
            if rel != expected:
                errors.append(f"HR-PARSE {rel_dir}: harness_variants[{key!r}] is {rel!r}; "
                              f"it must be {expected!r}")
                continue
            if fname in adapters:
                continue
            try:
                adapters[fname] = parse_adapter(fname, read_text(repo / rel))
            except ParseError as exc:
                errors.append(f"HR-PARSE {expected}: {exc}")
        mapped = {r.rsplit("/", 1)[-1] for r in variants.values()
                  if isinstance(r, str)}
        hdir = adir / "harnesses"
        if hdir.is_dir():
            for extra in sorted(p.name for p in hdir.iterdir() if p.name not in mapped):
                errors.append(f"HR-PARSE {rel_dir}/harnesses/{extra}: not named by "
                              "harness_variants, so no rule checks it; map it or delete it")

        errors += [f"HR-WRITE {rel_dir}: {p}" for p in writer_problems(tier, maestro, adapters)]
        if tier == STATIC:
            bad = {f: probs for f in GRANT_HARNESSES if f in adapters
                   and (probs := grant_problems(f, adapters[f][0]))}
            if bad:
                found["static_grants"][agent_id] = bad
        elif tier is not None:
            bad = {f: probs for f in sorted(adapters)
                   if (probs := implicit_grant_problems(f, adapters[f][0]))}
            if bad:
                found["implicit_grants"][agent_id] = bad
        if maestro and "claude-code.agent.md" in adapters:
            probs = dispatch_problems(adapters["claude-code.agent.md"][0])
            if probs:
                found["maestro_dispatch"][agent_id] = probs
        if maestro and tier != STATIC:
            errors.append(f"HR-DISPATCH {rel_dir}/metadata.json: execution_tier is "
                          f"{tier!r}; a maestro is {STATIC!r}")
        if maestro:
            bodies = {f: body for f, (_data, body) in adapters.items()}
            if not (adir / "AGENT.md").is_file():
                errors.append(f"HR-DISPATCH {rel_dir}/AGENT.md: missing; a maestro's "
                              "AGENT.md carries the dispatch-plan sentence")
            else:
                # The sentence counts in the body only, as it does in every adapter: a
                # frontmatter value is metadata, not an instruction the agent follows.
                try:
                    text = read_text(adir / "AGENT.md")
                    bodies["AGENT.md"] = (split_frontmatter(text)[1]
                                          if text.startswith("---") else text)
                except ParseError as exc:
                    errors.append(f"HR-PARSE {rel_dir}/AGENT.md: {exc}")
            for f, body in sorted(bodies.items()):
                if not carries_plan_sentence(f, body):
                    errors.append(f"HR-DISPATCH {rel_dir}/{f}: carries no dispatch-plan "
                                  "sentence (base maestro_plan_sentence); a maestro returns "
                                  "a plan, the caller dispatches")
        if paired:
            bad_files = [f for f in NO_SKILL_EXPORT if f in adapters
                         and not carries_missing_skill_sentence(f, adapters[f][1])]
            if bad_files:
                found["missing_skill_fail_closed"][agent_id] = bad_files
    return found


def load_baseline(path: Path = BASELINE) -> dict:
    """The baselined rules, plus ``unknown``: any other key, which compare() rejects so a
    retired or never-baselined rule (HR-BASE, HR-PARSE) cannot be given debt again."""
    data = json.loads(path.read_text(encoding="utf-8"))
    out = {k: data.get(k, [] if k == "untiered" else {}) for k in RULES}
    out["unknown"] = sorted(set(data) - set(RULES) - {"_comment"})
    return out


def _applies(rule: str, info: dict | None) -> bool:
    if info is None:
        return False
    return {"static_grants": info["tier"] == STATIC,
            "implicit_grants": info["tier"] not in (None, STATIC),
            "maestro_dispatch": info["maestro"],
            "missing_skill_fail_closed": info["companion"]}[rule]


def _flat(rule: str, data: dict) -> set[tuple[str, str, str]]:
    out: set[tuple[str, str, str]] = set()
    for agent_id, value in data.items():
        if rule in FILE_PROBLEM_RULES:
            out |= {(agent_id, f, p) for f, probs in value.items() for p in probs}
        elif rule == "maestro_dispatch":
            out |= {(agent_id, "claude-code.agent.md", p) for p in value}
        else:
            out |= {(agent_id, f, "sentence:missing") for f in value}
    return out


def compare(found: dict, base: dict) -> list[str]:
    """Gate failures: parse errors, new debt, growth, and stale baseline entries."""
    errors: list[str] = list(found["errors"])
    for path, lines in found["skill_size"].items():
        if path not in base["skill_size"]:
            errors.append(f"HR-SIZE {path}: {lines} lines > {MAX_SKILL_LINES}; move detail "
                          "into references/")
        elif lines > base["skill_size"][path]:
            errors.append(f"HR-SIZE {path}: grew to {lines} lines (baseline "
                          f"{base['skill_size'][path]}); a baselined skill may only shrink")
    for path in base["skill_size"]:
        if path not in found["skill_size"]:
            errors.append(f"HR-SIZE {path}: stale baseline entry (now within the limit or "
                          "gone); run --prune")
    for agent_id in sorted(set(found["untiered"]) - set(base["untiered"])):
        errors.append(f"HR-TIER {agent_id}: metadata.json declares no execution_tier")
    for agent_id in sorted(set(base["untiered"]) - set(found["untiered"])):
        errors.append(f"HR-TIER {agent_id}: stale baseline entry; run --prune")
    for key in base.get("unknown", []):
        errors.append(f"baseline {key}: not a baselined rule; HR-BASE, HR-PARSE and "
                      "HR-PROFILE are never baselined. Remove the key.")
    for rel, probs in sorted(found["generator_base"].items()):
        fix = ("import harness_base, render through adapter(...) and spell no grant of your "
               "own" if rel.endswith(".py") else "a non-Python script cannot render through "
               "the base: move adapter writing into a Python generator")
        for problem in probs:
            errors.append(f"HR-BASE {rel}: {problem}; {fix}")

    labels = {"static_grants": "HR-GRANT", "implicit_grants": "HR-GRANT-RUNTIME",
              "maestro_dispatch": "HR-DISPATCH", "missing_skill_fail_closed": "HR-SKILL"}
    for rule, label in labels.items():
        now, then = _flat(rule, found[rule]), _flat(rule, base[rule])
        for agent_id, f, p in sorted(now - then):
            errors.append(f"{label} {agent_id}/{f}: {p}: violation not in baseline")
        for agent_id, f, p in sorted(then - now):
            info = found["agents"].get(agent_id)
            if info is not None and not _applies(rule, info):
                errors.append(
                    f"{label} {agent_id}/{f}: {p}: the rule no longer applies to this "
                    "agent (re-tiered or unpaired) while its debt is baselined; --prune "
                    "keeps it. Fix the adapter, or remove the entry in a reviewed hand edit "
                    "whose commit says why the agent changed")
            else:
                errors.append(f"{label} {agent_id}/{f}: {p}: stale baseline entry; run "
                              "--prune")
    return errors


def prune(found: dict, base: dict) -> dict:
    """The baseline shrunk to current debt: never adds an entry or raises a count.

    An entry is dropped only when it is fixed or its agent is gone. An entry whose rule
    stopped applying to a live agent is kept, so relabelling cannot launder debt.
    """
    out: dict = {"skill_size": {}, "untiered": [], "static_grants": {},
                 "maestro_dispatch": {}, "missing_skill_fail_closed": {},
                 "implicit_grants": {}}
    for path, lines in base["skill_size"].items():
        if path in found["skill_size"]:
            out["skill_size"][path] = min(lines, found["skill_size"][path])
    out["untiered"] = sorted(set(base["untiered"]) & set(found["untiered"]))
    for rule in ("static_grants", "maestro_dispatch", "missing_skill_fail_closed",
                 "implicit_grants"):
        for agent_id, value in sorted(base[rule].items()):
            info = found["agents"].get(agent_id)
            if info is not None and not _applies(rule, info):
                out[rule][agent_id] = value
                continue
            now = found[rule].get(agent_id)
            if not now:
                continue
            if rule in FILE_PROBLEM_RULES:
                kept = {f: sorted(set(probs) & set(now.get(f, [])))
                        for f, probs in sorted(value.items())}
                kept = {f: p for f, p in kept.items() if p}
            else:
                kept = sorted(set(value) & set(now))
            if kept:
                out[rule][agent_id] = kept
    return out


def dump(data: dict) -> str:
    ordered: dict = {"_comment": [
        "Ratchet baseline for tests/validate-harness-rules.py; rules in",
        "docs/harness-authoring-rules.md. Entries may only be removed or lowered",
        "(run --prune after a fix). Never add an entry to make the gate pass.",
        "A new rule's legacy debt is seeded once, in the commit that adds the rule.",
    ]}
    ordered["skill_size"] = dict(sorted(data["skill_size"].items()))
    ordered["untiered"] = sorted(data["untiered"])
    ordered["static_grants"] = {
        a: {f: sorted(p) for f, p in sorted(files.items())}
        for a, files in sorted(data["static_grants"].items())}
    ordered["maestro_dispatch"] = {a: sorted(p) for a, p in
                                   sorted(data["maestro_dispatch"].items())}
    ordered["missing_skill_fail_closed"] = {
        a: sorted(f) for a, f in sorted(data["missing_skill_fail_closed"].items())}
    ordered["implicit_grants"] = {
        a: {f: sorted(p) for f, p in sorted(files.items())}
        for a, files in sorted(data["implicit_grants"].items())}
    return json.dumps(ordered, indent=2) + "\n"


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--prune", action="store_true")
    ap.add_argument("--report", action="store_true")
    args = ap.parse_args()
    found = collect()
    base = load_baseline()
    if args.report:
        for rule in RULES:
            print(f"{rule}: {len(found[rule])} current, {len(base[rule])} baselined")
        print(f"generator_base (never baselined): {len(found['generator_base'])} current")
        print(f"parse errors (never baselined): {len(found['errors'])}")
        return 0
    if args.prune:
        if found["errors"]:
            print("FAIL: fix the HR-PARSE and HR-PROFILE errors before pruning:", file=sys.stderr)
            for e in found["errors"]:
                print(f"  {e}", file=sys.stderr)
            return 1
        BASELINE.write_text(dump(prune(found, base)), encoding="utf-8", newline="\n")
        print(f"OK: pruned {BASELINE.relative_to(REPO)}")
        return 0
    errors = compare(found, base)
    if (problem := doc_block_problem()) is not None:
        errors.append(f"HR-PROFILE {problem}")
    errors += rule_sync_problems() + rule_link_problems()
    if errors:
        print("FAIL: harness rules (docs/harness-authoring-rules.md)", file=sys.stderr)
        for e in errors:
            print(f"  {e}", file=sys.stderr)
        return 1
    debt = sum(len(found[k]) for k in RULES)
    print(f"OK: harness rules hold; {debt} baselined item(s) of legacy debt remain "
          "(--report for counts)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
