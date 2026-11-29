#!/usr/bin/env python3
"""Assemble COMPREHENSIVE_PLAN_FOR_FRANKEN_CONCRETE.md from planning/plan_parts.

Usage: python3 -I assemble.py [--out PATH] [--stats]

Deterministic: same inputs give the same bytes. Strips PART-REGISTERS blocks and leading SPINE-CONFLICT
notes (recorded as IR-01…IR-07 in §0.6), fills generated registers, and builds Appendices C and I.
"""
import collections
import json
import pathlib
import re
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import registers  # noqa: E402

PLANNING = HERE.parents[1]
PARTS = PLANNING / 'plan_parts'
ROOT = PLANNING.parent
CLAIMS = ROOT / 'MOR_CLAIMS.jsonl'
DEFAULT_OUT = ROOT / 'COMPREHENSIVE_PLAN_FOR_FRANKEN_CONCRETE.md'


def read(name):
    return (PARTS / f'{name}.md').read_text()


def clean(text):
    """Drop PART-REGISTERS blocks and any SPINE-CONFLICT preamble before the first ## heading."""
    out, inside = [], False
    for line in text.splitlines():
        if line.startswith('```PART-REGISTERS'):
            inside = True
            continue
        if inside:
            if line.startswith('```'):
                inside = False
            continue
        out.append(line)
    lines = out
    first = next((i for i, l in enumerate(lines) if l.startswith('## ')), 0)
    pre = '\n'.join(lines[:first])
    if 'SPINE-CONFLICT' in pre:
        lines = lines[first:]
    while lines and not lines[-1].strip():
        lines.pop()
    return '\n'.join(lines) + '\n'


def split_at(text, marker):
    i = text.find('\n' + marker)
    if i < 0:
        raise SystemExit(f'marker not found: {marker!r}')
    return text[:i + 1], text[i + 1:]


def reg_index():
    by = collections.defaultdict(list)
    for p, i, m, s in registers.blocks():
        by[i].append((p, m, s))
    return by


def table(by, pred, title_cols=('ID', 'Meaning', 'Section')):
    sel = [(i, v) for i, v in by.items() if pred(i)]
    sel.sort(key=lambda iv: registers.sort_key(iv[0]))
    rows = [f'| {" | ".join(title_cols)} |', '|' + '---|' * len(title_cols)]
    for i, v in sel:
        p, m, s = v[0]
        secs = [x[2] for x in v[1:] if x[2] != s]
        sec = s + (f' (restated {", ".join(secs)})' if secs else '')
        rows.append(f'| {i} | {m.replace("|", "/")} | {sec} |')
    return '\n'.join(rows), len(sel)


def fam(*prefixes):
    return lambda i: any(i.startswith(p) for p in prefixes)


CLAIM_RE = re.compile(r'(?<![A-Za-z0-9-])C(0\d\d|10[0-5])(?!\d)')


def claim_citations(body):
    cites = collections.defaultdict(set)
    sec = None
    for line in body.splitlines():
        m = re.match(r'## (\d+A?)\.', line) or re.match(r'## (Appendix [A-I])\.', line)
        if m:
            sec = m.group(1)
            sec = sec if sec.startswith('Appendix') else '§' + sec
            continue
        if sec is None:
            continue
        for cm in CLAIM_RE.finditer(line):
            if line[max(0, cm.start() - 5):cm.start()].endswith('ASTM '):
                continue
            cites['C' + cm.group(1)].add(sec)
    return cites


def sec_key(s):
    if s.startswith('Appendix'):
        return (1000, s)
    m = re.match(r'§(\d+)(A?)', s)
    return (int(m.group(1)), m.group(2))


ABBREV = {'v.', 'vs.', 'e.g.', 'i.e.', 'U.S.', 'No.', 'no.', 'cf.', 'al.', 'Fig.', 'approx.', 'St.', 'Ste.'}


def abridge(s, cap=230):
    s = ' '.join(str(s).split()).replace('|', '/')
    for m in re.finditer(r'(?<=[.;])\s', s):
        if m.start() < 60:
            continue
        if m.start() > cap:
            break
        prev = s[:m.start()].rsplit(' ', 1)[-1]
        if prev in ABBREV or re.fullmatch(r'[A-Z]\.', prev) or re.search(r'\d\.$', prev):
            continue
        return s[:m.start()].rstrip()
    if len(s) <= cap:
        return s
    return s[:cap].rsplit(' ', 1)[0] + ' …'


# Claims an owner statement made moot (IR-13: the franken suite is the owner's own). The ledger is left as audited.
OWNER_NOTE = {cid: ' — moot: the suite is the owner\'s own (IR-13)' for cid in ('C006', 'C007', 'C052')}


def appendix_c(body):
    claims = [json.loads(l) for l in CLAIMS.read_text().splitlines() if l.strip()]
    cites = claim_citations(body)
    counts = collections.Counter(c['status'] for c in claims)
    out = ['## Appendix C. MOR audited findings', '',
           'The modes-of-reasoning run `20261128T204029Z` produced 105 canonical claims, each audited by an independent '
           'auditor who did not author it (§0.2). Statuses: '
           + ', '.join(f'{k} {v}' for k, v in sorted(counts.items(), key=lambda kv: -kv[1])) + '. '
           'Statements are abridged to their first sentence; `MOR_CLAIMS.jsonl` holds the full audited statement, '
           'scope, horizon, evidence and audit record, and `MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md` the '
           'decision report. "Cited in" is computed from this plan\'s text. A claim is cited at its audited status, '
           'never stronger.', '',
           '### C.1 Rejected claims worth remembering', '',
           '| Claim | As proposed (abridged) | Audited correction (abridged) |', '|---|---|---|']
    for c in claims:
        if c['status'] == 'REJECTED':
            out.append(f'| {c["claim_id"]} | {abridge(c.get("original_statement") or c["statement"], 220)} '
                       f'| {abridge(c["statement"], 320)} |')
    out += ['', '### C.2 Ledger', '', '| Claim | Status | Type | Statement (audited, abridged) | Cited in |',
            '|---|---|---|---|---|']
    for c in claims:
        cid = c['claim_id']
        where = ', '.join(sorted(cites.get(cid, ()), key=sec_key)) or '—'
        out.append(f'| {cid} | {c["status"]}{OWNER_NOTE.get(cid, "")} | {c.get("claim_type", "")} | {abridge(c["statement"])} | {where} |')
    return '\n'.join(out) + '\n'


BLOCKS = """| Block | Meaning | Owning sections |
|---|---|---|
| 101–119 | Conduct gates: 101 `LoadPastSpecAge`, 102 discharge past `DischargeTerm`, legal load, HOS, water and w/cm, tolerance, permit | §19–§20 |
| 120–159 | Regulatory status and carbon semantics (B6's 120–150 kept); 130–132 are §20's quality guards (IR-02) | §23–§24, §20 |
| 160–199 | Units, bases, measurand mixing, physics validity box, unsupported family; 176–189 kiln-feed to SCM | §8, §13–§18 |
| 200–249 | Evidence, provenance, staleness, confidentiality and CBI (B6 210 kept) | §7, §12 |
| 250–279 | The data lane: per-operation source rights, mirror, first print, entity resolution (B5 253–258 kept; 252 withdrawn into 275); 260–269 unassigned (IR-13) | §30, §33 |
| 300–399 | Authority, mandate, OT, walls, release (B7 308 and 330–335 kept) | §28 |
| 400–449 | Claim limits: no-claim flags, UU, contrast-only, counterfactual not observable | §7, §11, §22–§26 |
| 450–469 | Solver: budget, gap above bound, infeasible certificate, unadmitted solver | §19–§21, §31 |
| 470–479 | FC-2 supply-chain solver refusals (IR-01) | §13–§17 |
| 500–599 | Integration and substrate: runtime ids, closures, lifts, workers, FA bridge, FQ seam, MCP | §30–§32, §35 |
| 600–699 | Gym: invalid or ineligible request, insufficient power, sealed-truth access, unreleased outcome, foil audit | §27 |
| 700–749 | Fence and antitrust (B6 701–705 kept) | §22, §27 |
| 750–799 | Books and FA: projection vs truth, election, materiality, intercompany | §25 |
| 800–849 | National twin: posterior-only quantity, CBI-derived, district-withheld | §34 |
| 850–899 | Precast, products, packaged goods | §21 |"""


def appendix_i(by):
    tab, n = table(by, fam('FCONC-REF-'), ('Code', 'Name and meaning', 'Section'))
    return ('## Appendix I. Refusal catalog\n\n'
            'Every refusal is a typed envelope with a stable code, a name, an exit code (App. H.7), a fix and '
            '`next_actions`. A refusal is a successful, informative result, never an error to retry blindly. '
            'Codes are never reused; a retired code stays reserved. The catalog below is generated from the '
            f'part registers ({n} codes). Codes cited but owned by another section are listed once, under their '
            'owner.\n\n### I.1 Blocks\n\n' + BLOCKS + '\n\n### I.2 Codes\n\n' + tab + '\n')


def toc(body):
    out = ['## Contents', '']
    for line in body.splitlines():
        if line.startswith('# PART') or line.startswith('# APPENDICES'):
            out.append(f'- **{line[2:].strip()}**')
        elif line.startswith('## ') and not line.startswith('## Contents'):
            title = line[3:].strip()
            out.append(f'  - {title}')
    return '\n'.join(out) + '\n'


PREAMBLE = """# COMPREHENSIVE PLAN FOR FRANKENCONCRETE

> **Read this first.**
> - Design plan v1.1-draft, 2026-11-29 (v1.0 plus the GPR review, §0.2). No code exists, so nothing here is Implemented in the sense of §0.5.
> - No real dispatch claim is promised inside 12 months, and the public forecast lanes may stay descriptive (§1.4).
> - FrankenConcrete owns cement and concrete. Construction aggregates belong to franken_aggregates (`fquarry-`),
>   which this plan consumes by reference and never duplicates (§35).
"""


import textwrap

SIG = re.compile(r'^\s*([-*+]\s|\d+[.)]\s|#|\||>|```)')


def rewrap(text, width=118):
    """Soft-wrap prose lines over `width`; tables, headings and code are left alone."""
    out, code = [], False
    for line in text.split('\n'):
        if line.startswith('```'):
            code = not code
            out.append(line)
            continue
        if code or len(line) <= width or line.lstrip().startswith(('|', '#')):
            out.append(line)
            continue
        m = re.match(r'^(\s*>\s?)?(\s*(?:[-*+]|\d+\.)\s+|\s+)?', line)
        quote, lead = m.group(1) or '', m.group(2) or ''
        first = quote + lead
        cont = quote + ' ' * len(lead)
        rest = line[len(first):]
        done = None
        for w in range(width, width - 12, -1):
            parts = textwrap.wrap(rest, width=w - len(first), break_long_words=False, break_on_hyphens=False)
            if not parts:
                break
            if all(not SIG.match(x) for x in parts[1:]) and all(len(cont + x) <= width or ' ' not in x for x in parts[1:]):
                done = [first + parts[0]] + [cont + x for x in parts[1:]]
                break
        out.extend(done or [line])
    return '\n'.join(out)


def main():
    args = sys.argv[1:]
    out_path = pathlib.Path(args[args.index('--out') + 1]) if '--out' in args else DEFAULT_OUT
    by = reg_index()

    p01 = clean(read('P01_lead'))
    part0, part1 = split_at(p01, '## 1. ')
    p5a = clean(read('P5A'))
    p5a_a, p5a_35 = split_at(p5a, '## 35. ')
    p5b = clean(read('P5B'))
    p5b_body, p5b_apps = split_at(p5b, '## Appendix E. ')

    p6 = clean(read('P6_lead'))
    gates, ng = table(by, fam('GATE-', 'INT-'))
    kills, nk = table(by, fam('KILL-'))
    opens, no = table(by, fam('OPEN-'))
    nclosed = sum(1 for i, v in by.items() if i.startswith('OPEN-') and 'closed' in v[0][1].lower())
    p6 = (p6.replace('<<GATES>>', f'Generated from the part registers: {ng} gates. Each gate\'s arithmetic, inputs and '
                     'fallback are in its owning section.\n\n' + gates)
          .replace('<<KILLS>>', f'{nk} kills.\n\n' + kills)
          .replace('<<OPENS>>', f'{no} OPEN items ({nclosed} already closed and kept for the record), plus the §0.3 owner '
                    'decisions.\n\n' + opens))

    app_h = clean(read('APP_H_lead'))
    foils, _ = table(by, fam('FOIL-'))
    adrs, na = table(by, fam('ADR-'))
    invg, _ = table(by, lambda i: i.startswith('INV-') or i.startswith('G-'))
    other_parts = []
    for title, pred in [('Formats', fam('FMT-')), ('Upstream asks', fam('UA-')), ('Planted exploits', fam('PX-')),
                        ('Baselines', fam('BL-')), ('Real lanes', fam('RL-')), ('Bets', fam('BET-')),
                        ('Known answers registered by parts', fam('KAT-', 'KA-'))]:
        t, n = table(by, pred)
        if n:
            other_parts.append(f'**{title}** ({n}).\n\n{t}\n')
    app_h = (app_h.replace('<<FOILS>>', foils).replace('<<ADRS>>', f'{na} ADRs.\n\n' + adrs)
             .replace('<<INVG>>', invg).replace('<<OTHER>>', '\n'.join(other_parts).rstrip()))

    body = '\n'.join([
        '# PART 0 — DOCUMENT CONTROL\n', part0,
        '# PART I — THESIS\n', part1,
        '# PART II — THE EPISTEMIC CORE\n', clean(read('P2')),
        '# PART III — THE CEMENT AND CONCRETE CHAIN END TO END\n', clean(read('P3A')), clean(read('P3B')),
        clean(read('P3C')),
        '# PART IV — THE GYM, AGENCY AND THE AGENT SURFACE\n', clean(read('P4')),
        '# PART V — SUBSTRATE, SUITE, FRANKENSIM AND DATA\n', p5a_a, p5b_body, p5a_35,
        '# PART VI — VERIFICATION, GATES, KILLS AND RISKS\n', p6,
        '# PART VII — MILESTONES, WORK PACKAGES AND BEADS\n', clean(read('P7_lead')),
        '# APPENDICES\n', clean(read('APP_A_lead')), clean(read('APP_B_lead')),
    ])
    body_for_cites = body + '\n' + '\n'.join([clean(read('APP_D_lead')), p5b_apps, clean(read('APP_G_lead')), app_h])
    body = '\n'.join([body, appendix_c(body_for_cites), clean(read('APP_D_lead')), p5b_apps,
                      clean(read('APP_G_lead')), app_h, appendix_i(by)])
    left = re.findall(r'<<[A-Z]+>>', body)
    if left:
        raise SystemExit(f'unfilled placeholders: {left}')
    text = PREAMBLE + '\n' + toc(body) + '\n' + body
    text = re.sub(r'\n{3,}', '\n\n', text)
    text = rewrap(text)
    out_path.write_text(text)
    if '--stats' in args:
        lines = text.splitlines()
        print(out_path, len(lines), 'lines', len(text.encode()), 'bytes')


if __name__ == '__main__':
    main()
