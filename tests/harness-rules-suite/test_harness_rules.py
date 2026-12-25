"""Positive and negative probes for tests/validate-harness-rules.py on a synthetic repo."""

from __future__ import annotations

import importlib.util
import json
import os
import re
import shutil
import subprocess
import tempfile
import tomllib
import unittest
import unittest.mock
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
_spec = importlib.util.spec_from_file_location("vhr", ROOT / "tests" / "validate-harness-rules.py")
VHR = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(VHR)
import harness_base as HB  # noqa: E402  (the gate put scripts/lib on sys.path)

SENTENCE = VHR.MISSING_SKILL_SENTENCE
PLAN = VHR.MAESTRO_PLAN_SENTENCE
FM = '---\nname: "x"\ndescription: "x"\n{}---\n\n# X\n\n{}\n'
GOOD = {
    "claude-code.agent.md": FM.format('tools: "Read, Grep, Glob"\n', SENTENCE),
    "gemini.agent.md": FM.format("tools:\n  - read_file\n  - glob\n", ""),
    "cursor.agent.md": FM.format("readonly: true\n", SENTENCE),
    "kiro-ide.agent.md": FM.format('tools:\n  - "read"\n', SENTENCE),
    "kiro-cli.agent.json": json.dumps({"name": "x", "tools": ["read"], "prompt": SENTENCE}),
    "codex.toml": 'name = "x"\n[features]\nshell_tool = false\n',
    "copilot.agent.md": FM.format('tools:\n  - "read"\n  - "search"\n', ""),
}
KEYS = {"claude-code.agent.md": "claude-code", "gemini.agent.md": "gemini",
        "cursor.agent.md": "cursor", "kiro-ide.agent.md": "kiro-ide",
        "kiro-cli.agent.json": "kiro-cli", "codex.toml": "codex",
        "copilot.agent.md": "copilot"}


def with_plan(files: dict, plan: str = PLAN) -> dict:
    """The same adapters with the maestro dispatch-plan sentence in every body."""
    out = {}
    for fname, text in files.items():
        if fname.endswith(".json"):
            data = json.loads(text)
            data["prompt"] = data.get("prompt", "") + "\n\n" + plan
            out[fname] = json.dumps(data)
        elif fname.endswith(".toml"):
            out[fname] = f"developer_instructions = {json.dumps(plan)}\n" + text
        else:
            out[fname] = text + "\n" + plan + "\n"
    return out


EMPTY = {"skill_size": {}, "untiered": [], "static_grants": {}, "maestro_dispatch": {},
         "missing_skill_fail_closed": {}, "implicit_grants": {}}
PROFILE_FILES = ("catalog/harness-profiles.json", "schemas/harness-profiles.schema.json")


# Every harness ships skills today, so HR-SKILL would never fire on the real profiles. The
# synthetic repo keeps its machinery tested by treating these adapters as exported without
# their skill, as a harness whose profile says "not-implemented" would be.
NO_EXPORT = ("cursor.agent.md", "kiro-ide.agent.md", "kiro-cli.agent.json")


class Synthetic(unittest.TestCase):
    def setUp(self):
        self.repo = Path(tempfile.mkdtemp(prefix="harness-rules-"))
        self.addCleanup(shutil.rmtree, self.repo, ignore_errors=True)
        patcher = unittest.mock.patch.object(VHR, "NO_SKILL_EXPORT", NO_EXPORT)
        patcher.start()
        self.addCleanup(patcher.stop)
        for rel in PROFILE_FILES:
            (self.repo / rel).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(ROOT / rel, self.repo / rel)

    def agent(self, agent_id: str, tier="static-review", skills=("s",), **overrides):
        """A synthetic agent; a maestro also gets an AGENT.md whose body carries the plan."""
        adir = self.repo / "agents" / "p" / agent_id
        shutil.rmtree(adir, ignore_errors=True)
        (adir / "harnesses").mkdir(parents=True)
        files = {**GOOD, **overrides}
        data = {"id": agent_id,
                "harness_variants": {KEYS[f]: f"agents/p/{agent_id}/harnesses/{f}"
                                     for f in files}}
        if tier is not None:
            data["execution_tier"] = tier
        if skills is not None:
            data["companion_skills"] = list(skills)
        (adir / "metadata.json").write_text(json.dumps(data))
        for fname, text in files.items():
            (adir / "harnesses" / fname).write_text(text)
        if agent_id.endswith("-maestro-agent"):
            (adir / "AGENT.md").write_text(f"---\nname: {agent_id}\n---\n\n# P\n\n{PLAN}\n")
        return adir

    def skill(self, rel: str, lines: int):
        path = self.repo / rel / "SKILL.md"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("x\n" * lines)

    def errors(self, base=EMPTY):
        return VHR.compare(VHR.collect(self.repo), base)

    def assertFails(self, needle: str, base=EMPTY):
        errs = self.errors(base)
        self.assertTrue(any(needle in e for e in errs), f"{needle!r} not in {errs}")


class SkillSize(Synthetic):
    def test_compliant_repo_passes(self):
        self.agent("ok-agent")
        self.agent("p-maestro-agent", **with_plan(GOOD))
        self.skill("skills/p/ok", 70)
        self.assertEqual(self.errors(), [])

    def test_limit_is_inclusive_and_every_skill_root_is_covered(self):
        self.skill("skills/p/long", 71)
        self.assertFails("HR-SIZE skills/p/long/SKILL.md")
        self.skill("skills/p/long", 70)
        self.assertEqual(self.errors(), [])
        for root in (".claude/skills/project", "plugins/x/skills/install", "templates/t"):
            with self.subTest(root=root):
                self.skill(root, 71)
                self.assertFails(f"HR-SIZE {root}/SKILL.md")

    def test_baselined_skill_may_shrink_but_not_grow_and_stale_entry_fails(self):
        base = {**EMPTY, "skill_size": {"skills/p/old/SKILL.md": 90}}
        self.skill("skills/p/old", 90)
        self.assertEqual(self.errors(base), [])
        self.skill("skills/p/old", 85)
        self.assertEqual(self.errors(base), [])
        self.skill("skills/p/old", 91)
        self.assertFails("grew", base)
        self.skill("skills/p/old", 60)
        self.assertFails("stale", base)

    def test_symlinks_and_unreadable_skills_fail(self):
        target = self.repo / "elsewhere"
        target.mkdir()
        (target / "SKILL.md").write_text("x\n" * 200)
        (self.repo / "skills" / "p").mkdir(parents=True)
        os.symlink(target, self.repo / "skills" / "p" / "linked")
        self.assertFails("HR-PARSE skills/p/linked: symlink")
        (self.repo / "skills" / "p" / "linked").unlink()
        (self.repo / "skills" / "p" / "bad").mkdir()
        (self.repo / "skills" / "p" / "bad" / "SKILL.md").write_bytes(b"\xff\xfe\n")
        self.assertFails("HR-PARSE skills/p/bad/SKILL.md: unreadable as UTF-8")


class Grants(Synthetic):
    def test_wide_or_missing_grants_fail_for_static_review(self):
        cases = [
            ("claude-code.agent.md", FM.format("", ""), "tools:omitted"),
            ("gemini.agent.md", FM.format("tools:\n  - run_shell_command\n", ""),
             "tool:run_shell_command"),
            ("cursor.agent.md", FM.format('readonly: "true"\n', SENTENCE), "readonly:not-true"),
            ("cursor.agent.md", FM.format("readonly: yes\n", SENTENCE), "readonly:not-true"),
            ("cursor.agent.md", FM.format("readonly: on\n", SENTENCE), "readonly:not-true"),
            ("kiro-ide.agent.md", FM.format('tools:\n  - "*"\n', SENTENCE), "tool:*"),
            ("kiro-cli.agent.json", json.dumps({"tools": ["read", "shell"], "prompt": SENTENCE}),
             "tool:shell"),
            ("codex.toml", 'name = "x"\n', "shell_tool:not-false"),
            ("codex.toml", 'name = "x"\n[features]\nother = true\n', "shell_tool:not-false"),
            ("codex.toml", 'name = "x"\n[features]\nshell_tool = "false"\n',
             "shell_tool:not-false"),
            ("copilot.agent.md", FM.format("", ""), "tools:omitted"),
            ("copilot.agent.md", FM.format('tools:\n  - "read"\n  - "edit"\n', ""), "tool:edit"),
            ("copilot.agent.md", FM.format('tools:\n  - "shell"\n', ""), "tool:shell"),
            ("copilot.agent.md", FM.format('tools:\n  - "Read"\n', ""), "tool:Read"),
            ("copilot.agent.md", FM.format('tools:\n  - "*"\n', ""), "tool:*"),
            ("copilot.agent.md", FM.format('tools:\n  - "read"\nmcp-servers: {}\n', ""),
             "key:mcp-servers"),
            # Copilot CLI's marketplace install loads claude-code adapters, not copilot ones.
            ("claude-code.agent.md", FM.format("tools: Read, Grep\nmcp-servers: {}\n", ""),
             "key:mcp-servers"),
        ]
        for fname, text, code in cases:
            with self.subTest(fname=fname, code=code, text=text):
                self.agent("a-agent", **{fname: text})
                self.assertIn(f"HR-GRANT a-agent/{fname}: {code}: violation not in baseline",
                              self.errors())

    def test_keys_that_widen_reach_fail_even_with_a_read_only_tools_list(self):
        hook = "hooks:\n  PreToolUse:\n    - command: x\n"
        cases = [
            ("claude-code.agent.md", FM.format('tools: "Read"\n' + hook, SENTENCE), "key:hooks"),
            ("claude-code.agent.md", FM.format('tools: "Read"\nmcpServers:\n  - s\n', SENTENCE),
             "key:mcpServers"),
            ("claude-code.agent.md",
             FM.format('tools: "Read"\npermissionMode: bypassPermissions\n', SENTENCE),
             "key:permissionMode"),
            ("gemini.agent.md", FM.format("tools:\n  - read_file\nmcpServers: {}\n", ""),
             "key:mcpServers"),
            ("kiro-ide.agent.md", FM.format("tools:\n  - read\ntoolAliases: {}\n", SENTENCE),
             "key:toolAliases"),
            ("kiro-cli.agent.json", json.dumps({"tools": ["read"], "prompt": SENTENCE,
                                                "hooks": {"agentSpawn": [{"command": "x"}]}}),
             "key:hooks"),
            ("claude-code.agent.md", FM.format('tools: "Read"\nmemory: user\n', SENTENCE),
             "key:memory"),
            ("gemini.agent.md", FM.format("tools:\n  - read_file\nmcp_servers: {}\n", ""),
             "key:mcp_servers"),
            ("kiro-cli.agent.json", json.dumps({"tools": ["read"], "prompt": SENTENCE,
                                                "includeMcpJson": True}),
             "key:includeMcpJson"),
            ("kiro-ide.agent.md", FM.format('tools:\n  - read\nincludePowers: "false"\n',
                                            SENTENCE),
             "key:includePowers"),
            ("kiro-ide.agent.md", FM.format("tools:\n  - read\nincludeMcpJson: true\n", SENTENCE),
             "key:includeMcpJson"),
            ("kiro-cli.agent.json", json.dumps({"tools": ["read"], "prompt": SENTENCE,
                                                "includePowers": "false"}),
             "key:includePowers"),
        ]
        for fname, text, code in cases:
            with self.subTest(fname=fname, code=code):
                self.agent("a-agent", **{fname: text})
                self.assertIn(f"HR-GRANT a-agent/{fname}: {code}: violation not in baseline",
                              self.errors())

    def test_kiro_inclusion_switches_set_to_false_pass(self):
        self.agent("a-agent", **{
            "kiro-cli.agent.json": json.dumps({"tools": ["read"], "prompt": SENTENCE,
                                               "includeMcpJson": False,
                                               "includePowers": False}),
            "kiro-ide.agent.md": FM.format(
                "tools:\n  - read\nincludeMcpJson: false\nincludePowers: false\n", SENTENCE),
        })
        self.assertFalse([e for e in self.errors() if "key:include" in e])

    def test_claude_code_grant_with_bash_write_or_agent_fails(self):
        for tools, code in (('"Read, Bash"', "tool:Bash"), ("\n  - Read\n  - Write", "tool:Write"),
                            ('"Read, Agent"', "tool:Agent"), ('"Read,"', "tools:malformed")):
            with self.subTest(tools=tools):
                self.agent("a-agent", **{"claude-code.agent.md": FM.format(
                    f"tools: {tools}\n", SENTENCE)})
                self.assertFails(f"HR-GRANT a-agent/claude-code.agent.md: {code}")

    def test_non_static_tiers_are_not_grant_checked(self):
        self.agent("live-agent", tier="read-only-runtime",
                   **{"claude-code.agent.md": FM.format('tools: "Read, Bash"\n', SENTENCE)})
        self.assertEqual(self.errors(), [])

    def test_an_agent_without_a_tier_fails_unless_baselined(self):
        self.agent("a-agent", tier=None)
        self.assertFails("HR-TIER a-agent: metadata.json declares no execution_tier")
        self.assertEqual(self.errors({**EMPTY, "untiered": ["a-agent"]}), [])

    def test_a_new_problem_in_a_baselined_file_fails(self):
        self.agent("a-agent", **{"claude-code.agent.md": FM.format('tools: "Read, Bash"\n',
                                                                   SENTENCE)})
        base = {**EMPTY, "static_grants": {"a-agent": {"claude-code.agent.md": ["tool:Bash"]}}}
        self.assertEqual(self.errors(base), [])
        self.agent("a-agent", **{"claude-code.agent.md": FM.format(
            'tools: "Read, Bash, Write"\n', SENTENCE)})
        self.assertFails("tool:Write: violation not in baseline", base)


class Writers(Synthetic):
    """HR-WRITE: an edit tool in a shipped grant makes the agent a local workspace writer."""

    WRITER = FM.format('tools: "Read, Grep, Glob, Edit, Write, Bash"\n', SENTENCE)

    def writer(self, agent_id="w-agent", tier="mutating-runtime", only=True, **files):
        adir = self.agent(agent_id, tier=tier, **{"claude-code.agent.md": self.WRITER, **files})
        if only:
            keep = {"claude-code.agent.md", *files}
            meta = json.loads((adir / "metadata.json").read_text())
            meta["harness_variants"] = {k: v for k, v in meta["harness_variants"].items()
                                        if v.rsplit("/", 1)[-1] in keep}
            (adir / "metadata.json").write_text(json.dumps(meta))
            for f in (adir / "harnesses").iterdir():
                if f.name not in keep:
                    f.unlink()
        return adir

    def test_a_writer_on_its_supported_harness_only_passes(self):
        self.writer()
        self.assertEqual(self.errors(), [])

    def test_a_write_tool_needs_the_writer_tier(self):
        for tier in ("read-only-runtime", "static-review"):
            with self.subTest(tier=tier):
                self.writer(tier=tier)
                self.assertFails("HR-WRITE agents/p/w-agent: a write grant in "
                                 "claude-code.agent.md needs execution_tier 'mutating-runtime'")

    def test_a_writer_ships_nowhere_its_profile_marks_unsupported(self):
        self.writer(only=False)
        self.assertFails("copilot.agent.md: a writer ships no adapter for a harness whose "
                         "profile marks workspace writers unsupported")

    def test_a_writer_holds_every_writer_tool_and_no_forbidden_key(self):
        self.writer(**{"claude-code.agent.md": FM.format('tools: "Read, Edit, Write"\n', "")})
        self.assertFails("a writer names every writer capability; missing Bash")
        self.writer(**{"claude-code.agent.md": FM.format(
            'tools: "Read, Grep, Glob, Edit, Write, Bash"\npermissionMode: "bypassPermissions"\n', "")})
        self.assertFails("claude-code.agent.md: key:permissionMode")

    def test_a_maestro_never_writes(self):
        self.writer("p-maestro-agent", tier="static-review")
        self.assertFails("a maestro never holds a write grant")

    def test_a_shell_without_an_edit_tool_is_not_a_writer(self):
        self.agent("live-agent", tier="read-only-runtime",
                   **{"claude-code.agent.md": FM.format('tools: "Read, Bash"\n', SENTENCE)})
        self.assertFalse([e for e in self.errors() if e.startswith("HR-WRITE")])


class RuntimeGrants(Synthetic):
    """HR-GRANT-RUNTIME: a runtime agent names its tool list wherever the grant is one."""

    OMITTED = {"claude-code.agent.md": FM.format("", SENTENCE),
               "gemini.agent.md": FM.format("", ""),
               "kiro-ide.agent.md": FM.format("", SENTENCE),
               "kiro-cli.agent.json": json.dumps({"name": "x", "prompt": SENTENCE}),
               "copilot.agent.md": FM.format("", "")}
    # Cursor and Codex grant by one switch; both left out here.
    SWITCHLESS = {"cursor.agent.md": FM.format("", SENTENCE), "codex.toml": 'name = "x"\n'}
    DEBT = {"r-agent": {"claude-code.agent.md": ["tools:omitted"]}}

    def implicit(self):
        return VHR.collect(self.repo)["implicit_grants"]

    def runtime_errors(self, base=EMPTY):
        return [e for e in self.errors(base) if e.startswith("HR-GRANT-RUNTIME")]

    def test_the_tool_list_files_are_the_profiles_tool_list_harnesses(self):
        self.assertEqual(sorted(VHR.TOOL_LIST_FILES),
                         sorted(set(self.OMITTED)))

    def test_an_omitted_tool_list_fails_on_every_tool_list_harness(self):
        for tier in ("mutating-runtime", "read-only-runtime"):
            for fname, text in self.OMITTED.items():
                field = VHR.PROFILE_BY_FILE[fname]["grant"]["field"]
                with self.subTest(tier=tier, fname=fname):
                    self.agent("r-agent", tier=tier, **{fname: text})
                    self.assertEqual(self.implicit(), {"r-agent": {fname: [f"{field}:omitted"]}})
                    self.assertIn(f"HR-GRANT-RUNTIME r-agent/{fname}: {field}:omitted: "
                                  "violation not in baseline", self.errors())
            with self.subTest(tier=tier, every_file=True):
                self.agent("r-agent", tier=tier, **self.OMITTED)
                self.assertEqual(sorted(self.implicit()["r-agent"]), sorted(self.OMITTED))

    def test_an_explicit_tool_list_passes(self):
        for tier in ("mutating-runtime", "read-only-runtime"):
            with self.subTest(tier=tier):
                # GOOD names an explicit list on every tool-list harness, in both spellings
                # (a comma string on Claude Code, a YAML or JSON list elsewhere).
                self.agent("r-agent", tier=tier)
                self.assertEqual(self.implicit(), {})
                self.assertEqual(self.errors(), [])
                # What the list holds is a review item: a wide runtime list still passes.
                self.agent("r-agent", tier=tier, **{"claude-code.agent.md": FM.format(
                    'tools: "Read, Grep, Glob, Bash, WebFetch"\n', SENTENCE)})
                self.assertEqual(self.implicit(), {})

    def test_a_malformed_tool_list_fails(self):
        cases = [
            ("claude-code.agent.md", FM.format('tools: "Read,"\n', SENTENCE)),
            ("claude-code.agent.md", FM.format("tools: []\n", SENTENCE)),
            ("claude-code.agent.md", FM.format("tools: 5\n", SENTENCE)),
            ("claude-code.agent.md", FM.format("tools:\n", SENTENCE)),
            ("gemini.agent.md", FM.format("tools:\n  - 1\n", "")),
            ("kiro-ide.agent.md", FM.format('tools:\n  - ""\n', SENTENCE)),
            ("kiro-cli.agent.json", json.dumps({"tools": [""], "prompt": SENTENCE})),
            ("kiro-cli.agent.json", json.dumps({"tools": {"read": True}, "prompt": SENTENCE})),
            ("copilot.agent.md", FM.format("tools: {}\n", "")),
        ]
        for fname, text in cases:
            with self.subTest(fname=fname, text=text):
                self.agent("r-agent", tier="read-only-runtime", **{fname: text})
                self.assertEqual(self.implicit(), {"r-agent": {fname: ["tools:malformed"]}})
                self.assertIn(f"HR-GRANT-RUNTIME r-agent/{fname}: tools:malformed: violation "
                              "not in baseline", self.errors())

    def test_a_wildcard_selector_is_not_an_explicit_list(self):
        cases = [
            ("claude-code.agent.md", FM.format('tools: "*"\n', SENTENCE)),
            ("claude-code.agent.md", FM.format('tools: "Read, mcp__*"\n', SENTENCE)),
            ("gemini.agent.md", FM.format('tools:\n  - read_file\n  - "*"\n', "")),
            ("gemini.agent.md", FM.format('tools:\n  - "mcp_*"\n', "")),
            ("kiro-ide.agent.md", FM.format('tools:\n  - "@builtin"\n', SENTENCE)),
            ("kiro-ide.agent.md", FM.format('tools:\n  - read\n  - "@mcp"\n', SENTENCE)),
            ("kiro-cli.agent.json", json.dumps({"tools": ["*"], "prompt": SENTENCE})),
            ("copilot.agent.md", FM.format('tools:\n  - "*"\n', "")),
        ]
        for tier in ("mutating-runtime", "read-only-runtime"):
            for fname, text in cases:
                with self.subTest(tier=tier, fname=fname, text=text):
                    self.agent("r-agent", tier=tier, **{fname: text})
                    self.assertEqual(self.implicit(), {"r-agent": {fname: ["tools:wildcard"]}})
                    self.assertIn(f"HR-GRANT-RUNTIME r-agent/{fname}: tools:wildcard: "
                                  "violation not in baseline", self.errors())
        # Negative control: a one-server group names its server, and a selector counts only
        # on the harness whose profile records it (Kiro's @builtin is just a name elsewhere).
        for fname, text in [
                ("claude-code.agent.md", FM.format('tools: "Read, mcp__github__*"\n', SENTENCE)),
                ("gemini.agent.md", FM.format('tools:\n  - "mcp_github_*"\n', "")),
                ("kiro-ide.agent.md", FM.format('tools:\n  - read\n  - "@git"\n', SENTENCE)),
                ("copilot.agent.md", FM.format('tools:\n  - read\n  - "@builtin"\n', ""))]:
            with self.subTest(allowed=fname, text=text):
                self.agent("r-agent", tier="read-only-runtime", **{fname: text})
                self.assertEqual(self.implicit(), {})

    def test_any_other_glob_fails_closed_as_a_wildcard(self):
        # An exact deny-list cannot see glob variants; any `*` outside one documented
        # server's group is a wildcard.
        for fname, text in [
                ("claude-code.agent.md", FM.format('tools: "Read, mcp__*__*"\n', SENTENCE)),
                ("claude-code.agent.md", FM.format('tools: "**"\n', SENTENCE)),
                ("gemini.agent.md", FM.format('tools:\n  - "mcp_*_*"\n', "")),
                ("kiro-ide.agent.md", FM.format('tools:\n  - "@builtin/*"\n', SENTENCE)),
                ("kiro-cli.agent.json", json.dumps({"tools": ["@git/read_*"],
                                                    "prompt": SENTENCE})),
                ("copilot.agent.md", FM.format('tools:\n  - read\n  - "execute/*"\n', ""))]:
            with self.subTest(fname=fname, text=text):
                self.agent("r-agent", tier="read-only-runtime", **{fname: text})
                self.assertEqual(self.implicit(), {"r-agent": {fname: ["tools:wildcard"]}})

    def test_a_widening_key_fails_beside_an_explicit_list(self):
        # memory adds Read, Write and Edit past an explicit list (memory-adds-tools); MCP
        # includes add servers' tools. The same keys HR-GRANT forbids a static agent.
        cases = [
            ("claude-code.agent.md",
             FM.format('tools: "Read, Grep"\nmemory: project\n', SENTENCE), "key:memory"),
            ("claude-code.agent.md",
             FM.format('tools: "Read"\npermissionMode: acceptEdits\n', SENTENCE),
             "key:permissionMode"),
            ("kiro-cli.agent.json", json.dumps({"tools": ["read"], "includeMcpJson": True,
                                                "prompt": SENTENCE}), "key:includeMcpJson"),
            ("gemini.agent.md", FM.format("tools:\n  - read_file\nmcpServers: {}\n", ""),
             "key:mcpServers"),
            ("cursor.agent.md", FM.format("mcpServers: {}\n", SENTENCE), "key:mcpServers"),
        ]
        for tier in ("mutating-runtime", "read-only-runtime"):
            for fname, text, code in cases:
                with self.subTest(tier=tier, fname=fname, code=code):
                    self.agent("r-agent", tier=tier, **{fname: text})
                    self.assertEqual(self.implicit(), {"r-agent": {fname: [code]}})
                    self.assertIn(f"HR-GRANT-RUNTIME r-agent/{fname}: {code}: violation not "
                                  "in baseline", self.errors())
        # Negative control: an unless-false key set to false widens nothing.
        self.agent("r-agent", tier="read-only-runtime", **{"kiro-cli.agent.json": json.dumps(
            {"tools": ["read"], "includeMcpJson": False, "prompt": SENTENCE})})
        self.assertEqual(self.implicit(), {})

    def test_every_tool_list_profile_records_its_wildcards(self):
        for fname in VHR.TOOL_LIST_FILES:
            with self.subTest(fname=fname):
                self.assertIn("*", VHR.PROFILE_BY_FILE[fname]["grant"]["wildcards"])

    def test_static_review_and_untiered_agents_are_not_runtime_checked(self):
        # Positive control: the same omissions on a runtime agent are reported.
        self.agent("r-agent", tier="read-only-runtime", **self.OMITTED)
        self.assertIn("r-agent", self.implicit())
        shutil.rmtree(self.repo / "agents" / "p" / "r-agent")
        # static-review: HR-GRANT's job, so it fires and HR-GRANT-RUNTIME does not.
        self.agent("s-agent", tier="static-review", **self.OMITTED)
        self.assertEqual(self.implicit(), {})
        self.assertEqual(self.runtime_errors(), [])
        self.assertIn("HR-GRANT s-agent/claude-code.agent.md: tools:omitted: violation not in "
                      "baseline", self.errors())
        shutil.rmtree(self.repo / "agents" / "p" / "s-agent")
        # Untiered: HR-TIER debt only.
        self.agent("u-agent", tier=None, **self.OMITTED)
        self.assertEqual(self.implicit(), {})
        self.assertEqual(self.errors(), ["HR-TIER u-agent: metadata.json declares no "
                                         "execution_tier"])

    def test_cursor_and_codex_switches_are_not_runtime_checked(self):
        for tier in ("mutating-runtime", "read-only-runtime"):
            with self.subTest(tier=tier):
                self.agent("r-agent", tier=tier, **self.SWITCHLESS)
                self.assertEqual(self.implicit(), {})
                self.assertEqual(self.errors(), [])
                # Positive control: the same agent is checked on a tool-list harness.
                self.agent("r-agent", tier=tier, **self.SWITCHLESS,
                           **{"claude-code.agent.md": self.OMITTED["claude-code.agent.md"]})
                self.assertEqual(self.implicit(),
                                 {"r-agent": {"claude-code.agent.md": ["tools:omitted"]}})

    def test_baselined_debt_passes_and_new_or_stale_debt_fails(self):
        base = {**EMPTY, "implicit_grants": self.DEBT}
        self.agent("r-agent", tier="read-only-runtime",
                   **{"claude-code.agent.md": self.OMITTED["claude-code.agent.md"]})
        self.assertIn("HR-GRANT-RUNTIME r-agent/claude-code.agent.md: tools:omitted: "
                      "violation not in baseline", self.errors())
        self.assertEqual(self.errors(base), [])
        # A new omission in another file of a baselined agent is new debt.
        self.agent("r-agent", tier="read-only-runtime",
                   **{"claude-code.agent.md": self.OMITTED["claude-code.agent.md"],
                      "gemini.agent.md": self.OMITTED["gemini.agent.md"]})
        self.assertEqual(self.errors(base), ["HR-GRANT-RUNTIME r-agent/gemini.agent.md: "
                                             "tools:omitted: violation not in baseline"])
        # Omitted -> malformed is a different problem: new debt plus a stale entry.
        self.agent("r-agent", tier="read-only-runtime",
                   **{"claude-code.agent.md": FM.format('tools: "Read,"\n', SENTENCE)})
        self.assertFails("HR-GRANT-RUNTIME r-agent/claude-code.agent.md: tools:malformed: "
                         "violation not in baseline", base)
        # Fixed: the entry is stale and prune drops it.
        self.agent("r-agent", tier="read-only-runtime")
        self.assertEqual(self.errors(base), ["HR-GRANT-RUNTIME r-agent/claude-code.agent.md: "
                                             "tools:omitted: stale baseline entry; run --prune"])
        self.assertEqual(VHR.prune(VHR.collect(self.repo), base)["implicit_grants"], {})

    def test_prune_keeps_live_debt_and_drops_only_what_is_fixed_or_gone(self):
        base = {**EMPTY, "implicit_grants": {"r-agent": {
            "claude-code.agent.md": ["tools:omitted"], "gemini.agent.md": ["tools:omitted"]}}}
        self.agent("r-agent", tier="mutating-runtime",
                   **{"claude-code.agent.md": self.OMITTED["claude-code.agent.md"],
                      "gemini.agent.md": self.OMITTED["gemini.agent.md"]})
        self.assertEqual(VHR.prune(VHR.collect(self.repo), base)["implicit_grants"],
                         base["implicit_grants"])
        # Gemini fixed: only its entry goes.
        self.agent("r-agent", tier="mutating-runtime",
                   **{"claude-code.agent.md": self.OMITTED["claude-code.agent.md"]})
        self.assertEqual(VHR.prune(VHR.collect(self.repo), base)["implicit_grants"], self.DEBT)
        # Agent gone: stale, and prune drops it.
        shutil.rmtree(self.repo / "agents" / "p" / "r-agent")
        self.assertFails("HR-GRANT-RUNTIME r-agent/claude-code.agent.md: tools:omitted: stale "
                         "baseline entry", {**EMPTY, "implicit_grants": self.DEBT})
        self.assertEqual(VHR.prune(VHR.collect(self.repo), base)["implicit_grants"], {})

    def test_retiering_cannot_launder_runtime_debt(self):
        # _applies() is false for static-review and untiered agents, so prune KEEPS their
        # baselined entry and compare reports that the rule no longer applies.
        base = {**EMPTY, "implicit_grants": self.DEBT,
                "static_grants": {"r-agent": {"claude-code.agent.md": ["tools:omitted"]}},
                "untiered": []}
        for tier in ("static-review", None):
            with self.subTest(tier=tier):
                self.agent("r-agent", tier=tier,
                           **{"claude-code.agent.md": self.OMITTED["claude-code.agent.md"]})
                found = VHR.collect(self.repo)
                self.assertFalse(VHR._applies("implicit_grants", found["agents"]["r-agent"]))
                self.assertEqual(found["implicit_grants"], {})
                self.assertEqual(VHR.prune(found, base)["implicit_grants"], self.DEBT)
                self.assertFails("HR-GRANT-RUNTIME r-agent/claude-code.agent.md: "
                                 "tools:omitted: the rule no longer applies to this agent", base)
        self.agent("r-agent", tier="read-only-runtime",
                   **{"claude-code.agent.md": self.OMITTED["claude-code.agent.md"]})
        self.assertTrue(VHR._applies("implicit_grants",
                                     VHR.collect(self.repo)["agents"]["r-agent"]))

    def test_a_baseline_file_carries_runtime_debt(self):
        # implicit_grants is a baselined rule: load_baseline reads it, and does not reject
        # it as unknown the way it rejects HR-BASE or a retired rule.
        path = self.repo / "baseline.json"
        path.write_text(VHR.dump({**EMPTY, "implicit_grants": self.DEBT}))
        base = VHR.load_baseline(path)
        self.assertEqual(base["unknown"], [])
        self.assertEqual(base["implicit_grants"], self.DEBT)
        self.agent("r-agent", tier="read-only-runtime",
                   **{"claude-code.agent.md": self.OMITTED["claude-code.agent.md"]})
        self.assertEqual(self.errors(base), [])
        path.write_text(VHR.dump(EMPTY))
        self.assertEqual(VHR.load_baseline(path)["implicit_grants"], {})
        self.assertFails("HR-GRANT-RUNTIME r-agent/claude-code.agent.md: tools:omitted: "
                         "violation not in baseline", VHR.load_baseline(path))

    def test_dump_writes_runtime_debt_in_canonical_form(self):
        data = {**EMPTY, "implicit_grants": {"z-agent": {"gemini.agent.md": ["tools:omitted"]},
                                             "a-agent": {"kiro-cli.agent.json": ["tools:omitted"],
                                                         "claude-code.agent.md": ["b", "a"]}}}
        out = json.loads(VHR.dump(data))["implicit_grants"]
        self.assertEqual(list(out), ["a-agent", "z-agent"])
        self.assertEqual(out["a-agent"], {"claude-code.agent.md": ["a", "b"],
                                          "kiro-cli.agent.json": ["tools:omitted"]})


class Resolution(Synthetic):
    def test_adapters_are_read_through_harness_variants_and_a_decoy_fails(self):
        adir = self.agent("a-agent")
        meta = json.loads((adir / "metadata.json").read_text())
        (adir / "shipped.md").write_text(FM.format('tools: "Read, Bash"\n', ""))
        meta["harness_variants"]["claude-code"] = "agents/p/a-agent/shipped.md"
        (adir / "metadata.json").write_text(json.dumps(meta))
        self.assertFails("HR-PARSE agents/p/a-agent: harness_variants['claude-code'] is "
                         "'agents/p/a-agent/shipped.md'")

    def test_an_unmapped_adapter_fails_and_the_legacy_kiro_key_is_unknown(self):
        adir = self.agent("a-agent")
        self.assertEqual(self.errors(), [])
        (adir / "harnesses" / "unshipped.agent.md").write_text("anything")
        self.assertFails("HR-PARSE agents/p/a-agent/harnesses/unshipped.agent.md: not "
                         "named by harness_variants")
        (adir / "harnesses" / "unshipped.agent.md").unlink()
        meta = json.loads((adir / "metadata.json").read_text())
        meta["harness_variants"]["kiro"] = meta["harness_variants"].pop("kiro-ide")
        (adir / "metadata.json").write_text(json.dumps(meta))
        self.assertFails("HR-PARSE agents/p/a-agent: unknown harness_variants key 'kiro'")

    def test_parse_errors_fail_even_when_the_file_is_baselined(self):
        cases = [
            ("kiro-cli.agent.json", '{"tools": ["read"], "prompt": "a"b"}', "unparsable JSON"),
            ("codex.toml", 'name = "x\n', "unparsable TOML"),
            ("cursor.agent.md", FM.format("readonly: true\nreadonly: false\n", SENTENCE),
             "duplicate key 'readonly'"),
            ("claude-code.agent.md", "﻿" + GOOD["claude-code.agent.md"], "byte-order mark"),
            ("gemini.agent.md", "no frontmatter\n", "no YAML frontmatter"),
        ]
        base = {**EMPTY, "static_grants": {"a-agent": {f: ["tools:omitted"] for f in GOOD}}}
        for fname, text, msg in cases:
            with self.subTest(fname=fname, msg=msg):
                self.agent("a-agent", **{fname: text})
                self.assertFails(f"HR-PARSE agents/p/a-agent/harnesses/{fname}: ", base)
                self.assertFails(msg, base)

    def test_malformed_metadata_is_reported_not_raised(self):
        adir = self.repo / "agents" / "p" / "b-agent"
        adir.mkdir(parents=True)
        for text, msg in (("[]", "not a JSON object"), ("{", "Expecting"),
                          ('{"id": "other"}', "does not match its directory"),
                          ('{"id": "b-agent", "harness_variants": []}', "not an object")):
            with self.subTest(text=text):
                (adir / "metadata.json").write_text(text)
                self.assertFails(msg)


class DispatchAndSkill(Synthetic):
    def test_maestro_dispatch_fails_whatever_the_tier(self):
        for tools in ("", 'tools: "Read, Agent"\n', 'tools: "Read, Agent(worker)"\n',
                      'tools: "Read, Task"\n'):
            with self.subTest(tools=tools):
                self.agent("p-maestro-agent", tier="read-only-runtime",
                           **{"claude-code.agent.md": FM.format(tools, SENTENCE)})
                self.assertFails("HR-DISPATCH p-maestro-agent/claude-code.agent.md")

    def test_a_maestro_carries_the_plan_sentence_everywhere(self):
        # Lower case and a severity label in front still count; wrapping does too.
        label = "- CRITICAL — " + PLAN[0].lower() + PLAN[1:].replace(" by design:", "\nby design:")
        self.agent("p-maestro-agent", **with_plan(GOOD, label))
        self.assertEqual(self.errors(), [])
        files = with_plan(GOOD)
        files["kiro-cli.agent.json"] = GOOD["kiro-cli.agent.json"]
        self.agent("p-maestro-agent", **files)
        self.assertFails("HR-DISPATCH agents/p/p-maestro-agent/kiro-cli.agent.json: carries "
                         "no dispatch-plan sentence")
        adir = self.agent("p-maestro-agent", **with_plan(GOOD))
        (adir / "AGENT.md").write_text(f"# P\n\n<!-- {PLAN} -->\nI dispatch.\n")
        self.assertFails("HR-DISPATCH agents/p/p-maestro-agent/AGENT.md")
        (adir / "AGENT.md").write_text(f"# P\n\n{PLAN}\n")
        self.assertEqual(self.errors(), [])
        # The sentence counts in AGENT.md's body only, as in every adapter.
        (adir / "AGENT.md").write_text(f"---\ndescription: {json.dumps(PLAN)}\n---\n\n"
                                       "# P\n\nI dispatch.\n")
        self.assertFails("HR-DISPATCH agents/p/p-maestro-agent/AGENT.md: carries no "
                         "dispatch-plan sentence")
        # A maestro without an AGENT.md fails rather than skipping the check.
        (adir / "AGENT.md").unlink()
        self.assertFails("HR-DISPATCH agents/p/p-maestro-agent/AGENT.md: missing")
        (adir / "AGENT.md").write_text(f"# P\n\n{PLAN}\n")
        # A non-maestro needs no plan sentence.
        self.agent("ok-agent")
        self.assertEqual(self.errors(), [])

    def test_a_maestro_is_static_review(self):
        for tier in ("read-only-runtime", None):
            with self.subTest(tier=tier):
                self.agent("p-maestro-agent", tier=tier, **with_plan(GOOD))
                self.assertFails("HR-DISPATCH agents/p/p-maestro-agent/metadata.json: "
                                 "execution_tier is")

    def test_the_sentence_is_required_with_an_explicit_or_conventional_companion(self):
        no_sentence = {"cursor.agent.md": FM.format("readonly: true\n", "")}
        self.agent("a-agent", **no_sentence)
        self.assertFails("HR-SKILL a-agent/cursor.agent.md: sentence:missing")
        # No companion_skills key: the exporter pairs <id minus -agent> by name.
        self.agent("a-agent", skills=None, **no_sentence)
        self.assertEqual(self.errors(), [])
        self.skill("skills/p/a", 10)
        self.assertFails("HR-SKILL a-agent/cursor.agent.md: sentence:missing")
        # companion_skills: [] is an explicit no-pair, as in the exporter.
        self.agent("a-agent", skills=(), **no_sentence)
        self.assertEqual(self.errors(), [])

    def test_the_sentence_counts_only_whole_and_only_in_the_body(self):
        wrapped = SENTENCE.replace(" (some", "\n(some")
        self.agent("a-agent", **{"cursor.agent.md": FM.format("readonly: true\n", wrapped)})
        self.assertEqual(self.errors(), [])
        fakes = [
            FM.format(f"readonly: true\n# {SENTENCE}\n", "Answer from memory."),
            FM.format("readonly: true\n", f"<!-- {SENTENCE} -->\nAnswer from memory."),
            FM.format("readonly: true\n", "say so and stop: never substitute a review from memory"),
        ]
        for text in fakes:
            with self.subTest(text=text):
                self.agent("a-agent", **{"cursor.agent.md": text})
                self.assertFails("HR-SKILL a-agent/cursor.agent.md: sentence:missing")


class Ratchet(Synthetic):
    def test_relabelling_cannot_launder_debt(self):
        self.agent("a-agent", tier="read-only-runtime", **{"codex.toml": 'name = "x"\n'})
        base = {**EMPTY, "static_grants": {"a-agent": {"codex.toml": ["shell_tool:not-false"]}}}
        self.assertFails("the rule no longer applies to this agent", base)
        self.assertEqual(VHR.prune(VHR.collect(self.repo), base)["static_grants"],
                         base["static_grants"])
        shutil.rmtree(self.repo / "agents" / "p" / "a-agent")
        self.assertFails("stale baseline entry", base)
        self.assertEqual(VHR.prune(VHR.collect(self.repo), base)["static_grants"], {})

    def test_unpairing_cannot_launder_skill_debt(self):
        self.agent("a-agent", skills=(), **{"cursor.agent.md": FM.format("readonly: true\n", "")})
        base = {**EMPTY, "missing_skill_fail_closed": {"a-agent": ["cursor.agent.md"]}}
        self.assertFails("the rule no longer applies to this agent", base)
        self.assertEqual(VHR.prune(VHR.collect(self.repo), base)["missing_skill_fail_closed"],
                         base["missing_skill_fail_closed"])

    def test_prune_only_removes_and_lowers(self):
        self.skill("skills/p/old", 80)
        self.agent("a-agent", tier=None, **{"codex.toml": 'name = "x"\n'})
        self.agent("b-agent", **{"codex.toml": 'name = "x"\n'})
        base = {"skill_size": {"skills/p/old/SKILL.md": 90, "skills/p/gone/SKILL.md": 99},
                "untiered": ["a-agent", "gone-agent"],
                "static_grants": {"b-agent": {"codex.toml": ["shell_tool:not-false"],
                                              "cursor.agent.md": ["readonly:not-true"]}},
                "maestro_dispatch": {"fixed-maestro-agent": ["tools:omitted"]},
                "missing_skill_fail_closed": {}, "implicit_grants": {}}
        found = VHR.collect(self.repo)
        found["static_grants"]["new-agent"] = {"codex.toml": ["shell_tool:not-false"]}
        found["untiered"].append("new-agent")
        pruned = VHR.prune(found, base)
        self.assertEqual(pruned["skill_size"], {"skills/p/old/SKILL.md": 80})
        self.assertEqual(pruned["untiered"], ["a-agent"])
        self.assertEqual(pruned["static_grants"],
                         {"b-agent": {"codex.toml": ["shell_tool:not-false"]}})
        self.assertEqual(pruned["maestro_dispatch"], {})


ON_BASE = ('from harness_base import adapter\n'
           'def render(h, spec):\n    return adapter(h).render(spec)  # claude-code.agent.md\n')
HAND_ROLLED = 'OUT = "claude-code.agent.md"\nFRONT = "---\\ntools: Read, Bash\\n---"\n'


class GeneratorBase(Synthetic):
    def generator(self, rel: str, text: str):
        path = self.repo / "scripts" / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)

    def base_errors(self, base=EMPTY):
        return [e for e in self.errors(base) if e.startswith("HR-BASE")]

    def test_a_hand_rolled_generator_fails_on_every_problem(self):
        self.generator("gen_x_agents.py", HAND_ROLLED)
        self.assertEqual(VHR.collect(self.repo)["generator_base"],
                         {"scripts/gen_x_agents.py": ["base:not-imported", "base:not-rendering",
                                                     "grant:literal"]})
        self.generator("gen_x_agents.py", ON_BASE)
        self.assertEqual(self.errors(), [])

    def test_a_generator_on_the_base_is_scanned_without_naming_a_file(self):
        # It names its files through adapter(h).file, so importing the base is what makes
        # it a board generator; a grant it spells after render() is still drift.
        on_base = ("from harness_base import adapter\n"
                   "def render(h, spec):\n    a = adapter(h)\n    return a.file, a.render(spec)\n")
        self.generator("gen_x_board.py", on_base)
        self.assertEqual(self.errors(), [])
        self.generator("gen_x_board.py", on_base + 'EXTRA = "---\\ntools: Read, Bash\\n---"\n')
        self.assertEqual(VHR.collect(self.repo)["generator_base"],
                         {"scripts/gen_x_board.py": ["grant:literal"]})
        # A script that uses the base for something other than adapters (a doc block)
        # writes none of its own, so only a grant literal counts against it.
        self.generator("gen_x_board.py", "import harness_base\nprint(harness_base.BASE)\n")
        self.assertEqual(self.errors(), [])

    def test_a_script_that_is_not_utf8_is_an_error_and_pycache_is_skipped(self):
        path = self.repo / "scripts" / "gen_x_agents.py"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(b"# -*- coding: latin-1 -*-\n# caf\xe9\n" + HAND_ROLLED.encode())
        errs = VHR.compare(VHR.collect(self.repo), EMPTY)
        self.assertTrue(any(e.startswith("HR-PARSE scripts/gen_x_agents.py: not UTF-8")
                            for e in errs), errs)
        path.unlink()
        cache = self.repo / "scripts" / "__pycache__" / "gen_x_agents.cpython-313.pyc"
        cache.parent.mkdir(parents=True)
        cache.write_bytes(b"\xe9\x00claude-code.agent.md")
        self.assertEqual(self.errors(), [])

    def test_an_unused_import_or_a_docstring_does_not_count(self):
        self.generator("gen_x_agents.py", "import harness_base  # noqa\n" + HAND_ROLLED)
        self.assertEqual(VHR.collect(self.repo)["generator_base"]["scripts/gen_x_agents.py"],
                         ["base:not-rendering", "grant:literal"])
        self.generator("gen_x_agents.py", '"""\n    from harness_base import adapter\n'
                                          '    adapter(h)\n"""\n' + HAND_ROLLED)
        self.assertIn("base:not-imported",
                      VHR.collect(self.repo)["generator_base"]["scripts/gen_x_agents.py"])

    def test_detection_covers_every_script_but_the_shared_library(self):
        self.generator("boards/build_x.py", HAND_ROLLED)
        self.generator("lib/helpers.py", HAND_ROLLED)
        self.generator("gen_x_routing_fixtures.py", 'OUT = "agents/x/harnesses"\n')
        self.assertEqual(sorted(VHR.collect(self.repo)["generator_base"]),
                         ["scripts/boards/build_x.py"])

    def test_rendering_is_resolved_through_the_import_binding(self):
        cases = {
            "alias": ("from harness_base import adapter as render_for\n" +
                      'OUT = "codex.toml"\nrender_for("codex")\n', []),
            "module alias": ('import harness_base as hb\nOUT = "codex.toml"\n' +
                             'hb.adapter("codex")\n', []),
            "shadowed": ("from harness_base import BASE\ndef adapter(h):\n    return h\n" +
                         'OUT = "codex.toml"\nadapter("codex")\n', ["base:not-rendering"]),
            "foreign attribute": ('import harness_base\nimport other\nOUT = "codex.toml"\n' +
                                  'other.adapter("codex")\n', ["base:not-rendering"]),
        }
        for name, (text, want) in cases.items():
            with self.subTest(name):
                self.assertEqual(VHR.generator_problems(text), want)

    def test_every_grant_spelling_is_a_literal(self):
        head = 'import harness_base\nharness_base.adapter("x")\nOUT = "cursor.agent.md"\n'
        for name, line in {
                "yaml bool case": 'T = "---\\nreadonly: True\\n---"\n',
                "json key": 'T = \'{\\n  "tools": ["read"]\\n}\'\n',
                "space before colon": 'T = "tools : Read"\n',
                "dict key": 'T = {"tools": ["Read", "Bash"]}\n',
                "keyword": "T = dict(readonly=True)\n"}.items():
            with self.subTest(name):
                self.assertEqual(VHR.generator_problems(head + line), ["grant:literal"])

    def test_more_ways_to_write_a_grant_are_literals(self):
        head = 'import harness_base\nharness_base.adapter("x")\nOUT = "codex.toml"\n'
        for name, line in {
                "subscript store": 'm = {}\nm["tools"] = ["read"]\n',
                "setdefault": 'm = {}\nm.setdefault("readonly", True)\n',
                "dotted toml key": 'T = "features.shell_tool = false"\n',
                "inline toml table": 'T = "features = { shell_tool = false }"\n',
                "single-quoted key": "T = \"'tools': [read]\"\n"}.items():
            with self.subTest(name):
                self.assertEqual(VHR.generator_problems(head + line), ["grant:literal"])

    def test_a_docstring_is_prose_not_output(self):
        self.assertEqual(VHR.generator_problems(
            '"""Writes the adapter frontmatter\n  tools: Read, Grep\nfrom the profile."""\n'
            'import harness_base\nharness_base.adapter("x")\nOUT = "codex.toml"\n'), [])

    def test_any_rebinding_drops_the_base_adapter(self):
        head = "from harness_base import adapter\n"
        for name, line in {
                "for target": "for adapter in []:\n    pass\n",
                "with target": "with open('x') as adapter:\n    pass\n",
                "walrus": "(adapter := 1)\n",
                "tuple unpack": "(adapter, _) = (1, 2)\n",
                "another import": "from other import adapter\n",
                "parameter": "def f(adapter):\n    return adapter\n",
                "except": "try:\n    pass\nexcept Exception as adapter:\n    pass\n"}.items():
            with self.subTest(name):
                self.assertIn("base:not-rendering", VHR.generator_problems(
                    head + line + 'adapter("codex")\n'))
        self.assertIn("base:not-rendering", VHR.generator_problems(
            'import harness_base as hb\nhb.adapter = print\nhb.adapter("codex")\n'))
        for name, src in {
                "patch, then import the name": "import harness_base as hb\nhb.adapter = print\n"
                                               "from harness_base import adapter\n",
                "globals()": "from harness_base import adapter\nglobals()['adapter'] = print\n",
                "exec": "from harness_base import adapter\nexec('adapter = print')\n",
                "sys.modules": "import sys\nfrom harness_base import adapter\n"
                               "sys.modules['harness_base'].adapter = print\n",
                "setattr on an expression": "import harness_base\nfrom harness_base import "
                                            "adapter\nsetattr(harness_base.x, 'a', 1)\n"}.items():
            with self.subTest(name):
                self.assertIn("base:not-rendering", VHR.generator_problems(
                    src + 'adapter("codex")\n'))
        self.assertIn("base:not-imported", VHR.generator_problems(
            'from evil.harness_base import adapter\nadapter("codex")\n'))

    def test_a_non_python_script_with_escaped_newlines_is_checked(self):
        self.generator("writer.mjs", 'writeFileSync("x/claude-code.agent.md", '
                                     '"---\\nname: x\\ntools: Read, Bash\\n---\\n");\n')
        self.generator("writer.sh", 'printf -- "tools: Read, Bash" > x/claude-code.agent.md\n')
        self.assertEqual(VHR.collect(self.repo)["generator_base"],
                         {"scripts/writer.mjs": ["grant:literal"],
                          "scripts/writer.sh": ["grant:literal"]})
        self.assertIn("a non-Python script cannot render through the base",
                      " ".join(self.base_errors()))

    def test_a_javascript_script_that_names_an_adapter_is_checked_for_grants(self):
        self.generator("gen_x.mjs", 'const f = "claude-code.agent.md";\n'
                                    "const t = `---\ntools: Read, Bash\n---`;\n")
        self.generator("names_only.mjs", 'const f = "claude-code.agent.md";\n')
        self.assertEqual(VHR.collect(self.repo)["generator_base"],
                         {"scripts/gen_x.mjs": ["grant:literal"]})

    def test_hr_base_is_never_baselined(self):
        self.generator("gen_kotlin_agents.py", "import harness_base\n" + HAND_ROLLED)
        want = [("HR-BASE scripts/gen_kotlin_agents.py: base:not-rendering; import harness_base, "
                 "render through adapter(...) and spell no grant of your own"),
                ("HR-BASE scripts/gen_kotlin_agents.py: grant:literal; import harness_base, "
                 "render through adapter(...) and spell no grant of your own")]
        self.assertEqual(self.base_errors(), want)
        self.assertNotIn("generator_base", VHR.prune(VHR.collect(self.repo), EMPTY))

    def test_a_baseline_key_for_a_retired_rule_is_rejected(self):
        path = self.repo / "baseline.json"
        path.write_text(json.dumps({**EMPTY, "generator_base": {
            "scripts/gen_x_agents.py": ["grant:literal"]}}))
        base = VHR.load_baseline(path)
        self.assertEqual(base["unknown"], ["generator_base"])
        self.assertIn("baseline generator_base: not a baselined rule",
                      " ".join(self.errors(base)))


class ProfileSchema(Synthetic):
    def test_an_invalid_profile_fails_and_is_never_baselined(self):
        path = self.repo / "catalog" / "harness-profiles.json"
        data = json.loads(path.read_text())
        data["harnesses"]["cursor"]["grant"]["check"] = "trust_me"
        path.write_text(json.dumps(data))
        errors = self.errors(EMPTY)
        self.assertTrue(any(e.startswith("HR-PROFILE catalog/harness-profiles.json: "
                                         "harnesses/cursor/grant") for e in errors), errors)


class ProfileSchemaConditions(Synthetic):
    def mutate(self, edit):
        path = self.repo / "catalog" / "harness-profiles.json"
        data = json.loads(path.read_text())
        edit(data["harnesses"])
        path.write_text(json.dumps(data))
        return [e for e in self.errors() if e.startswith("HR-PROFILE")]

    def test_conditional_fields_are_required(self):
        cases = {
            "notice": lambda h: h["cursor"].update(skill_export={"status": "not-implemented", "native_dir": ".cursor/skills"}),
            "dir": lambda h: h["gemini"]["skill_export"].pop("dir"),
            "read_only_allowlist": lambda h: h["gemini"]["grant"].pop("read_only_allowlist"),
            "read_on": lambda h: next(f for f in h["codex"]["facts"]
                                      if f["status"] == "observed").pop("read_on"),
        }
        for name, edit in cases.items():
            with self.subTest(name):
                shutil.copy(ROOT / PROFILE_FILES[0], self.repo / PROFILE_FILES[0])
                self.assertTrue(any(name in e for e in self.mutate(edit)), name)
        shutil.copy(ROOT / PROFILE_FILES[0], self.repo / PROFILE_FILES[0])
        errs = self.mutate(lambda h: h["codex"]["grant"].update(field="features.tools.shell"))
        self.assertTrue(errs and "does not match" in errs[0], errs)


class ProfileDoc(unittest.TestCase):
    def test_the_generated_block_is_current(self):
        self.assertIsNone(HB.doc_block_problem())

    def test_a_hand_edited_or_missing_block_is_reported(self):
        tmp = Path(tempfile.mkdtemp(prefix="harness-doc-"))
        self.addCleanup(shutil.rmtree, tmp, ignore_errors=True)
        doc = HB.DOC_PATH.read_text(encoding="utf-8")
        row = "| cursor | `cursor.agent.md` | `readonly: true` |"
        self.assertEqual(doc.count(row), 1)
        cases = {"stale": doc.replace(row, row.replace("true", "false")),
                 "missing": doc.replace(HB.DOC_END, "", 1)}
        for name, text in cases.items():
            path = HB.REPO / "docs" / f".tmp-harness-doc-{name}.md"
            self.addCleanup(lambda p=path: p.unlink(missing_ok=True))
            path.write_text(text, encoding="utf-8")
            self.assertIn("stale" if name == "stale" else "exactly one",
                          HB.doc_block_problem(path))

    def test_misordered_markers_are_refused_and_never_spliced(self):
        doc = HB.DOC_PATH.read_text(encoding="utf-8")
        swapped = (doc.replace(HB.DOC_BEGIN, "@@B@@").replace(HB.DOC_END, HB.DOC_BEGIN)
                   .replace("@@B@@", HB.DOC_END))
        self.assertIsNone(HB.block_span(swapped))
        path = HB.REPO / "docs" / ".tmp-harness-doc-swapped.md"
        self.addCleanup(lambda: path.unlink(missing_ok=True))
        path.write_text(swapped, encoding="utf-8")
        self.assertIn("begin marker before end marker", HB.doc_block_problem(path))


class BaseResolution(unittest.TestCase):
    """scripts/lib/harness_base.py resolves the profiles and refuses inconsistent ones."""

    def setUp(self):
        raw = json.loads((ROOT / "catalog" / "harness-profiles.json").read_text())
        self.base, self.harnesses = raw["base"], raw["harnesses"]

    def resolve(self, harnesses):
        return HB._resolve(self.base, harnesses)

    def test_extends_inherits_everything_but_the_adapter_and_the_facts(self):
        got = self.resolve(self.harnesses)
        self.assertEqual(got["kiro-cli"]["grant"], got["kiro-ide"]["grant"])
        self.assertEqual(got["kiro-cli"]["adapter"]["file"], "kiro-cli.agent.json")
        self.assertTrue(got["kiro-ide"]["facts"])
        self.assertEqual(got["kiro-cli"]["facts"], [])
        self.assertIn("hooks", got["cursor"]["forbidden_keys"])
        self.assertEqual(got["codex"]["forbidden_keys"], [])

    def test_inconsistent_profiles_are_refused(self):
        bad = json.loads(json.dumps(self.harnesses))
        bad["kiro-ide"]["grant"]["static_review"] = ["read", "shell"]
        with self.assertRaisesRegex(HB.ProfileError, "not within"):
            self.resolve(bad)
        bad = json.loads(json.dumps(self.harnesses))
        bad["kiro-ide"]["extends"] = "gemini"
        with self.assertRaisesRegex(HB.ProfileError, "extends"):
            self.resolve(bad)
        for edit, needle in (
                (lambda h: h["cursor"].update(skill_export={"status": "not-implemented", "native_dir": ".cursor/skills"}), "notice"),
                (lambda h: h["gemini"]["grant"].pop("read_only_allowlist"), "read_only_allowlist"),
                (lambda h: h["codex"]["grant"].update(field="features.tools.shell"), "<table>.<key>"),
                (lambda h: h["gemini"]["grant"].update(static_review=[]), "empty")):
            bad = json.loads(json.dumps(self.harnesses))
            edit(bad)
            with self.assertRaisesRegex(HB.ProfileError, re.escape(needle)):
                self.resolve(bad)
        bad = json.loads(json.dumps(self.harnesses))
        bad["gemini"]["adapter"]["file"] = "cursor.agent.md"
        with self.assertRaisesRegex(HB.ProfileError, "unique"):
            self.resolve(bad)


class BaseShape(unittest.TestCase):
    """A malformed profile is a ProfileError (a clean HR-PROFILE line), never a traceback."""

    def load(self, edit):
        data = json.loads((ROOT / PROFILE_FILES[0]).read_text())
        edit(data)
        tmp = Path(tempfile.mkdtemp(prefix="harness-shape-"))
        self.addCleanup(shutil.rmtree, tmp, ignore_errors=True)
        path = tmp / "profiles.json"
        path.write_text(json.dumps(data))
        return HB.load_profiles(path)

    def test_profiles_without_wildcards_still_load_and_fail_closed_on_star(self):
        # Profiles written before grant.wildcards existed stay valid (a required schema field
        # would be a major release); a tool_list grant without it treats only `*` as one.
        def strip(d):
            for h in d["harnesses"].values():
                if isinstance(h.get("grant"), dict):
                    h["grant"].pop("wildcards", None)
        _, profiles = self.load(strip)
        self.assertTrue(profiles)
        for name, profile in profiles.items():
            grant = profile["grant"]
            if grant["check"] == "tool_list":
                with self.subTest(name):
                    self.assertNotIn("wildcards", grant)
                    self.assertEqual(HB.wildcards(grant), ("*",))

    def test_shape_errors_are_profile_errors(self):
        cases = {
            "base is missing forbidden_keys": lambda d: d["base"].pop("forbidden_keys"),
            "base is missing missing_skill_sentence": lambda d: d["base"].pop("missing_skill_sentence"),
            "grant.check must be a non-empty string": lambda d: d["harnesses"]["cursor"]["grant"].update(
                check=["bool_true"]),
            "skill_export.status must be a non-empty string": lambda d: d["harnesses"]["cursor"]["skill_export"]
            .update(status=["shipped"]),
            "field must be a non-empty string": lambda d: d["harnesses"]["codex"]["grant"]
            .update(field=5),
            "notice must be a non-empty string": lambda d: d["harnesses"]["cursor"].update(
                skill_export={"status": "not-implemented", "native_dir": ".cursor/skills",
                              "notice": ""}),
            "resource_scheme must be one of": lambda d: d["harnesses"]["kiro-ide"]
            ["skill_export"].update(resource_scheme="file"),
            "cannot render a bool_true grant": lambda d: d["harnesses"]["cursor"]["adapter"]
            .update(format="json", file="cursor.agent.json", export_ext=".json"),
            "renderer writes markdown": lambda d: d["harnesses"]["gemini"]["adapter"]
            .update(format="json", file="gemini.agent.json", export_ext=".json"),
            "file must end in '.json'": lambda d: d["harnesses"]["kiro-cli"]["adapter"]
            .update(format="json", file="kiro-cli.agent.md"),
            "missing harness claude-code": lambda d: d["harnesses"].pop("claude-code"),
            "missing harness kiro-cli": lambda d: d["harnesses"].pop("kiro-cli"),
            "forbidden_keys_exempt needs a documented 'parent-settings' fact":
                lambda d: d["harnesses"]["gemini"].update(forbidden_keys_exempt=True),
            "grant (tool_list).wildcards must be a list of names": lambda d: d["harnesses"]
            ["gemini"]["grant"].update(wildcards="*"),
            "wildcards ['Read'] are in the read-only allowlist": lambda d: d["harnesses"]
            ["claude-code"]["grant"]["wildcards"].append("Read"),
            "capability 'web-fetch' names a wildcard": lambda d: d["harnesses"]["copilot"]
            ["grant"]["capabilities"]["web-fetch"].append("*"),
            "only a tool_list grant can name wildcards": lambda d: d["harnesses"]["cursor"]
            ["grant"].update(wildcards=["*"]),
            "only a tool_list grant can name server_groups": lambda d: d["harnesses"]["cursor"]
            ["grant"].update(server_groups=["{server}/*"]),
            "server_groups template 'mcp__*__{server}' names": lambda d: d["harnesses"]
            ["claude-code"]["grant"].update(server_groups=["mcp__*__{server}"]),
            "server_groups template 'mcp__x__*' names": lambda d: d["harnesses"]
            ["claude-code"]["grant"].update(server_groups=["mcp__x__*"]),
            "only a tool_list grant can name mcp_tool": lambda d: d["harnesses"]["cursor"]
            ["grant"].update(mcp_tool="{server}/{tool}"),
            "mcp_tool template '{server}/*' names": lambda d: d["harnesses"]["copilot"]
            ["grant"].update(mcp_tool="{server}/*"),
            "mcp_tool template '{tool}/{server}' names": lambda d: d["harnesses"]["copilot"]
            ["grant"].update(mcp_tool="{tool}/{server}"),
            "mcp_tool template '{server}/{tool}/{tool}' names": lambda d: d["harnesses"]
            ["copilot"]["grant"].update(mcp_tool="{server}/{tool}/{tool}"),
            "mcp_tool template '{server}/{tool}*' names": lambda d: d["harnesses"]["copilot"]
            ["grant"].update(mcp_tool="{server}/{tool}*"),
            "only a tool_list grant can name reserved_servers": lambda d: d["harnesses"]
            ["cursor"]["grant"].update(reserved_servers=["edit"]),
            "reserved_servers must be a list of lowercase slugs": lambda d: d["harnesses"]
            ["copilot"]["grant"].update(reserved_servers=["Edit"]),
        }
        for needle, edit in cases.items():
            with self.subTest(needle):
                with self.assertRaisesRegex(HB.ProfileError, re.escape(needle)):
                    self.load(edit)

    def test_invalid_json_is_a_profile_error(self):
        tmp = Path(tempfile.mkdtemp(prefix="harness-shape-"))
        self.addCleanup(shutil.rmtree, tmp, ignore_errors=True)
        (tmp / "p.json").write_text("{nope")
        with self.assertRaisesRegex(HB.ProfileError, "not valid JSON"):
            HB.load_profiles(tmp / "p.json")

    def test_the_schema_agrees_on_empty_strings_and_format(self):
        schema = json.loads((ROOT / "schemas" / "harness-profiles.schema.json").read_text())
        import jsonschema
        validator = jsonschema.Draft202012Validator(schema)
        for name, edit in {
                "empty notice": lambda h: h["cursor"].update(skill_export={
                    "status": "not-implemented", "native_dir": ".cursor/skills", "notice": ""}),
                "scheme on a skipped export": lambda h: h["cursor"].update(skill_export={
                    "status": "not-implemented", "native_dir": ".cursor/skills",
                    "notice": "x", "resource_scheme": "skill"}),
                "unknown scheme": lambda h: h["kiro-ide"]["skill_export"].update(
                    resource_scheme="file"),
                "empty dir": lambda h: h["gemini"]["skill_export"].update(dir=""),
                "json bool grant": lambda h: h["cursor"]["adapter"].update(format="json"),
                "suffix": lambda h: h["kiro-cli"]["adapter"].update(format="markdown"),
                "external check": lambda h: h["claude-code"]["grant"].update(check="external"),
                "mcp_tool without {tool}": lambda h: h["copilot"]["grant"].update(
                    mcp_tool="{server}/x"),
                "mcp_tool tool first": lambda h: h["copilot"]["grant"].update(
                    mcp_tool="{tool}/{server}"),
                "mcp_tool glob": lambda h: h["copilot"]["grant"].update(mcp_tool="{server}/*"),
                }.items():
            with self.subTest(name):
                data = json.loads((ROOT / PROFILE_FILES[0]).read_text())
                edit(data["harnesses"])
                self.assertTrue(list(validator.iter_errors(data)), name)


class BaseRender(unittest.TestCase):
    """The base writes the profile grant for a static-review agent and none for any other."""

    def spec(self, tier):
        return HB.AgentSpec(id="a-agent", name="A", summary="s", body="# A", tier=tier)

    def test_every_harness_renders_a_checkable_grant_for_static_review(self):
        for harness, prof in HB.PROFILES.items():
            with self.subTest(harness=harness):
                fname = prof["adapter"]["file"]
                text = HB.adapter(harness).render(self.spec("static-review"), instructions="x")
                data, _body = VHR.parse_adapter(fname, text)
                self.assertEqual(VHR.grant_problems(fname, data), [])

    def test_other_tiers_render_without_a_grant(self):
        for harness, prof in HB.PROFILES.items():
            with self.subTest(harness=harness):
                fname = prof["adapter"]["file"]
                text = HB.adapter(harness).render(self.spec("mutating-runtime"), instructions="x")
                data, body = VHR.parse_adapter(fname, text)
                self.assertTrue(VHR.grant_problems(fname, data), text)
                self.assertIn("x" if fname.endswith(".toml") else "# A", body)

    def test_a_named_capability_extends_the_grant_on_its_harness_only(self):
        caps = HB.PROFILES["copilot"]["grant"]["capabilities"]
        read_only = HB.PROFILES["copilot"]["grant"]["read_only_allowlist"]
        ro = next(c for c, t in caps.items() if set(t) <= set(read_only))
        spec = HB.AgentSpec(id="a-agent", name="A", summary="s", body="# A",
                            grants={"copilot": (ro,)})
        data, _ = VHR.parse_adapter("copilot.agent.md", HB.adapter("copilot").render(spec))
        self.assertEqual(data["tools"],
                         HB.PROFILES["copilot"]["grant"]["static_review"] + caps[ro])
        self.assertEqual(VHR.grant_problems("copilot.agent.md", data), [])
        claude, _ = VHR.parse_adapter("claude-code.agent.md",
                                      HB.adapter("claude-code").render(spec))
        self.assertEqual(claude["tools"], ", ".join(
            HB.PROFILES["claude-code"]["grant"]["static_review"]))

    def test_a_runtime_agent_keeps_an_explicit_list_where_it_names_one(self):
        caps = HB.PROFILES["copilot"]["grant"]["capabilities"]
        spec = HB.AgentSpec(id="a-agent", name="A", summary="s", body="# A",
                            tier="mutating-runtime", grants={"copilot": tuple(caps)})
        data, _ = VHR.parse_adapter("copilot.agent.md", HB.adapter("copilot").render(spec))
        self.assertTrue(data["tools"])
        for tools in caps.values():
            self.assertLessEqual(set(tools), set(data["tools"]))
        gemini, _ = VHR.parse_adapter("gemini.agent.md", HB.adapter("gemini").render(spec))
        self.assertNotIn("tools", gemini)

    def test_capability_requests_fail_closed(self):
        caps = HB.PROFILES["copilot"]["grant"]["capabilities"]
        read_only = HB.PROFILES["copilot"]["grant"]["read_only_allowlist"]
        writer = next(c for c, t in caps.items() if not set(t) <= set(read_only))
        cases = {
            "not read-only": ({"copilot": (writer,)}, "static-review"),
            "defines no capability": ({"cursor": ("web-fetch",)}, "mutating-runtime"),
            "defines no capability 'nope'": ({"copilot": ("nope",)}, "mutating-runtime"),
            "unknown harness": ({"nope": ()}, "mutating-runtime"),
        }
        for message, (grants, tier) in cases.items():
            with self.subTest(message), self.assertRaisesRegex(HB.ProfileError, message):
                HB.AgentSpec(id="a", name="A", summary="s", body="b", tier=tier, grants=grants)

    def test_a_board_names_its_agent_without_touching_the_id(self):
        spec = HB.AgentSpec(id="a-agent", name="A", summary="s", body="# A")
        codex = tomllib.loads(HB.adapter("codex").render(spec, instructions="x"))
        self.assertEqual((codex["name"], codex["description"]), ("a_agent", "s"))
        codex = tomllib.loads(HB.adapter("codex").render(
            spec, instructions="x", name="a_role", description="Role. s"))
        self.assertEqual((codex["name"], codex["description"]), ("a_role", "Role. s"))
        self.assertIs(codex["features"]["shell_tool"], False)
        kiro = json.loads(HB.adapter("kiro-cli").render(spec))
        self.assertEqual(kiro["name"], "a-agent")
        kiro = json.loads(HB.adapter("kiro-cli").render(spec, name="A Display"))
        self.assertEqual((kiro["name"], kiro["tools"]),
                         ("A Display", HB.PROFILES["kiro-cli"]["grant"]["static_review"]))

    def test_codex_instructions_round_trip_backslashes_and_triple_quotes(self):
        spec = HB.AgentSpec(id="a-agent", name="A", summary="s", body="# A")
        for text in ('a \\ b', 'say """x"""', '\\"""', 'ends with a quote "'):
            with self.subTest(text=text):
                out = HB.adapter("codex").render(spec, instructions=text)
                self.assertEqual(tomllib.loads(out)["developer_instructions"], text + "\n")


class BaseWriter(unittest.TestCase):
    """A writer renders only where its profile supports writers, with every writer tool."""

    def spec(self, **kw):
        args = dict(id="w-agent", name="W", summary="s", body="# W", tier="mutating-runtime",
                    writer=True, grants={h: tuple(HB.PROFILES[h]["workspace_writer"]["capabilities"])
                                         for h in HB.writer_harnesses()})
        args.update(kw)
        return HB.AgentSpec(**args)

    def test_only_claude_code_supports_a_writer_today(self):
        self.assertEqual(HB.writer_harnesses(), ["claude-code"])

    def test_a_writer_adapter_passes_hr_write_and_unsupported_harnesses_refuse(self):
        spec = self.spec()
        for harness in HB.PROFILES:
            with self.subTest(harness=harness):
                if harness in HB.writer_harnesses():
                    fname = HB.PROFILES[harness]["adapter"]["file"]
                    data, _ = VHR.parse_adapter(fname, HB.adapter(harness).render(spec))
                    self.assertEqual(VHR.writer_problems("mutating-runtime", False,
                                                         {fname: (data, "")}), [])
                else:
                    with self.assertRaisesRegex(HB.ProfileError, "writer adapter"):
                        HB.adapter(harness).render(spec, instructions="x")

    def test_writer_specs_fail_closed(self):
        cc = tuple(HB.PROFILES["claude-code"]["workspace_writer"]["capabilities"])
        cases = {
            "only a writer may ask": dict(writer=False),
            "a writer declares 'mutating-runtime'": dict(tier="read-only-runtime"),
            "names every claude-code workspace_writer capability": dict(
                grants={"claude-code": cc[:1]}),
            "does not support a workspace writer": dict(
                grants={"claude-code": cc, "copilot": ("terminal",)}),
            "names its grant on every harness": dict(grants={}),
        }
        for needle, kw in cases.items():
            with self.subTest(needle), self.assertRaisesRegex(HB.ProfileError, needle):
                self.spec(**kw)

    def test_an_inconsistent_writer_profile_is_refused(self):
        raw = json.loads((ROOT / PROFILE_FILES[0]).read_text())
        for edit, needle in (
                (lambda h: h["claude-code"]["workspace_writer"].update(marks="nope"), "marks"),
                (lambda h: h["copilot"]["workspace_writer"].update(capabilities=["terminal"]),
                 "names no capabilities"),
                (lambda h: h["claude-code"]["workspace_writer"].update(status="maybe"),
                 "unknown workspace_writer status"),
                (lambda h: h["gemini"].pop("workspace_writer"), "workspace_writer")):
            bad = json.loads(json.dumps(raw["harnesses"]))
            edit(bad)
            with self.subTest(needle), self.assertRaisesRegex(HB.ProfileError, needle):
                HB._resolve(raw["base"], bad)


class BaseRuntimeShell(unittest.TestCase):
    """Only the writer mark is writer-only: a runtime agent may name the shell, never edit."""

    def spec(self, tier, caps):
        return HB.AgentSpec(id="r-agent", name="R", summary="s", body="# R", tier=tier,
                            grants={"claude-code": caps})

    def test_a_runtime_agent_may_name_the_shell_but_not_the_edit_tools(self):
        cc = HB.PROFILES["claude-code"]
        mark = cc["workspace_writer"]["marks"]
        shell = set(cc["workspace_writer"]["capabilities"]) - {mark}
        self.assertTrue(shell, "claude-code has a writer capability besides the mark")
        for tier in ("read-only-runtime", "mutating-runtime"):
            with self.subTest(tier=tier):
                tools = HB.adapter("claude-code").tools(self.spec(tier, tuple(shell)))
                self.assertFalse(set(tools) & set(cc["grant"]["capabilities"][mark]))
                for cap in shell:
                    self.assertLessEqual(set(cc["grant"]["capabilities"][cap]), set(tools))
                with self.assertRaisesRegex(HB.ProfileError, "only a writer may ask"):
                    self.spec(tier, (mark,))

    def test_a_static_review_agent_still_cannot_name_the_shell(self):
        with self.assertRaisesRegex(HB.ProfileError, "not read-only"):
            self.spec("static-review", ("local-shell",))

    def test_tool_list_harnesses_keeps_order_and_drops_switch_grants(self):
        got = HB.tool_list_harnesses(["codex", "copilot", "claude-code", "cursor", "gemini"])
        self.assertEqual(got, ["copilot", "claude-code", "gemini"])


class BaseMcpTools(unittest.TestCase):
    """AgentSpec.mcp_tools renders one named MCP tool per harness through grant.mcp_tool."""

    HARNESSES = ("claude-code", "gemini", "kiro-ide", "kiro-cli", "copilot")

    def spec(self, mcp, tier="read-only-runtime", harnesses=HARNESSES, **kw):
        return HB.AgentSpec(id="m-agent", name="M", summary="s", body="# M", tier=tier,
                            grants={h: () for h in harnesses}, mcp_tools=mcp, **kw)

    def test_each_harness_spells_the_tool_its_own_way(self):
        want = {"claude-code": "mcp__jira-x__getIssue", "gemini": "mcp_jira-x_getIssue",
                "kiro-ide": "@jira-x/getIssue", "kiro-cli": "@jira-x/getIssue",
                "copilot": "jira-x/getIssue"}
        spec = self.spec({"jira-x": ("getIssue",)})
        for harness, name in want.items():
            with self.subTest(harness):
                tools = HB.adapter(harness).tools(spec)
                self.assertEqual(tools[-1], name)
                self.assertEqual(tools[:-1], HB.PROFILES[harness]["grant"]["static_review"])

    def test_an_ungranted_harness_renders_no_mcp_tool(self):
        spec = self.spec({"jira": ("getIssue",)}, harnesses=("claude-code",))
        self.assertEqual(HB.adapter("gemini").tools(spec),
                         HB.PROFILES["gemini"]["grant"]["static_review"])

    def test_a_switch_grant_harness_needs_no_template(self):
        spec = self.spec({"jira": ("getIssue",)}, harnesses=("cursor", "codex", "gemini"))
        self.assertIn("mcp_jira_getIssue", HB.adapter("gemini").tools(spec))

    def test_refusals(self):
        long = "a" * (HB.MCP_NAME_MAX - len("mcp__s__") + 1)
        for kw, needle in (
                ({"mcp": {"jira": ("getIssue",)}, "tier": "static-review",
                  "harnesses": ()}, "static-review agent takes no MCP tool"),
                ({"mcp": {"Jira": ("getIssue",)}}, "must be a slug"),
                ({"mcp": {"jira_cloud": ("getIssue",)}}, "must be a slug"),
                ({"mcp": {"jira": ()}}, "must be distinct"),
                ({"mcp": {"jira": ("getIssue", "getIssue")}}, "must be distinct"),
                ({"mcp": {"jira": ("get*",)}}, "must be distinct"),
                ({"mcp": {"jira": ("get.issue",)}}, "must be distinct"),
                ({"mcp": {"s": (long,)}}, f"over {HB.MCP_NAME_MAX} characters")):
            with self.subTest(needle), self.assertRaisesRegex(HB.ProfileError, needle):
                self.spec(kw.pop("mcp"), **kw)

    def test_a_server_named_after_a_built_in_tool_is_refused(self):
        # execute/runInTerminal on Copilot is the terminal, not an MCP tool; @builtin/shell on
        # Kiro is the shell; Gemini CLI would not prefix a server named mcp.
        for harness, server in (("copilot", "execute"), ("copilot", "web"),
                                ("copilot", "edit"), ("copilot", "agent"),
                                ("copilot", "todo"), ("kiro-cli", "builtin"),
                                ("kiro-ide", "shell"), ("gemini", "mcp"),
                                ("claude-code", "mcp")):
            with self.subTest(harness=harness, server=server):
                with self.assertRaisesRegex(HB.ProfileError, "built-in tool names"):
                    self.spec({server: ("runInTerminal",)}, harnesses=(harness,))
        for harness in self.HARNESSES:
            self.assertNotIn("atlassian", HB.reserved_servers(HB.PROFILES[harness]["grant"]))

    def test_a_tool_list_harness_without_a_template_is_refused(self):
        profile = dict(HB.PROFILES["gemini"])
        profile["grant"] = {k: v for k, v in profile["grant"].items() if k != "mcp_tool"}
        with unittest.mock.patch.dict(HB.PROFILES, {"gemini": profile}):
            with self.assertRaisesRegex(HB.ProfileError, "gemini names no MCP tool template"):
                self.spec({"jira": ("getIssue",)}, harnesses=("gemini",))

    def test_atlassian_read_set_is_explicit_and_read_only(self):
        full = json.loads(ARG.MAP.read_text(encoding="utf-8"))
        read = full["mcp_sets"]["atlassian-read"]
        self.assertEqual(read["server"], "atlassian")
        self.assertFalse({"executeWrite", "executeDestructive"} & set(read["tools"]))
        board = [a for a, e in full["agents"].items() if "atlassian-read" in e.get("mcp", [])]
        self.assertEqual(len(board), 4)
        for agent_id in board:
            meta = json.loads((ARG.agent_dir(agent_id) / "metadata.json").read_text())
            for harness in HB.tool_list_harnesses(full["agents"][agent_id]["harnesses"]):
                with self.subTest(agent=agent_id, harness=harness):
                    text = (ROOT / meta["harness_variants"][harness]).read_text()
                    data, _ = VHR.parse_adapter(HB.PROFILES[harness]["adapter"]["file"], text)
                    tools = data["tools"]
                    if isinstance(tools, str):
                        tools = [t.strip() for t in tools.split(",")]
                    grant = HB.PROFILES[harness]["grant"]
                    want = [HB.mcp_tool_name(grant, "atlassian", t) for t in read["tools"]]
                    self.assertEqual(tools, grant["static_review"] + want)


_grants_spec = importlib.util.spec_from_file_location(
    "apply_runtime_grants", ROOT / "scripts" / "apply_runtime_grants.py")
ARG = importlib.util.module_from_spec(_grants_spec)
_grants_spec.loader.exec_module(ARG)


class HandWrittenGrants(unittest.TestCase):
    """scripts/apply_runtime_grants.py: hand-written runtime agents match their map."""

    def spec(self, harness="gemini", caps=("web-fetch",)):
        return ARG.spec_for("h-agent", "read-only-runtime", harness, list(caps))

    def test_every_mapped_adapter_matches_the_map(self):
        drift = [str(p.relative_to(ROOT)) for p, text in ARG.planned().items()
                 if p.read_text(encoding="utf-8") != text]
        self.assertEqual(drift, [], "run python3 scripts/apply_runtime_grants.py")

    def test_mapped_agents_are_paid_down(self):
        mapped = json.loads(ARG.MAP.read_text(encoding="utf-8"))["agents"]
        debt = VHR.load_baseline()["implicit_grants"]
        self.assertEqual(sorted(set(mapped) & set(debt)), [])

    def test_markdown_grant_replaces_an_old_list_after_a_folded_description(self):
        text = ('---\nname: "x"\ndescription: >-\n  long\n  text\ntools:\n  - "*"\n'
                'kind: "local"\n---\n\n# X\n')
        out = ARG.with_markdown_grant(text, "gemini", self.spec())
        tools = HB.adapter("gemini").tools(self.spec())
        want = ('---\nname: "x"\ndescription: >-\n  long\n  text\ntools:\n'
                + "".join(f'  - "{t}"\n' for t in tools) + 'kind: "local"\n---\n\n# X\n')
        self.assertEqual(out, want)
        self.assertEqual(ARG.with_markdown_grant(out, "gemini", self.spec()), out)
        # A quoted key, or a block sequence at the key's own indentation, is replaced too.
        for old in ('"tools":\n- "*"\n', "'tools' : [\"*\"]\n", 'tools:\n- "*"\n- "x"\n'):
            with self.subTest(old=old):
                text = f'---\nname: "x"\ndescription: "d"\n{old}kind: "local"\n---\n\n# X\n'
                data, _ = VHR.parse_adapter(
                    "gemini.agent.md", ARG.with_markdown_grant(text, "gemini", self.spec()))
                self.assertEqual(data["tools"], tools)
                self.assertEqual(data["kind"], "local")

    def test_json_grant_keeps_the_layout_and_refuses_an_unknown_one(self):
        spec = self.spec("kiro-cli")
        for kw in ({}, {"ensure_ascii": False}, {"indent": 2},
                   {"indent": 2, "ensure_ascii": False}):
            with self.subTest(layout=kw):
                text = json.dumps({"name": "x", "prompt": "é"}, **kw) + "\n"
                out = ARG.with_json_grant(text, "kiro-cli", spec)
                self.assertEqual(json.loads(out)["tools"], HB.adapter("kiro-cli").tools(spec))
                self.assertEqual(out, json.dumps(json.loads(out), **kw) + "\n")
        with self.assertRaisesRegex(HB.ProfileError, "layout"):
            ARG.with_json_grant('{"name":"x"}\n', "kiro-cli", spec)

    def test_mcp_sets_merge_by_server_and_an_unknown_set_is_refused(self):
        sets = {"a": {"server": "jira", "tools": ["getIssue", "search"]},
                "b": {"server": "jira", "tools": ["search", "getScreen"]},
                "c": {"server": "wiki", "tools": ["getPage"]}}
        self.assertEqual(ARG.mcp_tools("h-agent", ["a", "b", "c"], sets),
                         {"jira": ["getIssue", "search", "getScreen"], "wiki": ["getPage"]})
        self.assertEqual(ARG.mcp_tools("h-agent", [], sets), {})
        with self.assertRaisesRegex(HB.ProfileError, "no MCP tool set 'd'"):
            ARG.mcp_tools("h-agent", ["a", "d"], sets)

    def test_markdown_grant_is_replaced_where_it_stands(self):
        spec = ARG.spec_for("h-agent", "read-only-runtime", "gemini", [],
                            {"jira": ["getIssue"]})
        text = ('---\nname: "x"\ndescription: "d"\nkind: "local"\ntools:\n  - "read_file"\n'
                'max_turns: 5\n---\n\n# X\n')
        out = ARG.with_markdown_grant(text, "gemini", spec)
        keys = [line.split(":")[0] for line in out.split("\n---\n")[0].split("\n")[1:]
                if line and not line.startswith(" ")]
        self.assertEqual(keys, ["name", "description", "kind", "tools", "max_turns"])
        data, _ = VHR.parse_adapter("gemini.agent.md", out)
        self.assertEqual(data["tools"][-1], "mcp_jira_getIssue")
        self.assertEqual(ARG.with_markdown_grant(out, "gemini", spec), out)

    def test_refuses_static_tier_switch_grants_and_the_writer_mark(self):
        for args, needle in (
                (("h-agent", "static-review", "gemini", ["web-fetch"]), "runtime agent"),
                (("h-agent", None, "gemini", ["web-fetch"]), "runtime agent"),
                (("h-agent", "read-only-runtime", "codex", []), "not a tool list"),
                (("h-agent", "mutating-runtime", "claude-code", ["workspace-edit"]),
                 "only a writer may ask")):
            with self.subTest(needle), self.assertRaisesRegex(HB.ProfileError, needle):
                ARG.spec_for(*args)


class ExporterLoader(unittest.TestCase):
    def test_the_node_loader_refuses_a_profile_it_cannot_export(self):
        data = json.loads((ROOT / PROFILE_FILES[0]).read_text())
        data["harnesses"]["cursor"]["skill_export"] = {"status": "not-implemented",
                                                       "native_dir": ".cursor/skills"}
        tmp = Path(tempfile.mkdtemp(prefix="harness-js-"))
        self.addCleanup(shutil.rmtree, tmp, ignore_errors=True)
        bad = tmp / "profiles.json"
        bad.write_text(json.dumps(data))
        lib = (ROOT / "scripts" / "lib" / "harness-profiles.mjs").as_uri()
        script = (f'import {{loadHarnessProfiles}} from "{lib}";'
                  f'loadHarnessProfiles({json.dumps(str(bad))});')
        run = subprocess.run(["node", "--input-type=module", "-e", script],
                             capture_output=True, text=True)
        self.assertNotEqual(run.returncode, 0)
        self.assertIn("skill_export.notice is required", run.stderr)


class ExporterComposite(unittest.TestCase):
    def test_a_composite_whose_members_disagree_is_refused(self):
        data = json.loads((ROOT / PROFILE_FILES[0]).read_text())
        data["harnesses"]["kiro-cli"]["skill_export"] = {"status": "shipped",
                                                         "dir": ".kiro/skills"}
        tmp = Path(tempfile.mkdtemp(prefix="harness-js-"))
        self.addCleanup(shutil.rmtree, tmp, ignore_errors=True)
        bad = tmp / "profiles.json"
        bad.write_text(json.dumps(data))
        lib = (ROOT / "scripts" / "lib" / "harness-profiles.mjs").as_uri()
        for fn in ("exportPlatforms", "skillExportDirs", "skillExportNotices"):
            with self.subTest(fn):
                script = (f'import {{loadHarnessProfiles, {fn}}} from "{lib}";'
                          f'{fn}(loadHarnessProfiles({json.dumps(str(bad))}));')
                run = subprocess.run(["node", "--input-type=module", "-e", script],
                                     capture_output=True, text=True)
                self.assertNotEqual(run.returncode, 0)
                self.assertIn("composite platform kiro", run.stderr)


class RuleSync(unittest.TestCase):
    def _variant(self, old, new):
        tmp = VHR.RULE_FILE.parent / ".tmp-rule-sync.md"
        self.addCleanup(lambda: tmp.unlink(missing_ok=True))
        text = VHR.RULE_FILE.read_text(encoding="utf-8")
        self.assertIn(old, text)
        tmp.write_text(text.replace(old, new), encoding="utf-8", newline="\n")
        return tmp

    def test_the_always_on_rule_cites_exactly_the_documented_ids(self):
        self.assertEqual(VHR.rule_sync_problems(), [])

    def test_the_rule_is_internal_not_shipped(self):
        # Ask npm itself: whatever spelling a package.json `files` entry uses ("./.claude",
        # "x/../.claude", a trailing space), the packed file list is the ground truth.
        rel = VHR.RULE_FILE.relative_to(VHR.REPO)
        self.assertEqual(rel.parts[:2], (".agents", "rules"))
        # On Windows npm is npm.cmd, which CreateProcess finds only by its full name.
        npm = shutil.which("npm") or "npm"
        packed = subprocess.run([npm, "pack", "--dry-run", "--json", "--ignore-scripts"],
                                cwd=ROOT, capture_output=True, text=True, check=True)
        # npm 11 prints a list of tarballs; npm 12 keys them by package name (npm 12.0.0
        # breaking change). `npm run` puts node_modules/.bin first on PATH, so the npm that
        # semantic-release brings in may answer here instead of the system npm.
        report = json.loads(packed.stdout)
        tarballs = report if isinstance(report, list) else list(report.values())
        self.assertEqual(len(tarballs), 1, packed.stdout[:200])
        files = {f["path"] for f in tarballs[0]["files"]}
        self.assertTrue(files, "npm pack listed no files")
        self.assertEqual(sorted(f for f in files
                                if f.startswith((".agents/rules/", ".claude/", ".codex/"))), [])
        self.assertIn(".agents/plugins/marketplace.json", files)  # the rest of .agents/ ships

    def test_a_missing_or_invented_id_is_reported(self):
        tmp = self._variant("(HR-DISPATCH)", "(HR-WISHFUL)")
        self.assertEqual(VHR.rule_sync_problems(tmp), [
            "HR-RULE .agents/rules/.tmp-rule-sync.md: does not cite HR-DISPATCH, which " +
            "harness-authoring-rules.md defines",
            "HR-RULE .agents/rules/.tmp-rule-sync.md: cites HR-WISHFUL, which " +
            "harness-authoring-rules.md does not define"])

    def test_a_stale_paths_glob_is_reported(self):
        tmp = self._variant('"tests/validate-harness-rules.py"', '"tests/validate-hr.py"')
        self.assertEqual(VHR.rule_sync_problems(tmp), [
            "HR-RULE .agents/rules/.tmp-rule-sync.md: paths glob 'tests/validate-hr.py' " +
            "matches no file"])

    def test_an_extra_frontmatter_key_is_reported(self):
        tmp = self._variant("---\npaths:", "---\nalwaysApply: true\npaths:")
        self.assertEqual(VHR.rule_sync_problems(tmp), [
            "HR-RULE .agents/rules/.tmp-rule-sync.md: frontmatter must hold `paths` and " +
            "nothing else"])

    def test_globs_match_like_claude_code_on_every_python(self):
        # Semantics from code.claude.com/docs/en/memory: `*.md` matches at any depth, `/*.md`
        # only at the root, and braces expand (nested too) before the glob is read.
        files = ["agents/a/metadata.json", "scripts/gen_x.py", "scripts/lib/y.mjs",
                 "README.md", "docs/guide.md", ".claude/skills/s/SKILL.md"]
        for glob, hit in {"agents/**": True, "scripts/*.py": True, "scripts/*.mjs": False,
                          "scripts/**/*.mjs": True, "scripts/gen_*.{py,mjs}": True,
                          "skills/**": False, "*.md": True, "guide.md": True,
                          "/guide.md": False, "/*.md": True, "**/SKILL.md": True,
                          "{agents,skills}/**": True, "scripts/{lib/{z,y},q}.mjs": True,
                          "scripts/{gen_*,none}.py": True, "a{b": False, "*.{md}": False,
                          "scripts/?en_x.py": True, "scripts/*/y.mjs": True,
                          "scripts/*.mjs/": False}.items():
            with self.subTest(glob):
                self.assertEqual(VHR.glob_problems(glob, files) == [], hit)

    def test_globs_outside_the_modelled_subset_say_why(self):
        files = ["agents/a/metadata.json", "tests/x.py"]
        for glob, reason in {"../outside/*": "must stay inside the repository",
                             "./agents/**": "must stay inside the repository",
                             "agents/./a/*": "must stay inside the repository",
                             "{agents,..}/**": "must stay inside the repository",
                             "tests**.py": "`**` inside a segment",
                             "agents/[ab]/*": "bracket expression",
                             "agents\\a/*": "bracket expression or a backslash",
                             "/etc/passwd": "matches no file"}.items():
            with self.subTest(glob):
                tmp = self._variant('"agents/**"', json.dumps(glob))
                self.assertIn(reason, " ".join(VHR.rule_sync_problems(tmp, files=files)))

    def test_only_tracked_or_unignored_files_count(self):
        files = VHR.repo_files()
        self.assertIn("package.json", files)
        self.assertFalse([f for f in files if f.startswith(("node_modules/", ".git/"))])

    def test_bom_malformed_yaml_and_uncited_comments_are_reported(self):
        tmp = VHR.RULE_FILE.parent / ".tmp-rule-sync.md"
        self.addCleanup(lambda: tmp.unlink(missing_ok=True))
        text = VHR.RULE_FILE.read_text(encoding="utf-8")
        tmp.write_bytes(b"\xef\xbb\xbf" + text.encode())
        self.assertIn("byte-order mark", " ".join(VHR.rule_sync_problems(tmp)))
        tmp.write_text(text.replace("paths:\n", "paths: [\n", 1), encoding="utf-8", newline="\n")
        self.assertIn("malformed frontmatter", " ".join(VHR.rule_sync_problems(tmp)))
        tmp.write_text(text.replace("(HR-DISPATCH)", "<!-- (HR-DISPATCH) -->"), encoding="utf-8", newline="\n")
        self.assertIn("does not cite HR-DISPATCH", " ".join(VHR.rule_sync_problems(tmp)))

    def test_a_symlinked_rule_is_reported(self):
        tmp = VHR.RULE_FILE.parent / ".tmp-rule-link.md"
        self.addCleanup(lambda: tmp.unlink(missing_ok=True))
        tmp.symlink_to(VHR.RULE_FILE.name)
        self.assertEqual(VHR.rule_sync_problems(tmp), [
            "HR-RULE .agents/rules/.tmp-rule-link.md: is a symlink; keep the rule a regular " +
            "file"])


class RuleLinks(unittest.TestCase):
    """Each harness folder holds a symlink to the one rule file: written once, never copied."""

    def setUp(self):
        self.repo = Path(tempfile.mkdtemp(prefix="rule-links-"))
        self.addCleanup(shutil.rmtree, self.repo, ignore_errors=True)
        self.target = self.repo / ".agents" / "rules" / "r.md"
        self.target.parent.mkdir(parents=True)
        self.target.write_text("rule\n")
        self.links = tuple(self.repo / d / "rules" / "r.md" for d in (".claude", ".codex"))
        for link in self.links:
            link.parent.mkdir(parents=True)
            link.symlink_to("../../.agents/rules/r.md")

    def problems(self):
        return VHR.rule_link_problems(self.links, self.target, self.repo)

    def test_the_real_links_hold(self):
        self.assertEqual(VHR.rule_link_problems(), [])
        for link in VHR.RULE_LINKS:
            mode = subprocess.run(["git", "-C", str(VHR.REPO), "ls-files", "-s", "--",
                                   link.relative_to(VHR.REPO).as_posix()],
                                  capture_output=True, text=True, check=True).stdout
            self.assertTrue(mode.startswith("120000 "), link)

    def test_relative_links_to_the_one_file_pass(self):
        self.assertEqual(self.problems(), [])

    def test_a_copy_is_reported(self):
        self.links[0].unlink()
        self.links[0].write_text("rule\n")
        self.assertEqual(self.problems(), [
            "HR-RULE .claude/rules/r.md: is a regular file, not a symlink to " +
            ".agents/rules/r.md; a checkout with core.symlinks=false writes links as text " +
            "files (set core.symlinks true and check out again)"])

    def test_a_wrong_or_absolute_target_and_a_missing_link_are_reported(self):
        self.links[0].unlink()
        self.links[0].symlink_to(self.target)  # absolute: breaks on every other machine
        self.links[1].unlink()
        # The report quotes what the link holds: the target here, which Windows reads back
        # with its \\?\ prefix.
        self.assertTrue(os.path.samefile(os.readlink(self.links[0]), self.target))
        if os.name != "nt":
            self.assertEqual(os.readlink(self.links[0]), str(self.target))
        self.assertEqual(self.problems(), [
            f"HR-RULE .claude/rules/r.md: must link to '../../.agents/rules/r.md', found " +
            f"{os.readlink(self.links[0])!r}",
            "HR-RULE .codex/rules/r.md: missing"])


    def test_a_second_copy_or_link_is_reported(self):
        (self.repo / ".claude" / "rules" / "other.md").write_text("rule\n")
        (self.repo / ".codex" / "rules" / "r.rules").symlink_to("../../.agents/rules/r.md")
        (self.repo / ".codex" / "rules" / "unrelated.rules").write_text("prefix_rule()\n")
        self.assertEqual(self.problems(), [
            "HR-RULE .claude/rules/other.md: a second copy or link of the rule; keep only " +
            ".claude/rules/r.md",
            "HR-RULE .codex/rules/r.rules: a second copy or link of the rule; keep only " +
            ".codex/rules/r.md"])

    def test_a_linked_folder_is_reported_as_such(self):
        folder = self.repo / ".claude" / "rules"
        shutil.rmtree(folder)
        folder.symlink_to("../.agents/rules")
        self.assertEqual(self.problems(), [
            "HR-RULE .claude/rules/r.md: its folder is a symlink; keep the folder real and " +
            "link the file"])

    def test_an_untracked_link_is_reported(self):
        subprocess.run(["git", "init", "-q", str(self.repo)], check=True)
        subprocess.run(["git", "-C", str(self.repo), "add", ".agents", ".codex"], check=True)
        self.assertEqual(self.problems(), [
            "HR-RULE .claude/rules/r.md: is not tracked by git; add the link"])


class RealBaseline(unittest.TestCase):
    def test_baseline_is_canonical(self):
        text = VHR.BASELINE.read_text(encoding="utf-8")
        self.assertEqual(text, VHR.dump(VHR.load_baseline()),
                         "baseline must be in --prune's canonical form")

    def test_rust_board_carries_no_legacy_debt(self):
        base = VHR.load_baseline()
        listed = (list(base["skill_size"]) + base["untiered"] + list(base["static_grants"])
                  + list(base["maestro_dispatch"]) + list(base["missing_skill_fail_closed"]))
        self.assertEqual([x for x in listed if x.startswith(("rust-", "skills/rust/"))], [])


if __name__ == "__main__":
    unittest.main()
