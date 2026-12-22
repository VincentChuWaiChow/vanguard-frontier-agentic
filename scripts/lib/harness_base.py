"""The common harness base every board generator and gate extends.

catalog/harness-profiles.json is the single source of per-harness facts: adapter file and
format, read-only grant, forbidden keys, skill export and the evidence behind each. A
harness entry extends ``base`` and may ``extends`` one other harness (shallow, key by key;
``adapter`` and ``facts`` are never inherited: an adapter is one file, and evidence belongs
to the surface it was gathered on). This module resolves those profiles and renders a
static-review adapter for each harness, so a generator supplies only what is its own: the
agent's id, name, summary and body.

Consumers: tests/validate-harness-rules.py (the gate), scripts/export-marketplace-agents.mjs
(resolves the same JSON) and every board generator under scripts/ that writes adapters.

Only a ``static-review`` agent gets the profile's read-only grant by default. A board may
ask, per harness, for named capabilities the profile defines (``grant.capabilities``): a
static-review agent only for read-only ones (tools inside ``read_only_allowlist``), any other
tier for any of them except the edit capability that marks a writer (``workspace_writer.marks``,
which only a writer names), which also writes the profile's read-only grant on that harness. That
keeps an explicit list on a harness where an omitted one grants every tool (Copilot). A
harness the board names nothing for leaves a runtime agent without a grant. Where that
harness's grant is a tool list, the gate fails the omission (HR-GRANT-RUNTIME; the omissions
that predate it are baselined). What a runtime grant holds is a review item, never a literal
a generator spells (HR-BASE).
"""
from __future__ import annotations

import json
import re
import tomllib
from dataclasses import dataclass, field
from types import MappingProxyType
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
PROFILES_PATH = REPO / "catalog" / "harness-profiles.json"


NOT_INHERITED = ("adapter", "facts", "extends")


class ProfileError(ValueError):
    """catalog/harness-profiles.json is inconsistent."""


def y(s: str) -> str:
    """Quote as a single-line double-quoted scalar (YAML, TOML and JSON safe)."""
    return json.dumps(s, ensure_ascii=False)


# Fields each part of a resolved profile must carry, so a consumer never meets a KeyError.
# schemas/harness-profiles.schema.json states the same requirements; this is the check that
# runs at import, before any gate or generator reads a profile.
ADAPTER_REQUIRES = ("file", "format", "variant_keys", "export_dir", "export_ext")
GRANT_REQUIRES = {
    "tool_list": ("field", "style", "read_only_allowlist", "static_review"),
    "bool_true": ("field",),
    "toml_feature_false": ("field",),
}
SKILL_EXPORT_REQUIRES = {"shipped": ("dir",), "not-implemented": ("native_dir", "notice")}
# How an exported agent is told where its bundled skills are. "skill": the agent lists each
# one in `resources` as skill://<dir>/<name>/SKILL.md (Kiro custom agents load skills only so).
RESOURCE_SCHEMES = ("skill",)
BASE_REQUIRES = ("missing_skill_sentence", "maestro_plan_sentence", "forbidden_keys")
STATIC = "static-review"
# A local workspace writer edits files and runs a restricted test command in an authorized
# workspace. It declares the only agent tier that may hold a mutation grant; the harness
# profile's workspace_writer fact decides where it may ship (docs/execution-tiers.md).
WRITER_TIER = "mutating-runtime"
WRITER_STATUSES = ("supported", "unsupported")
# Required keys whose value is a list of names; every other required key is a non-empty string.
LIST_KEYS = frozenset({"variant_keys", "read_only_allowlist", "static_review", "forbidden_keys",
                       "wildcards", "server_groups"})
# grant.wildcards is optional, so profiles written before it keep loading (a required schema
# field is a major release, docs/release-versioning.md). Without it a tool_list grant counts
# only `*` as a wildcard, the one selector every tool-list harness here documents or refuses.
DEFAULT_WILDCARDS = ("*",)


def wildcards(grant: dict) -> tuple[str, ...]:
    """The selectors a tool_list grant records as granting every tool of a kind."""
    return tuple(grant.get("wildcards", DEFAULT_WILDCARDS))


# grant.server_groups holds the documented selectors for every tool of ONE named server, as
# templates with a {server} placeholder (mcp__{server}__*). A server name holds no `*`.
SERVER = "{server}"
# grant.mcp_tool names one tool of one MCP server ("mcp__{server}__{tool}"). The names a board
# passes are kept to characters every tool-list harness here keeps as written: Gemini CLI
# turns others into underscores, cuts a name over 63 characters, and its docs warn against
# underscores in server names (fact mcp-tool-name).
TOOL = "{tool}"
MCP_SERVER_NAME = re.compile(r"^[a-z][a-z0-9-]*$")
MCP_TOOL_NAME = re.compile(r"^[A-Za-z][A-Za-z0-9_-]*$")
MCP_NAME_MAX = 63
# A server named mcp is refused everywhere: Gemini CLI adds its mcp_ prefix only to a name that
# lacks it (so mcp_{server}_{tool} would not be the real name), and Kiro reserves @mcp.
RESERVED_MCP_SERVERS = frozenset({"mcp"})


def reserved_servers(grant: dict) -> frozenset:
    """Server names that would make a rendered MCP tool read as one of the harness's own: the
    profile's reserved_servers, mcp, and the namespace of every name the grant lists
    (execute/runInTerminal gives execute, @builtin gives builtin)."""
    names = list(grant.get("static_review", ())) + list(grant.get("read_only_allowlist", ()))
    names += list(wildcards(grant)) if grant.get("check") == "tool_list" else []
    for tools in grant.get("capabilities", {}).values():
        names += tools
    spaces = {n.lstrip("@").split("/")[0].lower() for n in names}
    return frozenset(spaces | set(grant.get("reserved_servers", ())) | RESERVED_MCP_SERVERS)


def mcp_tool_name(grant: dict, server: str, tool: str) -> str:
    """The harness's name for one MCP tool, from its profile's mcp_tool template."""
    return grant["mcp_tool"].replace(SERVER, server).replace(TOOL, tool)


def server_group_patterns(grant: dict) -> tuple[re.Pattern, ...]:
    return tuple(re.compile(re.escape(t).replace(re.escape(SERVER), r"[^*]+"))
                 for t in grant.get("server_groups", ()))


def is_wildcard(grant: dict, name: str) -> bool:
    """True when a tool_list name selects more than named tools: a recorded wildcard, or any
    name with `*` that is not one documented server's group. Fails closed on unknown globs."""
    if name in wildcards(grant):
        return True
    return "*" in name and not any(p.fullmatch(name) for p in server_group_patterns(grant))
# The grant checks each adapter format's renderer can draw.
FORMAT_CHECKS = {"markdown": ("tool_list", "bool_true"), "json": ("tool_list",),
                 "toml": ("toml_feature_false",)}
# The file suffix each adapter format is written to (adapter file and export extension).
FORMAT_SUFFIX = {"markdown": ".md", "json": ".json", "toml": ".toml"}
# Harnesses a consumer names directly: the gate reads claude-code's dispatch tools, and the
# exporter's composite `kiro` platform writes both Kiro adapters.
REQUIRED_HARNESSES = ("claude-code", "kiro-ide", "kiro-cli")
# forbidden_keys_exempt drops the base ban; only a harness that documents that agent-file
# session settings cannot widen the parent may claim it, and the fact must say so.
EXEMPT_FACT = "parent-settings"
TOML_FEATURE = re.compile(r"^([a-z_]+)\.([a-z_]+)$")
CAPABILITY = re.compile(r"^[a-z][a-z0-9-]*$")


def toml_feature(field: str) -> tuple[str, str]:
    """``features.shell_tool`` -> (``features``, ``shell_tool``): one table, one key."""
    match = TOML_FEATURE.match(field)
    if match is None:
        raise ProfileError(f"toml_feature_false field {field!r} must be <table>.<key>")
    return match.group(1), match.group(2)


def _require(name: str, part: str, data: object, keys) -> None:
    if not isinstance(data, dict):
        raise ProfileError(f"{name}: {part} must be an object")
    missing = [k for k in keys if k not in data]
    if missing:
        raise ProfileError(f"{name}: {part} is missing {', '.join(missing)}")
    for k in keys:
        value = data[k]
        ok = (isinstance(value, list) and all(isinstance(i, str) and i for i in value)
              if k in LIST_KEYS else isinstance(value, str) and value != "")
        if not ok:
            kind = "a list of names" if k in LIST_KEYS else "a non-empty string"
            raise ProfileError(f"{name}: {part}.{k} must be {kind}")


def _check(name: str, merged: dict) -> None:
    _require(name, "adapter", merged.get("adapter"), ADAPTER_REQUIRES)
    grant, export = merged.get("grant"), merged.get("skill_export")
    _require(name, "grant", grant, ("check",))
    if grant["check"] not in GRANT_REQUIRES:
        raise ProfileError(f"{name}: unknown grant check {grant['check']!r}")
    _require(name, f"grant ({grant['check']})", grant, GRANT_REQUIRES[grant["check"]])
    fmt = merged["adapter"]["format"]
    for key in ("file", "export_ext"):
        if not merged["adapter"][key].endswith(FORMAT_SUFFIX.get(fmt, "\0")):
            raise ProfileError(f"{name}: a {fmt!r} adapter's {key} must end in "
                               f"{FORMAT_SUFFIX.get(fmt)!r}")
    if grant["check"] not in FORMAT_CHECKS.get(fmt, ()):
        raise ProfileError(f"{name}: a {fmt!r} adapter cannot render a {grant['check']} grant")
    if name in _CLASSES and fmt != "markdown":
        raise ProfileError(f"{name}: its renderer writes markdown, not {fmt!r}")
    if grant["check"] == "toml_feature_false":
        toml_feature(grant["field"])
    if "static_review" in grant and not grant["static_review"]:
        raise ProfileError(f"{name}: static_review grant is empty")
    allow = grant.get("read_only_allowlist")
    if allow is not None and not set(grant["static_review"]) <= set(allow):
        raise ProfileError(f"{name}: static_review grant {grant['static_review']} is not "
                           f"within {allow}")
    for opt in ("wildcards", "server_groups"):
        if opt in grant:
            if grant["check"] != "tool_list":
                raise ProfileError(f"{name}: only a tool_list grant can name {opt}")
            _require(name, f"grant ({grant['check']})", grant, (opt,))
    if "reserved_servers" in grant:
        reserved = grant["reserved_servers"]
        if grant["check"] != "tool_list":
            raise ProfileError(f"{name}: only a tool_list grant can name reserved_servers")
        if not isinstance(reserved, list) or not all(
                isinstance(r, str) and MCP_SERVER_NAME.match(r) for r in reserved):
            raise ProfileError(f"{name}: reserved_servers must be a list of lowercase slugs")
    if "mcp_tool" in grant:
        template = grant["mcp_tool"]
        if grant["check"] != "tool_list":
            raise ProfileError(f"{name}: only a tool_list grant can name mcp_tool")
        if (not isinstance(template, str) or template.count(SERVER) != 1
                or template.count(TOOL) != 1 or "*" in template
                or template.index(SERVER) > template.index(TOOL)):
            raise ProfileError(f"{name}: mcp_tool template {template!r} names {SERVER} and "
                               f"then {TOOL}, once each, and no `*`")
    for template in grant.get("server_groups", ()):
        rest = template.replace(SERVER, "")
        if template.count(SERVER) != 1 or "*" in rest[:-1]:
            raise ProfileError(f"{name}: server_groups template {template!r} names {SERVER} "
                               f"once and at most one trailing `*`")
    wild = set(wildcards(grant)) if grant["check"] == "tool_list" else set()
    if wild & set(allow or ()):
        raise ProfileError(f"{name}: wildcards {sorted(wild & set(allow))} are in the "
                           f"read-only allowlist")
    caps = grant.get("capabilities", {})
    if caps and grant["check"] != "tool_list":
        raise ProfileError(f"{name}: only a tool_list grant can name capabilities")
    for cap, tools in caps.items():
        if not CAPABILITY.match(cap) or not isinstance(tools, list) or not tools or not all(
                isinstance(t, str) and t for t in tools):
            raise ProfileError(f"{name}: capability {cap!r} must be a slug naming a "
                               f"non-empty list of tools")
        if set(tools) & set(grant["static_review"]):
            raise ProfileError(f"{name}: capability {cap!r} repeats the static_review grant")
        if set(tools) & wild:
            raise ProfileError(f"{name}: capability {cap!r} names a wildcard")
    if merged.get("forbidden_keys_exempt") and not any(
            isinstance(f, dict) and f.get("id") == EXEMPT_FACT and f.get("status") == "documented"
            for f in merged["facts"]):
        raise ProfileError(f"{name}: forbidden_keys_exempt needs a documented "
                           f"{EXEMPT_FACT!r} fact")
    writer = merged.get("workspace_writer")
    _require(name, "workspace_writer", writer, ("status", "reason"))
    if writer["status"] not in WRITER_STATUSES:
        raise ProfileError(f"{name}: unknown workspace_writer status {writer['status']!r}")
    wcaps = writer.get("capabilities")
    if writer["status"] == "supported":
        if not isinstance(wcaps, list) or not wcaps or not set(wcaps) <= set(caps):
            raise ProfileError(f"{name}: a supported workspace_writer names a non-empty list "
                               f"of capabilities its grant defines")
        if any(set(caps[c]) <= set(grant["read_only_allowlist"]) for c in wcaps):
            raise ProfileError(f"{name}: a workspace_writer capability must not be read-only")
        if writer.get("marks") not in wcaps:
            raise ProfileError(f"{name}: workspace_writer.marks names one of its capabilities")
    elif wcaps is not None or "marks" in writer:
        raise ProfileError(f"{name}: an unsupported workspace_writer names no capabilities")
    _require(name, "skill_export", export, ("status",))
    if export["status"] not in SKILL_EXPORT_REQUIRES:
        raise ProfileError(f"{name}: unknown skill_export status {export['status']!r}")
    _require(name, f"skill_export ({export['status']})", export,
             SKILL_EXPORT_REQUIRES[export["status"]])
    scheme = export.get("resource_scheme")
    if scheme is not None and (export["status"] != "shipped" or scheme not in RESOURCE_SCHEMES):
        raise ProfileError(f"{name}: skill_export.resource_scheme must be one of "
                           f"{RESOURCE_SCHEMES} on a shipped export")


def _resolve(base: dict, harnesses: dict) -> dict:
    resolved = {}
    for name, own in harnesses.items():
        merged: dict = {}
        parent = own.get("extends")
        if parent is not None:
            if parent not in harnesses or "extends" in harnesses[parent]:
                raise ProfileError(f"{name}: extends must name a harness that extends nothing")
            merged.update({k: v for k, v in harnesses[parent].items() if k not in NOT_INHERITED})
        merged.update(own)
        merged["name"] = name
        keys = [] if merged.get("forbidden_keys_exempt") else base["forbidden_keys"]
        merged["forbidden_keys"] = list(dict.fromkeys([*keys, *merged.get("forbidden_keys", [])]))
        merged.setdefault("forbidden_unless_false", [])
        merged.setdefault("dispatch_tools", [])
        merged.setdefault("facts", [])
        _check(name, merged)
        resolved[name] = merged
    missing = [h for h in REQUIRED_HARNESSES if h not in resolved]
    if missing:
        raise ProfileError(f"missing harness {', '.join(missing)}, which a consumer names")
    files = [h["adapter"]["file"] for h in resolved.values()]
    keys = [k for h in resolved.values() for k in h["adapter"]["variant_keys"]]
    if len(files) != len(set(files)) or len(keys) != len(set(keys)):
        raise ProfileError("adapter files and variant keys must be unique across harnesses")
    return resolved


def load_profiles(path: Path = PROFILES_PATH) -> tuple[dict, dict]:
    """Return (base, resolved harness profiles keyed by harness name)."""
    try:
        raw = json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        raise ProfileError(f"not valid JSON: {exc}") from exc
    if not isinstance(raw, dict) or not isinstance(raw.get("harnesses"), dict):
        raise ProfileError("the file must hold a base and a harnesses object")
    _require("catalog/harness-profiles.json", "base", raw.get("base"), BASE_REQUIRES)
    try:
        return raw["base"], _resolve(raw["base"], raw["harnesses"])
    except (KeyError, TypeError, AttributeError) as exc:  # a shape the checks above missed
        raise ProfileError(f"does not match schemas/harness-profiles.schema.json ({exc!r})") \
            from exc




def by_file() -> dict[str, dict]:
    return {p["adapter"]["file"]: p for p in PROFILES.values()}


def writer_harnesses() -> list[str]:
    """Harnesses whose profile supports a local workspace writer, in profile order."""
    return [h for h, p in PROFILES.items() if p["workspace_writer"]["status"] == "supported"]


def tool_list_harnesses(harnesses) -> list[str]:
    """Those of ``harnesses`` whose grant is a tool list: where a runtime agent names one
    explicitly (HR-GRANT-RUNTIME), in the order given."""
    return [h for h in harnesses if PROFILES[h]["grant"]["check"] == "tool_list"]


def harness_variants(prefix: str, harnesses: list[str]) -> dict[str, str]:
    """metadata.json ``harness_variants`` for an agent rooted at ``prefix``."""
    return {h: f"{prefix}/harnesses/{PROFILES[h]['adapter']['file']}" for h in harnesses}


@dataclass(frozen=True)
class AgentSpec:
    """What a board supplies; everything else comes from the harness profile."""

    id: str
    name: str
    summary: str
    body: str
    tier: str = STATIC
    # harness -> capability names from that harness's grant.capabilities, e.g.
    # {"copilot": ("web-fetch",)}. Never tool names: those live in the profile.
    grants: dict = field(default_factory=dict)
    # A local workspace writer. Only a writer may name the workspace_writer ``marks``
    # capability (the edit tools), and a writer names every workspace_writer capability on
    # each harness it ships to, all of them supported.
    writer: bool = False
    # MCP server -> tool names the agent may call on every harness it is granted on, rendered
    # through each profile's grant.mcp_tool, e.g. {"atlassian": ("getJiraIssue",)}. Never a
    # server group or `*`: an explicit list names each tool.
    mcp_tools: dict = field(default_factory=dict)

    def __post_init__(self):
        object.__setattr__(self, "grants", MappingProxyType(
            {h: tuple(caps) for h, caps in self.grants.items()}))
        object.__setattr__(self, "mcp_tools", MappingProxyType(
            {s: tuple(tools) for s, tools in self.mcp_tools.items()}))
        if self.mcp_tools and self.tier == STATIC:
            raise ProfileError(f"{self.id}: a static-review agent takes no MCP tool; its grant "
                               f"is the read-only allowlist")
        for server, tools in self.mcp_tools.items():
            if not MCP_SERVER_NAME.match(server):
                raise ProfileError(f"{self.id}: MCP server name {server!r} must be a slug")
            if not tools or len(set(tools)) != len(tools) or not all(
                    isinstance(t, str) and MCP_TOOL_NAME.match(t) for t in tools):
                raise ProfileError(f"{self.id}: MCP tools of {server!r} must be distinct "
                                   f"names of letters, digits, `_` and `-`")
        for harness, caps in self.grants.items():
            if harness not in PROFILES:
                raise ProfileError(f"{self.id}: grants names unknown harness {harness!r}")
            grant = PROFILES[harness]["grant"]
            defined = grant.get("capabilities", {})
            for cap in caps:
                if cap not in defined:
                    raise ProfileError(f"{self.id}: {harness} defines no capability {cap!r}")
                if self.tier == STATIC and not set(defined[cap]) <= set(
                        grant["read_only_allowlist"]):
                    raise ProfileError(f"{self.id}: a static-review agent may not ask for "
                                       f"{harness} capability {cap!r}, which is not read-only")
            writer_profile = PROFILES[harness]["workspace_writer"]
            write_caps = set(writer_profile.get("capabilities", ()))
            # Only the marking capability (the edit tools HR-WRITE reads as a writer) is
            # writer-only. A runtime agent may name the shell its tier needs; a static-review
            # agent cannot, because the shell is outside the read-only allowlist.
            mark = writer_profile.get("marks")
            if not self.writer and mark in caps:
                raise ProfileError(f"{self.id}: only a writer may ask for {harness} "
                                   f"capability {mark!r}")
            if self.writer and not write_caps <= set(caps):
                raise ProfileError(f"{self.id}: a writer names every {harness} "
                                   f"workspace_writer capability {sorted(write_caps)}")
        # MCP tools render on every tool-list harness the board granted, so each needs the
        # template, and no rendered name may be one Gemini CLI would cut.
        for harness in self.grants if self.mcp_tools else ():
            grant = PROFILES[harness]["grant"]
            if grant["check"] != "tool_list":
                continue
            if "mcp_tool" not in grant:
                raise ProfileError(f"{self.id}: {harness} names no MCP tool template "
                                   f"(grant.mcp_tool)")
            clash = sorted(set(self.mcp_tools) & reserved_servers(grant))
            if clash:
                raise ProfileError(f"{self.id}: MCP server names {clash} are {harness} "
                                   f"built-in tool names; rename the server")
            long = [n for server, tools in self.mcp_tools.items()
                    for n in (mcp_tool_name(grant, server, t) for t in tools)
                    if len(n) > MCP_NAME_MAX]
            if long:
                raise ProfileError(f"{self.id}: {harness} MCP tool names over "
                                   f"{MCP_NAME_MAX} characters: {long}")
        if self.writer:
            if self.tier != WRITER_TIER:
                raise ProfileError(f"{self.id}: a writer declares {WRITER_TIER!r}, not "
                                   f"{self.tier!r}")
            if not self.grants:
                raise ProfileError(f"{self.id}: a writer names its grant on every harness "
                                   f"it ships to")
            for harness in self.grants:
                if PROFILES[harness]["workspace_writer"]["status"] != "supported":
                    raise ProfileError(f"{self.id}: {harness} does not support a workspace "
                                       f"writer: {PROFILES[harness]['workspace_writer']['reason']}")


class HarnessAdapter:
    """Base renderer: one static-review adapter per harness, grant taken from the profile."""

    def __init__(self, harness: str):
        self.harness = harness
        self.profile = PROFILES[harness]
        self.grant = self.profile["grant"]

    @property
    def file(self) -> str:
        return self.profile["adapter"]["file"]

    def render(self, spec: AgentSpec, **board) -> str:
        raise NotImplementedError

    def check_writer(self, spec: AgentSpec) -> None:
        """Fail closed: a writer renders only where it named its grant (so the harness is a
        supported one); an omitted grant would inherit every tool."""
        if spec.writer and self.harness not in spec.grants:
            writer = self.profile["workspace_writer"]
            raise ProfileError(f"{spec.id}: no {self.harness} writer adapter "
                               f"({writer['status']}: {writer['reason']})")

    def granted(self, spec: AgentSpec) -> bool:
        """The grant is written for a static-review agent, or where the board named one."""
        return spec.tier == STATIC or self.harness in spec.grants

    def tools(self, spec: AgentSpec) -> list[str]:
        """The read-only grant plus the capabilities the board asked for, in that order."""
        out = list(self.grant["static_review"])
        for cap in spec.grants.get(self.harness, ()):
            out += [t for t in self.grant["capabilities"][cap] if t not in out]
        # MCP tools only where the board granted this harness: AgentSpec checked the template
        # and the name lengths there, and nowhere else.
        for server, tools in (spec.mcp_tools.items() if self.harness in spec.grants else ()):
            out += [n for n in (mcp_tool_name(self.grant, server, t) for t in tools)
                    if n not in out]
        return out


class MarkdownAdapter(HarnessAdapter):
    """YAML frontmatter plus body. Subclasses change the head or tail, never the grant."""

    def head(self, spec: AgentSpec) -> list[str]:
        return [f"name: {y(spec.name)}", f"description: {y(spec.summary)}"]

    def grant_lines(self, spec: AgentSpec) -> list[str]:
        g = self.grant
        if g["check"] == "bool_true":
            return [f"{g['field']}: true"]
        tools = self.tools(spec)
        if g["style"] == "csv":
            return [f"{g['field']}: {y(', '.join(tools))}"]
        return [f"{g['field']}:", *(f"  - {y(t)}" for t in tools)]

    def tail(self) -> list[str]:
        return []

    def render(self, spec: AgentSpec, **board) -> str:
        self.check_writer(spec)
        grant = self.grant_lines(spec) if self.granted(spec) else []
        front = "\n".join([*self.head(spec), *grant, *self.tail()])
        return f"---\n{front}\n---\n\n{spec.body}\n"


class GeminiAdapter(MarkdownAdapter):
    # Gemini CLI requires `name` to be a slug; the readable name moves to display_name.
    def head(self, spec: AgentSpec) -> list[str]:
        return [f"name: {y(spec.id)}", f"display_name: {y(spec.name)}",
                f"description: {y(spec.summary)}", 'kind: "local"']


class CopilotAdapter(MarkdownAdapter):
    # Copilot's frontmatter order: description first.
    def head(self, spec: AgentSpec) -> list[str]:
        return [f"description: {y(spec.summary)}", f"name: {y(spec.name)}"]

    def tail(self) -> list[str]:
        return ["disable-model-invocation: false", "user-invocable: true"]


class JsonAdapter(HarnessAdapter):
    def render(self, spec: AgentSpec, *, name: str | None = None, **board) -> str:
        """``name`` is the agent name the harness shows; it defaults to the id. A board that
        names its agents by display name passes it here, never through ``spec.id``."""
        self.check_writer(spec)
        obj = {"name": spec.id if name is None else name, "description": spec.summary,
               "prompt": spec.body}
        if self.granted(spec):
            obj[self.grant["field"]] = self.tools(spec)
        return json.dumps(obj, indent=2, ensure_ascii=False) + "\n"


class CodexAdapter(HarnessAdapter):
    """TOML agent. The board passes developer_instructions and any extra tables."""

    def render(self, spec: AgentSpec, *, instructions: str, tables: list[str] = (),
               name: str | None = None, description: str | None = None, **board) -> str:
        """``name`` defaults to the id with underscores and ``description`` to the summary;
        a board whose Codex agents carry other names or descriptions passes them here."""
        self.check_writer(spec)
        table, key = toml_feature(self.grant["field"])
        if spec.grants.get(self.harness):
            raise ProfileError(f"{spec.id}: {self.harness} names no capabilities")
        # Escape for a multi-line basic string: a backslash starts an escape and three
        # quotes end the string, so each is written escaped and parses back to itself.
        escaped = instructions.replace("\\", "\\\\").replace('"""', '""\\"')
        lines = [
            f"name = {y(spec.id.replace('-', '_') if name is None else name)}",
            f"description = {y(spec.summary if description is None else description)}",
            "",
            'developer_instructions = """',
            escaped,
            '"""',
            *(["", f"[{table}]", f"{key} = false"] if self.granted(spec) else []),
            *(line for t in tables for line in ("", *t.split("\n"))),
        ]
        text = "\n".join(lines) + "\n"
        # The newline before the closing delimiter is part of the value. Parse it back
        # and fail closed unless it round-trips (HR-TOML).
        try:
            parsed = tomllib.loads(text)["developer_instructions"]
        except tomllib.TOMLDecodeError as exc:
            raise ProfileError(f"{spec.id}: codex adapter does not parse: {exc}") from exc
        if parsed != instructions + "\n":
            raise ProfileError(f"{spec.id}: codex developer_instructions does not round-trip")
        return text


_CLASSES = {"gemini": GeminiAdapter, "copilot": CopilotAdapter}
_BY_FORMAT = {"markdown": MarkdownAdapter, "json": JsonAdapter, "toml": CodexAdapter}

# Loaded at import, after the renderers, so _check can see which harness has its own class.
BASE, PROFILES = load_profiles()
MISSING_SKILL_SENTENCE = BASE["missing_skill_sentence"]
MAESTRO_PLAN_SENTENCE = BASE["maestro_plan_sentence"]


def adapter(harness: str) -> HarnessAdapter:
    cls = _CLASSES.get(harness) or _BY_FORMAT[PROFILES[harness]["adapter"]["format"]]
    return cls(harness)


# ---------------------------------------------------------------------------------------
# Generated documentation: docs/harness-authoring-rules.md carries this block between the
# markers, written by scripts/harness-profiles-doc.py and checked by the harness-rules gate.
DOC_PATH = REPO / "docs" / "harness-authoring-rules.md"
DOC_BEGIN = "<!-- harness-profiles:begin (generated by scripts/harness-profiles-doc.py; do not edit) -->"
DOC_END = "<!-- harness-profiles:end -->"


def _code(items) -> str:
    return ", ".join(f"`{i}`" for i in items) if items else "none"


def _grant_cell(grant: dict) -> str:
    check, field = grant["check"], grant["field"]
    if check == "bool_true":
        return f"`{field}: true`"
    if check == "toml_feature_false":
        table, key = toml_feature(field)
        return f"`[{table}] {key} = false`"
    text = f"`{field}`: {_code(grant['static_review'])}"
    extra = [t for t in grant["read_only_allowlist"] if t not in grant["static_review"]]
    text = f"{text}; also allowed: {_code(extra)}" if extra else text
    text += f"; never a wildcard: {_code(wildcards(grant))} or any other `*` name"
    if grant.get("server_groups"):
        text += f" except one server's group {_code(grant['server_groups'])}"
    caps = grant.get("capabilities", {})
    if caps:
        text += "; capabilities a board may name: " + ", ".join(
            f"`{c}` ({_code(t)})" for c, t in caps.items())
    return text


def _keys_cell(p: dict) -> str:
    keys = _code(p["forbidden_keys"])
    if p.get("forbidden_keys_exempt"):
        keys = "exempt from the base list (session settings come from the parent)" + (
            f"; {_code(p['forbidden_keys'])}" if p["forbidden_keys"] else "")
    if p["forbidden_unless_false"]:
        keys += f"; {_code(p['forbidden_unless_false'])} unless `false`"
    return keys


def _skill_cell(export: dict) -> str:
    if export["status"] == "shipped":
        wired = (f"; agents list them as `{export['resource_scheme']}://` resources"
                 if export.get("resource_scheme") else "")
        return f"shipped to `{export['dir']}`{wired}"
    return f"not implemented (native: `{export['native_dir']}`)"


def _writer_cell(writer: dict) -> str:
    if writer["status"] == "supported":
        return f"supported; a writer names {_code(writer['capabilities'])}"
    return "unsupported: no writer adapter is generated or exported"


def profiles_markdown(profiles: dict | None = None) -> str:
    """The generated block, markers included."""
    profiles = PROFILES if profiles is None else profiles
    header = "| Harness | Adapter | Static-review grant | Forbidden keys | Skill export | Workspace writer |"
    rows = [header, "|---|---|---|---|---|---|"]
    unverified = []
    for name, p in profiles.items():
        keys = _keys_cell(p)
        label = f"{name} (extends {p['extends']})" if p.get("extends") else name
        rows.append(f"| {label} | `{p['adapter']['file']}` | {_grant_cell(p['grant'])} | "
                    f"{keys} | {_skill_cell(p['skill_export'])} | "
                    f"{_writer_cell(p['workspace_writer'])} |")
        unverified += [f"- **{name}** `{f['id']}`: {f['claim']} ([source]({f['source']}))"
                       for f in p["facts"] if f["status"] == "unverified"]
    return "\n".join([DOC_BEGIN, "", *rows, "",
                      "Unverified, each needing a live install to settle:", "",
                      *unverified, "", DOC_END])


def block_span(text: str) -> tuple[int, int] | None:
    """(start, end) of the one generated block, or None unless exactly one, in order."""
    if text.count(DOC_BEGIN) != 1 or text.count(DOC_END) != 1:
        return None
    start, end = text.index(DOC_BEGIN), text.index(DOC_END)
    return (start, end + len(DOC_END)) if start < end else None


def doc_block_problem(path: Path = DOC_PATH) -> str | None:
    """None when the generated block in ``path`` is current, else what is wrong."""
    text = path.read_text(encoding="utf-8")
    span = block_span(text)
    if span is None:
        return (f"{path.relative_to(REPO)}: needs exactly one generated harness-profiles "
                "block, begin marker before end marker")
    start, end = span
    if text[start:end] != profiles_markdown():
        return (f"{path.relative_to(REPO)}: harness-profiles block is stale; run "
                "npm run harness-profiles:write")
    return None
