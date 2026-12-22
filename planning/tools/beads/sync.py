"""Bring every bead in line with out/specs.json (title, type, priority, labels, description, acceptance).
Only beads that differ are updated. Prints the count of updates per field.

A closed bead is a record: it keeps the text it was closed with. If it is reopened, the next run updates it."""
import json
import pathlib
import subprocess
import sys

_ROOT = pathlib.Path(__file__).resolve().parents[3]  # the repository root

HERE = pathlib.Path(__file__).parent
WS = str(_ROOT)
SPECS = json.loads(((_ROOT / 'planning/integrate/beads') / 'specs.json').read_text())
idmap = json.loads(((_ROOT / 'planning/integrate/beads') / 'idmap.json').read_text())
FORCE = set(sys.argv[1:])  # keys whose text may shrink by more than half (reviewed first)


def br(*args, check=True):
    p = subprocess.run(['br', *args], cwd=WS, capture_output=True, text=True)
    if check and p.returncode != 0:
        sys.exit(f'br {args[:3]} failed: {p.stderr[-600:]}')
    return p.stdout


cur = {}
for d in json.loads(br('list', '--json', '--all', '--limit', '0')).get('issues', []):
    cur[d['id']] = d
counts = {}
closed = 0
for n in SPECS:
    i = idmap.get(n['key'])
    if not i:
        print('NOT CREATED', n['key'])
        continue
    c = cur.get(i) or json.loads(br('show', i, '--json'))[0]
    if c.get('status') == 'closed':
        closed += 1
        continue
    if 'description' not in c:
        c = json.loads(br('show', i, '--json'))[0]
    desc = pathlib.Path(n['desc_path']).read_text()
    args = []
    if c.get('title') != n['title']:
        args += ['--title', n['title']]
    if c.get('issue_type') != n['type']:
        args += ['--type', n['type']]
    if c.get('priority') != n['prio']:
        args += ['--priority', str(n['prio'])]
    if sorted(c.get('labels') or []) != sorted(n['labels']):
        args += ['--set-labels', ','.join(n['labels'])]
    if (c.get('description') or '').strip() != desc.strip():
        args += ['--description-file', n['desc_path']]
    if (c.get('acceptance_criteria') or '').strip() != n['acc'].strip():
        args += ['--acceptance-criteria', n['acc']]
    if args:
        for a in args:
            if a.startswith('--'):
                counts[a] = counts.get(a, 0) + 1
        if n['key'] in FORCE:
            args.append('--force')
        br('update', i, *args, '--no-auto-flush')
moves = 0
for n in SPECS:
    if not n['key'].startswith('kill/') or n['key'] not in idmap:
        continue
    i = idmap[n['key']]
    deps = json.loads(br('show', i, '--json'))[0].get('dependencies') or []
    par = [d['id'] for d in deps if d.get('dependency_type') == 'parent-child']
    want_par = idmap[n['parent']]
    if par != [want_par]:
        br('update', i, '--parent', want_par, '--no-auto-flush')
        moves += 1
    have = {d['id'] for d in deps if d.get('dependency_type') == 'blocks'}
    want = {idmap[d] for d in n.get('deps', [])}
    for d in sorted(want - have):
        br('dep', 'add', i, d, '--no-auto-flush')
    for d in sorted(have - want):
        br('dep', 'remove', i, d, '--no-auto-flush')
print('closed beads left as they were:', closed)
print('kill re-parents:', moves)
print('updates by field:', counts or 'none')
