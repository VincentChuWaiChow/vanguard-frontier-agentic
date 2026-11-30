"""Build a blinded grading packet: per scenario, criteria + two responses labelled A/B (seeded)."""
import json, random, re, sys
from pathlib import Path
E, repo = sys.argv[1], sys.argv[2]
sc = {s['id']: s for s in json.loads(Path(f'{repo}/tests/fixtures/cilium-board-evals/scenarios.json').read_text())['scenarios']}
def split(path):
    t = Path(path).read_text().split('\n## Files read')[0]
    parts = re.split(r'^## (S\d\d[^\n]*)\n', t, flags=re.M)
    return {parts[i].strip().split()[0]: parts[i+1].strip() for i in range(1, len(parts), 2)}
spec, gen = {}, {}
for b in ('b1', 'b2', 'b3'):
    spec.update(split(f'{E}/{b}-specialist-responses.md')); gen.update(split(f'{E}/{b}-generalist-responses.md'))
rng = random.Random(20261130); key = {}; out = []
for sid in sorted(sc):
    a_is_spec = rng.random() < 0.5; key[sid] = 'A=specialist' if a_is_spec else 'A=generalist'
    A, B = (spec[sid], gen[sid]) if a_is_spec else (gen[sid], spec[sid])
    s = sc[sid]
    out.append(f"# {sid}\n\nRequest: {s['request']}\n\nEvidence: {s['evidence']}\n\nMUST: {json.dumps(s['must'])}\nMUST NOT: {json.dumps(s['must_not'])}\n\n## Response A\n\n{A}\n\n## Response B\n\n{B}\n")
Path(f'{E}/packet.md').write_text('\n---\n\n'.join(out)); Path(f'{E}/key.json').write_text(json.dumps(key, indent=1))
print(len(out), 'scenarios;', sum(len(x) for x in spec.values()), 'spec chars;', sum(len(x) for x in gen.values()), 'gen chars')
