#!/usr/bin/env python3
"""The store for captures too large for git (BD-094; plan §44.5).

    python3 -I tools/week1/objects.py verify [--full] [--json]
    python3 -I tools/week1/objects.py put FILE [FILE ...]
    python3 -I tools/week1/objects.py mirror
    python3 -I tools/week1/objects.py lose SHA256 --cause "..." --used-by "..." [--replaced-by SHA256]

An object is <store>/<sha256>/<file name>, read-only. archive/first-print/stores.json lists the store folders, so a
manifest row names an object by digest and never by a disk. The first folder is the one read first; every folder gets
a copy. The five objects of 2026-11-30 and 2026-12-01 were kept under $BIG_SCRATCH, which is cleaned, and were lost.

`verify` takes every local object in the manifest and checks its size in each store, and its SHA-256 when the last
good hash is more than 30 days old (always with --full). An object missing everywhere needs a loss record in
archive/first-print/losses.jsonl. Exit 0: every object is good or recorded as lost. Exit 8: something is missing,
truncated or altered. One store is reported as `copies: 1` and does not change the exit; GATE-ARCHIVE-DUR-01 needs two
stores on two volumes. `put` accepts only a file whose digest and size match a manifest row, and exits 8 when a store
beside the first did not take it. A capture goes on without that copy: a full or unplugged second disk must not lose what
can be fetched only today. `verify` reports the copy as missing until `mirror` brings every other store up to the first.

The stores also hold captures that no manifest row names: the files that the tables of archive/twin and archive/first-print
were built from, put there by tools/twin and tools/data_rho. Their folder names are their digests, so `mirror` and `verify`
take them along: the same size in every store, and the digest once in 30 days. What is gone from every store is seen only
for objects of the manifest.

Not checked: that two volumes are two physical disks, and the captures kept in git (`verify_capture.py --all`).
"""

import argparse
import datetime as dt
import fcntl
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import shutil
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
import preledger as pl

FIRST_PRINT = pl.ROOT / "archive/first-print"
STORES = FIRST_PRINT / "stores.json"
LOSSES = FIRST_PRINT / "losses.jsonl"
UTC = dt.timezone.utc
REHASH = dt.timedelta(days=30)


def roots(stores=STORES):
    doc = pl.parse_json(stores.read_bytes())
    if doc.get("schema") != "object-stores/1" or not doc.get("stores"):
        raise ValueError(f"{stores} names no store")
    return [Path(p).expanduser() for p in doc["stores"]]


def place(root, digest, stored):
    """Where a store keeps an object. `stored` is a manifest path; only its last part is used."""
    name = PurePosixPath(stored).name
    if not pl.DIGEST.fullmatch(digest) or name in ("", ".", ".."):
        raise ValueError(f"not an object: {digest} {stored}")
    return Path(root) / digest / name


def find(row, stores=None):
    """The first stored file for a local manifest row, or None. The caller checks its bytes."""
    paths = (place(root, row["sha256"], row["path"]) for root in (stores or roots()))
    return next((p for p in paths if p.is_file()), None)


def put(source, digest, name, stores=None):
    """Copy a file into every store, checking what each store received. An existing good copy is left alone.

    The first store has to take it. If another one cannot, that is said on stderr and the copy is not in what returns."""
    done = []
    for root in stores or roots():
        dest = place(root, digest, name)
        try:
            copy(source, dest)
        except OSError as err:
            if not done:
                raise
            print(f"objects: NO COPY in {root}: {err}", file=sys.stderr)
            continue
        if hash_file(dest) != digest:
            raise ValueError(f"stored object has unexpected bytes: {dest}")
        done.append(dest)
    return done


def copy(source, dest):
    """Copy a file to a place that has none, whole or not at all."""
    if dest.is_file():
        return
    dest.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=dest.parent, delete=False) as tmp:
        try:
            with open(source, "rb") as src:
                shutil.copyfileobj(src, tmp, 1 << 20)
            tmp.flush()
            os.fsync(tmp.fileno())
            os.chmod(tmp.name, 0o444)
            os.replace(tmp.name, dest)
        except BaseException:
            Path(tmp.name).unlink(missing_ok=True)
            raise


def hash_file(path):
    with open(path, "rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def wanted(manifest=pl.MANIFEST):
    """Every distinct object the manifest keeps outside git: digest -> row."""
    rows = [pl.parse_json(line) for line in manifest.read_bytes().splitlines()]
    return {r["sha256"]: r for r in rows if r.get("store") == "local"}


def unnamed(stores, named):
    """The objects in any store that the manifest does not name, as rows. The largest copy tells the size: one cut short is
    smaller."""
    rows = {}
    for root in stores:
        for folder in root.iterdir() if root.is_dir() else ():
            if folder.name in named or not pl.DIGEST.fullmatch(folder.name):
                continue
            for path in folder.iterdir():
                # A copy under way has a name of its own (tempfile) until it is whole.
                if path.name != "hashed" and not path.name.startswith("tmp"):
                    row = {"source_id": "-", "path": path.name, "bytes": path.stat().st_size, "sha256": folder.name}
                    rows[folder.name] = max(row, rows.get(folder.name, row), key=lambda r: r["bytes"])
    return rows


def mirror(stores=None, manifest=pl.MANIFEST):
    """Copy what the first store holds into the others. How many objects there are, and how many now stand in every store."""
    stores = stores or roots()
    first, named = stores[0], wanted(manifest)
    rows = [row for row in [*named.values(), *unnamed(stores[:1], named).values()] if find(row, [first])]
    whole = sum(len(put(find(row, [first]), row["sha256"], row["path"], stores)) == len(stores) for row in rows)
    return len(rows), whole


def losses(path=LOSSES):
    if not path.is_file():
        return {}
    return {r["sha256"]: r for r in map(pl.parse_json, path.read_bytes().splitlines())}


def verify(now, full=False, stores=None, manifest=pl.MANIFEST, lost=LOSSES):
    """One line per object: `Good`, `Lost` (recorded), or what is wrong in which store."""
    stores, lost, out = stores or roots(), losses(lost), []
    named = wanted(manifest)
    for digest, row in sorted({**unnamed(stores, named), **named}.items(), key=lambda kv: (kv[1]["source_id"], kv[0])):
        bad, good = [], 0
        for root in stores:
            path = place(root, digest, row["path"])
            stamp = path.parent / "hashed"
            if not path.is_file():
                bad.append(f"missing from {root}")
            elif path.stat().st_size != row["bytes"]:
                bad.append(f"{path.stat().st_size} bytes, not {row['bytes']}, in {root}")
            elif full or not stamp.is_file() or now - pl.instant(stamp.read_text().strip()) > REHASH:
                if hash_file(path) != digest:
                    bad.append(f"altered in {root}")
                else:
                    good += 1
                    stamp.write_text(pl.stamp(now) + "\n")
            else:
                good += 1
        # A wrong copy is still a problem after a loss is recorded: it could be taken for the original.
        absent = all(p.startswith("missing") for p in bad)
        state = "Lost" if digest in lost and not good and absent else "Bad" if bad else "Good"
        out.append({"source_id": row["source_id"], "sha256": digest, "name": PurePosixPath(row["path"]).name,
                    "state": state, "copies": good, "problems": [] if state == "Lost" else bad})
    volumes = {root.stat().st_dev for root in stores if root.is_dir()}
    return {"schema": "object-check/1", "as_of": pl.stamp(now), "volumes": len(volumes), "objects": out,
            "exit": 8 if any(o["state"] == "Bad" for o in out) else 0}


def problems(doc, stores=None):
    """What is wrong, a line each. A store that is not there at all is one line, whatever it should hold."""
    gone = [root for root in stores or roots() if not root.is_dir()]
    lines = [f"the store {root} is not there: is its disk attached?" for root in gone]
    for o in doc["objects"]:
        rest = [text for text in o["problems"] if text not in {f"missing from {root}" for root in gone}]
        if o["state"] == "Bad" and rest:
            lines.append(f"{o['source_id']} {o['name']}: {'; '.join(rest)}")
    return lines


def lose(digest, cause, used_by, replaced_by, now, stores=None, manifest=pl.MANIFEST, path=LOSSES):
    rows = wanted(manifest)
    if digest not in rows or not cause.strip() or not used_by.strip():
        raise ValueError("a loss record needs an object of the manifest, a cause and what used it")
    if find(rows[digest], stores):
        raise ValueError("this object is still in a store")
    known = {r.get("sha256") for r in map(pl.parse_json, manifest.read_bytes().splitlines())}
    if replaced_by and (replaced_by == digest or replaced_by not in known):
        raise ValueError("the replacement is not a different capture in the manifest")
    row = {"schema": "object-loss/1", "sha256": digest, "source_id": rows[digest]["source_id"],
           "captured_at": rows[digest]["captured_at"], "cause": cause.strip(), "used_by": used_by.strip(),
           "replaced_by": replaced_by, "recorded_at": pl.stamp(now)}
    with path.open("a+b") as out:
        fcntl.flock(out, fcntl.LOCK_EX)
        if digest in losses(path):
            raise ValueError("this loss is already recorded")
        out.write(pl.canonical(row) + b"\n")
        out.flush()
        os.fsync(out.fileno())
    return row


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = parser.add_subparsers(dest="command", required=True)
    p = sub.add_parser("verify")
    p.add_argument("--full", action="store_true", help="hash every object now")
    p.add_argument("--json", action="store_true")
    p = sub.add_parser("put")
    p.add_argument("files", nargs="+", type=Path)
    sub.add_parser("mirror")
    p = sub.add_parser("lose")
    p.add_argument("sha256")
    p.add_argument("--cause", required=True)
    p.add_argument("--used-by", required=True)
    p.add_argument("--replaced-by")
    args = parser.parse_args(argv)
    now = dt.datetime.now(UTC)
    if args.command == "lose":
        print(json.dumps(lose(args.sha256, args.cause, args.used_by, args.replaced_by, now), sort_keys=True))
        return 0
    if args.command == "put":
        rows, stores, short = wanted(), roots(), False
        for source in args.files:
            digest = hash_file(source)
            if digest not in rows or source.stat().st_size != rows[digest]["bytes"]:
                raise ValueError(f"{source} is not an object of the manifest ({digest})")
            done = put(source, digest, rows[digest]["path"], stores)
            short |= len(done) < len(stores)
            for dest in done:
                print(f"{rows[digest]['source_id']} {dest}")
        return 8 if short else 0
    if args.command == "mirror":
        count, whole = mirror()
        print(f"{whole} of {count} objects of the first store stand in all {len(roots())}")
        return 0 if whole == count else 8
    doc = verify(now, args.full)
    if args.json:
        print(json.dumps(doc, sort_keys=True))
    else:
        for o in doc["objects"]:
            if o["source_id"] != "-":
                print(f"{o['state']:<5} {o['source_id']:<8} copies {o['copies']}  {o['name']}")
        good = [o["copies"] for o in doc["objects"] if o["source_id"] == "-" and o["state"] == "Good"]
        print(f"{len(good)} objects that no manifest row names are good, in {min(good, default=0)} stores or more")
        print("\n".join([f"{doc['volumes']} volume(s)", *problems(doc)]))
    return doc["exit"]


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (ValueError, OSError, TypeError, KeyError) as err:
        print(f"objects: {err}", file=sys.stderr)
        sys.exit(getattr(err, "exit_class", 3))
