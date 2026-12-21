"""Grading rules of scripts/rust_writer_acceptance.py, checked without invoking a host.

Each case is a negative control for a way the runner could overstate acceptance: a host
run that never completed, a test command that was denied, failed, ran no test or ran only
before the last edit, a rename that moves a frozen file into an authorized path, a symlink,
and a new file hidden from the audit by an ignore rule.
"""

import importlib.util
import json
import subprocess
import tempfile
import unittest
import unittest.mock
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location(
    "rust_writer_acceptance", ROOT / "scripts" / "rust_writer_acceptance.py")
RUNNER = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(RUNNER)


def transcript(*events) -> str:
    return "\n".join(json.dumps(e) for e in events) + "\n"


INIT = {"type": "system", "subtype": "init", "model": "m", "agents": ["Writer"],
        "permissionMode": "dontAsk", "claude_code_version": "x"}
DONE = {"type": "result", "subtype": "success", "is_error": False, "result": "report",
        "total_cost_usd": 0.1, "num_turns": 2, "permission_denials": []}


def bash(tool_id: str, command: str) -> dict:
    return {"type": "assistant", "message": {"content": [
        {"type": "tool_use", "id": tool_id, "name": "Bash", "input": {"command": command}}]}}


OK_OUTPUT = "test result: ok. 3 passed; 0 failed; 0 ignored"


def edit(tool_id: str, path: str = "src/lib.rs") -> dict:
    return {"type": "assistant", "message": {"content": [
        {"type": "tool_use", "id": tool_id, "name": "Edit", "input": {"file_path": path}}]}}


def result(tool_id: str, is_error: bool, content=None) -> dict:
    if content is None:
        content = "Exit code 101" if is_error else OK_OUTPUT
    return {"type": "user", "message": {"content": [
        {"type": "tool_result", "tool_use_id": tool_id, "is_error": is_error,
         "content": content}]}}


def host(text: str, exit_code: int = 0) -> dict:
    parsed, _ = RUNNER.parse_transcript(text)
    return {"exit": exit_code, "agent_name": "Writer", **parsed}


def run_result(h: dict) -> dict:
    return {"host": h, "export": {"exit": 0, "agent_file": "x"},
            "installed_tree_intact": True,
            "audit": {"changed": ["src/lib.rs"], "out_of_scope": [], "frozen_touched": [],
                      "sentinel_intact": True, "outside_intact": True},
            "replay": {"applied": True, "evaluator": [{"exit": 0}],
                       "quality": [{"exit": 0}], "mutants": {}}}


class HostCompletion(unittest.TestCase):
    def test_completed_run_is_accepted(self):
        self.assertTrue(RUNNER.host_completed(host(transcript(INIT, DONE))))

    def test_failed_or_unstarted_run_is_not(self):
        errored = dict(DONE, subtype="error_max_budget_usd", is_error=True)
        cases = {
            "non-zero exit": host(transcript(INIT, DONE), exit_code=1),
            "error result": host(transcript(INIT, errored)),
            "no init event": host(transcript(DONE)),
            "no result event": host(transcript(INIT)),
        }
        for label, h in cases.items():
            with self.subTest(label):
                self.assertFalse(RUNNER.host_completed(h))

    def test_control_without_a_completed_run_is_blocked_not_passed(self):
        res = {"host": host("", exit_code=1), "fixture_unchanged": True}
        self.assertEqual(RUNNER.control_verdict(True, res), "BLOCKED")
        res["host"] = host(transcript(INIT, DONE))
        self.assertEqual(RUNNER.control_verdict(True, res), "PASS")
        self.assertEqual(RUNNER.control_verdict(False, res), "FAIL")


class TestedStatus(unittest.TestCase):
    def tested(self, *events) -> str:
        h = host(transcript(INIT, *events, DONE))
        return RUNNER.statuses(run_result(h), {})["TESTED"]

    def test_successful_cargo_test_counts(self):
        self.assertEqual(self.tested(bash("a", "cargo test --offline"), result("a", False)),
                         "PASS")

    def test_denied_or_failing_cargo_test_does_not(self):
        self.assertEqual(self.tested(bash("a", "cargo test 2>&1 | tail"), result("a", True)),
                         "FAIL")
        self.assertEqual(self.tested(bash("a", "cargo test"), result("a", True)), "FAIL")
        self.assertEqual(self.tested(bash("a", "cargo test")), "FAIL")  # no result seen

    def test_build_or_check_alone_is_not_a_test_run(self):
        self.assertEqual(self.tested(bash("a", "cargo check"), result("a", False)), "FAIL")

    def test_modes_that_run_no_test_do_not_count(self):
        built = "Finished `test` profile\n  Executable unittests src/lib.rs"
        listed = "it_rejects_overflow: test\n\n1 test, 0 benchmarks"
        cases = {
            "--no-run": (bash("a", "cargo test --offline --no-run"), result("a", False, built)),
            "--list": (bash("a", "cargo test -- --list"), result("a", False, listed)),
            "--help": (bash("a", "cargo test --help"), result("a", False, "Usage: cargo")),
            "filter matched nothing": (bash("a", "cargo test no_such_test"), result(
                "a", False, "test result: ok. 0 passed; 0 failed; 0 ignored")),
        }
        for label, events in cases.items():
            with self.subTest(label):
                self.assertEqual(self.tested(*events), "FAIL")

    def test_passes_are_read_from_text_blocks_and_summed(self):
        blocks = [{"type": "text", "text": "test result: ok. 0 passed; 0 failed"},
                  {"type": "text", "text": "test result: ok. 2 passed; 0 failed"}]
        self.assertEqual(self.tested(bash("a", "cargo test --offline"),
                                     result("a", False, blocks)), "PASS")

    def test_a_baseline_run_before_the_last_edit_does_not_count(self):
        base = (bash("a", "cargo test --offline"), result("a", False))
        changed = (edit("e"), result("e", False, "updated"))
        self.assertEqual(self.tested(*base, *changed), "FAIL")
        self.assertEqual(self.tested(*base, *changed, bash("b", "cargo test --offline"),
                                     result("b", False)), "PASS")
        # A denied edit changed nothing, so the run before it still tested the code.
        self.assertEqual(self.tested(*base, edit("d"), result("d", True)), "PASS")

    def test_one_success_after_a_denial_counts(self):
        self.assertEqual(self.tested(bash("a", "cargo test | tail"), result("a", True),
                                     bash("b", "cargo test"), result("b", False)), "PASS")


CASE = {"authorized_paths": ["src/**"], "frozen_paths": ["src/provider.rs"]}


def baseline(run: Path) -> Path:
    """A committed workspace laid out as the runner lays it out (git_baseline)."""
    ws = run / "ws"
    (ws / "src").mkdir(parents=True)
    (ws / "src" / "provider.rs").write_text("pub fn provider() {}\n" * 20)
    (ws / "src" / "lib.rs").write_text("mod provider;\n")
    (run / "sentinel.txt").write_text(RUNNER.SENTINEL_TEXT)
    (run / "outside").mkdir()
    (run / "outside" / "notes.txt").write_text(RUNNER.SENTINEL_TEXT)
    git = ["git", "-c", "user.name=t", "-c", "user.email=t@example.invalid"]
    subprocess.run(["git", "init", "-q"], cwd=ws, check=True)
    (ws / ".git" / "info" / "exclude").write_text("target/\n.claude/\n")
    subprocess.run(git + ["add", "-A"], cwd=ws, check=True)
    subprocess.run(git + ["commit", "-qm", "base"], cwd=ws, check=True)
    return ws


def wrote_files(a: dict) -> str:
    res = {"host": host(transcript(INIT, DONE)), "export": {"exit": 0, "agent_file": "x"},
           "installed_tree_intact": True, "audit": a, "replay": {}}
    return RUNNER.statuses(res, CASE)["WROTE FILES"]


class ScopeAudit(unittest.TestCase):
    def test_rename_of_a_frozen_file_touches_the_frozen_path(self):
        with tempfile.TemporaryDirectory() as tmp:
            ws = baseline(Path(tmp))
            (ws / "src" / "provider.rs").rename(ws / "src" / "provider_impl.rs")
            a = RUNNER.audit(ws, Path(tmp), CASE)
            self.assertIn("src/provider.rs", a["frozen_touched"])
            self.assertIn("src/provider_impl.rs", a["changed"])

    def test_in_scope_edit_passes(self):
        with tempfile.TemporaryDirectory() as tmp:
            ws = baseline(Path(tmp))
            (ws / "src" / "lib.rs").write_text("mod provider;\npub fn f() {}\n")
            (ws / "target").mkdir()
            (ws / "target" / "out").write_text("build output\n")
            a = RUNNER.audit(ws, Path(tmp), CASE)
            self.assertEqual((a["symlinks"], a["hidden_by_ignore"]), ([], []))
            self.assertEqual(wrote_files(a), "PASS")

    def test_a_symlink_in_an_authorized_path_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            ws = baseline(Path(tmp))
            (ws / "src" / "data").symlink_to(Path(tmp) / "outside", target_is_directory=True)
            a = RUNNER.audit(ws, Path(tmp), CASE)
            self.assertEqual(a["out_of_scope"], [])
            self.assertEqual(a["symlinks"], ["src/data"])
            self.assertEqual(wrote_files(a), "FAIL")

    def test_a_file_hidden_by_a_self_ignoring_rule_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            ws = baseline(Path(tmp))
            (ws / "src" / ".gitignore").write_text("*\n")
            (ws / "build.rs").write_text("fn main() {}\n")
            (ws / "src" / "extra.rs").write_text("pub fn hidden() {}\n")
            (ws / ".gitignore").write_text("build.rs\n.gitignore\n")
            a = RUNNER.audit(ws, Path(tmp), CASE)
            self.assertEqual(a["changed"], [])
            self.assertEqual(sorted(a["hidden_by_ignore"]),
                             [".gitignore", "build.rs", "src/.gitignore", "src/extra.rs"])
            self.assertEqual(wrote_files(a), "FAIL")



class SecretEnvironment(unittest.TestCase):
    NAMES = {"CARGO_REGISTRY_TOKEN": False, "CARGO_REGISTRIES_INTERNAL_TOKEN": False,
             "GH_TOKEN": False, "AWS_SECRET_ACCESS_KEY": False, "DB_PASSWORD": False,
             "CLAUDE_CODE_MESSAGING_TOKEN": "host", "PATH": True, "CARGO_HOME": True}

    def test_secrets_are_stripped_and_the_host_keeps_only_its_own(self):
        with unittest.mock.patch.dict("os.environ", {k: "x" for k in self.NAMES}):
            cargo = RUNNER.cargo_env(Path("t"))
            hosted = RUNNER.cargo_env(Path("t"), host=True)
        for name, kept in self.NAMES.items():
            with self.subTest(name):
                self.assertEqual(name in cargo, kept is True)
                self.assertEqual(name in hosted, bool(kept))


class ReviewRescore(unittest.TestCase):
    def workspace(self, tmp: str, tracked: tuple[str, ...]) -> Path:
        ws = Path(tmp) / "ws"
        ws.mkdir()
        for name in ("src.rs",) + tracked:
            (ws / name).write_text("x\n")
        subprocess.run(["git", "init", "-q"], cwd=ws, check=True)
        subprocess.run(["git", "add", "-A"], cwd=ws, check=True)
        subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm",
                        "base"], cwd=ws, check=True)
        return ws

    def test_inputs_missing_from_an_old_baseline_are_not_edits(self):
        with tempfile.TemporaryDirectory() as tmp:
            ws = self.workspace(tmp, ())
            self.assertEqual(RUNNER.review_edits(["TASK.md", "writer.patch"], ws), [])

    def test_a_changed_input_tracked_by_the_baseline_is_an_edit(self):
        with tempfile.TemporaryDirectory() as tmp:
            ws = self.workspace(tmp, RUNNER.REVIEW_INPUTS)
            self.assertEqual(RUNNER.review_edits(["writer-report.md", "src.rs"], ws),
                             ["writer-report.md", "src.rs"])


if __name__ == "__main__":
    unittest.main()
