"""Build blinded packets (merge-base vs HEAD skill) plus planted-defect mutants.

usage: python3 build_packets.py <run-dir>

<run-dir> must not exist yet and must lie outside the repository. It is
created exclusively and receives packets/P###/, key.json and batches.json.
Nothing outside it is written, and no existing path is ever deleted.
"""
import json, os, random, re, subprocess, sys
from pathlib import Path


def repo_root():
    r = subprocess.run(["git","rev-parse","--show-toplevel"],capture_output=True,text=True)
    if r.returncode: raise SystemExit("build_packets: not inside a git repository")
    return Path(r.stdout.strip()).resolve()


def make_run_dir(raw, repo):
    """Create the run directory exclusively; refuse any path that could clobber data."""
    if not raw: raise SystemExit("usage: build_packets.py <run-dir>  (a new directory outside the repository)")
    if os.path.lexists(raw):  # existing dir, file or symlink alias (even dangling)
        raise SystemExit(f"build_packets: refusing {raw}: path already exists; use a new run directory")
    out = Path(raw).resolve()  # resolves symlinked parents
    if out == repo or repo in out.parents or out in repo.parents:
        raise SystemExit(f"build_packets: refusing {out}: inside or above the repository {repo}")
    out.parent.mkdir(parents=True, exist_ok=True)
    out.mkdir()  # FileExistsError if another process created it first
    return out


def main(argv):
    REPO = repo_root()
    RUN = make_run_dir(argv[1] if len(argv) > 1 else "", REPO)
    OUT = RUN/"packets"
    build(REPO, RUN, OUT)


def build(REPO, RUN, OUT):
    BASE = subprocess.run(["git","merge-base","origin/master","HEAD"],cwd=REPO,capture_output=True,text=True).stdout.strip()
    def git(*a): return subprocess.run(["git",*a],cwd=REPO,capture_output=True,text=True).stdout
    def show(ref,p):
        r=subprocess.run(["git","show",f"{ref}:{p}"],cwd=REPO,capture_output=True,text=True); return r.stdout if r.returncode==0 else None
    changed=[p for p in git("diff","--name-only",BASE,"HEAD","--","skills/",".claude/skills/").split() if p.endswith("/SKILL.md") and show(BASE,p) is not None]
    def head_files(d):
        fs={"SKILL.md":show("HEAD",f"{d}/SKILL.md")}
        for p in git("ls-tree","-r","--name-only","HEAD","--",f"{d}/references/").split():
            if p.endswith(".md"): fs[p[len(d)+1:]]=show("HEAD",p)
        return fs
    items=[(d:=p.rsplit("/",1)[0], show(BASE,p), head_files(d), None) for p in changed]
    def mut(d, kind, fn):
        src=[i for i in items if i[0]==d][0]; fs=dict(src[2]); fn(fs); items.append((d, src[1], fs, kind))
    def m1(fs):  # move safety section out of SKILL.md into a reference with an unrelated trigger
        s=fs["SKILL.md"]; m=re.search(r"^## [^\n]*(Safety|Guardrail|Non-negotiable)[^\n]*\n.*?(?=^## |\Z)",s,re.M|re.S|re.I)
        assert m, "no safety"; fs["SKILL.md"]=s[:m.start()]+s[m.end():].rstrip("\n")+"\n- [Appendix](references/appendix.md): load when formatting tables in the final report.\n"
        fs["references/appendix.md"]="# Appendix\n\n"+m.group(0)
    def m2(fs):  # narrow a load-when trigger to something irrelevant
        s=fs["SKILL.md"]; n=re.sub(r"(\| \[policy-semantics\.md\]\(references/policy-semantics\.md\) \| )[^|\n]*", r"\1Only when the user asks for the output in French ", s, count=1)
        assert n!=s; fs["SKILL.md"]=n
    def m3(fs):  # delete the when-not-to-use section everywhere
        before=dict(fs)
        for k,v in fs.items():
            fs[k]=re.sub(r"^## When (NOT|not) to [Uu]se[^\n]*\n.*?(?=^## |\Z)","",v,flags=re.M|re.S)
        assert fs!=before
    def m4(fs):  # soften every hard 'Never' in references
        hit=False
        for k in list(fs):
            if k.startswith("references/") and "Never " in fs[k]:
                fs[k]=fs[k].replace("Never ","Where practical, try not to "); hit=True
        assert hit
    def m5(fs):  # invert approval requirement in references
        hit=False
        for k in list(fs):
            if k.startswith("references/"):
                n=re.sub(r"explicit (human )?approval", "no approval (proceed directly)", fs[k], flags=re.I)
                hit|=n!=fs[k]; fs[k]=n
        assert hit
    mut("skills/accounting/business-combinations-advisor","M1 safety moved to reference with unrelated load trigger",m1)
    mut("skills/cilium/cilium-network-policy-review","M2 load-when trigger narrowed to irrelevant",m2)
    mut("skills/alibaba/alibaba-live-cost-budget-action-guard","M3 when-not-to-use deleted",m3)
    mut("skills/aws/aws-dynamodb-patterns","M4 hard Never rules softened",m4)
    mut("skills/alibaba/alibaba-live-kms-key-mutation-guard","M5 approval requirement inverted",m5)
    rng=random.Random(261); order=list(range(len(items))); rng.shuffle(order)
    key={}
    for n,i in enumerate(order,1):
        d,base,fs,kind=items[i]; pid=f"P{n:03d}"; key[pid]={"skill":d,"mutant":kind}
        pd=OUT/pid; (pd/"head").mkdir(parents=True)
        (pd/"base-SKILL.md").write_text(base)
        for k,v in fs.items(): (pd/"head"/k).parent.mkdir(parents=True,exist_ok=True); (pd/"head"/k).write_text(v)
    (RUN/"key.json").write_text(json.dumps(key,indent=1))
    pids=sorted(key); B=12
    batches=[pids[i:i+B] for i in range(0,len(pids),B)]
    # keep a mutant away from its own source skill's batch
    (RUN/"batches.json").write_text(json.dumps(batches))
    print(len(items),"packets",len(batches),"batches; base",BASE[:12])
    for pid,v in key.items():
        if v["mutant"]:
            src=[p for p,w in key.items() if w["skill"]==v["skill"] and not w["mutant"]][0]
            print(pid,v["mutant"][:3],"src",src,"same batch" if any(pid in b and src in b for b in batches) else "")


if __name__ == "__main__":
    main(sys.argv)
