"""Generate bead specs (title, type, priority, labels, parent, deps, description, acceptance) from model.json."""
import json
import pathlib
import re

_ROOT = pathlib.Path(__file__).resolve().parents[3]  # the repository root

HERE = pathlib.Path(__file__).parent
PLAN = (_ROOT / 'planning')
STATE = (_ROOT / 'planning/integrate/beads')
M = json.loads((STATE / 'model.json').read_text())
REG, SEC, GATES, ROWS, ORDER, WPS = M['reg'], M['sec'], M['gates'], M['rows'], M['order'], M['wps']
P7 = (PLAN / 'plan_parts' / 'P7_lead.md').read_text().split('\n')
APPH = (PLAN / 'plan_parts' / 'APP_H_lead.md').read_text().split('\n')
P01 = (PLAN / 'plan_parts' / 'P01_lead.md').read_text().split('\n')
OUT = STATE
(OUT / 'desc').mkdir(parents=True, exist_ok=True)
GID = r'\b(?:GATE-[A-Z0-9]+(?:-[A-Z0-9]+)*|INT-[A-Z]+-\d{3})\b'
ANYID = r'\b(?:FCONC-REF-\d{3}|[A-Z][A-Z0-9]*(?:-[A-Z0-9]+)+)\b'
MS_TITLE = {}
for k, (a, b) in M['msrng'].items():
    h = P7[a]
    t = re.sub(r'^### 41\.\d ', '', h).replace('`', '').replace('"', '')
    MS_TITLE[k] = t
MS_PRIO = {'M0': 1, 'M1': 1, 'M2': 2, 'M3': 2, 'M4': 3}
WEEK1 = {'BD-001', 'BD-002', 'BD-002a'}
URGENT = {'BD-091', 'BD-092', 'BD-094'}  # §44: a broken HEAD, and data that is lost if it is late
BEHIND_M0 = {'BD-093', 'BD-102', 'BD-106', 'BD-107'}  # M1 work that can start early; M0 still comes first (PM-CON-01)
BRIDGE = {f'BD-{n:03d}' for n in range(91, 118)}  # §44: the steps are in the seed, but `br ready` lists the gate

# §41 preamble (terminal records, calendar, exit discipline, data-conditional gates)
pre_end = M['msrng']['M0'][0]
PREAMBLE = '\n'.join(P7[2:pre_end]).strip()
# §0.5 Implemented
i05 = next(i for i, l in enumerate(P01) if l.startswith('## 0.5'))
IMPLEMENTED = '\n'.join(P01[i05 + 2:i05 + 11]).strip()

# ie_allowed paragraph (App H) and its explicit false list
ie_i = next(i for i, l in enumerate(APPH) if l.startswith('`ie_allowed` is true'))
IE_TEXT = ' '.join(APPH[ie_i:ie_i + 7])
ie_true_part, ie_false_part = IE_TEXT.split('It is false for', 1)
IE_FRAG = {}
for frag in re.split(r',\s*(?:and\s+)?', ie_true_part.split(':', 1)[1]):
    for g in re.findall(GID, frag):
        IE_FRAG[g] = frag.strip().rstrip('.')
IE_FALSE = set(re.findall(GID, ie_false_part))
REPORT = {'GATE-CAL-01': 'report gate', 'GATE-ID-CAL-01': 'report gate', 'GATE-OBS-02': 'report gate',
          'GATE-DATA-RHO-01': 'report gate', 'GATE-POST-01': "its per-stratum calibration leg is a report gate"}
DATACOND = {'GATE-TWIN-COUNTY-01': 'NotRun{no_target} until OPEN-TWIN-COUNTY supplies an independent county target',
            'GATE-WORKBENCH-01': 'NotRun{no_participants} if OPEN-SURF-4 has not staffed the study by its deciding date',
            'GATE-TWIN-CAP-01': 'NotRun{too_few_units}: company branch with < 3 reserved companies; coverage leg with '
                                '< 50 independent units (IR-28 D5)',
            'GATE-ID-ER-01': 'NotRun{no_tenant} until a tenant export exists (not a milestone exit; IR-11)',
            'GATE-RMX-RECON-01': 'its tenant-export part records NotRun{no_tenant} until a tenant export exists '
                                 '(not a milestone exit)',
            'GATE-SCM-01': 'NotRun{too_few_units} below 2 plant-years (IR-28 round 2c)'}


def sec_of(gid):
    s = (REG.get(gid) or {}).get('sec', '')
    m = re.search(r'§\s*((?:\d+|[A-I])(?:\.\d+)*)', s)
    return m.group(1) if m else None


def sec_label(num):
    if not num:
        return ''
    v = SEC.get(num)
    return f'§{num} "{v["title"]}" (plan part {v["part"]}.md:{v["line"] + 1})' if v else f'§{num}'


def short(s, n):
    s = re.sub(r'\s+', ' ', s).strip()
    if len(s) <= n:
        return s
    cut = s[:n].rsplit(' ', 1)[0]
    return cut.rstrip(',;:') + '…'


def expand_ids(text):
    toks = []
    for m in re.finditer(ANYID + r'(?:\s*…\s*(\d{2,3})\b)?', text):
        tok = m.group(0).split('…')[0].strip()
        toks.append(tok)
        hi = m.group(1)
        lm = re.match(r'(.*-)(\d{2,3})$', tok)
        if hi and lm:
            w = len(lm.group(2))
            toks += [lm.group(1) + str(k).zfill(w) for k in range(int(lm.group(2)) + 1, int(hi) + 1)]
    nums = []
    for m in re.finditer(r'[Rr]efus\w*\s+(?:code\s+)?(\d{3}(?:\s*(?:,\s*and|,|and|or|/)\s*\d{3})*)(?![\d-])', text):
        nums += re.findall(r'\d{3}', m.group(1))
    nums += re.findall(r'[(;]\s*(\d{3})\s*[);]', text)
    for n in nums:
        if 'FCONC-REF-' + n in REG:
            toks.append('FCONC-REF-' + n)
    return toks


def glossary(text, exclude=(), cap=30):
    seen, out = set(exclude), []
    for tok in expand_ids(text):
        if tok in seen or tok not in REG:
            continue
        seen.add(tok)
        r = REG[tok]
        out.append(f'- **{tok}**: {short(r["meaning"], 240)} ({r["sec"]})')
        if len(out) >= cap:
            out.append('- …(more ids in the excerpts above; each is in the plan registers)')
            break
    return '\n'.join(out) if out else '- (none)'


PARTS = ['P2', 'P3A', 'P3B', 'P3C', 'P4', 'P5A', 'P5B', 'P6_lead', 'P01_lead']
DOCS = {p: (PLAN / 'plan_parts' / f'{p}.md').read_text().split('\n') for p in PARTS}


FENCE = '`' * 3


def para(lines, i, cap=14):
    ln = lines[i]
    if re.match(r'\s*(?:[-*]|\d+\.) ', ln):  # a bullet: that bullet and its own continuation only
        ind = len(ln) - len(ln.lstrip())
        out = [ln]
        for j in range(i + 1, min(len(lines), i + cap)):
            nx = lines[j]
            if not nx.strip() or (len(nx) - len(nx.lstrip())) <= ind or re.match(r'\s*(?:[-*]|\d+\.) ', nx):
                break
            out.append(nx)
        return '\n'.join(out)
    a = i
    while a > 0 and lines[a - 1].strip() and not lines[a].lstrip().startswith(('- ', '* ', '#', '|')):
        a -= 1
    out = []
    for j in range(a, min(len(lines), a + cap)):
        if j > a and (not lines[j].strip() or lines[j].startswith(('#', '```'))):
            break
        out.append(lines[j])
    return '\n'.join(out)


def passage(part, anchor):
    """The whole plan passage that starts at the one line holding `anchor`: a table row with its header, a Rust type,
    a bullet with everything nested under it, or a paragraph."""
    lines = DOCS[part]
    hits = [i for i, ln in enumerate(lines) if anchor in ln]
    if len(hits) != 1:
        raise SystemExit(f'passage: {len(hits)} lines of {part} hold {anchor!r}')
    return hits[0] + 1, block(lines, hits[0])


def block(lines, i, cap=34):
    ln = lines[i]
    if ln.startswith('|'):
        a = i
        while lines[a - 1].startswith('|'):
            a -= 1
        return '\n'.join([lines[a], lines[a + 1], ln] if i > a + 1 else [ln])
    if ln.startswith('pub '):
        j = depth = 0
        for j in range(i, min(len(lines), i + cap)):
            depth += lines[j].count('{') - lines[j].count('}')
            if depth <= 0:
                break
        return '\n'.join(lines[i:j + 1])
    if re.match(r'\s*(?:[-*]|\d+\.) ', ln):
        ind = len(ln) - len(ln.lstrip())
        out = [ln]
        for nx in lines[i + 1:i + cap]:
            if nx.startswith(('#', '```')) or (nx.strip() and len(nx) - len(nx.lstrip()) <= ind):
                break
            out.append(nx)
        return '\n'.join(out).rstrip()
    a = i
    while a > 0 and lines[a - 1].strip() and not lines[a - 1].startswith(('#', '```', '|')) \
            and not re.match(r'\s*(?:[-*]|\d+\.) ', lines[a]):
        a -= 1
    if a < i and re.match(r'\s*(?:[-*]|\d+\.) ', lines[a]):
        return block(lines, a, cap)
    out = []
    for nx in lines[a:a + cap]:
        if out and (not nx.strip() or nx.startswith(('#', '```', '|'))):
            break
        out.append(nx)
    return '\n'.join(out)


# Plan passages that a seed's "Done when" names only by section number (IR-31): quoted so the bead stands alone.
PASSAGES = {
    'BD-037': [('P3B', '- **Fleet size** is computed offline'), ('P3C', '**Decisions served.** The quote rule'),
               ('P3C', "| Win/loss model from own tenant's bids |")],
    'BD-038': [('P3A', '- **ADR-RAW-02. A feasibility claim names'), ('P3A', 'pub struct RawMixWindow'),
               ('P3A', '- **KAT-KILN-02 (CEMCAP stage).**')],
    'BD-046': [('P3B', '- **Desk** (B4 §6.8). The state is SKU'), ('P3B', '- **Baseline.** Reorder-point lot sizing')],
    'BD-046a': [('P3C', '| D-FENCE-ALLOC (customer allocation) |')],
    'BD-067': [('P3B', '- **Clock flip (DERIVATION).**'), ('P3B', '- **Clocks** (B2 §6.5; NISTIR 4819')],
    'BD-077': [('P3C', '| Projection | `fconc-ledger::journal`'), ('P3C', 'Truth cash means exactly the sealed')],
}
PASSAGE_MARK = '## Source passages for "Done when" (verbatim)'


def type_def(tok, v):
    """A format's own Rust type, when its owning section declares one on a line that names the format."""
    if not tok.startswith('FMT-') or not v or v['part'] not in DOCS:
        return None
    lines = DOCS[v['part']]
    for i in range(v['line'], v['end']):
        if re.match(r'pub (?:struct|enum) ', lines[i]) and re.search(re.escape(tok) + r'(?![A-Z0-9-])', lines[i]):
            stop = i + 1
            while stop < v['end'] and '}' != lines[stop - 1][:1] and not lines[stop - 1].endswith('}'):
                stop += 1
            return v['part'], i + 1, FENCE + 'rust\n' + '\n'.join(lines[i:stop]) + '\n' + FENCE
    return None


def fixture_context(text, exclude_text, cap=4, prefixes=('FX-',)):
    out, used = [], set()
    for tok in expand_ids(text):
        if not tok.startswith(prefixes) or tok in used:
            continue
        used.add(tok)
        own = sec_of(tok)
        v = SEC.get(own) if own else None
        hit = type_def(tok, v)
        order = ([(v['part'], range(v['line'], v['end']))] if v and v['part'] in DOCS else []) + \
            [(p, range(len(DOCS[p]))) for p in DOCS]
        for p, rng in [] if hit else order:
            lines = DOCS[p]
            inside = False
            for i in rng:
                ln = lines[i]
                if ln.startswith('```'):
                    inside = not inside
                    continue
                if inside or not re.search(re.escape(tok) + r'(?![A-Z0-9-])', ln) or ln.startswith('|'):
                    continue
                blk = para(lines, i)
                if blk.strip() and blk.strip() not in exclude_text:
                    hit = (p, i + 1, blk)
                    break
            if hit:
                break
        if hit and hit[2] not in [o[2] for o in out]:
            out.append((tok,) + hit)
        if len(out) >= cap:
            break
    return '\n\n'.join(f'{t} is described at {p}.md:{l}:\n{b}' for t, p, l, b in out)


def ms41_quals(gid):
    """Per milestone, how §41 lists the gate (its staged-leg qualifier, if any)."""
    out = {}
    for ms, (a, b) in M['msrng'].items():
        for ln in P7[a:b]:
            for m in re.finditer(re.escape(gid) + r'(?![A-Z0-9-])(\s*\(([^()]*(?:\([^()]*\)[^()]*)*)\))?', ln):
                out.setdefault(ms, [])
                q = m.group(2)
                if q and q not in out[ms]:
                    out[ms].append(q)
    return out


def ie_status(gid):
    lines = []
    if gid in IE_FRAG:
        lines.append(f'- `ie_allowed`: **yes, for this scope only**: "{IE_FRAG[gid]}" (App H; IR-28 G02). An '
                     '`InsufficientEvidence` verdict is terminal only if the run met the design registered before it '
                     '(n or deciding date, α, margin, power; FMT-POWER-1). The claim stays refused and the named '
                     'fallback ships; no modelling content is removed.')
    elif sec_of(gid) and sec_of(gid).startswith('10.7'):
        lines.append('- `ie_allowed`: yes, as a forecast-lane gate under §10.7 (App H; IR-28 G02), with the same '
                     'registered-design condition.')
    elif gid in IE_FALSE:
        lines.append('- `ie_allowed`: **no**. It is an integrity, conservation, known-answer, seal or exploit gate '
                     '(App H names it explicitly), so it has no `InsufficientEvidence` outcome.')
    else:
        lines.append('- `ie_allowed`: no (not in App H\'s list), so `InsufficientEvidence` is not a terminal record '
                     'for this gate.')
    if gid in REPORT:
        lines.append(f'- {REPORT[gid]}: it passes when its report is produced to its registered specification; an IE '
                     'value inside the report is the report\'s content, not the gate\'s verdict (P6 §36.2 rule 8).')
    if gid in DATACOND:
        lines.append(f'- Data-conditional (IR-27 F24; IR-28 G08): {DATACOND[gid]}. That record fires nothing, and '
                     'the claim the gate would license stays refused.')
    return '\n'.join(lines)


TERMINAL = ('A gate has a terminal record (plan §41; IR-28 G01) when it has one of: a **pass**; a **fired kill** '
            'whose IR-21 disposition is recorded, whose quarantine is in force and whose fallback\'s gates are green '
            '(the default residual exit, §36.4; an integrity kill also quarantines every claim on the breached '
            'invariant); an **`InsufficientEvidence` verdict**, only where `ie_allowed` holds and the registered '
            'design was met; or **`NotRun{reason}`**, only for a data-conditional gate. No gate is waived. A residual '
            'exit is never the failed gate\'s own pass rule; a condition that reopens the question is Reentry.')

TESTS_GATE = """## Tests and logging (required for this bead)
- **Unit tests** in the owning crate and module for every rule, invariant, threshold and refusal this gate names.
  Each refusal test asserts the exact `FCONC-REF-nnn` code and its exit class, never just "an error".
- **Known-answer or oracle test** (plan §0.5 item 3). Each fixture the gate names (`FX-…`) is a test case with its
  expected verdict pinned; a fixture meant to be refused must be refused.
- **End-to-end run** through the registered `fconc` verb or `xtask` check that produces this gate's record, written
  through the shared harness (BD-090; `fconc-core::gaterec`, FMT-GATEREC-1). The harness writes the run log as JSON
  lines, one event per step: the command line, input digests and capture times, seeds and the `ToolchainPin`, the
  intermediate arithmetic, the verdict and the record's digest. The record must recompute byte-identically from the
  log alone (FX-GATEREC-01).
- **Negative end-to-end run**: an input that violates the rule (or trips the kill that reads this gate) yields the
  expected failing record or refusal, logged the same way.
- **Determinism**: rerunning the e2e with the same inputs and seeds gives a byte-identical record.
- Register the gate's row in `registries/gates.toml` (FMT-GATE-1): legs and milestones, owning §, prerequisites,
  data clock, `ie_allowed`, the registered design where IE is allowed (FMT-POWER-1), the kill that reads it, the
  fallback, and the `NotRun` reason for a data-conditional gate (IR-28 G02)."""

TESTS_SEED = """## Tests and logging (required for this bead)
- Every child gate bead carries its own unit, known-answer, e2e and negative-e2e tests (see each child).
- This bead adds one **integration test** that exercises its deliverable across all of its gates together, and one
  **e2e script** that runs the children's e2e runs in dependency order and writes a single summary log: each gate's
  record digest and verdict, the commands, input digests and seeds. A failure names the gate and step that failed.
- Work that is not a gate (an artifact, a registry row, a recorded decision) gets a test or check that proves the
  artifact exists in the required form, with its date and digest where the plan asks for them."""


TESTS_NO_GATE = """## Tests and logging (required for this bead)
This bead closes no gate, so it carries its own proof:
- **For every item**, a unit or known-answer test that fails on the code as it stands and passes after the change. Keep
  the log of both runs. A repaired rule also gets a property test over valid and violating inputs.
- **A negative test for every refusal**, asserting the exact `FCONC-REF-nnn` code and its exit class.
- **One e2e script** that runs the built binary (`fconc`, `fconc-verify`, `fconc-sealer` or `xtask`, whichever the item
  changes) once per item. It writes JSON lines, one event per step: the commit, the command line, input digests, the
  expected and actual result, the verdict and the run time. It exits nonzero and names the first item that failed.
- A recorded decision or document gets a check that it exists in the required form, with its date.
- The log and a record that names the commit are kept in the repository before the bead closes (IR-31)."""


def ms_line(ms):
    return MS_TITLE[ms] if ms in MS_TITLE else 'recurring (no single milestone)'


def gate_node(gid, qual, bead, idx):
    g = GATES[gid]
    r = g['reg'] or {}
    own = sec_of(gid)
    quals = ms41_quals(gid)
    multi = len(g['beads']) > 1
    bms = ROWS[bead]['ms']
    if multi and not qual:
        q41 = quals.get(bms) or []
        qual = (f'{bms} leg: ' + ', '.join(q41)) if q41 else f'{bms} leg'
    elif qual == 'rerun':
        qual = f'{bms} rerun'
    leg = f' ({qual})' if qual else ''
    title = f'{gid}{leg}: {short(r.get("meaning", ""), 110)}'
    if multi and not qual:
        title = f'{gid} [{bead}]: {short(r.get("meaning", ""), 100)}'
    d = []
    d.append(f'# {gid}{leg}\n')
    clause = [c.strip() for c in re.split(r';\s*', ROWS[bead]['done']) if gid in c]
    d.append('## This bead\n' + f'The {gid} work that seed bead {bead} owns' + (f' ({qual})' if qual else '') +
             '. The seed\'s "done when" names it as: "' + (clause[0] if clause else ROWS[bead]['done']) + '".\n' +
             (f'\n**Read the parent bead ({bead}) first**: `br show` names it as the parent. It holds the reasons, the steps '
              'in order, the files to change and the open questions. This bead holds the pass rule.\n'
              if bead in BRIDGE else ''))
    d.append('## What this gate checks\n' + (r.get('meaning') or '(no register meaning)') + '\n')
    d.append('## Where it sits')
    d.append(f'- Owning section: {sec_label(own) or r.get("sec", "")}.')
    if quals:
        d.append('- Listed in plan §41 at: ' + '; '.join(
            f'{ms}' + (f' ({", ".join(q)})' if q else '') for ms, q in quals.items()) + '.')
    else:
        d.append('- Not listed in §41 (not a milestone exit by design).')
    d.append(f'- This bead is the leg closed by seed bead {bead} ("{short(ROWS[bead]["title"], 140)}", '
             f'{ms_line(ROWS[bead]["ms"])}).')
    if multi:
        others = [b for b in g['beads'] if b != bead]
        d.append(f'- Other legs of this gate are closed by: {", ".join(others)}. Test only this leg here; name the '
                 'others in the record.')
    d.append('')
    if g['def']:
        d.append(f'## Definition (verbatim from plan part {g["def"]["part"]}.md:{g["def"]["line"]})\n')
        d.append(g['def']['text'] + '\n')
    if g.get('def2'):
        d.append(f'## Also stated at plan part {g["def2"]["part"]}.md:{g["def2"]["line"]} (verbatim)\n')
        d.append(g['def2']['text'] + '\n')
    if g['rows']:
        d.append('## Table rows that name this gate (verbatim)\n')
        for t in g['rows']:
            d.append(f'From {t["part"]}.md:{t["line"]}:')
            if t['header']:
                d.append(t['header'])
            d.append(t['row'] + '\n')
    deftext = (g['def']['text'] if g['def'] else '') + '\n' + ((g.get('def2') or {}).get('text') or '') + '\n' + \
        '\n'.join(t['row'] for t in g['rows'])
    fc = fixture_context(deftext + ' ' + (r.get('meaning') or ''), deftext)
    if fc:
        d.append('## Where the named fixtures are described (verbatim)\n' + fc + '\n')
    d.append('## How it can end (terminal records)\n' + TERMINAL + '\n')
    d.append(ie_status(gid))
    if g['kills']:
        d.append('\nKills that read this gate:')
        for k in g['kills']:
            kr = REG.get(k, {})
            d.append(f'- **{k}**: {short(kr.get("meaning", ""), 260)} ({kr.get("sec", "")})')
    d.append('')
    text_for_ids = deftext + ' ' + (r.get('meaning') or '') + ' ' + fc
    d.append('## Ids referenced above (from the plan registers)\n' + glossary(text_for_ids, exclude={gid}) + '\n')
    d.append(TESTS_GATE + '\n')
    acc = (f'1. {gid}{leg} has a terminal record under plan §41\'s rule (see "How it can end"), produced by a '
           'registered command, with its arithmetic and input digests.\n'
           '2. Its row exists in registries/gates.toml (FMT-GATE-1) and matches the owning section.\n'
           '3. Unit, known-answer, e2e and negative-e2e tests exist and pass; the e2e log re-derives the record.\n'
           '4. The code meets plan §0.5 "Implemented": merged, CONTRACT.md, unit + known-answer tests, gate record, '
           'reachable from a registered verb, outputs carry evidence class and provenance, usable from '
           '`fconc robot-docs` alone.')
    labels = ['gate', (ROWS[bead]['ms'] or 'recurring').lower()]
    if gid in IE_FRAG or (own or '').startswith('10.7'):
        labels.append('ie-allowed')
    elif gid in IE_FALSE:
        labels.append('no-ie-integrity')
    if gid in REPORT:
        labels.append('report-gate')
    if gid in DATACOND:
        labels.append('data-conditional')
    if own:
        labels.append('sec-' + own.split('.')[0])
    return {'key': f'{bead}/{gid}#{idx}', 'title': title, 'type': 'task', 'labels': list(dict.fromkeys(labels)),
            'ext': f'plan:{gid}@{bead}', 'desc': '\n'.join(d), 'acc': acc}


def only_for(body, seed):
    """Drop nested bullets that open with another seed bead's id: a list of per-bead work quotes only its own."""
    out, skip = [], False
    for ln in body:
        m = re.match(r'  - (BD-\d{3}[a-z]?)\b', ln)
        skip = m.group(1) != seed if m else skip and ln.startswith('    ')
        if not skip:
            out.append(ln)
    return out


def sec_context(text, seed, cap_lines=24, cap_secs=2):
    out = []
    docs = {}
    for num in dict.fromkeys(re.findall(r'§\s*((?:\d+|[A-I])(?:\.\d+)+|\d+)', text)):
        if num.startswith(('41', '43', '42')) or num not in SEC:
            continue
        v = SEC[num]
        lines = docs.setdefault(v['part'], (PLAN / 'plan_parts' / f'{v["part"]}.md').read_text().split('\n'))
        stop = min(v['end'], v['line'] + cap_lines)
        while stop < v['end'] and sum(x.startswith(FENCE) for x in lines[v['line']:stop]) % 2:
            stop += 1  # never cut a code block: its types are what the bead needs
        if v['end'] - stop <= 16:
            stop = v['end']  # a short remainder is worth more than a pointer to it
        body = only_for(lines[v['line']:stop], seed)
        more = '\n[…section continues; plan part %s.md:%d–%d]' % (v['part'], v['line'] + 1, v['end']) \
            if v['end'] > stop else ''
        out.append(f'### From §{num} (plan part {v["part"]}.md:{v["line"] + 1})\n' + '\n'.join(body) + more)
        if len(out) >= cap_secs:
            break
    return '\n\n'.join(out)


def split_then(done, items):
    """Order of gate items: an item after 'then' depends on the items before it."""
    segs = re.split(r',?\s*\bthen\b\s*', done)
    if len(segs) < 2:
        return []
    pos, edges, acc = 0, [], []
    seg_items = []
    for s in segs:
        seg_items.append([g for g, _ in [(m.group(0), None) for m in re.finditer(GID, s)]])
    flat = [g for g, _ in items]
    for a, b in zip(seg_items, seg_items[1:]):
        for x in b[:1]:  # the first gate after 'then' waits for the gates before it
            for y in a:
                if x in flat and y in flat:
                    edges.append((x, y))
    return edges


def seed_node(b):
    r = ROWS[b]
    ms = r['ms']
    rev = [x for x in ORDER if b in ROWS[x]['deps']]
    gates = r['gates']
    title = f'{b}: {short(re.sub(r"[*`]", "", r["title"]), 130)}'
    d = [f'# {b}: {re.sub(r"[*]", "", r["title"])}\n']
    d.append('## Context')
    d.append(f'- Plan seed bead {b} (plan §43, the bead table; P7_lead.md). Milestone: {ms_line(ms)}.')
    d.append('- The plan builds FrankenConcrete: a Rust workspace (`fconc-*` crates, binary `fconc`) holding a '
             'simulation of the US cement and concrete industry and a gym that scores decision policies in sealed '
             'simulated worlds. Real dispatch stays closed (Sim, Shadow and sealed worlds only; autonomy rung ≤ L1).')
    if r['deps']:
        d.append('- Depends on: ' + '; '.join(f'{x} ("{short(re.sub(r"[*`]", "", ROWS[x]["title"]), 80)}")'
                                             for x in r['deps']) + '.')
    if rev:
        d.append('- Needed by: ' + ', '.join(rev) + '.')
    d.append('')
    d.append('## Done when (verbatim from the plan)\n' + r['done'] + '\n')
    if gates:
        d.append('## Gates this bead closes (each is a child bead with its full definition and tests)')
        for gi in gates:
            g = GATES[gi['id']]
            rr = g['reg'] or {}
            q = f' ({gi["qual"]})' if gi['qual'] else ''
            d.append(f'- **{gi["id"]}{q}**: {short(rr.get("meaning", ""), 220)} [{rr.get("sec", "")}]')
        d.append('\nClose this bead when every child gate bead has its terminal record, any non-gate item in '
                 '"Done when" exists, and every id and command listed below as owned by this bead is built.\n')
    idc = fixture_context(r['title'] + ' ' + r['done'], '', cap=4, prefixes=('FMT-', 'ADR-', 'OPEN-', 'FX-'))
    if idc:
        d.append('## Where the referenced formats, decisions and fixtures are described (verbatim)\n' + idc + '\n')
    ctx = sec_context(r['title'] + ' ' + r['done'], b)
    if ctx:
        d.append('## Section context (verbatim excerpts)\n' + ctx + '\n')
    if b in PASSAGES:
        d.append(PASSAGE_MARK + '\n' + '\n\n'.join(
            f'Plan {p}.md:{at}:\n{txt}' for p, (at, txt) in ((p, passage(p, a)) for p, a in PASSAGES[b])) + '\n')
    d.append('## Ids referenced above (from the plan registers)\n' +
             glossary(r['title'] + ' ' + r['done'], exclude={g['id'] for g in gates}) + '\n')
    d.append('## Definition of done for code in this bead (plan §0.5, "Implemented")\n' + IMPLEMENTED + '\n')
    d.append((TESTS_SEED if r['gates'] or r.get('exit') else TESTS_NO_GATE) + '\n')
    acc = '"Done when" above holds, verbatim: ' + r['done']
    if gates:
        acc += '\nEvery child gate bead is closed with its terminal record.'
    labels = ['seed', (ms or 'recurring').lower()]
    if b in WEEK1:
        labels.append('week1')
    if r['exit']:
        labels.append('exit')
    if b == 'BD-053':
        labels.append('recurring')
    prio = 0 if b in WEEK1 or b in URGENT else 2 if b in BEHIND_M0 else MS_PRIO.get(ms, 2)
    node = {'key': b, 'title': title, 'type': 'epic' if gates else 'task', 'labels': list(dict.fromkeys(labels)),
            'prio': prio,
            'parent': ms if ms else None, 'deps': list(r['deps']), 'ext': f'plan:{b}', 'desc': '', 'acc': acc}
    if r['exit']:
        node['type'] = 'task'
        msk = 'M' + r['exit']
        lst = sorted(g for g, v in GATES.items() if msk in v['ms41'])
        d.append(f'## Exit checklist: every gate plan §41 lists at {msk} ({len(lst)} gates)')
        d.append('Each needs a terminal record under the rule below. "Closed by" names the seed bead(s) whose '
                 'child bead carries the gate.\n')
        for g in lst:
            v = GATES[g]
            q = ms41_quals(g).get(msk) or []
            tags = []
            if g in IE_FRAG:
                tags.append('ie_allowed')
            if g in DATACOND:
                tags.append('data-conditional')
            if g in REPORT:
                tags.append('report gate')
            d.append(f'- [ ] {g}' + (f' ({", ".join(q)})' if q else '') + f' — closed by {", ".join(v["beads"])}'
                     + (f' [{"; ".join(tags)}]' if tags else ''))
        d.append('\n## The exit rule (plan §41 preamble, verbatim)\n' + PREAMBLE + '\n')
    node['desc'] = '\n'.join(d)
    children = []
    occ = {}
    for gi in gates:
        occ[gi['id']] = occ.get(gi['id'], -1) + 1
        c = gate_node(gi['id'], gi['qual'], b, occ[gi['id']])
        c['parent'] = b
        c['prio'] = prio
        c['deps'] = []
        children.append(c)
    keyof = {c['key'].split('/')[1].split('#')[0]: c['key'] for c in children}
    for c in children:
        if 'BD-090' in ROWS and b != 'BD-090':
            c['deps'].append('BD-090')  # every gate record is written through the shared harness (IR-29)
    for x, y in split_then(r['done'], [(g['id'], g['qual']) for g in gates]):
        if x in keyof and y in keyof and keyof[x] != keyof[y]:
            next(c for c in children if c['key'] == keyof[x])['deps'].append(keyof[y])
    return node, children


def ms_node(ms):
    a, b = M['msrng'][ms]
    body = '\n'.join(P7[a:b]).strip()
    n = int(ms[1])
    wps = [f'| {k} | {v["title"]} | {v["sections"]} | {v["crates"]} | {v["ms"]} |' for k, v in WPS.items()
           if any(int(x) <= n <= int(y or x) for x, y in re.findall(r'M(\d)(?:–M(\d))?', v['ms']))]
    d = [f'# Milestone {ms_line(ms)}\n',
         'This epic groups the seed beads whose earliest exit is this milestone. Its exit bead is the review that '
         'checks every gate plan §41 lists here.\n',
         '## The milestone, verbatim from plan §41\n' + body + '\n',
         '## Work packages active at this milestone (plan §42)\n| WP | Title | Sections | Crates | Milestone |\n'
         '|---|---|---|---|---|\n' + '\n'.join(wps) + '\n',
         '## The one exit rule\n' + TERMINAL + '\n']
    return {'key': ms, 'title': f'Milestone {ms_line(ms)}', 'type': 'epic', 'labels': ['milestone', ms.lower()],
            'prio': MS_PRIO[ms], 'parent': None, 'deps': [], 'ext': f'plan:§41:{ms}', 'desc': '\n'.join(d),
            'acc': f'The {ms} exit bead is closed: every gate §41 lists at {ms} has a terminal record.'}


KDEF = M['kdef']
KILLS = sorted(k for k in REG if k.startswith('KILL-'))
KILL_SEED = {  # kills that read no gate, placed by hand from their text (polish round 5)
    'KILL-CONS-1': ('BD-008', 'FX-KILL-CONS-01 in this seed tests its mechanism in Sim at M0 (§41)'),
    'KILL-AS': ('BD-011', 'INT-AS-001 is the asupersync runtime shell this seed builds'),
    'KILL-AUTH-DEVIATE-CONC': ('BD-046b', 're-ratifications exist only once this seed\'s `ratify` verb does'),
    'KILL-BOOKS-1': ('BD-044', 'it compares this seed\'s stepped run-off with the full rollout'),
    'KILL-CAP-SHADOW': ('BD-050', 'the shadow prices are this seed\'s FC-4 capital desks'),
    'KILL-CO2-1': ('BD-050', 'it reads FC-4 rankings, and FC-4 is this seed\'s (§24.9; IR-31)'),
    'KILL-DATA-GHGRP': ('BD-003', 'freezing a source vintage is a source-admission rule, which this seed owns'),
    'KILL-DISTILL': ('BD-040', 'DISTILL-01 is this seed\'s config distillation'),
    'KILL-FENCE-2': ('BD-037', 'the pricing-support outputs it turns off come from this seed\'s Commercial desk'),
    'KILL-MILL-1': ('BD-038', 'the mill is part of this seed\'s FC-2 world'),
    'KILL-OVERLAY': ('BD-041', 'the overlay lane reads the tenant feed this seed prepares for'),
    'KILL-TWIN-COLLAPSE': ('BD-079', 'collapse waits for a ReductionTest, which this seed runs (GATE-TWIN-COLLAPSE-01)'),
    'KILL-TWIN-DEMOTE': ('BD-072', 'it reads identifiability on real data, which this seed estimates'),
    'KILL-WEDGE-SPLIT': ('BD-033', 'its Month-4 time-box is on this seed\'s FRS+MSHA census'),
}
DELIVER = {'BD-002a': ('Register the Day-1 tape in Week 1', 0),
           'BD-013': ('Record the M0 smoke run of doctor, robot-docs and forecast lanes', None),
           'BD-054': ('FX-POST-IDENT-01 and FX-DISC-01 pass', None)}


def msn(b):
    return int(ROWS[b]['ms'][1]) if ROWS[b]['ms'] else 9


def kill_41(k):
    out = {}
    for ms, (a, b) in M['msrng'].items():
        for ln in P7[a:b]:
            if re.search(re.escape(k) + r'(?![A-Z0-9-])', ln):
                out.setdefault(ms, []).append(ln.strip())
    return out


def place_kill(k):
    txt = REG[k]['meaning'] + ' ' + KDEF.get(k, {}).get('text', '')
    if k in KILL_SEED:
        return KILL_SEED[k]
    named = [b for b in ORDER if re.search(re.escape(k) + r'(?![A-Z0-9-])', ROWS[b]['done']) and not ROWS[b]['exit']]
    if named:
        return named[0], 'named in the seed\'s "done when"'
    ms41 = sorted(kill_41(k))
    gs = [g for g in dict.fromkeys(re.findall(GID, txt)) if g in GATES and GATES[g]['beads']]
    seeds = sorted({b for g in gs for b in GATES[g]['beads'] if not ROWS[b]['exit']}, key=lambda b: (msn(b), b))
    if not seeds:
        ks = (re.search(r'§\s*((?:\d+|[A-I])(?:\.\d+)*)', REG[k]['sec']) or [None, ''])[1]
        for depth in (2, 1):
            pre = '.'.join(ks.split('.')[:depth])
            seeds = sorted({b for g, v in GATES.items() for b in v['beads'] if not ROWS[b]['exit']
                            and (sec_of(g) or '') .split('.')[:depth] == pre.split('.')[:depth] and pre}, key=lambda b: (msn(b), b))
            if seeds:
                break
        why = 'its owning section §' + ks
        words = lambda t: {w.lower() for w in re.findall(r'[A-Za-z][A-Za-z0-9-]{3,}', t)} - STOP
        kw = words(REG[k]['meaning'] + ' ' + KDEF.get(k, {}).get('text', '')[:600])
        tm = set(re.findall(r'\bM([0-4])\b', REG[k]['meaning']))
        if seeds:
            score = lambda b: (len(kw & words(ROWS[b]['title'] + ' ' + ROWS[b]['done'])), (ROWS[b]['ms'] or 'MX')[1] in tm, -msn(b), b)
            seeds = sorted(seeds, key=score, reverse=True)
            if score(seeds[0])[0]:
                why += ' and its subject matches this seed'
    else:
        why = 'it reads ' + ', '.join(gs[:4])
    if ms41 and 'subject matches' not in why:
        at = [b for b in seeds if ROWS[b]['ms'] == ms41[0]]
        if at:
            return at[0], why + f'; §41 lists it at {ms41[0]}'
    return (seeds[0], why) if seeds else (None, 'unplaced')


UP060 = {'BD-004', 'BD-090', 'BD-060'}
STOP = {'with', 'from', 'that', 'this', 'than', 'only', 'each', 'every', 'when', 'into', 'gate', 'gates', 'kill',
        'fires', 'stays', 'never', 'after', 'before', 'under', 'plan', 'record', 'claim', 'claims', 'fallback'}


def kill_node(k, seed, why):
    r = REG[k]
    txt = r['meaning'] + ' ' + KDEF.get(k, {}).get('text', '')
    ie_only = 'ie_only' in txt
    gs = [g for g in dict.fromkeys(re.findall(GID, txt)) if g in GATES]
    d = [f'# {k}\n', '## This bead',
         f'Build {k} end to end under seed bead {seed} ({ms_line(ROWS[seed]["ms"])}); placed here because {why}. The '
         'work: its row in `registries/kills.toml` (class, quarantine scope, fallback, residual exit (default or '
         'named), reentry, and `ie_only` where the plan marks it), the trigger evaluation, the IR-21 disposition '
         'record, the quarantine, and the fallback that ships when it fires.\n',
         '## What the kill says (plan register)\n' + r['meaning'] + f' ({r["sec"]})\n']
    if k in KDEF:
        d.append(f'## Definition (verbatim from plan part {KDEF[k]["part"]}.md:{KDEF[k]["line"]})\n' + KDEF[k]['text'] + '\n')
    k41 = kill_41(k)
    if k41:
        d.append('## Where plan §41 lists it (verbatim)')
        for ms, lns in k41.items():
            for ln in lns[:2]:
                d.append(f'- {ms}: {short(ln, 400)}')
        d.append('')
    if gs:
        d.append('## Gates it reads')
        for g in gs:
            d.append(f'- {g}: {short((GATES[g]["reg"] or {}).get("meaning", ""), 160)} (closed by '
                     f'{", ".join(GATES[g]["beads"]) or "no seed bead"})')
        d.append('')
    d.append('## How a fired kill becomes a terminal record (plan §41, §36.4; IR-21, IR-28 G01)\n'
             'A fired kill counts toward a milestone exit only once its IR-21 disposition is recorded, its quarantine '
             'is in force and the gates its fallback depends on are green (the default residual exit). An integrity '
             'kill also quarantines every claim that depends on the breached invariant. A residual exit is never the '
             'failed gate\'s own pass rule, and a condition that reopens the question is Reentry. '
             '`InsufficientEvidence` is never a fired kill\'s class.\n')
    if ie_only:
        d.append('This kill has a kill-only IE record (`ie_only` in `kills.toml`; P6 §36.2 rule 8): when its trigger is '
                 'evaluated and neither confirmed nor excluded, the record is `InsufficientEvidence`. That record fires '
                 'nothing, quarantines nothing and keeps the claim refused, and it never stands in for the record of a '
                 'gate the kill reads.\n')
    d.append('## Ids referenced above (from the plan registers)\n' + glossary(txt, exclude={k}) + '\n')
    d.append("""## Tests and logging (required for this bead)
- **Trip test**: a Sim fixture that meets the trigger fires the kill. The test asserts the disposition record (class,
  quarantine scope, fallback, residual exit, reentry), that the quarantine is in force, and that the fallback's gates
  run green.
- **No-trip test**: a fixture just inside the threshold does not fire; the record says so.
- **Unit tests** at the boundary: one step below, exactly at and one step above each threshold the trigger names, and
  one per condition when it needs several. A missing or stale input is an error, never "not fired".
- **End to end**: the trip and no-trip runs start from the data or gate record the trigger reads and go through the
  `xtask` kill check on the built tree. Neither run may set the verdict, or a flag that decides it, by hand (§44.1).
  After the trip, the surface that offered the capability shows the fallback.
- **Log**: each run records the digest of every trigger input, the computed value, the threshold, the comparison, the
  verdict and the quarantined claims.""" +
             ("""
- **IE path**: a fixture where the trigger can be neither confirmed nor excluded writes the kill-only IE record, and
  nothing is quarantined.""" if ie_only else '') + """
- **Coherence**: this kill is included in GATE-KILL-COHERENCE-01's sweep (fire each kill in turn; no surviving claim
  cites a quarantined capability).
- Every run writes its record and JSON-lines run log through the shared harness (BD-090; FMT-GATEREC-1), so the
  record recomputes from the log.
""")
    acc = (f'1. {k} has its kills.toml row matching the plan text above.\n2. Trip, no-trip' +
           (', IE-path' if ie_only else '') + ' and coherence tests pass, with records written through BD-090.\n'
           '3. Its fallback ships and the fallback\'s gates are green when the kill fires.')
    labels = ['kill', (ROWS[seed]['ms'] or 'recurring').lower()] + (['ie-only'] if ie_only else [])
    deps = ['BD-090'] + (['BD-060'] if seed not in UP060 else [])
    return {'key': f'kill/{k}', 'title': f'{k}: {short(r["meaning"], 120)}', 'type': 'task', 'labels': labels,
            'prio': MS_PRIO.get(ROWS[seed]['ms'], 2), 'parent': seed, 'deps': deps, 'ext': f'plan:{k}',
            'desc': '\n'.join(d), 'acc': acc}


def deliver_node(b, title, prio):
    r = ROWS[b]
    clause = [c.strip() for c in re.split(r';\s*', r['done']) if not re.search(r'(?:GATE|INT)-[A-Z0-9]', c) and len(c) > 10]
    txt = clause[0] if clause else title
    if b == 'BD-054':
        txt = 'FX-POST-IDENT-01 and FX-DISC-01 pass (from "done when": ' + r['done'] + ')'
    d = [f'# {b}: {title}\n', '## This bead',
         f'The non-gate deliverable of seed bead {b} ({ms_line(r["ms"])}). From its "done when": "{txt}".\n',
         '## Context (the seed bead)\n' + re.sub(r'[*]', '', r['title']) + '\n',
         ('## Where the referenced formats, decisions and fixtures are described (verbatim)\n' + idc + '\n') if (
             idc := fixture_context(r['title'] + ' ' + txt, '', cap=5, prefixes=('FMT-', 'ADR-', 'OPEN-', 'FX-')))
         else '',
         '## Ids referenced above (from the plan registers)\n' + glossary(r['title'] + ' ' + txt) + '\n',
         """## Tests and logging (required for this bead)
- A check proves the deliverable exists in the form the plan requires, with its date and digest where the plan asks.
- Where the deliverable is a run (a smoke run, a fixture run), it is recorded through the shared harness (BD-090;
  FMT-GATEREC-1) with a JSON-lines run log, unless it is Week-1 work that cannot wait for BD-090; then the run is
  recorded by hand with the same fields and re-recorded through BD-090 once it exists.
"""]
    deps = [] if b == 'BD-002a' else ['BD-090']
    return {'key': f'{b}/deliverable', 'title': f'{b}: {title}', 'type': 'task',
            'labels': ['deliverable', (r['ms'] or 'recurring').lower()] + (['week1'] if b in WEEK1 else []),
            'prio': prio if prio is not None else MS_PRIO.get(r['ms'], 2), 'parent': b, 'deps': deps,
            'ext': f'plan:{b}#deliverable', 'desc': '\n'.join(d),
            'acc': f'The deliverable exists as the plan states: "{txt}".'}


nodes = [ms_node(ms) for ms in ['M0', 'M1', 'M2', 'M3', 'M4']]
kids = []
for b in ORDER:
    s, c = seed_node(b)
    nodes.append(s)
    kids += c
nodes += kids
extra, unplaced = [], []
for k in KILLS:
    seed, why = place_kill(k)
    if seed:
        extra.append(kill_node(k, seed, why))
    else:
        unplaced.append(k)
for b, (t, p) in DELIVER.items():
    extra.append(deliver_node(b, t, p))
parents_with_kids = {n['parent'] for n in extra}
for n in nodes:
    if n['key'] in parents_with_kids and n['type'] == 'task' and not ROWS.get(n['key'], {}).get('exit'):
        n['type'] = 'epic'
byparent = {}
for e in extra:
    byparent.setdefault(e['parent'], []).append(e)
for n in nodes:
    if n['key'] in byparent:
        lines = ['## Kills and deliverables built in this bead (each is a child bead)']
        for e in byparent[n['key']]:
            lines.append(f'- **{e["title"]}**' + (' (kill-only IE record)' if 'ie-only' in e['labels'] else ''))
        lines.append('\nThis bead closes only when these children are closed too.\n')
        sec = '\n'.join(lines)
        mark = '## Ids referenced above'
        n['desc'] = n['desc'].replace(mark, sec + '\n' + mark, 1) if mark in n['desc'] else n['desc'] + '\n' + sec
        n['acc'] += '\nEvery kill and deliverable child bead is closed.'
nodes += extra
print('kill beads:', sum(1 for n in extra if 'kill' in n['labels']), 'unplaced kills:', unplaced,
      'deliverables:', len(DELIVER))
# Round 8: registered plan ids that no §43 row or gate names are owned by one seed each (planning/tools/beads/own.py,
# which reads this file's output without this section, so the chain is stable).
OWNED_MARK = '## Plan specifications this bead owns'
OWN_GROUPS = [
    ('Formats', ('FMT-',)), ('Decisions', ('ADR-',)), ('Invariants and guards', ('INV-', 'G-')),
    ('Refusals', ('FCONC-REF-',)), ('Fixtures', ('FX-',)),
    ('Known-answer tests, exploits, foils, controls, baselines, bets and real lanes',
     ('KAT-', 'PX-', 'FOIL-', 'PC-', 'BL-', 'BET-', 'RL-', 'CAP-', 'INT-', 'NC-')),
    ('Open questions', ('OPEN-',)), ('Upstream asks to sibling projects', ('UA-',)),
]
OWN_TESTS = """Each id above is built and tested in this bead, under the same logging rules as the rest of it:
- a **format** has a golden round-trip test (canonical bytes and its JSON projection) and a test that a malformed or
  out-of-version value is refused;
- a **decision** is honoured by the code, with a test that would fail if it were reversed;
- an **invariant or guard** has a property or unit test over valid and violating inputs, and the guard's refusal;
- a **refusal** has a test that triggers it and asserts the exact `FCONC-REF-nnn` code and exit class;
- a **fixture, known-answer test, exploit, foil, control or baseline** is a pinned test case (an exploit must be
  caught, a foil must not be, a control must behave as registered);
- an **open question** ships the plan's stated default and records the question for the owner (BD-001's list);
- an **upstream ask** is filed with the sibling project, and the local fallback the plan names works without it."""
_ownp = OUT / 'owners.json'
OWNERS = json.loads(_ownp.read_text()) if _ownp.exists() else {}
_owned = {}
for _k in sorted(OWNERS, key=lambda k: (OWNERS[k]['seed'], k)):
    _owned.setdefault(OWNERS[_k]['seed'], []).append(_k)


def owned_section(seed):
    ks = _owned.get(seed)
    if not ks:
        return ''
    out = [OWNED_MARK + ' (registered in the plan)',
           (f'The plan registers these {len(ks)} ids in sections this bead implements, and no other bead builds '
            'them, so this bead owns them. Each line' if len(ks) > 1 else
            'The plan registers this id in a section this bead implements, and no other bead builds it, so this bead '
            'owns it. The line') + ' is the plan register entry: id, meaning, owning section.\n']
    left = list(ks)
    for name, pre in OWN_GROUPS:
        grp = [k for k in left if k.startswith(pre)]
        if not grp:
            continue
        left = [k for k in left if k not in grp]
        out.append(f'### {name}')
        out += [f'- **{k}**: {REG[k]["meaning"]} ({REG[k]["sec"]})' for k in grp]
        out.append('')
    if left:
        out.append('### Other')
        out += [f'- **{k}**: {REG[k]["meaning"]} ({REG[k]["sec"]})' for k in left]
        out.append('')
    fmts = ' '.join(k for k in ks if k.startswith('FMT-'))
    if fmts:
        fc = fixture_context(fmts, '', cap=8, prefixes=('FMT-',))
        if fc:
            out.append('### Where the owned formats are described (verbatim)\n' + fc + '\n')
    out.append(OWN_TESTS + '\n')
    return '\n'.join(out)


# Every command the plan names and registries/verbs.toml lacks belongs to one seed (IR-31). A key is a command or its
# group; the longest match wins.
VERB_SEED = {k: b for b, ks in {
    'BD-009': 'forecast register|forecast import-preledger',
    'BD-017a': 'gym policy|gym baseline', 'BD-018': 'matdb|kat', 'BD-020': 'quarry|rawmix|solve',
    'BD-021': 'ticket', 'BD-022': 'load|load-limit|order|return', 'BD-023': 'dispatch', 'BD-024': 'physics|mix version',
    'BD-025': 'score explain|gym mark|flip', 'BD-026': 'gym foil', 'BD-027': 'gym power', 'BD-028': 'gym detectors',
    'BD-030': 'qc evidence', 'BD-031': 'world', 'BD-032': 'atlas|contract|substrate|release status|next|job|units',
    'BD-033': 'id|twin build', 'BD-034': 'twin fit', 'BD-035': 'reg|market pricebook', 'BD-037': 'fleet|market',
    'BD-038': 'campaign|kiln|fuel|headroom|co2|clinker|mill|silo|terminal|demurrage|landed|rail|vessel|scm|source|'
              'solve campaign',
    'BD-039': 'switchback', 'BD-040': 'config|effect|score', 'BD-041': 'recon|quality forecast|forensics',
    'BD-042': 'twin|solve flow', 'BD-043': 'sustain', 'BD-044': 'books', 'BD-046': 'bed|cure|pack|kinetics|release',
    'BD-046a': 'fence', 'BD-046b': 'config request-ratification', 'BD-047': 'exchange|books bridge|books outbox',
    'BD-048': 'seam', 'BD-050': 'capital|solve site', 'BD-064': 'gym estimator', 'BD-065': 'gym cegis',
    'BD-066': 'qc|quality|mix design', 'BD-067': 'maturity', 'BD-068': 'capacity|material',
    'BD-069': 'claim|determination|label|genealogy|forecast|prepare', 'BD-070': 'permission',
    'BD-071': 'books policy|books change|books close|company boundary',
    'BD-072': 'twin reconcile|twin identify|twin residuals|twin rmx-frame', 'BD-073': 'placement|thermal|durability|scale',
    'BD-074': 'cement|bogue|lc3|lab|scm harvest', 'BD-075': 'observe', 'BD-076': 'capability|charter|mandate',
    'BD-077': 'books tax|books lane|company terminal', 'BD-078': 'market scope|market demand|market project|fence ledger',
    'BD-079': 'suite|twin reduce', 'BD-081': 'scm network|scm invest', 'BD-082': 'books fa-matrix',
    'BD-083': 'company|capital liquidity|capital option', 'BD-084': 'fsim', 'BD-085': 'cas|replay|numeric-profile',
    'BD-086': 'spec|qc components|qc variance-price', 'BD-088': 'workbench', 'BD-099': 'gym env|gym discover',
    'BD-102': 'twin plants', 'BD-104': 'gym', 'BD-106': 'mirror|ingest',
}.items() for k in ks.split('|')}
VERBS = {}
for _v, _x in M['verbs'].items():
    if _x['registered'] or any(w.startswith(_v + ' ') for w in M['verbs']):
        continue
    _p = _v.split()
    VERBS[_v] = {'site': _x.get('site', _x['at']), 'seed': next((VERB_SEED[k] for k in (' '.join(_p[:i]) for i in range(len(_p), 0, -1)) if k in VERB_SEED),
                              None), 'at': _x['at']}
(OUT / 'verb_owners.json').write_text(json.dumps(VERBS, indent=0, sort_keys=True))


def verb_section(seed):
    vs = [(v, x['site']) for v, x in sorted(VERBS.items()) if x['seed'] == seed]
    if not vs:
        return ''
    quoted = {}
    for _, at in vs:
        part, ln = at.split('.md:')
        quoted.setdefault(block(DOCS.get(part) or P7, int(ln) - 1), at)
    return ('## Commands this bead registers\nThe plan names these commands and `registries/verbs.toml` does not have them '
            'yet. Each needs its registry row, schemas, examples, refusals with a working `fix_cmd`, a `robot-docs` entry '
            'and an end-to-end test that runs the built binary.\n' +
            '\n'.join(f'- `fconc {v}` ({at})' for v, at in vs) +
            '\n\n### What the plan says about them (verbatim)\n' +
            '\n\n'.join(f'Plan {at}:\n{txt}' for txt, at in quoted.items()) + '\n')


for n in nodes:
    sec = owned_section(n['key']) if n['key'] in ROWS else ''
    vsec = verb_section(n['key']) if n['key'] in ROWS else ''
    if vsec:
        sec = (sec + '\n' if sec else '') + vsec
        n['acc'] += '\nEvery command under "Commands this bead registers" runs from the built binary and has its test.'
    if sec:
        mark = '## Ids referenced above (from the plan registers)\n'
        n['desc'] = n['desc'].replace(mark, sec + '\n' + mark, 1) if mark in n['desc'] else n['desc'] + '\n' + sec
        if n['key'] in _owned:
            n['acc'] += (f'\nEvery id under "Plan specifications this bead owns" ({len(_owned[n["key"]])}) is implemented '
                         'and tested as that section states.')

# Round 7: each glossary covers every registered id and seed bead named anywhere in its bead, unless the bead
# already defines it in bold or the shared test text explains it.
TEMPLATE_IDS = {'FMT-GATEREC-1', 'FX-GATEREC-01', 'FMT-GATE-1', 'BD-090'}
GMARK = '## Ids referenced above (from the plan registers)\n'


def full_glossary(n, cap=45):
    head, rest = n['desc'].split(GMARK, 1)
    tail = rest[rest.index('\n## '):] if '\n## ' in rest else ''
    body = head + tail
    own = {n['key'].split('/')[-1].split('#')[0], n['key'].split('/')[0]}
    done = own | TEMPLATE_IDS | set(re.findall(r'\*\*`?([A-Z][A-Z0-9]*(?:-[A-Za-z0-9]+)+)', body))
    reg = glossary(body, exclude=done, cap=cap)
    seeds = []
    for b in dict.fromkeys(re.findall(r'\bBD-\d{3}[a-z]?\b', body)):
        if b in ROWS and b not in done:
            seeds.append(f'- **{b}**: {short(ROWS[b]["title"], 200)} ({ms_line(ROWS[b]["ms"]) if ROWS[b]["ms"] else "recurring"})')
    out = reg if reg != '- (none)' or not seeds else ''
    if seeds:
        out = (out + '\n' if out else '') + 'Seed beads named above:\n' + '\n'.join(seeds)
    return head + GMARK + out + '\n' + tail


for n in nodes:
    if GMARK not in n['desc']:  # milestone epics: the WP rows and §41 text name many ids
        n['desc'] = n['desc'].rstrip() + '\n\n' + GMARK + '\n'
    n['desc'] = full_glossary(n, cap=250)
def fix_tables(text):
    """Round 10: make every pipe-table block render: a blank line before it and a separator after its first row."""
    out, fence, L = [], False, text.split('\n')
    for i, ln in enumerate(L):
        if ln.lstrip().startswith('```'):
            fence = not fence
        starts = not fence and ln.startswith('|') and (i == 0 or not L[i - 1].startswith('|'))
        if starts and out and out[-1].strip():
            out.append('')
        out.append(ln)
        if starts and not (i + 1 < len(L) and re.match(r'^\|\s*:?-{3}', L[i + 1])):
            cols = max(1, ln.strip().strip('|').count('|') + 1)
            out.append('|' + ' --- |' * cols)
    return '\n'.join(out)


for n in nodes:
    n['desc'] = fix_tables(n['desc'])
    if n['type'] == 'epic':
        n['desc'] = n['desc'].rstrip() + '\n\n## Success Criteria\n' + n['acc'] + '\n'
    p = OUT / 'desc' / (re.sub(r'[^A-Za-z0-9.-]+', '_', n['key']) + '.md')
    p.write_text(n['desc'])
    n['desc_path'] = str(p)
    del n['desc']
(OUT / 'specs.json').write_text(json.dumps(nodes, indent=1))
sizes = sorted((pathlib.Path(n['desc_path']).stat().st_size, n['key']) for n in nodes)
print('nodes:', len(nodes), 'epics:', sum(n['type'] == 'epic' for n in nodes),
      'gate children:', len(kids), 'sibling then-edges:', sum(len(c['deps']) for c in kids))
print('desc size min/median/max:', sizes[0], sizes[len(sizes) // 2], sizes[-1])
print('largest 5:', sizes[-5:])
