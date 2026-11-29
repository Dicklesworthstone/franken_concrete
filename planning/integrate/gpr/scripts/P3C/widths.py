"""Report lines over 118 characters (unicode-aware) in a file. Usage: python3 -I widths.py <file>"""
import pathlib as _pl
_PLAN = _pl.Path(__file__).resolve().parents[4]  # .../planning
import sys

path = sys.argv[1] if len(sys.argv) > 1 else _PLAN / 'plan_parts' / 'P3C.md'
bad = 0
for n, line in enumerate(open(path, encoding='utf-8').read().splitlines(), 1):
    if len(line) > 118:
        bad += 1
        print(f'{n}: {len(line)}: {line[:90]}...')
print('over-118 lines:', bad, '; total lines:', n)
