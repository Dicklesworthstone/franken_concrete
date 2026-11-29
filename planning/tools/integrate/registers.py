#!/usr/bin/env python3
"""Parse PART-REGISTERS blocks from plan parts; report collisions; emit register tables (Markdown).

Usage: python3 -I registers.py report | json | <FAMILY-or-prefix>   (e.g. GATE, KILL, OPEN, REF, ADR, UA-FSIM)
"""
import collections
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2] / 'plan_parts'
PARTS = ['P01_lead', 'P2', 'P3A', 'P3B', 'P3C', 'P4', 'P5A', 'P5B', 'P6_lead', 'P7_lead']


def blocks():
    out = []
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
                    out.append((p, cells[0], cells[1], cells[2]))
    return out


def family(i):
    if i.startswith('FCONC-REF-'):
        return 'REF'
    m = re.match(r'([A-Z]+)', i)
    return m.group(1) if m else 'OTHER'


def sort_key(i):
    m = re.search(r'(\d+)', i)
    return (re.sub(r'\d+', '#', i), int(m.group(1)) if m else 0, i)


def main():
    rows = blocks()
    by = collections.defaultdict(list)
    for p, i, m, s in rows:
        by[i].append((p, m, s))
    coll = {i: v for i, v in by.items() if len({x[0] for x in v}) > 1}
    mode = sys.argv[1] if len(sys.argv) > 1 else 'report'
    if mode == 'report':
        fams = collections.Counter(family(i) for i in by)
        print('rows', len(rows), 'unique', len(by), dict(fams.most_common()))
        print('cross-part collisions:', len(coll))
        for i, v in sorted(coll.items(), key=lambda kv: sort_key(kv[0])):
            print(' ', i, '::', ' || '.join(f'{p}:{s}:{m[:70]}' for p, m, s in v))
    elif mode == 'json':
        json.dump(by, sys.stdout, ensure_ascii=False, indent=0)
    else:
        sel = [(i, v) for i, v in by.items() if family(i) == mode or i.startswith(mode)]
        sel.sort(key=lambda iv: sort_key(iv[0]))
        print('| ID | Meaning | Section | Part |')
        print('|---|---|---|---|')
        for i, v in sel:
            p, m, s = v[0]
            extra = '' if len(v) == 1 else f' (also {", ".join(x[0] for x in v[1:])})'
            print(f'| {i} | {m.replace("|", "/")} | {s} | {p}{extra} |')


if __name__ == '__main__':
    main()
