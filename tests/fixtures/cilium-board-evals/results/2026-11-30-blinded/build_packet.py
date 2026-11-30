"""Build a blinded grading packet: per scenario, criteria + two responses labelled A/B (seeded)."""
import json, random, re, sys
E, repo = sys.argv[1], sys.argv[2]
sc = {s['id']: s for s in json.load(open(f'{repo}/tests/fixtures/cilium-board-evals/scenarios.json'))['scenarios']}
def split(path):
    t = open(path).read().split('\n## Files read')[0]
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
open(f'{E}/packet.md', 'w').write('\n---\n\n'.join(out)); json.dump(key, open(f'{E}/key.json', 'w'), indent=1)
print(len(out), 'scenarios;', sum(len(x) for x in spec.values()), 'spec chars;', sum(len(x) for x in gen.values()), 'gen chars')
