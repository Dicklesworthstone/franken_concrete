"""One-time import of the plan's refusal register into registries/refusals.toml (IR-22; GATE-REF-01).

Reads the assembled plan: App. I.1 (blocks), App. I.2 (codes, names, meanings, exits, sections), App. H.7 (exit
classes), and every fix the plan states for a code: a Fix or `fix_cmd` column in a code table, a
"fixes (`fix_cmd`)" list, "After NNN: `fconc …`", "NNN's `fix_cmd` is `fconc …`", "a NNN `fix_cmd` names … (`fconc
…`)" and "NNN's fix is `fconc …`". After the import the registry is the normative source; the plan's prose tables are
to be generated from it (§36.2 rule 10), so this script is not rerun over an edited registry.

Usage: python3 -I planning/tools/registries/import_refusals.py [--check]
--check compares the import with registries/refusals.toml and exits 1 on any difference, without writing.
"""
import hashlib
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
PLAN = ROOT / 'COMPREHENSIVE_PLAN_FOR_FRANKEN_CONCRETE.md'
OUT = ROOT / 'registries/refusals.toml'
EMITTERS = {'530': 'xtask', '531': 'xtask', '532': 'xtask', '533': 'xtask'}  # codes some crate already emits
WIRE = {'NoEffect': 'none', 'PartialRecoverable': 'partial_recoverable', 'EffectUnknown': 'unknown'}


def q(s):
    s = s.replace('\\', '\\\\').replace('"', '\\"')
    assert not any(ord(c) < 0x20 for c in s), s
    return '"' + s + '"'


def code_of(cell):
    m = re.fullmatch(r'`?(?:FCONC-REF-)?(\d{3})`?', cell.strip())
    return m.group(1) if m else None


def first_cmd(text):
    m = re.search(r'`(fconc [^`]+)`', text)
    return m.group(1) if m else None


def lead_name(c, body, text):
    """The code's CamelCase name: the identifier that opens its I.2 row, or else the name the code carries in a
    "NNN Name" list in the body (I.2 sometimes opens with prose, as 210's "Substitute-data or stale ...")."""
    m = re.match(r'([A-Z][A-Za-z0-9]*)(?=[:;{(, ]|$)', body)
    if m and (body[m.end():m.end() + 1] in (':', ';', '{', '(') or sum(ch.isupper() for ch in m.group(1)) >= 2):
        rest = re.sub(r'^\{[^}]*\}', '', body[m.end():])
        return m.group(1), rest.lstrip(':; ,').strip()
    for l in text:
        k = re.search(r'(?<![\d.])' + c + r' ([A-Z][a-z0-9]+(?:[A-Z][a-z0-9]*)+)\b', l)
        if k:
            return k.group(1), body
    label, sep, rest = body.partition(':')
    words = re.findall(r'[A-Za-z0-9]+', label)
    if sep and 1 <= len(words) <= 6:  # "Wall crossing: tenant, ..." -> WallCrossing (marked name_derived)
        return '+' + ''.join(w[:1].upper() + w[1:] for w in words), rest.strip()
    return '', body


def main():
    raw = PLAN.read_bytes()
    lines = raw.decode('utf-8').split('\n')
    at = {l: i for i, l in enumerate(lines) if l.startswith('### ')}
    i1, i2, h7 = at['### I.1 Blocks'], at['### I.2 Codes'], at['### H.7 Exit codes (inherited from franken_mining, E022)']

    blocks = []
    for l in lines[i1:i2]:
        m = re.match(r'\| (\d{3})–(\d{3}) \| (.*) \| (.*) \|$', l)
        if m:
            blocks.append((int(m.group(1)), int(m.group(2)), m.group(3).strip(), m.group(4).strip()))

    exits = []
    for l in lines[h7:h7 + 20]:
        m = re.match(r'\| (\d) \| (.*) \|$', l)
        if m:
            exits.append((int(m.group(1)), m.group(2).strip()))

    codes = {}
    for l in lines[i2:]:
        m = re.match(r'\| FCONC-REF-(\d{3}) \| (.*) \| (§[\d.]+) \|$', l)
        if not m:
            continue
        c, body, sec = m.groups()
        name, meaning = lead_name(c, body, lines[:i1])
        ex = sorted(set(re.findall(r'\bexit (\d)\b', body)))
        retired = not ex and re.match(r'\*?(retired|withdrawn)\b', body.strip(), re.I)
        if retired:
            name, meaning = '', body
        codes[c] = {'name': name.strip(), 'meaning': meaning.strip(), 'section': sec, 'exits': ex,
                    'retired': bool(retired)}

    # fixes stated in the plan body (before the appendices)
    body_end = min(i1, h7)
    fixes = {}

    def add(c, kind, line, cmd, hint):
        fixes.setdefault(c, []).append({'kind': kind, 'line': line + 1, 'cmd': cmd, 'hint': hint})
    hdr = None
    for i, l in enumerate(lines[:body_end]):
        if l.startswith('| Code') and re.search(r'fix', l, re.I):
            hdr = [h.strip() for h in l.strip().strip('|').split('|')]
            continue
        if hdr and l.startswith('|'):
            cells = [c.strip() for c in l.strip().strip('|').split('|')]
            c = code_of(cells[0]) if cells else None
            if c and len(cells) == len(hdr):
                j = next(k for k, h in enumerate(hdr) if re.search(r'fix', h, re.I))
                cell = cells[j]
                if '→' in hdr[j]:  # a "Fires when → fix" column: the fix follows the arrow
                    cell = cell.split('→', 1)[1].strip() if '→' in cell else ''
                if cell and cell not in ('—', '-'):
                    add(c, 'table', i, first_cmd(cell), cell)
            continue
        if not l.startswith('|'):
            hdr = None
        if re.search(r'fix', l, re.I):
            if re.search(r'\bfix(es)?\b', l, re.I):
                for m in re.finditer(r'(?<![\d.])(\d{3}) `(fconc [^`]+)`', l):
                    add(m.group(1), 'list', i, m.group(2), None)
            for m in re.finditer(r'(?<![\d.])(\d{3})\'s (?:`fix_cmd`|fix) is `(fconc [^`]+)`', l):
                add(m.group(1), 'sentence', i, m.group(2), None)
            for m in re.finditer(r'\b[Aa] (\d{3}) `fix_cmd` names[^`]*`(fconc [^`]+)`', l):
                add(m.group(1), 'sentence', i, m.group(2), None)
        for m in re.finditer(r'After (\d{3}): `(fconc [^`]+)`', l):
            add(m.group(1), 'after', i, m.group(2), None)

    def in_block(c):
        n = int(c)
        return next((b for b in blocks if b[0] <= n <= b[1]), None)

    out = [
        '# registries/refusals.toml: the refusal registry (ADR-GUARD-04; plan §11.6–§11.7, App. I; GATE-REF-01).',
        '#',
        '# Imported once from the assembled plan by planning/tools/registries/import_refusals.py; plan sha256',
        f'# {hashlib.sha256(raw).hexdigest()}. From now on this file is the source (IR-22, §36.2 rule 10): edit it',
        '# here, then run `cargo run -p xtask -- gen-refusals` to regenerate `fconc-core::refusal`.',
        '#',
        '# [[exit]]: the exit classes (App. H.7). [[effect_state]]: the three effect states and their wire names (§11.4).',
        '# [[block]]: the owner blocks (App. I.1). [[refusal]]: one row per code: `name`, `meaning`, `section`, `status`',
        '# (`active`, or `retired`, which is never emitted and reserved against reuse), `exit` and `effect_state` (active',
        '# codes), `fix_cmd` (a `fconc` command template) and `fix_hint` (prose) where the plan gives them, `fix_source`',
        '# (the plan line each fix came from), and `crate` once some crate emits the code.',
        '',
        'schema_version = 1',
        '',
    ]
    for n, meaning in exits:
        out += ['[[exit]]', f'code = {n}', f'meaning = {q(meaning)}', '']
    for st, wire in WIRE.items():
        out += ['[[effect_state]]', f'name = {q(st)}', f'wire = {q(wire)}', '']
    for lo, hi, meaning, secs in blocks:
        out += ['[[block]]', f'first = {lo}', f'last = {hi}', f'meaning = {q(meaning)}', f'sections = {q(secs)}', '']
    stats = {'active': 0, 'retired': 0, 'fix_cmd': 0, 'fix_hint_only': 0, 'no_fix': 0, 'conflicts': [], 'no_block': [],
             'multi_exit': []}
    for c in sorted(codes):
        r = codes[c]
        out += ['[[refusal]]', f'code = "FCONC-REF-{c}"']
        if r['name']:
            out += [f'name = {q(r["name"].lstrip("+"))}']
            if r['name'].startswith('+'):
                out += ['name_derived = true']
        out += [f'meaning = {q(r["meaning"])}', f'section = {q(r["section"])}']
        if not in_block(c):
            stats['no_block'].append(c)
        if r['retired']:
            stats['retired'] += 1
            out += ['status = "retired"', '']
            continue
        stats['active'] += 1
        if r['name'].startswith('+'):
            stats.setdefault('derived', []).append((c, r['name'][1:]))
        if not re.fullmatch(r'[A-Z][A-Za-z0-9]*', r['name'].lstrip('+')):
            stats.setdefault('bad_names', []).append((c, r['name'][:40]))
        if len(r['exits']) != 1:
            stats['multi_exit'].append((c, r['exits']))
        out += ['status = "active"', f'exit = {",".join(r["exits"]) or "0"}']
        es = 'EffectUnknown' if r['exits'] == ['9'] else ('PartialRecoverable' if 'PartialRecoverable' in r['meaning'] else 'NoEffect')
        out += [f'effect_state = {q(es)}']
        fs = fixes.get(c, [])
        cmds = list(dict.fromkeys(f['cmd'] for f in fs if f['cmd']))
        hints = list(dict.fromkeys(f['hint'] for f in fs if f['hint']))
        table_cmd = next((f['cmd'] for f in fs if f['kind'] == 'table' and f['cmd']), None)
        cmd = table_cmd or (cmds[0] if cmds else None)
        if len(cmds) > 1:
            stats['conflicts'].append((c, cmds))
        if cmd:
            out += [f'fix_cmd = {q(cmd)}']
            stats['fix_cmd'] += 1
        if hints and hints[0] != f'`{cmd}`':
            out += [f'fix_hint = {q(hints[0])}']
            if not cmd:
                stats['fix_hint_only'] += 1
        if not cmd and not hints:
            stats['no_fix'] += 1
        if fs:
            out += [f'fix_source = {q(", ".join(sorted({"plan:" + str(f["line"]) for f in fs})))}']
        if c in EMITTERS:
            out += [f'crate = {q(EMITTERS[c])}']
        out += ['']
    text = '\n'.join(out).rstrip('\n') + '\n'
    print('blocks', len(blocks), 'exits', len(exits), 'codes', len(codes), {k: v if isinstance(v, int) else len(v) for k, v in stats.items()})
    nofix = {}
    for c in sorted(codes):
        if not codes[c]['retired'] and not fixes.get(c):
            nofix.setdefault(codes[c]['section'], []).append(c)
    print('  no fix by section', {k: len(v) for k, v in sorted(nofix.items(), key=lambda x: -len(x[1]))})
    names = [codes[c]['name'].lstrip('+') for c in codes if codes[c]['name']]
    print('  duplicate names', sorted({n for n in names if names.count(n) > 1}))
    for k in ('no_block', 'multi_exit', 'conflicts', 'bad_names', 'derived'):
        if stats.get(k):
            print(' ', k, len(stats[k]), stats[k][:45 if k == 'derived' else 12])
    if '--check' in sys.argv:
        same = OUT.exists() and OUT.read_text(encoding='utf-8') == text
        print('registries/refusals.toml', 'matches the import' if same else 'DIFFERS from the import')
        sys.exit(0 if same else 1)
    OUT.write_text(text, encoding='utf-8')
    print('wrote', OUT.relative_to(ROOT))


main()
