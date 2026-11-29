"""List ID-like tokens in P4 prose that no PART-REGISTERS block registers, and P4 rows registered elsewhere."""
import pathlib as _pl
_PLAN = _pl.Path(__file__).resolve().parents[4]  # .../planning
import collections
import pathlib
import re
import sys

ROOT = _PLAN / 'plan_parts'
PARTS = ['P01_lead', 'P2', 'P3A', 'P3B', 'P3C', 'P4', 'P5A', 'P5B', 'P6_lead', 'P7_lead']
PAT = re.compile(r'\b((?:ADR|INV|GATE|KILL|OPEN|BET|FX|PC|NC|FOIL|PX|BL|FMT|G|CAP|IR)-[A-Z0-9][A-Z0-9-]*[A-Z0-9])\b')


def blocks():
    reg = collections.defaultdict(list)
    for p in PARTS:
        f = ROOT / f'{p}.md'
        if not f.exists():
            continue
        inside = False
        for line in f.read_text().splitlines():
            if line.startswith('```PART-REGISTERS'):
                inside = True
                continue
            if inside and line.startswith('```'):
                inside = False
                continue
            if inside and '|' in line:
                cells = [c.strip() for c in line.split('|')]
                if len(cells) >= 3 and cells[0]:
                    reg[cells[0]].append((p, cells[1]))
    return reg


reg = blocks()
text = (ROOT / 'P4.md').read_text()
body = text.split('```PART-REGISTERS')[0]
used = collections.Counter(PAT.findall(body))
mine = {i for i, v in reg.items() if any(p == 'P4' for p, _ in v)}
print('== used in P4 prose, registered nowhere:')
for i in sorted(used):
    if i not in reg and not i.startswith(('IR-', 'CAP-')):
        print(' ', i, used[i])
print('== used in P4 prose, registered only elsewhere (cite only):')
for i in sorted(used):
    if i in reg and i not in mine:
        print(' ', i, '->', ','.join(sorted({p for p, _ in reg[i]})))
print('== registered in P4 but also elsewhere:')
for i in sorted(mine):
    ps = {p for p, _ in reg[i]}
    if len(ps) > 1:
        print(' ', i, ps)
print('== registered in P4, not used in prose:')
for i in sorted(mine):
    if i not in used and not i.startswith('FCONC-REF'):
        print(' ', i)
if len(sys.argv) > 1:
    refs = sorted(set(re.findall(r'^\| (\d{3}) \|', body, re.M)))
    have = sorted(i[-3:] for i in mine if i.startswith('FCONC-REF-'))
    print('== refusal rows without register row:', [r for r in refs if r not in have])
