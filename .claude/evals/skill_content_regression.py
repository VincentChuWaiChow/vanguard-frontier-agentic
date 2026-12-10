#!/usr/bin/env python3
"""Regression eval: a SKILL.md split must not lose, tear or unlink content.

usage: python3 .claude/evals/skill_content_regression.py [BASE_REF] [HEAD_REF]
       (defaults: merge-base of origin/master and HEAD, and HEAD)

Code grader, deterministic: reads only git objects, never the working tree or
the clock. For every skills/**/SKILL.md
or .claude/skills/**/SKILL.md, it grades the HEAD skill against the BASE one:

  E1 size        SKILL.md is at most 70 lines
  E2 frontmatter frontmatter is byte-identical
  E3 body        every non-heading body line of BASE SKILL.md is in HEAD
                 SKILL.md or one of its references/*.md (normalized)
  E4 references  every line of a reference that existed in BASE is kept
  E5 links       every relative link in HEAD SKILL.md resolves inside the skill
  E6 safety      a BASE safety-like heading leaves a safety-like heading
  E7 blocks      wrapped paragraphs/bullets stay contiguous in one file

A line listed in expected-deltas.json (skill dir -> list of {line, reason})
is an intentional change: it is reported as such, never as a pass. Exit 1 on
any failure. Prints one row per graded skill and a pass^1 summary.
"""
import json, re, subprocess, sys
from pathlib import Path

LIMIT = 70
HERE = Path(__file__).resolve().parent
LINK = re.compile(r"\]\(([^)#\s]+)(?:#[^)]*)?\)")
SAFETY = re.compile(r"safety|live|guardrail|non-negotiable|operating rules|security|boundar|refus|untrusted|secret|never", re.I)


def git(*args):
    r = subprocess.run(["git", *args], capture_output=True, text=True)
    if r.returncode:
        raise SystemExit(f"git {' '.join(args)} failed: {r.stderr.strip()}")
    return r.stdout


def show(ref, path):
    r = subprocess.run(["git", "show", f"{ref}:{path}"], capture_output=True, text=True)
    return r.stdout if r.returncode == 0 else None


def tree(ref, prefix):
    out = subprocess.run(["git", "ls-tree", "-r", "--name-only", ref, "--", prefix],
                         capture_output=True, text=True).stdout
    return sorted(out.split())


def norm(line):
    line = line.strip()
    line = re.sub(r"^([-*+]|\d+\.)\s+", "", line)
    line = re.sub(r"^\|\s*", "", line)
    line = re.sub(r"\]\((?:\.\./)+", "](", line)
    line = line.replace("](references/", "](")
    return re.sub(r"\s+", " ", line)


def split_fm(text):
    if text.startswith("---\n"):
        end = text.index("\n---\n", 4) + 5
        return text[:end], text[end:]
    return "", text


def blocks_of(body):
    blocks, cur, in_code = [], [], False
    for l in body.splitlines():
        st = l.strip()
        if st.startswith("```"):
            in_code = not in_code
        if in_code or not st or st.startswith(("#", "|")) or re.fullmatch(r"[-*_ ]{3,}", st):
            if len(cur) > 1:
                blocks.append(cur)
            cur = []
            continue
        if re.match(r"^\s*([-*+]|\d+\.)\s+", l) or st.startswith(">"):
            if len(cur) > 1:
                blocks.append(cur)
            cur = [norm(l)]
        else:
            cur.append(norm(l))
    if len(cur) > 1:
        blocks.append(cur)
    return blocks


def grade(base, head, skill_md, expected):
    d = skill_md.rsplit("/", 1)[0]
    old, new = show(base, skill_md), show(head, skill_md)
    fails, intended = [], []
    allowed = {norm(e["line"]) for e in expected.get(d, [])}
    n = new.count("\n") + (0 if new.endswith("\n") else 1)
    if n > LIMIT:
        fails.append(f"E1 {n} lines > {LIMIT}")
    ofm, obody = split_fm(old)
    nfm, nbody = split_fm(new)
    if ofm != nfm:
        fails.append("E2 frontmatter changed")
    refs_head = [p for p in tree(head, f"{d}/references/") if p.endswith(".md")]
    corpus = [nbody] + [show(head, p) for p in refs_head]
    have = set().union(*({norm(l) for l in t.splitlines()} for t in corpus))
    for p in [p for p in tree(base, f"{d}/references/") if p.endswith(".md")]:
        now = show(head, p)
        if now is None:
            fails.append(f"E4 {p} deleted")
            continue
        keep = {norm(l) for l in now.splitlines()}
        for l in show(base, p).splitlines():
            k = norm(l)
            if k and k not in keep:
                (intended if k in allowed else fails).append(f"E4 {Path(p).name}: {l.strip()[:100]!r}")
    in_code = False
    for l in obody.splitlines():
        if l.strip().startswith("```"):
            in_code = not in_code
        k = norm(l)
        if not k or re.fullmatch(r"[-|: ]+", k) or (l.lstrip().startswith("#") and not in_code):
            continue
        if k not in have:
            (intended if k in allowed else fails).append(f"E3 {l.strip()[:100]!r}")
    for m in LINK.finditer(nbody):
        t = m.group(1)
        if re.match(r"[a-z]+:", t):
            continue
        target = str(Path(d, t)).replace("\\", "/")
        target = str(Path(target))  # collapse ./
        if ".." in Path(t).parts or show(head, target) is None:
            fails.append(f"E5 link {t} does not resolve inside the skill")
    if any(SAFETY.search(h) for h in re.findall(r"^#+ (.*)$", obody, re.M)) and \
            not any(SAFETY.search(h) for h in re.findall(r"^#+ (.*)$", nbody, re.M)):
        fails.append("E6 safety-like heading lost from SKILL.md")
    # keep blank lines: a paragraph split by an inserted blank line is torn
    files = [[norm(x) for x in t.splitlines()] for t in corpus]
    for b in blocks_of(obody):
        if any(x in allowed for x in b):
            continue
        if not any(f[i:i + len(b)] == b for f in files for i in range(len(f) - len(b) + 1)):
            fails.append(f"E7 block torn: {b[0][:80]!r}")
    return fails, intended


def main():
    head = sys.argv[2] if len(sys.argv) > 2 else "HEAD"
    base = sys.argv[1] if len(sys.argv) > 1 else git("merge-base", "origin/master", head).strip()
    exp_path = HERE / "expected-deltas.json"
    expected = json.loads(exp_path.read_text()) if exp_path.exists() else {}
    changed = [p for p in git("diff", "--name-only", base, head, "--", "skills/", ".claude/skills/").split()
               if p.endswith("/SKILL.md") and show(base, p) is not None and show(head, p) is not None]
    failed = 0
    for p in sorted(changed):
        fails, intended = grade(base, head, p, expected)
        status = "FAIL" if fails else "PASS"
        failed += bool(fails)
        note = f" ({len(intended)} intended delta(s))" if intended else ""
        print(f"{status} {p.rsplit('/', 1)[0]}{note}")
        for f in fails[:5]:
            print(f"     {f}")
        if len(fails) > 5:
            print(f"     ... {len(fails) - 5} more")
    total = len(changed)
    print(f"\nbase {base[:12]} head {git('rev-parse', head).strip()[:12]}")
    print(f"pass^1: {total - failed}/{total} skills passed")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
