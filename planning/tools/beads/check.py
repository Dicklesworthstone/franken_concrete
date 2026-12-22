"""Polish checks over the generated bead specs (rounds 7-10). Exit 0 only when every check finds nothing.

Run after gen.py:  python3 -I planning/tools/beads/check.py
"""
import collections
import json
import pathlib
import re
import sys

_ROOT = pathlib.Path(__file__).resolve().parents[3]  # the repository root

B = (_ROOT / 'planning/integrate/beads')
M = json.loads((B / 'model.json').read_text())
R, G = M['reg'], M['gates']
S = json.loads((B / 'specs.json').read_text())
IDRE = re.compile(r'\b(?:FCONC-REF-\d{3}|[A-Z][A-Z0-9]*(?:-[A-Za-z0-9]+)+)\b')
BOLD = re.compile(r'\*\*`?([A-Z][A-Z0-9]*(?:-[A-Za-z0-9]+)+)')
GLOSS, OWNED = '## Ids referenced above', '## Plan specifications this bead owns'
TEMPLATE = {'FMT-GATEREC-1', 'FX-GATEREC-01', 'FMT-GATE-1'}  # explained in prose by the shared test text
OUT_OF_PROGRAM = {'GATE-PROMOTE-CONFIG'}  # IR-11: real config promotion is not a milestone exit


def strip(t, *marks):
    for mk in marks:
        if mk in t:
            h, r = t.split(mk, 1)
            t = h + (r[r.index('\n## '):] if '\n## ' in r else '')
    return t


fails = 0


def report(name, bad, show=6):
    global fails
    fails += bool(bad)
    print(f'{"FAIL" if bad else "ok  "} {name}: {len(bad)}' + (f'  e.g. {bad[:show]}' if bad else ''))


texts = {n['key']: pathlib.Path(n['desc_path']).read_text() for n in S}

# 1. every registered id (not retired) is named in some bead's own content, not only in a derived section
primary = set()
for n in S:
    primary |= set(IDRE.findall(strip(texts[n['key']], GLOSS, OWNED) + ' ' + n['title'] + ' ' + n['acc']))
owned = json.loads((B / 'owners.json').read_text()) if (B / 'owners.json').exists() else {}
lost = [k for k in R if k not in primary and k not in owned and not R[k]['meaning'].lower().startswith('retired')]
report('registered ids no bead owns', lost)

# 1a. every command the plan names is registered or belongs to a seed (IR-31)
verbs = json.loads((B / 'verb_owners.json').read_text())
report('plan commands no bead registers', [v for v, x in verbs.items() if x['seed'] not in texts])

# 1b. no decision falls due before the first bead that names or owns it
level = {n['key']: min([int(x[1]) for x in n['labels'] if re.fullmatch(r'm\d', x)] or [9]) for n in S}
first = {}
for n in S:
    for i in set(IDRE.findall(strip(texts[n['key']], GLOSS, OWNED) + ' ' + n['title'] + ' ' + n['acc'])):
        first[i] = min(first.get(i, 9), level[n['key']])
for i, x in owned.items():
    first[i] = min(first.get(i, 9), level[x['seed']])
late = []
for k, v in R.items():
    due = re.search(r'\bM([0-4])\b', v['meaning'])
    if k.startswith('OPEN-') and due and first.get(k, 9) > int(due.group(1)):
        late.append(f'{k}: due M{due.group(1)}, first bead M{first.get(k, 9)}')
report('decisions due before any bead that names them', late)

# 2. every registered id a bead's body uses is explained in that bead (bold definition or glossary)
unexplained = []
for n in S:
    t = texts[n['key']]
    have = set(BOLD.findall(t)) | set(re.findall(r'^#+ `?([A-Z][A-Z0-9]*(?:-[A-Za-z0-9]+)+)', t, re.M))
    for i in set(IDRE.findall(strip(t, GLOSS))):
        if i in R and i not in have and i not in TEMPLATE:
            unexplained.append(f'{n["key"]}:{i}')
report('ids used but not explained in their bead', unexplained)

# 3. every (gate, milestone) pair in §41 has a gate bead; a recurring bead's leg counts for any milestone
have = collections.defaultdict(set)
for n in S:
    if '/GATE-' in n['key'] or '/INT-' in n['key']:
        g = n['key'].split('/')[1].split('#')[0]
        have[g] |= {lab.upper() for lab in n['labels'] if re.fullmatch(r'm\d|recurring', lab)}
pairs = [f'{g}@{ms}' for g, v in G.items() for ms in (v.get('ms41') or [])
         if g not in OUT_OF_PROGRAM and ms not in have[g] and 'RECURRING' not in have[g]]
report('§41 gate-milestone pairs without a gate bead', pairs)
report('gates without any bead', [g for g in G if not have[g] and g not in OUT_OF_PROGRAM])

# 4. rendering: code fences balanced; every pipe table has a blank line before it and a separator after its header
fence = [k for k, t in texts.items() if t.count('```') % 2]
report('beads with an unbalanced code fence', fence)
tables = []
for k, t in texts.items():
    L = t.split('\n')
    for i, ln in enumerate(L):
        if ln.startswith('|') and (i == 0 or not L[i - 1].startswith('|')):
            if (i > 0 and L[i - 1].strip()) or not (i + 1 < len(L) and re.match(r'^\|\s*:?-{3}', L[i + 1])):
                tables.append(f'{k}@{i + 1}')
report('pipe tables that will not render', tables)

# 5. structure: tests in every work bead; Success Criteria in every epic; acceptance never empty; unique external refs
report('work beads without a tests section',
       [n['key'] for n in S if not re.match(r'M\d$', n['key']) and '## Tests and logging' not in texts[n['key']]])
report('epics without Success Criteria', [n['key'] for n in S if n['type'] == 'epic' and '## Success Criteria' not in texts[n['key']]])
report('beads with empty acceptance', [n['key'] for n in S if not n['acc'].strip()])
ext = collections.Counter(n['ext'] for n in S)
report('duplicate external refs', [e for e, c in ext.items() if c > 1])

# 6. edges: every dependency names a spec; every child's parent exists
keys = {n['key'] for n in S}
report('dangling dependencies', [f'{n["key"]}->{d}' for n in S for d in n.get('deps', []) if d not in keys])
report('children with a missing parent', [n['key'] for n in S if n.get('parent') and n['parent'] not in keys])

print('beads:', len(S), '| owned ids:', len(owned), '| checks failed:', fails)
sys.exit(1 if fails else 0)
