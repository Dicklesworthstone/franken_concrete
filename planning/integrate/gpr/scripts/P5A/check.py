import pathlib as _pl
_PLAN = _pl.Path(__file__).resolve().parents[4]  # .../planning
import pathlib
import re
import sys

root = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else _PLAN / 'plan_parts'
parts = ['P01_lead', 'P2', 'P3A', 'P3B', 'P3C', 'P4', 'P5A', 'P5B', 'P6_lead', 'P7_lead']
reg = {}
for p in parts:
    f = root / f'{p}.md'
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
            i = line.split('|')[0].strip()
            reg.setdefault(i, p)

lines = (root / 'P5A.md').read_text().splitlines()
inreg = False
incode = False
pat = re.compile(r'\b(?:FCONC-REF-\d+|(?:ADR|INV|GATE|FX|PX|KILL|OPEN|UA|FMT|BET|INT|G)-[A-Z0-9]+(?:-[A-Z0-9]+)*)\b')
missing = {}
long_prose = []
for n, l in enumerate(lines, 1):
    if l.startswith('```PART-REGISTERS'):
        inreg = True
        continue
    if inreg and l.startswith('```'):
        inreg = False
        continue
    if not inreg and l.startswith('```'):
        incode = not incode
        continue
    if inreg:
        continue
    if len(l) > 118 and not l.startswith('|'):
        long_prose.append((n, len(l), 'CODE' if incode else 'PROSE', l[:60]))
    for m in pat.finditer(l):
        i = m.group(0)
        if i not in reg:
            missing.setdefault(i, n)
print('long non-table lines:')
for x in long_prose:
    print(' ', x)
print('ids used in P5A prose but in no register:')
for i, n in sorted(missing.items(), key=lambda kv: kv[1]):
    print(' ', n, i)
