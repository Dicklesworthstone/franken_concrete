#!/usr/bin/env python3
"""Cross-reference checks on the assembled plan.

Usage: python3 -I xref.py PLAN.md [--verbose]
Reports: undefined IDs by family, dangling § references, over-width prose lines.
"""
import collections
import pathlib
import re
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import registers  # noqa: E402

# CAP, FX and PC added for the GPR revision (IR-22, IR-25); NC is left out because NC-ND is a licence name.
FAMS = r'(?:GATE|KILL|OPEN|ADR|BET|FOIL|PX|RL|UA|FMT|INV|BL|KAT|INT|RISK|PM-CON|WP|BD|CAP|FX|PC)'
ID_RE = re.compile(r'(?<![A-Za-z0-9_-])(' + FAMS + r'-[A-Z0-9][A-Za-z0-9-]*[A-Za-z0-9])')
REF_RE = re.compile(r'FCONC-REF-(\d{3})')
SEC_RE = re.compile(r'§(\d+A?)(?:\.(\d+))?')
SPINE_DEFINED = re.compile(r'^(FOIL-(ACC-(MAX|MIN|FLOOR)|DSP-(NULL|UTIL)|CAP-LIQ|MKT-GOUGE|KPI-DENSE)|INV-P[1-9]'
                           r'|ADR-PROG-\d+|ADR-NAME-01|ADR-WEDGE-01|BET-[1-7]|RISK-\d+|PM-CON-\d+|WP-\d+|BD-\d+[a-z]?'
                           r'|FOIL-CON-.*)$')


def main():
    path = pathlib.Path(sys.argv[1])
    verbose = '--verbose' in sys.argv
    text = path.read_text()
    lines = text.splitlines()
    defined = {i for _, i, _, _ in registers.blocks()}
    # headings present
    secs, subs = set(), set()
    for l in lines:
        m = re.match(r'## (\d+A?)\. ', l)
        if m:
            secs.add(m.group(1))
        m = re.match(r'### (\d+A?)\.(\d+)', l)
        if m:
            subs.add((m.group(1), m.group(2)))
        m = re.match(r'## (0)\.(\d+) ', l)
        if m:
            secs.add('0')
            subs.add(('0', m.group(2)))
    undefined = collections.defaultdict(list)
    dangling = collections.defaultdict(list)
    refs_cited = collections.defaultdict(list)
    wide = []
    in_code = False
    for n, l in enumerate(lines, 1):
        if l.startswith('```'):
            in_code = not in_code
        for m in ID_RE.finditer(l):
            i = m.group(1)
            if i.endswith('-') or re.search(r'-(n|nn|nnn|x|\*)$', i) or '<' in i or l[m.end():m.end() + 2] == '-<':
                continue
            if i in defined or SPINE_DEFINED.match(i):
                continue
            # KAT-n is shorthand for KAT-FSIM-n, defined by the §32.5 table (1–21)
            if re.fullmatch(r'KAT-(\d+)', i) and 1 <= int(i[4:]) <= 21:
                continue
            # ranges App G.1 defines: PX-CON-01…24 (R2), PX-ACC-01…25 (R4), KAT-CON-00…28 (R4)
            m2 = re.fullmatch(r'(PX-CON|PX-ACC|KAT-CON)-(\d\d)', i)
            if m2 and int(m2.group(2)) <= {'PX-CON': 24, 'PX-ACC': 25, 'KAT-CON': 28}[m2.group(1)]:
                continue
            # tolerate range forms like GATE-REG-01…04 (prefix defined) and family stems
            if any(d.startswith(i + '-') for d in defined):
                continue
            undefined[i].append(n)
        for m in REF_RE.finditer(l):
            refs_cited['FCONC-REF-' + m.group(1)].append(n)
        for m in SEC_RE.finditer(l):
            s, sub = m.group(1), m.group(2)
            ctx = l[max(0, m.start() - 12):m.start()]
            if re.search(r'(spine|ADJ|B\d|X\d|R\d|DR|MP|TRN|ASTM|CFR|IRC|Topic|ASC|ACI|ACI 318(?:-\d+)?|section)\s*$', ctx, re.I):
                continue
            if s not in secs:
                dangling['§' + s].append(n)
            elif sub and (s, sub) not in subs and s not in ('0',):
                dangling[f'§{s}.{sub}'].append(n)
        if not in_code and not l.lstrip().startswith('|') and len(l) > 118 and not l.startswith('#'):
            wide.append(n)
    ref_undef = {r: v for r, v in refs_cited.items() if r not in defined}
    print(f'lines {len(lines)}; sections {len(secs)}; subsections {len(subs)}')
    print(f'undefined ids: {len(undefined)}')
    for i, v in sorted(undefined.items(), key=lambda kv: (-len(kv[1]), kv[0]))[:200 if verbose else 60]:
        print(f'  {i}: {len(v)}× lines {v[:6]}')
    print(f'undefined FCONC-REF codes: {len(ref_undef)}')
    for i, v in sorted(ref_undef.items()):
        print(f'  {i}: lines {v[:6]}')
    print(f'dangling § refs: {len(dangling)}')
    for i, v in sorted(dangling.items()):
        print(f'  {i}: lines {v[:8]}')
    print(f'prose lines > 118 cols: {len(wide)} (first: {wide[:15]})')


if __name__ == '__main__':
    main()
