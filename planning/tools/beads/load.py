"""Create the beads from out/specs.json with br (resumable through out/idmap.json)."""
import json
import pathlib
import subprocess
import sys

_ROOT = pathlib.Path(__file__).resolve().parents[3]  # the repository root

HERE = pathlib.Path(__file__).parent
WS = str(_ROOT)
SPECS = json.loads(((_ROOT / 'planning/integrate/beads') / 'specs.json').read_text())
MAP = (_ROOT / 'planning/integrate/beads') / 'idmap.json'
idmap = json.loads(MAP.read_text()) if MAP.exists() else {}


def br(*args):
    p = subprocess.run(['br', *args, '--no-auto-flush'], cwd=WS, capture_output=True, text=True)
    if p.returncode != 0:
        sys.exit(f'br {args[:3]} failed: {p.stderr[-800:]}')
    return p.stdout.strip()


for n in SPECS:
    if n['key'] in idmap:
        continue
    args = ['create', n['title'], '-t', n['type'], '-p', str(n['prio']), '-l', ','.join(n['labels']),
            '--description-file', n['desc_path'], '--acceptance-criteria', n['acc'],
            '--external-ref', n['ext'], '--silent']
    if n.get('parent'):
        args += ['--parent', idmap[n['parent']]]
    idmap[n['key']] = br(*args).split()[-1]
    MAP.write_text(json.dumps(idmap, indent=0))
print('created', len(idmap))
done = set(json.loads(((_ROOT / 'planning/integrate/beads') / 'deps_done.json').read_text())) if ((_ROOT / 'planning/integrate/beads') / 'deps_done.json').exists() else set()
for n in SPECS:
    for d in n.get('deps', []):
        k = f'{n["key"]}->{d}'
        if k in done:
            continue
        br('dep', 'add', idmap[n['key']], idmap[d])
        done.add(k)
        ((_ROOT / 'planning/integrate/beads') / 'deps_done.json').write_text(json.dumps(sorted(done)))
print('deps', len(done))
