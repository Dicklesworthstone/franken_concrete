import pathlib as _pl
_PLAN = _pl.Path(__file__).resolve().parents[4]  # .../planning
import sys

path = sys.argv[1] if len(sys.argv) > 1 else _PLAN / 'plan_parts' / 'P5B.md'
in_code = False
bad = []
code_wide = []
for n, l in enumerate(open(path, encoding='utf-8').read().splitlines(), 1):
    if l.startswith('```'):
        in_code = not in_code
        continue
    if in_code:
        if len(l) > 118 and not ('|' in l and l.count('|') >= 2):
            code_wide.append((n, len(l)))
        continue
    if l.startswith('|') or l.startswith('#'):
        continue
    if len(l) > 118:
        bad.append((n, len(l)))
print('prose >118:', bad)
print('code >118 (non-register):', code_wide)
