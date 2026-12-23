"""Build a bead model from the FrankenConcrete plan parts (read-only). Writes model.json next to this file."""
import json
import pathlib
import re

_ROOT = pathlib.Path(__file__).resolve().parents[3]  # the repository root

PLAN = (_ROOT / 'planning')
PARTS = ['P01_lead', 'P2', 'P3A', 'P3B', 'P3C', 'P4', 'P5A', 'P5B', 'P6_lead', 'P7_lead',
         'APP_A_lead', 'APP_B_lead', 'APP_D_lead', 'APP_G_lead', 'APP_H_lead']
OUT = (_ROOT / 'planning/integrate/beads') / 'model.json'
ID = r'[A-Z][A-Z0-9]*(?:-[A-Z0-9]+)+'
GID = r'\b(?:GATE-[A-Z0-9]+(?:-[A-Z0-9]+)*|INT-[A-Z]+-\d{3})\b'


def load():
    docs = {p: (PLAN / 'plan_parts' / f'{p}.md').read_text().split('\n') for p in PARTS}
    docs['SPINE'] = (PLAN / 'PLAN_SPINE.md').read_text().split('\n')
    return docs


def registers(docs):
    reg = {}
    for part, lines in docs.items():
        inside = False
        for ln in lines:
            if ln.startswith('```PART-REGISTERS'):
                inside = True
                continue
            if inside and ln.startswith('```'):
                inside = False
                continue
            if inside and ' | ' in ln:
                f = [x.strip() for x in ln.split(' | ')]
                if re.fullmatch(ID, f[0]) and f[0] not in reg:
                    reg[f[0]] = {'meaning': f[1] if len(f) > 1 else '', 'sec': f[2] if len(f) > 2 else '',
                                 'part': part}
    return reg


def sections(docs):
    sec = {}
    for part, lines in docs.items():
        for i, ln in enumerate(lines):
            m = re.match(r'^(#{2,4}) ((?:\d+|[A-I])(?:\.\d+)*)\.? (.*)', ln)
            if m and m.group(2) not in sec:
                sec[m.group(2)] = {'part': part, 'line': i, 'title': m.group(3).strip(), 'level': len(m.group(1))}
    for k, v in sec.items():  # end line = next heading of same or higher level, or the part's register block
        lines = docs[v['part']]
        end = len(lines)
        for j in range(v['line'] + 1, len(lines)):
            m = re.match(r'^(#{1,4}) ', lines[j])
            if (m and len(m.group(1)) <= v['level']) or lines[j].endswith('PART-REGISTERS'):
                end = j
                break
        v['end'] = end
    return sec


def block(lines, i, cap=40):
    """The bullet or paragraph starting at line i, with its continuation and sub-bullets."""
    first = lines[i]
    ind = len(first) - len(first.lstrip())
    is_bullet = first.lstrip().startswith(('- ', '* ')) or re.match(r'\s*\d+\. ', first)
    out = [first]
    for j in range(i + 1, min(len(lines), i + 200)):
        ln = lines[j]
        if not ln.strip():
            if is_bullet:
                break
            break
        lind = len(ln) - len(ln.lstrip())
        if ln.lstrip().startswith(('#', '```')):
            break
        if is_bullet and lind <= ind and (ln.lstrip().startswith(('- ', '* ', '| ')) or re.match(r'\s*\d+\. ', ln)):
            break
        if not is_bullet and ln.lstrip().startswith('| ') and not first.lstrip().startswith('| '):
            break
        out.append(ln)
    if len(out) > cap:
        out = out[:cap] + ['  […excerpt truncated; see the owning section…]']
    return '\n'.join(out)


def secnum(s):
    m = re.search(r'§\s*((?:\d+|[A-I])(?:\.\d+)*)', s or '')
    return m.group(1) if m else None


def in_section(sec, part, line, num):
    v = sec.get(num)
    return bool(v and v['part'] == part and v['line'] <= line < v['end'])


def definitions(docs, reg, sec, prefix):
    """For each id with the prefix: the defining block (bold first), preferring the owning section."""
    hits = {}
    pat = re.compile(r'\*\*(' + prefix + r'[A-Z0-9]+(?:-[A-Z0-9]+)*)')
    for part, lines in docs.items():
        if part == 'SPINE':
            continue
        inside = False
        for i, ln in enumerate(lines):
            if ln.startswith('```'):
                inside = not inside
            if inside:
                continue
            for m in pat.finditer(ln):
                hits.setdefault(m.group(1), []).append((part, i))
    out = {}
    for gid, locs in hits.items():
        own = secnum(reg.get(gid, {}).get('sec'))
        best = next((l for l in locs if own and any(in_section(sec, l[0], l[1], n) for n in [own])), None)
        best = best or next((l for l in locs if l[0] not in ('P7_lead', 'P01_lead', 'APP_H_lead', 'APP_G_lead')), locs[0])
        out[gid] = {'part': best[0], 'line': best[1] + 1, 'text': block(docs[best[0]], best[1])}
    return out


def first_mention(docs, sec, gid, own):
    v = sec.get(own) if own else None
    if not v:
        return None
    lines = docs[v['part']]
    for i in range(v['line'], v['end']):
        if gid in lines[i] and not lines[i].startswith(('```', '|')):
            j, ind = i, len(lines[i]) - len(lines[i].lstrip())
            if ind > 0 and lines[i].lstrip().startswith('- '):  # a sub-bullet: widen to its parent bullet
                for k in range(i - 1, max(v['line'], i - 25), -1):
                    kin = len(lines[k]) - len(lines[k].lstrip())
                    if lines[k].lstrip().startswith('- ') and kin < ind:
                        j = k
                        break
            return {'part': v['part'], 'line': j + 1, 'text': block(lines, j, cap=45)}
    return None


def table_rows(docs, gid, cap=5):
    out = []
    for part, lines in docs.items():
        inside = False
        for i, ln in enumerate(lines):
            if ln.startswith('```'):
                inside = not inside
            if inside or not ln.startswith('|') or gid not in ln or ln.startswith(('| BD-', '| WP-')):
                continue
            if part == 'P7_lead':
                continue
            h = i
            while h > 0 and lines[h - 1].startswith('|'):
                h -= 1
            out.append({'part': part, 'line': i + 1, 'header': lines[h] if h < i else '', 'row': ln})
    return out[:cap]


def ms41(docs):
    lines = docs['P7_lead']
    subs = {'41.1': 'M0', '41.2': 'M1', '41.3': 'M2', '41.4': 'M3', '41.5': 'M4'}
    cur, out, rng = None, {}, {}
    for i, ln in enumerate(lines):
        m = re.match(r'^### (41\.\d) ', ln)
        if m:
            cur = subs.get(m.group(1))
            rng[cur] = [i, None]
            continue
        if ln.startswith('## 42'):
            if cur:
                rng[cur][1] = i
            break
        if cur:
            if rng[cur][1] is None and i > rng[cur][0]:
                pass
            for g in re.findall(GID, ln):
                out.setdefault(g, [])
                if cur not in out[g]:
                    out[g].append(cur)
    keys = list(rng)
    for a, b in zip(keys, keys[1:]):
        rng[a][1] = rng[b][0]
    return out, rng


def seed(docs):
    lines = docs['P7_lead']
    rows, wps = {}, {}
    order = []
    for ln in lines:
        if ln.startswith('| BD-'):
            f = [x.strip() for x in ln.strip().strip('|').split(' | ')]
            bid = f[0]
            rows[bid] = {'title': f[1], 'deps_raw': f[2], 'done': f[3] if len(f) > 3 else ''}
            order.append(bid)
        elif ln.startswith('| WP-'):
            f = [x.strip() for x in ln.strip().strip('|').split(' | ')]
            wps[f[0]] = {'title': f[1], 'sections': f[2], 'crates': f[3], 'ms': f[4]}
    ids = set(rows)
    num = lambda s: int(re.match(r'BD-(\d+)', s).group(1))
    for bid, r in rows.items():
        deps = []
        for tok in re.split(r',\s*', r['deps_raw']):
            tok = tok.strip()
            m = re.match(r'(BD-\d+[a-z]?)\s*…\s*(BD-\d+[a-z]?)', tok)
            if m:
                lo, hi = num(m.group(1)), num(m.group(2))
                deps += sorted([x for x in ids if lo <= num(x) <= hi], key=lambda x: (num(x), x))
            else:
                deps += re.findall(r'BD-\d+[a-z]?', tok)
        r['deps'] = [d for d in dict.fromkeys(deps) if d != bid]
        r['dangling'] = [d for d in r['deps'] if d not in ids]
        r['exit'] = (re.search(r'\*\*M(\d) exit review\*\*', r['title']) or [None, None])[1]
    return rows, order, wps


def gate_items(done):
    """GATE ids in a done-when cell, with the parenthetical qualifier and '-02' shorthand."""
    items = []
    # a clause that names another seed bead points at that bead's work, not a leg of this one
    done = re.sub(r'\([^()]*BD-\d+[a-z]?[^()]*\)|[^.;(]*\bBD-\d+[a-z]?\b[^.;)]*', ' ', done)
    for m in re.finditer(r'(' + GID + r')((?:,\s*-\d\d)*)(\s*\(([^()]*(?:\([^()]*\)[^()]*)*)\))?', done):
        base, more, qual = m.group(1), m.group(2), m.group(4)
        poss = re.match(r"['’]s (\w+)", done[m.end(1):])
        if poss and poss.group(1) not in ('rerun', 'leg', 'part'):
            continue  # "GATE-X's earliest date" points at the gate; it is not a leg of this bead
        if poss and not qual:
            qual = poss.group(1)
        items.append((base, qual))
        for suf in re.findall(r'-(\d\d)', more or ''):
            items.append((re.sub(r'-\d\d$', '-' + suf, base), qual))
    return items


def plan_verbs(docs):
    """Every command the plan's subsystem parts name: where it is first named, and whether verbs.toml has it.

    The plan writes a command as a quoted `fconc group sub|sub`. §27.20 alone omits the `fconc gym` prefix.
    """
    have = set(re.findall(r'^name = "([^"]+)"', (_ROOT / 'registries' / 'verbs.toml').read_text(), re.M))
    word, out = r'[a-z][a-z0-9-]*', {}

    def add(group, subs, where, verbs):
        for s in (subs or '').split('|'):
            v = f'{group} {s}'.strip()
            done = v in have or group in have or (not s and any(h.startswith(group + ' ') for h in have))
            x = out.setdefault(v, {'at': where, 'registered': done, 'site': where, 'best': -1})
            rank = 2 if verbs else 0 if where.startswith('P01') else 1  # a section headed "Verbs" says most
            if rank > x['best']:
                x['site'], x['best'] = where, rank

    for part, lines in docs.items():
        if not re.match(r'P\d', part):
            continue
        text = '\n'.join(lines)
        for m in re.finditer(rf'`fconc\s+({word})(?:\s+({word}(?:\|{word})*))?(?![\w:-])', text):
            head = text.rfind('\n### ', 0, m.start())
            add(m.group(1), m.group(2), f'{part}.md:{text.count(chr(10), 0, m.start()) + 1}',
                'Verbs' in text[head:text.find(chr(10), head + 1)])
        at = text.find('\n### 27.20')
        if at >= 0:
            for m in re.finditer(rf'`({word})(?:\s+({word}(?:\|{word})*))?[^`]*`', text[at:text.index('\n### ', at + 5)]):
                if m.group(1) != 'fconc' and (m.group(2) or m.group(1) == 'tasks'):
                    add('gym ' + m.group(1), m.group(2), f'{part}.md:{text.count(chr(10), 0, at + m.start()) + 1}', True)
    return out


def main():
    docs = load()
    reg = registers(docs)
    sec = sections(docs)
    gdef = definitions(docs, reg, sec, '(?:GATE|INT)-')
    kdef = definitions(docs, reg, sec, 'KILL-')
    ms, msrng = ms41(docs)
    rows, order, wps = seed(docs)
    # milestone per seed bead: earliest exit bead that lists it
    exits = {r['exit']: b for b, r in rows.items() if r['exit'] is not None}

    def closure(b, seen=None):
        seen = set() if seen is None else seen
        for d in rows[b]['deps']:
            if d not in seen:
                seen.add(d)
                closure(d, seen)
        return seen
    for b, r in rows.items():
        cands = [int(m) for m, eb in exits.items() if b in closure(eb)]
        r['ms'] = ('M' + r['exit']) if r['exit'] else ('M%d' % min(cands) if cands else None)
    gates = {}
    for b in order:
        r = rows[b]
        r['gates'] = []
        for g, q in gate_items(r['done']):
            r['gates'].append({'id': g, 'qual': q})
            gates.setdefault(g, [])
            if b not in gates[g]:
                gates[g].append(b)
    allgates = sorted({k for k in reg if k.startswith(('GATE-', 'INT-'))} | set(gdef) | set(ms))
    gm = {}
    for g in allgates:
        own = secnum(reg.get(g, {}).get('sec'))
        bd, fm = gdef.get(g), first_mention(docs, sec, g, own)
        v = sec.get(own) if own else None
        bold_in_own = bool(bd and v and bd['part'] == v['part'] and v['line'] < bd['line'] <= v['end'])
        d = bd if bold_in_own else (fm or bd)
        d2 = bd if (bd and d is not bd and bd['part'] != 'P7_lead') else None
        gm[g] = {'reg': reg.get(g), 'def': d, 'def2': d2, 'rows': table_rows(docs, g), 'ms41': ms.get(g, []), 'beads': gates.get(g, []),
                 'kills': sorted(k for k in set(reg) | set(kdef) if k.startswith('KILL-') and (
                     g in reg.get(k, {}).get('meaning', '') or g in kdef.get(k, {}).get('text', '')))}
    model = {'reg': reg, 'sec': {k: {x: v[x] for x in ('part', 'line', 'end', 'title')} for k, v in sec.items()},
             'gates': gm, 'kdef': kdef, 'rows': rows, 'order': order, 'wps': wps,
             'msrng': msrng, 'verbs': plan_verbs(docs)}
    OUT.write_text(json.dumps(model, indent=1))
    print('plan commands:', len(model['verbs']), 'not registered:', sum(not v['registered'] for v in model['verbs'].values()))
    # stats
    pref = {}
    for k in reg:
        pref[k.split('-')[0]] = pref.get(k.split('-')[0], 0) + 1
    print('registers by prefix:', dict(sorted(pref.items(), key=lambda x: -x[1])))
    print('sections:', len(sec), 'seed rows:', len(rows), 'WPs:', len(wps))
    print('exit beads:', exits)
    print('seed beads without milestone:', [b for b in order if rows[b]['ms'] is None])
    print('dangling deps:', {b: r['dangling'] for b, r in rows.items() if r['dangling']})
    print('gate sub-items:', sum(len(r['gates']) for r in rows.values()), 'distinct gates in done-when:', len(gates))
    print('beads with 0 gate items:', [b for b in order if not rows[b]['gates']])
    g41 = set(ms)
    print('§41 gates:', len(g41), 'without closing bead:', sorted(g41 - set(gates)))
    print('done-when gates not in §41:', sorted(set(gates) - g41))
    print('gates w/o register row:', sorted(g for g in set(gates) | g41 if g not in reg))
    print('gates w/o definition text or rows:', sorted(g for g in set(gates) | g41 if not gm[g]['def'] and not gm[g]['rows']))
    nb = sum(1 for g in set(gates) | g41 if g in gdef)
    print('bold definitions found for', nb, 'of', len(set(gates) | g41))


if __name__ == '__main__':
    main()
