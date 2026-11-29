# AUD-D scratch: read-only closure walk over frankensim crate manifests at a commit.
# usage: python3 -I closure_walk.py <repo_dir> <commit>
# Reads crates/*/Cargo.toml via `git show <commit>:crates/<k>/Cargo.toml` (no files written).
# Walks NON-OPTIONAL [dependencies] and [target.*.dependencies] path edges and reports, per crate,
# the first path that reaches asupersync or frankensqlite (out-of-repo ../../../ paths).
import sys, subprocess, tomllib
from collections import deque

repo, commit = sys.argv[1], sys.argv[2]

def git(*args):
    return subprocess.run(['git', '-C', repo, *args], capture_output=True, text=True)

names = git('ls-tree', '--name-only', f'{commit}:crates/').stdout.split()
man = {}
for k in names:
    r = git('show', f'{commit}:crates/{k}/Cargo.toml')
    if r.returncode == 0:
        try:
            m = tomllib.loads(r.stdout)
            man[m.get('package', {}).get('name', k)] = m
        except Exception as e:
            print('parse-fail', k, e)

def edges(name):
    m = man.get(name, {})
    tabs = [m.get('dependencies', {})]
    for t in m.get('target', {}).values():
        tabs.append(t.get('dependencies', {}))
    out = []
    for tab in tabs:
        for dep, spec in tab.items():
            if not isinstance(spec, dict) or spec.get('optional'):
                continue
            p = spec.get('path', '')
            pkg = spec.get('package', dep)
            if p.startswith('../../../'):
                out.append('EXT:' + p.split('/')[3])
            elif p:
                out.append(pkg)
    return out

def path_to(start):
    q = deque([[start]])
    seen = {start}
    while q:
        path = q.popleft()
        for e in edges(path[-1]):
            if e in ('EXT:asupersync', 'EXT:frankensqlite'):
                return path + [e]
            if e in man and e not in seen:
                seen.add(e)
                q.append(path + [e])
    return None

free = [n for n in sorted(man) if path_to(n) is None]
print(f'commit {commit}: crates {len(man)}; no non-optional path to asupersync/fsqlite: {len(free)}')
for n in ['fs-matdb', 'fs-thermochem', 'fs-evidence', 'fs-eproc', 'fs-qty', 'fs-material', 'fs-conduction',
          'fs-thermal', 'fs-porous', 'fs-gas', 'fs-uq', 'fs-opt', 'fs-matdb-store', 'fs-exec']:
    if n not in man:
        print(f'  {n}: MISSING')
        continue
    p = path_to(n)
    print(f'  {n}: ' + (' > '.join(p) if p else 'async-free'))
