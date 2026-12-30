"""Assign each registered plan id that no bead names to one owning seed bead (polish round 8).

Run after gen.py's first pass (it reads specs.json) and before the final gen.py pass, which writes the owned ids into
each owner's description. Writes owners.json: {id: {"seed": BD-xxx, "why": "..."}}. Deterministic.

Signals, strongest first:
1. local co-occurrence: ids already owned by a seed that appear within 12 lines of the id's first mention in its
   owning section (weight 4 each);
2. section co-occurrence: the same, anywhere in the owning section (weight 1 each);
3. rare-word overlap between the id's register meaning and the seed's vocabulary (its title, "done when", and the
   meanings of its gates and kills), weighted by inverse document frequency;
4. ties: deeper shared section number, earlier milestone, earlier §43 row.
"""
import bisect
import collections
import json
import math
import pathlib
import re

_ROOT = pathlib.Path(__file__).resolve().parents[3]  # the repository root

PLAN = (_ROOT / 'planning')
B = PLAN / 'integrate' / 'beads'
M = json.loads((B / 'model.json').read_text())
R, ROWS, SEC, ORDER = M['reg'], M['rows'], M['sec'], M['order']
SPECS = json.loads((B / 'specs.json').read_text())
IDRE = re.compile(r'\b(?:FCONC-REF-\d{3}|[A-Z][A-Z0-9]*(?:-[A-Za-z0-9]+)+)\b')
OWNED_MARK = '## Plan specifications this bead owns'
STOP = {'with', 'that', 'from', 'this', 'each', 'when', 'into', 'only', 'gate', 'never', 'must', 'every', 'exit',
        'their', 'over', 'under', 'refused', 'refusal', 'plan', 'than', 'have', 'does', 'which', 'where', 'there'}


def words(s):
    return {w for w in re.findall(r'[a-z][a-z0-9]{3,}', s.lower())} - STOP


def norm(s):
    return re.sub(r'^§\s*', '', (s or '').strip()).split(',')[0].split(';')[0].strip()


def msn(b):
    return int((ROWS[b]['ms'] or 'M9')[1])


def depth(a, b):
    d = 0
    for p, q in zip(a.split('.'), b.split('.')):
        if p != q:
            break
        d += 1
    return d


DOCS = {}


def sec_lines(x):
    v = SEC.get(x)
    if not v:
        return []
    f = PLAN / ('PLAN_SPINE.md' if v['part'] == 'SPINE' else f'plan_parts/{v["part"]}.md')
    return DOCS.setdefault(v['part'], f.read_text().split('\n'))[v['line']:v['end']]


# What each seed already owns, its sections and its vocabulary.
alltext = []
idseed = collections.defaultdict(set)
secs = collections.defaultdict(set)
vocab = collections.defaultdict(set)
for n in SPECS:
    k = n['key']
    d = pathlib.Path(n['desc_path']).read_text()
    for mark in (OWNED_MARK, '## Ids referenced above', '## Commands this bead registers', '## Source passages'):
        # derived or quoted sections: none counts as owning an id
        if mark in d:
            h, r = d.split(mark, 1)
            d = h + (r[r.index('\n## '):] if '\n## ' in r else '')
    alltext.append(d + ' ' + n['title'] + ' ' + n['acc'])
    if k.startswith('BD-') and '/' not in k:
        t = ROWS[k]['title'] + ' ' + ROWS[k]['done']
        vocab[k] |= words(t)
        secs[k] |= set(re.findall(r'§\s*((?:\d+|[A-I])(?:\.\d+)*)', t))
        for i in IDRE.findall(t):
            idseed[i].add(k)
            if i in R:
                secs[k].add(norm(R[i]['sec']))
    elif '/GATE-' in k or '/INT-' in k or k.startswith('kill/'):
        seed = n['parent'] if k.startswith('kill/') else k.split('/')[0]
        i = k[5:] if k.startswith('kill/') else k.split('/')[1].split('#')[0]
        idseed[i].add(seed)
        if i in R:
            secs[seed].add(norm(R[i]['sec']))
            vocab[seed] |= words(R[i]['meaning'])
seeds = sorted((b for b in secs if not ROWS[b].get('exit')), key=ORDER.index)  # exit reviews own no specs


def fam(i):
    """The subject segment of an id: LEDGER in FMT-LEDGER-1, FENCE in GATE-FENCE-02, none for FCONC-REF-nnn."""
    p = i.split('-')
    return p[1] if len(p) > 2 and p[0] != 'FCONC' and not p[1].isdigit() else None


fams = collections.defaultdict(set)
for i, bs in idseed.items():
    if fam(i):
        for b in bs:
            fams[b].add(fam(i))
for b in seeds:
    fams[b] |= {w.upper() for w in re.findall(r'[A-Za-z][A-Za-z0-9]{2,}', ROWS[b]['title'])}
famcount = collections.Counter(f for b in seeds for f in fams[b])
used = set(IDRE.findall('\n'.join(alltext)))
lost = [k for k in R if k not in used and not R[k]['meaning'].lower().startswith('retired')]
df = collections.Counter(w for b in seeds for w in vocab[b])
idf = {w: math.log(len(seeds) / c) for w, c in df.items()}

PARTFILES = sorted((PLAN / 'plan_parts').glob('*.md')) + [PLAN / 'PLAN_SPINE.md']
ALL = []  # (part, line index, text, section number) for every plan line outside register tables
for f in PARTFILES:
    cur = None
    starts = sorted((v['line'], num) for num, v in SEC.items() if v['part'] == f.stem.replace('PLAN_', ''))
    L = f.read_text().split('\n')
    si = 0
    for j, ln in enumerate(L):
        while si < len(starts) and starts[si][0] <= j:
            cur = starts[si][1]
            si += 1
        ALL.append((f.stem, j, ln, cur))
BYPART = collections.defaultdict(list)
for row in ALL:
    BYPART[row[0]].append(row)


TEXT = {p: '\n'.join(r[2] for r in rows) for p, rows in BYPART.items()}
STARTS = {}
for _p, _t in TEXT.items():
    STARTS[_p] = [0] + [m.end() for m in re.finditer('\n', _t)]


def rows_with(lits):
    """Every plan line that contains one of the literals, in plan order (a fast filter before the real pattern)."""
    out = []
    for p, t in TEXT.items():
        hit = set()
        for s in lits:
            at = t.find(s)
            while at >= 0:
                hit.add(bisect.bisect_right(STARTS[p], at) - 1)
                at = t.find(s, at + 1)
        out += [BYPART[p][j] for j in sorted(hit)]
    return out


def mention_patterns(k):
    pats, lits = [re.escape(k) + r'\b'], [k]
    m = re.match(r'FCONC-REF-(\d{3})$', k)
    if m:
        name = re.match(r'\s*([A-Z][A-Za-z0-9]+)', R[k]['meaning'])
        if name and len(name.group(1)) > 6:
            pats.append(r'\b' + re.escape(name.group(1)) + r'\b')
            lits.append(name.group(1))
        pats.append(r'refus\w*\s+(?:code\s+)?(?:\d{3}\s*(?:,|and|or|/)\s*)*' + m.group(1) + r'\b')
        lits.append(m.group(1))
    return re.compile('|'.join(pats)), lits


# Lead judgment (round 8): the seeds that implement each plan chapter, primary first. An id is owned by one seed in
# its chapter's set, chosen by the signals above; with no signal it goes to the primary. §0.4 (the decision register)
# and chapters not listed spread across every seed.
CHAPTER = {
    '0.1': ['BD-004'],
    '7': ['BD-006', 'BD-055'],
    '8': ['BD-005', 'BD-056'],
    '9': ['BD-007'],
    '10': ['BD-009', 'BD-058', 'BD-069', 'BD-002a'],
    '11': ['BD-006', 'BD-013', 'BD-004'],
    '11.6': ['BD-004', 'BD-005', 'BD-006', 'BD-007', 'BD-008', 'BD-009', 'BD-013', 'BD-055', 'BD-056', 'BD-057'],
    '12': ['BD-008', 'BD-057', 'BD-069'],
    '13': ['BD-020', 'BD-038', 'BD-018'],
    '14': ['BD-038', 'BD-062', 'BD-065', 'BD-039', 'BD-019'],
    '15': ['BD-038', 'BD-068'],
    '16': ['BD-038'],
    '17': ['BD-038', 'BD-074', 'BD-081'],
    '18': ['BD-024', 'BD-018', 'BD-067', 'BD-073', 'BD-086', 'BD-068'],
    '19': ['BD-021', 'BD-022', 'BD-023', 'BD-067', 'BD-037', 'BD-029', 'BD-041'],
    '20': ['BD-015', 'BD-066', 'BD-030', 'BD-086', 'BD-059', 'BD-069'],
    '21': ['BD-046', 'BD-081'],
    '22': ['BD-078', 'BD-035', 'BD-037', 'BD-046a', 'BD-083', 'BD-050'],
    '23': ['BD-062', 'BD-035', 'BD-043'],
    '24': ['BD-043', 'BD-078', 'BD-071', 'BD-035'],
    '25': ['BD-071', 'BD-044', 'BD-077', 'BD-082', 'BD-047', 'BD-089'],
    '26': ['BD-050', 'BD-077', 'BD-083', 'BD-025'],
    '27': ['BD-026', 'BD-025', 'BD-014', 'BD-017a', 'BD-027', 'BD-028', 'BD-054', 'BD-064', 'BD-066', 'BD-029',
           'BD-037', 'BD-030'],
    '28': ['BD-076', 'BD-031', 'BD-016', 'BD-040', 'BD-070', 'BD-046b'],
    '29': ['BD-032', 'BD-013', 'BD-087', 'BD-088', 'BD-004'],
    '30': ['BD-011', 'BD-061', 'BD-008'],
    '31': ['BD-004', 'BD-060', 'BD-068', 'BD-020'],
    '32': ['BD-084', 'BD-018', 'BD-068', 'BD-019'],
    '33': ['BD-010', 'BD-002', 'BD-003', 'BD-058', 'BD-051', 'BD-012'],
    '34': ['BD-034', 'BD-042', 'BD-063', 'BD-072', 'BD-079', 'BD-046c', 'BD-033'],
    '35': ['BD-061', 'BD-082', 'BD-047', 'BD-048', 'BD-089', 'BD-074', 'BD-084', 'BD-085'],
    '36': ['BD-060', 'BD-090'],
    '44': ['BD-091', 'BD-092', 'BD-093', 'BD-094', 'BD-095', 'BD-096', 'BD-097', 'BD-098', 'BD-099', 'BD-100',
           'BD-101', 'BD-102', 'BD-103', 'BD-104', 'BD-105', 'BD-106', 'BD-107', 'BD-108',
           'BD-109', 'BD-110', 'BD-111', 'BD-112', 'BD-113', 'BD-114', 'BD-115', 'BD-116',
           'BD-117', 'BD-118',
           'BD-119', 'BD-120', 'BD-121', 'BD-122', 'BD-123', 'BD-124', 'BD-125', 'BD-126', 'BD-127', 'BD-128',
           'BD-129', 'BD-130', 'BD-131', 'BD-132', 'BD-133', 'BD-134', 'BD-135', 'BD-136',
           'BD-137', 'BD-138', 'BD-139', 'BD-140', 'BD-141', 'BD-142', 'BD-143',
           'BD-144', 'BD-145', 'BD-146'],
}
# Lead judgment: ids checked by hand where the signals above disagree with the plan text.
OVERRIDE = {
    'FMT-LEDGER-1': 'BD-008',    # §12.4 types of fconc-ledger: the ledger's journal entry
    'FCONC-REF-320': 'BD-004',   # verb outside the milestone allowlist: xtask's verbs and flags
    'FCONC-REF-706': 'BD-035',   # DeltaAsEligibility: the Fence join refusals
    'ADR-FENCE-02': 'BD-035',    # the Fence delta is a diagnostic, never an eligibility rule
    'FCONC-REF-601': 'BD-014',   # sealed-truth access outside the sealer
    'ADR-ATLAS-05': 'BD-004',    # every crate ships CONTRACT.md: xtask's CONTRACT check
    # Round 12: weak placements (score < 2) reviewed by the lead.
    'FCONC-REF-164': 'BD-006',
    'FCONC-REF-170': 'BD-005',
    'FCONC-REF-200': 'BD-006',
    'FCONC-REF-202': 'BD-006',
    'FCONC-REF-203': 'BD-006',
    'FCONC-REF-204': 'BD-008',
    'FCONC-REF-205': 'BD-006',
    'FCONC-REF-209': 'BD-056',
    'FCONC-REF-218': 'BD-008',
    'FCONC-REF-220': 'BD-008',
    'FCONC-REF-221': 'BD-008',
    'FCONC-REF-222': 'BD-008',
    'FCONC-REF-224': 'BD-008',
    'FCONC-REF-225': 'BD-008',
    'FCONC-REF-227': 'BD-008',
    'FCONC-REF-230': 'BD-007',
    'FCONC-REF-231': 'BD-007',
    'FCONC-REF-232': 'BD-055',
    'FCONC-REF-233': 'BD-055',
    'FCONC-REF-244': 'BD-058',
    'FCONC-REF-404': 'BD-006',
    'OPEN-KILN-6': 'BD-062',
    # §44's text shifts the signals; these keep the owners they had before it (IR-31).
    'ADR-CO2-04': 'BD-043',
    'ADR-CO2-05': 'BD-043',
    'ADR-GYM-12': 'BD-037',
    'ADR-PROG-03': 'BD-003',
    'FCONC-REF-854': 'BD-046',
    'OPEN-CO2-3': 'BD-071',
    'OPEN-DATA-TB23': 'BD-010',
    'FCONC-REF-104': 'BD-022',
    'FCONC-REF-108': 'BD-067',
    'OPEN-GYM-8': 'BD-007',
    'OPEN-SURF-1': 'BD-087',
    'FCONC-REF-516': 'BD-012',
    'FCONC-REF-526': 'BD-061',
    'FCONC-REF-451': 'BD-020',
    'FCONC-REF-454': 'BD-020',
    'FCONC-REF-455': 'BD-020',
    'ADR-FQ-01': 'BD-061',
    'FCONC-REF-317': 'BD-046b',
    'FCONC-REF-648': 'BD-066',
    'INV-MAT-8': 'BD-067',
    'OPEN-MKT-3': 'BD-035',
    'OPEN-QUAL-6': 'BD-066',
    'FCONC-REF-456': 'BD-020',
    'FCONC-REF-541': 'BD-018',
    'FCONC-REF-542': 'BD-018',
    'FCONC-REF-545': 'BD-018',
    'FCONC-REF-546': 'BD-018',
    # Round 12: sibling asks and suite decisions moved off BD-061 to the seed that uses them.
    'ADR-PROG-02': 'BD-020',
    'UA-FNX-1': 'BD-020',
    'UA-FOCR-1': 'BD-007',
    'UA-FMINE-1': 'BD-012',
    'UA-FFOREST-1': 'BD-038',
    'UA-FWM-1': 'BD-038',
    'UA-FORL-1': 'BD-038',
    'UA-FORL-2': 'BD-038',
    'UA-FPLINE-1': 'BD-038',
    'UA-FPLINE-2': 'BD-038',
    'UA-FRR-1': 'BD-042',
    'UA-FRR-4': 'BD-042',
    'UA-FRR-5': 'BD-042',
    'UA-FCHEM-1': 'BD-024',
    'UA-FCHEM-2': 'BD-062',
    'FMT-PROV-1': 'BD-061',
    'ADR-SUB-10': 'BD-061',
    'UA-FA-2': 'BD-082',
    'UA-FA-4': 'BD-082',
    'UA-FA-6': 'BD-082',
    'UA-FA-7': 'BD-082',
    'UA-FA-9': 'BD-082',
    'UA-FA-10': 'BD-082',
    'UA-FA-13': 'BD-082',
    'UA-FA-15': 'BD-082',
    'UA-FA-16': 'BD-082',
    'UA-FA-17': 'BD-082',
    'UA-FA-19': 'BD-082',
    'UA-FA-20': 'BD-082',
    'UA-FA-22': 'BD-082',
    # Round 12: family outliers and sample misses.
    'INV-FENCE-1': 'BD-035',
    'INV-FENCE-2': 'BD-035',
    'INV-FENCE-3': 'BD-037',
    'INV-FENCE-5': 'BD-078',
    'INV-FENCE-7': 'BD-037',
    'INV-FENCE-8': 'BD-078',
    'ADR-FENCE-08': 'BD-078',
    'ADR-QUAL-13': 'BD-075',
    'G-ACC-3': 'BD-030',
    'INV-LEDGER-1': 'BD-008',
    'INV-LEDGER-4': 'BD-008',
    'INV-LEDGER-6': 'BD-057',
    'UA-FA-8': 'BD-082',
    'UA-FDIS-2': 'BD-046',
    'UA-FMINE-3': 'BD-006',
    'UA-FRR-2': 'BD-038',
    'UA-FRR-3': 'BD-038',
    'UA-FDIS-3': 'BD-005',
    'ADR-SURF-07': 'BD-088',
    'FCONC-REF-856': 'BD-046',
    'FCONC-REF-866': 'BD-046',
    'ADR-RMX-10': 'BD-023',
    # Found while executing BD-002 (2026-11-29): source-registry refusals and NOTICE generation are BD-003's
    # SourceRights and LicenceObligations work, not the Week-1 capture's.
    'FCONC-REF-250': 'BD-003',
    'G-DATA-ATTR': 'BD-003',
    # IR-31: BD-062 (M0) keeps the species balance and three-valued status. The regulatory registry and its poller are
    # M1 work, and the kiln campaign is M2 work.
    **dict.fromkeys(('ADR-REG-04', 'ADR-REG-06', 'ADR-REG-07', 'FCONC-REF-120', 'FCONC-REF-121', 'FCONC-REF-122',
                     'FCONC-REF-124', 'FCONC-REF-125', 'FCONC-REF-126', 'FCONC-REF-127', 'FCONC-REF-128',
                     'FCONC-REF-150', 'FCONC-REF-151', 'FMT-STATUS-1', 'G-REG-1', 'INV-REG-2', 'INV-REG-5', 'INV-REG-6',
                     'INV-REG-7', 'OPEN-REG-4', 'PX-REG-02', 'PX-REG-03', 'PX-REG-04'), 'BD-035'),
    **dict.fromkeys(('FCONC-REF-180', 'FCONC-REF-181', 'FCONC-REF-182', 'FCONC-REF-471', 'FCONC-REF-472',
                     'FCONC-REF-473', 'FCONC-REF-474', 'FOIL-KILN-DEFER', 'FOIL-KILN-NAMEPLATE', 'G-HEADROOM',
                     'INV-KILN-4', 'INV-KILN-5'), 'BD-038'),
    'FMT-CERT-1': 'BD-008',      # GATE-LEDGER-01 replays 100 certificates at M0
    'ADR-TWIN-02': 'BD-033',     # the linking pipeline is the M1 census
    'FCONC-REF-626': 'BD-104',   # campaign, commit and live-bundle refusals are met on the first M1 confirmation
    'FCONC-REF-627': 'BD-104',
    'FCONC-REF-629': 'BD-104',
    'INV-SURF-5': 'BD-087',      # MCP sidecar
    'INV-SURF-7': 'BD-088',      # workbench
    # §44's new beads and longer rows shift the signals again; these keep, or now get, the bead that builds them.
    'ADR-PROG-12': 'BD-076', 'ADR-UNIT-12': 'BD-005', 'ADR-UNIT-13': 'BD-005', 'FCONC-REF-168': 'BD-005',
    'FCONC-REF-172': 'BD-005', 'FCONC-REF-190': 'BD-018', 'FCONC-REF-234': 'BD-004', 'FCONC-REF-620': 'BD-028',
    'G-MAT-DOMAIN': 'BD-067', 'INV-CAP-6': 'BD-050', 'INV-RMX-2': 'BD-021', 'OPEN-CO2-5': 'BD-035',
    'INV-KILN-2': 'BD-062', 'INV-REG-4': 'BD-062',  # the M0 species balance and three-valued status
    'INV-MKT-3': 'BD-035',       # price-book replay
    # carbon accounts and EPD comparability (§24)
    **dict.fromkeys(('ADR-CO2-02', 'ADR-CO2-06', 'FCONC-REF-141', 'FCONC-REF-142', 'FCONC-REF-143',
                     'FCONC-REF-144', 'FCONC-REF-145', 'FCONC-REF-146', 'FCONC-REF-147',
                     'FCONC-REF-148', 'FCONC-REF-149', 'G-CO2-1', 'INV-CO2-2',
                     'INV-CO2-4', 'INV-CO2-5', 'INV-CO2-6', 'INV-CO2-7', 'OPEN-CO2-1',
                     'OPEN-CO2-2', 'OPEN-CO2-4'), 'BD-043'),
    'INV-SUB-5': 'BD-096',       # pins reach the live sealer over its socket (§44.7)
    'FCONC-REF-229': 'BD-007',   # a ticket without a canonical mix version
    # The owner, 2026-12-27: a refusal that nothing raises yet belongs to the unit that first needs it (§44.8).
    'FCONC-REF-210': 'BD-035',   # substitute-data shown as within a limit: the regulatory fixtures
    'FCONC-REF-228': 'BD-033',   # a link below its threshold: the census of plants
    'FCONC-REF-242': 'BD-021',   # a conflicted identity: `fconc ticket resolve`
    'FCONC-REF-249': 'BD-069',   # a stale genealogy view: `fconc genealogy regenerate`
    'FCONC-REF-255': 'BD-037',   # a restricted source in a bundle: live bundles
    'FCONC-REF-301': 'BD-037',   # the wall between rivals: frozen rivals
    'FCONC-REF-403': 'BD-064',   # a contrast told as a level: estimator admission
    'FCONC-REF-406': 'BD-069',   # company skill from public totals: forecast inference
    'FCONC-REF-410': 'BD-104',   # gym and forecast scores added: the first receipts an agent sees
    'FCONC-REF-259': 'BD-069',   # lanes pooled without a measured covariance: forecast inference
    'FCONC-REF-622': 'BD-105',   # a snapshot while a policy is scored: the sealer plays the policy
    'FCONC-REF-521': 'BD-084',   # a worker that is not the pinned one: the first worker
    'FCONC-REF-564': 'BD-048',   # a default discharge limit at import: the sibling seam
    'FCONC-REF-565': 'BD-048',   # moisture without its basis at import: the sibling seam
    'FCONC-REF-567': 'BD-089',   # a write outside the exchange root: the outbox's scripted double
    'FCONC-REF-123': 'BD-035',   # a legal gate told as satisfied: the regulatory fixtures
    'FCONC-REF-129': 'BD-035',   # a pause entered as a repeal: `fconc reg paths`
    'FCONC-REF-134': 'BD-035',   # a surviving path dropped: `fconc reg paths`
    # Their rule holds in another form (§44.8), so they stay.
    'FCONC-REF-223': 'BD-008',
    'FCONC-REF-251': 'BD-003',
    'FCONC-REF-257': 'BD-010',
    'FCONC-REF-270': 'BD-010',
    'FCONC-REF-271': 'BD-010',
}
# Ids that a later milestone's bead mentions in passing. Each is owned here by the bead that must build or answer it.
HOME = {
    'FMT-TICKET-1': 'BD-007', 'FMT-LOADEV-1': 'BD-007', 'FMT-SNAP-1': 'BD-106', 'OPEN-DATA-PUBLAG': 'BD-092',
    'RL-CON-06': 'BD-092', 'RL-CON-BID-01': 'BD-106', 'RL-CON-AML-01': 'BD-106', 'RL-CON-ASH-01': 'BD-106',
    'OPEN-DATA-TX': 'BD-107', 'OPEN-GYM-12': 'BD-097', 'OPEN-GYM-13': 'BD-097', 'OPEN-ID-1': 'BD-033',
    'OPEN-SCM-7': 'BD-074', 'OPEN-PLACE-2': 'BD-073', 'OPEN-QUAL-8': 'BD-066',
    # decisions due before the first bead that named them
    'OPEN-FENCE-3': 'BD-035', 'OPEN-CAP-1': 'BD-083', 'OPEN-CAP-2': 'BD-083', 'OPEN-LOOP-01': 'BD-097',
    # §44 quotes these in passing; they keep the bead that builds them
    'ADR-DATA-01': 'BD-010', 'ADR-DATA-04': 'BD-003', 'ADR-RAW-02': 'BD-038', 'ADR-TWIN-02': 'BD-033',
    'ADR-TWIN-03': 'BD-042', 'ADR-UNIT-03': 'BD-005', 'BL-C0': 'BD-099', 'INV-MKT-6': 'BD-078',
}
for _x, _v in list(CHAPTER.items()) + [('override', list(OVERRIDE.values()))]:
    assert all(b in ROWS and not ROWS[b].get('exit') for b in _v), _x


def candidates(x):
    for key in (x, '.'.join(x.split('.')[:2]), x.split('.')[0]):
        if key in CHAPTER:
            return CHAPTER[key]
    return None


def assign():
    owners = {}
    for k in lost:
        v = R[k]
        x = norm(v['sec'])
        pat, lits = mention_patterns(k)
        local = collections.Counter()
        whole = collections.Counter()
        for part, j, ln, cur in rows_with(lits):
            if not pat.search(ln) or re.match(r'\s*\|?\s*' + re.escape(k) + r'\s*\|', ln):
                continue
            rows = BYPART[part]
            for _, jj, ln2, _ in rows[max(0, j - 8):j + 9]:
                for i in IDRE.findall(ln2):
                    for b in idseed.get(i, ()):
                        local[b] += 1
            if cur:
                for b in seeds:
                    if cur in secs[b]:
                        whole[b] += 2
        mw = words(v['meaning'])

        def score(b):
            lex = round(sum(idf.get(w, 0) for w in sorted(mw & vocab[b])), 6)
            f = fam(k)
            fm = 12 / famcount[f] if f and f in fams[b] else 0
            dp = max((depth(x, s) for s in secs[b]), default=0)
            return (4 * local[b] + whole[b] + lex + fm + (4 if dp >= 2 else 0), max((depth(x, s) for s in secs[b]), default=0), -msn(b),
                    -ORDER.index(b))

        cand = candidates(x)
        if cand:
            best = max(cand, key=lambda b: (score(b)[0], -cand.index(b)))
        else:
            best = max(seeds, key=score)
        s = score(best)
        why = []
        if local[best]:
            why.append(f'{local[best]} ids near its mentions in the plan belong to it')
        elif whole[best]:
            why.append('it is mentioned in a section this bead implements')
        if fam(k) and fam(k) in fams[best]:
            why.append(f'it owns other {fam(k)} ids')
        shared = sorted(mw & vocab[best], key=lambda w: (-idf.get(w, 0), w))[:4]
        if shared:
            why.append('shared terms: ' + ', '.join(shared))
        if not why:
            why.append(f'it is the primary bead for plan §{x.split(".")[0]}')
        owners[k] = {'seed': best, 'why': '; '.join(why), 'score': round(s[0], 2)}

    return owners


owners = assign()
# Pass 2: ids placed in pass 1 vote too, so neighbouring lost ids (a refusal next to its invariant) agree.
for _k, _o in owners.items():
    idseed[_k].add(_o["seed"])
owners = assign()
for _k, _b in OVERRIDE.items():
    if _k in owners:
        owners[_k] = {'seed': _b, 'why': 'lead judgment (OVERRIDE in own.py)', 'score': 99}
for _k, _b in HOME.items():
    if _k in R:
        owners[_k] = {'seed': _b, 'why': 'lead judgment (HOME in own.py)', 'score': 99}
(B / 'owners.json').write_text(json.dumps(owners, indent=0, sort_keys=True))
c = collections.Counter(o['seed'] for o in owners.values())
weak = sum(o['score'] < 2 for o in owners.values())
print('lost ids assigned:', len(owners), 'owners:', len(c), 'max per seed:', c.most_common(4), 'weak (<2):', weak)
