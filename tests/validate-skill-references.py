#!/usr/bin/env python3
"""Gate: skill/agent reference links resolve, and evidence ledgers are traceable.

Two checks, both deterministic (no network, no wall clock):

1. Every relative Markdown link in a ``SKILL.md``, ``AGENT.md`` or skill
   ``references/*.md`` file resolves to a file on disk. Progressive disclosure
   depends on these links: a broken one silently drops guidance the entry point
   promised to load.

2. Every plain-text ``references/<file>.md`` mention in a ``SKILL.md`` (for
   example a routing table cell) names a file that exists. Skills often route
   by path in prose rather than by Markdown link, and a promised reference
   that does not exist is the same silent gap as a broken link. Pre-existing
   gaps are listed in ``KNOWN_MISSING_REFERENCES`` so that no new one can be
   added; fixing one forces its removal from the list.

3. Any skill or agent directory that ships ``references/evidence-ledger.md``
   opts into claim-to-source traceability:

   * every ledger row has a unique evidence ID, an ``https`` URL on an
     allow-listed provider documentation host, a ``YYYY-MM-DD`` retrieval date
     and a status of ``VERIFIED``, ``UNVERIFIED`` or ``CONFLICT``;
   * every ``[EVIDENCE-ID]`` marker cited in that directory's Markdown exists in
     its ledger (no citation to nothing);
   * every ledger row is cited at least once outside the ledger (no orphan
     evidence that nothing depends on).

The allow-list is deliberately narrow: a ledger proves provider behaviour, so
its sources must be the provider's own documentation or SDK repositories.
Extend ``OFFICIAL_SOURCES`` only with a provider-owned host or org. The one
documented exception is ``nnethercote.github.io``, pinned to a single page; its
comment in ``OFFICIAL_SOURCES`` says why and what it may support.

Usage: python3 tests/validate-skill-references.py
"""
from __future__ import annotations

import re
import sys
from pathlib import Path
from urllib.parse import urlparse

REPO = Path(__file__).resolve().parent.parent

# host -> allowed path prefixes ("" = any path on that host)
OFFICIAL_SOURCES: dict[str, tuple[str, ...]] = {
    "docs.oracle.com": ("",),
    "docs.aws.amazon.com": ("",),
    # Provider-owned pricing pages are the authority for billing dimensions in the
    # NoSQL operations references (Cost sections record dimensions, never prices).
    "aws.amazon.com": ("/documentdb/pricing/", "/keyspaces/pricing/", "/dynamodb/pricing/"),
    "learn.microsoft.com": ("",),
    "firebase.google.com": ("/docs/",),
    "cloud.google.com": ("/",),
    "docs.cloud.google.com": ("/",),
    "www.alibabacloud.com": ("/help/",),
    "support.huaweicloud.com": ("/",),
    # Managed MongoDB documentation for the smaller clouds' NoSQL operations references.
    "www.scaleway.com": ("/en/docs/",),
    "help.ovhcloud.com": ("/csm/",),
    "docs.ovhcloud.com": ("/",),
    "docs.ionos.com": ("/cloud/",),
    # Provider-owned CLI references for the NoSQL audit commands: Alibaba's OpenAPI
    # portal CLI pages, and the Scaleway and OVHcloud CLI repositories' command docs.
    "api.alibabacloud.com": ("/api-tools/cli/",),
    # Atlassian developer documentation (Rovo MCP Server guides, Jira Cloud rate limiting)
    # for the atlassian-rovo-mcp-integration ledger; github.com/atlassian/ is the
    # vendor-maintained Rovo MCP Server repository.
    "developer.atlassian.com": ("/cloud/",),
    # Atlassian Support's own admin documentation, pinned to the security-and-access-policies
    # docs (organization-admin controls for the Rovo MCP Server, such as its Permissions tab);
    # the rest of the host stays out, and community.atlassian.com is a different host.
    "support.atlassian.com": ("/security-and-access-policies/docs/",),
    # Cilium board ledgers: the Cilium project's own documentation, its source and release
    # repository (github.com/cilium/, raw files served from the same org), its sibling project
    # Tetragon, and the Gateway API project whose APIs Cilium implements.
    "docs.cilium.io": ("/en/",),
    "tetragon.io": ("/docs/",),
    "gateway-api.sigs.k8s.io": ("/",),
    "raw.githubusercontent.com": ("/cilium/",),
    # Kyverno board ledgers (skills/kyverno/*): the Kyverno project's own documentation, its
    # versioned v1.18 documentation site (legacy ClusterPolicy defaults), and its source repository
    # at release tags (github.com/kyverno/); the Kubernetes project's documentation for admission
    # webhooks, ValidatingAdmissionPolicy and network policy (shared by the Cilium and Kyverno
    # boards); and Istio's documentation for mesh referral claims.
    "kyverno.io": ("/docs/",),
    "release-1-18-0.kyverno.io": ("/docs/",),
    "kubernetes.io": ("/docs/",),
    "istio.io": ("/latest/docs/",),
    # Rust board ledgers (skills/rust/*): the Rust project's own documentation (Reference,
    # std/core, Cargo Book, Rustonomicon, edition guide, rustc book) and its source org
    # (github.com/rust-lang/, which also hosts Miri); plus maintainer documentation for the
    # specific tools the board's rules cite. docs.rs serves every published crate, so it is
    # pinned to the crates cited (Tokio, tokio-util's TaskTracker, Loom) rather than allowed
    # wholesale; the
    # trailing slash keeps lookalike crate names (`/tokio-evil/`) out. cargo-vet is
    # documented by Mozilla, Kani by the model-checking org, and SLSA by its spec site.
    # Exception to the provider-owned rule: nnethercote.github.io is an individual
    # maintainer's personal GitHub Pages site hosting the Rust Performance Book, a community
    # book rather than a normative spec. It is pinned to the one benchmarking-method page,
    # and the rows citing it word themselves as community guidance; any claim about Cargo or
    # rustc behaviour must cite doc.rust-lang.org instead. Lookalike/traversal probes:
    # tests/rust-board-suite.
    "doc.rust-lang.org": ("/reference/", "/std/", "/core/", "/cargo/", "/nomicon/", "/edition-guide/", "/rustc/"),
    "docs.rs": ("/tokio/", "/tokio-util/", "/loom/"),
    "mozilla.github.io": ("/cargo-vet/",),
    "model-checking.github.io": ("/kani/",),
    "nnethercote.github.io": ("/perf-book/benchmarking.html",),
    "slsa.dev": ("/spec/",),
    "github.com": ("/oracle/", "/aws/", "/awslabs/", "/Azure/", "/googleapis/", "/aliyun/", "/scaleway/", "/ovh/", "/atlassian/", "/cilium/", "/kyverno/", "/rust-lang/"),
    # GitHub Pages of the github.com/oracle organisation (Oracle NoSQL Node.js SDK reference).
    "oracle.github.io": ("/nosql-node-sdk/",),
}

# Pre-existing, unrelated debt: these SKILL.md files route to reference files
# that were never written. Listed so the gate blocks *new* gaps today; remove an
# entry when its file is written (the gate fails on stale entries). Do not add
# to this list to get green - write the reference or drop the promise instead.
KNOWN_MISSING_REFERENCES: dict[str, set[str]] = {
    "skills/gcp/gcp-alloydb-ai-developer": {
        "references/ai-functions.md", "references/alloydb-omni.md", "references/hybrid-search.md",
        "references/iam-security.md", "references/model-endpoints.md", "references/vector-search.md",
    },
    "skills/gcp/gcp-firebase-developer": {
        "references/app-check.md", "references/auth.md", "references/emulators.md",
        "references/extensions.md", "references/functions.md", "references/hosting.md",
        "references/security-rules.md",
    },
    "skills/gcp/gcp-gemini-api-developer": {
        "references/batch.md", "references/caching.md", "references/embeddings.md",
        "references/live-api.md", "references/migration.md", "references/safety.md",
        "references/structured-output.md", "references/text-multimodal.md", "references/tools.md",
        "references/tuning.md",
    },
    "skills/gcp/gcp-networking-observability": {
        "references/cloud-nat-analysis.md", "references/connectivity-tests.md",
        "references/firewall-analysis.md", "references/metrics-analysis.md",
        "references/threat-analysis.md", "references/vpc-flow-analysis.md",
    },
}

LINK_RE = re.compile(r"\]\(([^)\s]+)\)")
PLAIN_REF_RE = re.compile(r"(?<![\w/.-])(references/[A-Za-z0-9._/-]+\.md)")
EVIDENCE_ID = r"[A-Z][A-Z0-9]*(?:-[A-Z0-9]+)*-E\d{2,}"
MARKER_RE = re.compile(r"\[(" + EVIDENCE_ID + r")\]")
ROW_RE = re.compile(r"^\|\s*(" + EVIDENCE_ID + r")\s*\|(.*)\|\s*$")
DATE_RE = re.compile(r"^\d{4}-\d{2}-\d{2}$")
STATUSES = {"VERIFIED", "UNVERIFIED", "CONFLICT"}
LEDGER_COLUMNS = 5  # claim | source URL | section | retrieved | status


def markdown_files() -> list[Path]:
    files: list[Path] = []
    for root in ("skills", "agents"):
        base = REPO / root
        files += base.rglob("SKILL.md")
        files += base.rglob("AGENT.md")
        files += base.rglob("references/**/*.md")  # includes references/commands/** guides
    return sorted(set(files))


def strip_code(text: str) -> str:
    """Drop fenced and inline code so example syntax is never read as a link."""
    text = re.sub(r"```.*?```", "", text, flags=re.S)
    return re.sub(r"`[^`\n]*`", "", text)


def check_links(errors: list[str]) -> int:
    checked = 0
    for path in markdown_files():
        for match in LINK_RE.finditer(strip_code(path.read_text(encoding="utf-8"))):
            target = match.group(1).split("#", 1)[0]
            if not target or re.match(r"^[a-z][a-z0-9+.-]*:", target):
                continue  # pure anchor, or an absolute URL / mailto
            checked += 1
            if not (path.parent / target).exists():
                errors.append(f"{path.relative_to(REPO)}: broken relative link '{target}'")
    return checked


def check_plain_references(errors: list[str]) -> int:
    checked = 0
    seen_dirs: set[str] = set()
    for skill_md in sorted((REPO / "skills").rglob("SKILL.md")):
        rel_dir = skill_md.parent.relative_to(REPO).as_posix()
        seen_dirs.add(rel_dir)
        known = KNOWN_MISSING_REFERENCES.get(rel_dir, set())
        for ref in sorted(set(PLAIN_REF_RE.findall(skill_md.read_text(encoding="utf-8")))):
            checked += 1
            exists = (skill_md.parent / ref).exists()
            if not exists and ref not in known:
                errors.append(f"{rel_dir}/SKILL.md: names '{ref}', which does not exist")
            elif exists and ref in known:
                errors.append(f"{rel_dir}: '{ref}' now exists; remove it from KNOWN_MISSING_REFERENCES")
    for rel_dir in sorted(set(KNOWN_MISSING_REFERENCES) - seen_dirs):
        errors.append(f"KNOWN_MISSING_REFERENCES lists '{rel_dir}', which has no SKILL.md")
    return checked


# Paths on an allow-listed code host that carry user-generated content rather than the owner's
# documentation or source: an issue, discussion, pull request or wiki page under an allowed org is
# still written by anyone, so it cannot stand as provider evidence.
USER_CONTENT_SEGMENTS = {"issues", "discussions", "pull", "pulls", "wiki", "compare"}
# github.com path segments (after /owner/repo/) whose next segment is a git ref.
GITHUB_REF_SEGMENTS = {"blob", "tree", "raw"}
# GitHub serves any commit in a repository's fork network under the parent's path, so a commit SHA
# (abbreviated or full) can point at a fork's commit that the owner never wrote or reviewed.
COMMIT_SHA_RE = re.compile(r"[0-9a-f]{7,40}", re.I)  # used with fullmatch


def official(url: str) -> bool:
    """Return True only for an https URL on an allow-listed host and path prefix.

    Rejected, so that the prefix check cannot be made to lie or to vouch for non-owner content:

    * userinfo, an explicit port, or a malformed port (``:abc``, ``:99999``) in the authority;
    * percent-encoded dots or slashes, backslashes, or ``.``/``..`` segments in the path, which
      would let ``github.com/cilium/../attacker/`` pass a ``startswith("/cilium/")`` test;
    * user-written content: on github.com a ``USER_CONTENT_SEGMENTS`` segment after
      ``/owner/repo/`` (compared case-insensitively, since GitHub routes ``/Issues/`` too), and on
      raw.githubusercontent.com a ``refs/pull/`` ref (a pull request's head or merge commit);
    * commit-SHA references, which can resolve to a fork's commit served under the parent repo:
      github.com ``/commit/`` and ``/commits/`` pages, and a 7-40 character hexadecimal ref in
      github.com ``blob``/``tree``/``raw`` URLs or in raw.githubusercontent.com
      ``/owner/repo/<ref>/`` URLs. Tags (``v1.20.5``) and branch names (``main``) stay accepted.
    """
    parsed = urlparse(url)
    if parsed.scheme != "https" or parsed.hostname not in OFFICIAL_SOURCES:
        return False
    try:
        port = parsed.port
    except ValueError:  # non-numeric or out-of-range port
        return False
    if "@" in parsed.netloc or port is not None:
        return False
    lowered = parsed.path.lower()
    if "%2e" in lowered or "%2f" in lowered or "\\" in parsed.path:
        return False
    segments = parsed.path.split("/")
    if any(seg in (".", "..") for seg in segments):
        return False
    if parsed.hostname == "github.com" and len(segments) > 3:
        kind = segments[3].lower()
        if kind in USER_CONTENT_SEGMENTS or kind in ("commit", "commits"):
            return False
        if kind in GITHUB_REF_SEGMENTS and len(segments) > 4 and COMMIT_SHA_RE.fullmatch(segments[4]):
            return False
    if parsed.hostname == "raw.githubusercontent.com":
        if "/refs/pull/" in lowered:
            return False
        if len(segments) > 3 and COMMIT_SHA_RE.fullmatch(segments[3]):
            return False
    return any(parsed.path.startswith(prefix) for prefix in OFFICIAL_SOURCES[parsed.hostname])


def check_ledger(ledger: Path, errors: list[str]) -> int:
    rel = ledger.relative_to(REPO)
    ids: dict[str, int] = {}
    for lineno, line in enumerate(ledger.read_text(encoding="utf-8").splitlines(), 1):
        row = ROW_RE.match(line.strip())
        if not row:
            continue
        evidence_id = row.group(1)
        cells = [c.strip() for c in row.group(2).split("|")]
        where = f"{rel}:{lineno} {evidence_id}"
        if evidence_id in ids:
            errors.append(f"{where}: duplicate evidence ID (first at line {ids[evidence_id]})")
        ids[evidence_id] = lineno
        if len(cells) != LEDGER_COLUMNS:
            errors.append(f"{where}: expected {LEDGER_COLUMNS} columns after the ID, found {len(cells)}")
            continue
        claim, source, _section, retrieved, status = cells
        url = re.sub(r"^<|>$", "", source)
        if len(claim) < 10:
            errors.append(f"{where}: claim text is missing or too short")
        if not official(url):
            errors.append(f"{where}: source '{url}' is not an https URL on an allow-listed provider host")
        if not DATE_RE.match(retrieved):
            errors.append(f"{where}: retrieved date '{retrieved}' is not YYYY-MM-DD")
        if status not in STATUSES:
            errors.append(f"{where}: status '{status}' not in {sorted(STATUSES)}")
    if not ids:
        errors.append(f"{rel}: ledger has no evidence rows")
        return 0

    cited: set[str] = set()
    for md in ledger.parent.parent.rglob("*.md"):
        if md == ledger:
            continue
        for marker in MARKER_RE.findall(md.read_text(encoding="utf-8")):
            cited.add(marker)
            if marker not in ids:
                errors.append(f"{md.relative_to(REPO)}: cites [{marker}] which is not in {rel}")
    for orphan in sorted(set(ids) - cited):
        errors.append(f"{rel}: {orphan} is never cited outside the ledger")
    return len(ids)


def main() -> int:
    errors: list[str] = []
    links = check_links(errors)
    plain = check_plain_references(errors)
    ledgers = sorted((REPO / "skills").rglob("references/evidence-ledger.md"))
    ledgers += sorted((REPO / "agents").rglob("references/evidence-ledger.md"))
    rows = sum(check_ledger(ledger, errors) for ledger in ledgers)
    if errors:
        print("validate-skill-references: FAIL", file=sys.stderr)
        for error in errors:
            print(f"  - {error}", file=sys.stderr)
        return 1
    print(
        f"validate-skill-references: OK ({links} relative links and {plain} plain-text reference paths resolved; "
        f"{len(ledgers)} evidence ledgers, {rows} rows traced)"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
