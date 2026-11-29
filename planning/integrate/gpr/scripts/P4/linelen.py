"""Report P4.md lines over 118 columns, split into prose, table, code and register lines."""
import pathlib as _pl
_PLAN = _pl.Path(__file__).resolve().parents[4]  # .../planning
import pathlib
import sys

f = _PLAN / 'plan_parts' / 'P4.md'
lim = int(sys.argv[1]) if len(sys.argv) > 1 else 118
kind = 'prose'
counts = {}
for n, line in enumerate(f.read_text().splitlines(), 1):
    if line.startswith('```PART-REGISTERS'):
        kind = 'reg'
        continue
    if line.startswith('```'):
        kind = 'code' if kind == 'prose' else 'prose'
        continue
    k = kind
    if k == 'prose' and line.startswith('|'):
        k = 'table'
    if len(line) > lim:
        counts[k] = counts.get(k, 0) + 1
        print(f'{k:5} {n:5} {len(line):4} {line[:90]}')
print(counts)
