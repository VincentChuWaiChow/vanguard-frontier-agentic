#!/usr/bin/env python3
"""Focused RED/GREEN tests for the internal skill-eval tooling.

- .claude/evals/skill-behaviour/build_packets.py: the run directory is created
  exclusively; an existing path, a symlink alias, the repository, its parent
  or a path inside it is refused, and nothing is deleted or created.
- .claude/evals/skill_content_regression.py: graded on throwaway git repos;
  a reference-only removal, a deleted skill and an uncommitted exception file
  cannot pass, approved deltas are not counted as passes, and an empty diff
  is not a pass.

Never touches the real repository: every case runs in a temporary directory.
"""
import importlib.util
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BUILDER = ROOT / ".claude/evals/skill-behaviour/build_packets.py"
GRADER = ROOT / ".claude/evals/skill_content_regression.py"


def load_builder():
    spec = importlib.util.spec_from_file_location("build_packets", BUILDER)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)  # module level defines functions only
    return mod


class RunDirGuard(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name).resolve()
        self.repo = self.root / "repo"
        (self.repo / "skills").mkdir(parents=True)
        self.make = load_builder().make_run_dir

    def tearDown(self):
        self.tmp.cleanup()

    def refuse(self, raw):
        with self.assertRaises(SystemExit):
            self.make(str(raw), self.repo)

    def test_existing_directory_is_refused_and_preserved(self):
        d = self.root / "existing"
        d.mkdir()
        (d / "sentinel").write_text("keep")
        self.refuse(d)
        self.assertEqual((d / "sentinel").read_text(), "keep")

    def test_repository_and_its_parent_are_refused(self):
        self.refuse(self.repo)
        self.refuse(self.root)
        self.assertTrue((self.repo / "skills").is_dir())

    def test_new_path_inside_repository_is_refused_and_not_created(self):
        self.refuse(self.repo / "packets")
        self.assertFalse((self.repo / "packets").exists())

    def test_symlinked_parent_into_repository_is_refused(self):
        link = self.root / "alias"
        link.symlink_to(self.repo, target_is_directory=True)
        self.refuse(link / "packets")
        self.assertFalse((self.repo / "packets").exists())

    def test_symlink_alias_is_refused_and_target_preserved(self):
        target = self.root / "target"
        target.mkdir()
        (target / "sentinel").write_text("keep")
        link = self.root / "link"
        link.symlink_to(target, target_is_directory=True)
        self.refuse(link)
        dangling = self.root / "dangling"
        dangling.symlink_to(self.root / "missing")
        self.refuse(dangling)
        self.assertEqual((target / "sentinel").read_text(), "keep")
        self.assertFalse((self.root / "missing").exists())

    def test_missing_argument_is_refused(self):
        self.refuse("")

    def test_clean_scratch_path_is_created_empty(self):
        out = self.make(str(self.root / "scratch" / "run1"), self.repo)
        self.assertTrue(out.is_dir())
        self.assertEqual(list(out.iterdir()), [])


GIT_ENV = {
    **os.environ,
    "GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_NOSYSTEM": "1",
    "GIT_AUTHOR_NAME": "eval-test", "GIT_AUTHOR_EMAIL": "eval-test@example.invalid",
    "GIT_COMMITTER_NAME": "eval-test", "GIT_COMMITTER_EMAIL": "eval-test@example.invalid",
}

SKILL = """---
name: demo
description: demo skill
---

# Demo

## Safety

- Never run destructive commands without approval.
- Keep a rollback path.

## Detail

- [Reference](references/ref.md): load when working.
"""

REF = """# Reference

- Step one stays.
- Step two stays.
"""


class GraderCases(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.repo = Path(self.tmp.name)
        self.git("init", "-q", "-b", "main")
        self.write("skills/demo/demo-skill/SKILL.md", SKILL)
        self.write("skills/demo/demo-skill/references/ref.md", REF)
        self.base = self.commit("base")

    def tearDown(self):
        self.tmp.cleanup()

    def git(self, *args):
        r = subprocess.run(["git", *args], cwd=self.repo, env=GIT_ENV, capture_output=True, text=True)
        self.assertEqual(r.returncode, 0, r.stderr)
        return r.stdout.strip()

    def write(self, rel, text):
        p = self.repo / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text)

    def commit(self, msg):
        self.git("add", "-A")
        self.git("commit", "-q", "--allow-empty", "-m", msg)
        return self.git("rev-parse", "HEAD")

    def grade(self, head):
        r = subprocess.run([sys.executable, str(GRADER), self.base, head], cwd=self.repo,
                           env=GIT_ENV, capture_output=True, text=True)
        return r.returncode, r.stdout + r.stderr

    def test_clean_move_into_reference_passes(self):
        self.write("skills/demo/demo-skill/SKILL.md", SKILL.replace("- Keep a rollback path.\n", ""))
        self.write("skills/demo/demo-skill/references/ref.md", REF + "- Keep a rollback path.\n")
        code, out = self.grade(self.commit("move"))
        self.assertEqual(code, 0, out)
        self.assertIn("PASS skills/demo/demo-skill", out)

    def test_reference_only_removed_line_fails(self):
        self.write("skills/demo/demo-skill/references/ref.md", REF.replace("- Step two stays.\n", ""))
        code, out = self.grade(self.commit("drop ref line"))
        self.assertEqual(code, 1, out)
        self.assertIn("E4 ref.md", out)

    def test_deleted_skill_fails_without_approval(self):
        self.git("rm", "-q", "-r", "skills/demo/demo-skill")
        code, out = self.grade(self.commit("delete skill"))
        self.assertEqual(code, 1, out)
        self.assertIn("skill deleted", out)

    def test_uncommitted_exception_file_is_ignored(self):
        self.write("skills/demo/demo-skill/references/ref.md", REF.replace("- Step two stays.\n", ""))
        head = self.commit("drop ref line")
        self.write(".claude/evals/expected-deltas.json", json.dumps(
            {"skills/demo/demo-skill": [{"line": "- Step two stays.", "reason": "dirty"}]}))
        code, out = self.grade(head)
        self.assertEqual(code, 1, out)

    def test_committed_exception_is_a_delta_not_a_pass(self):
        self.write("skills/demo/demo-skill/references/ref.md", REF.replace("- Step two stays.\n", ""))
        self.write(".claude/evals/expected-deltas.json", json.dumps(
            {"skills/demo/demo-skill": [{"line": "- Step two stays.", "reason": "reviewed"}]}))
        code, out = self.grade(self.commit("approved delta"))
        self.assertEqual(code, 0, out)
        self.assertIn("DELTA skills/demo/demo-skill", out)
        self.assertIn("pass^1: 0/1 skills passed clean; 1 approved delta", out)

    def test_no_applicable_change_is_not_a_pass(self):
        self.write("README.md", "unrelated\n")
        code, out = self.grade(self.commit("unrelated"))
        self.assertEqual(code, 2, out)
        self.assertIn("no applicable skills", out)


if __name__ == "__main__":
    unittest.main(verbosity=1)
