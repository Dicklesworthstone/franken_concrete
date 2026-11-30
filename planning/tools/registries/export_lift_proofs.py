"""Export the git objects that prove each registries/lifts.toml row (GATE-LIFT-01).

For each row this writes, from the upstream checkout DIR/<source_repo>, the raw bodies of the row's commit, every
tree on the way to the row's `path` and to `LICENSE`, and the two blobs, to
registries/lift-proofs/<source_repo>/<object id>. `cargo run -p xtask -- check-lifts` then re-hashes that chain
with SHA-1 back to the commit id, so the comparison runs without an upstream checkout. Existing files are checked,
never rewritten.

Usage: python3 -I planning/tools/registries/export_lift_proofs.py [--upstream DIR]   (DIR defaults to the parent
of the repository root)
"""
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
OUT = ROOT / 'registries/lift-proofs'


def git(repo, *args):
    return subprocess.run(['git', '-C', str(repo), *args], check=True, capture_output=True).stdout


def rows(text):
    for block in re.split(r'(?m)^\[\[lift\]\]$', text)[1:]:
        kv = dict(re.findall(r'(?m)^(\w+) = "([^"]*)"', block))
        yield kv['source_repo'], kv['commit'], kv['path']


def main():
    upstream = ROOT.parent
    if '--upstream' in sys.argv:
        upstream = pathlib.Path(sys.argv[sys.argv.index('--upstream') + 1])
    written = kept = 0
    for repo, commit, path in rows((ROOT / 'registries/lifts.toml').read_text(encoding='utf-8')):
        up = upstream / repo
        want = [('commit', commit), ('tree', git(up, 'rev-parse', commit + '^{tree}').decode().strip())]
        for target in (path, 'LICENSE'):
            parts = target.split('/')
            for k in range(1, len(parts) + 1):
                kind = 'blob' if k == len(parts) else 'tree'
                want.append((kind, git(up, 'rev-parse', commit + ':' + '/'.join(parts[:k])).decode().strip()))
        for kind, oid in dict.fromkeys(want):
            body = git(up, 'cat-file', kind, oid)
            f = OUT / repo / oid
            if f.exists():
                assert f.read_bytes() == body, f'{f} differs from upstream {kind} {oid}'
                kept += 1
            else:
                f.parent.mkdir(parents=True, exist_ok=True)
                f.write_bytes(body)
                written += 1
    print(f'lift proofs: {written} objects written, {kept} already present')


main()
