#!/usr/bin/env python3
"""Write and verify the RL-CON-08 forecast tape from MSHA quarterly mill hours (plan §10.5, BD-002a).

The lane (plan P5B lane table) is MSHA ProdQ subunit-30 mill hours at the 83 active cement Facility IDs. It is an
activity covariate only, never tonnage (E281). The facilities are the Mines.zip rows with primary SIC 324100,
status Active and type Facility (capture MSHA-01). Hours come from MinesProdQuarterly.zip (capture MSHA-02).

MSHA-02 is about 54 MB, so `capture.py` keeps it in the local store and commits only its manifest row. The
`extract` command writes the committed input: the header and the byte-exact ProdQ lines for those facilities at
subunit 30. It is recorded in the manifest as `first-print-derived/1` with both parents' digests. Tapes replay from
the extract; `verify --rederive` rebuilds it from the parents where the local ProdQ zip exists.

The measurand is the year-over-year log change ln(H[q]/H[q-4]) of a facility's quarterly hours, since kiln
maintenance makes hours seasonal. Two protocols per facility:
- `msha-8q-empirical-yoy-log-v1`: the inverse empirical CDF (order statistic ceil(8q)) of the 8 latest changes, at
  levels 0.1, 0.5 and 0.9;
- `msha-null0-persistence-yoy-log-v1`: the latest change, as a point mass.
A facility is registered only when each of the 12 latest quarters has positive hours.

The target is the quarter after the extract's latest. The cutoff is "Q+15d": 15 days after the target quarter ends,
at 00:00Z. Rows are Unwitnessed or Late, with no size receipt, so the skill count is 0. The tape engine (replay,
complete batches, atomic append) is mis_preledger.py's.
"""

import argparse
import datetime as dt
import fcntl
import functools
import importlib.util
import io
import json
import os
from pathlib import Path
import re
import sys
import tempfile
import zipfile
from decimal import Decimal, localcontext, ROUND_HALF_EVEN

HERE = Path(__file__).resolve().parent


def _load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


mis = _load("mis_preledger")
pl = mis.pl
Refusal, sha, canonical, instant, stamp = pl.Refusal, pl.sha, pl.canonical, pl.instant, pl.stamp

LANE, SOURCE, IDENTITY = "RL-CON-08", "MSHA-02", "MSHA-01"
EMPIRICAL = "msha-8q-empirical-yoy-log-v1"
PERSISTENCE = "msha-null0-persistence-yoy-log-v1"
WINDOW = 8
DERIVED = "first-print-derived/1"
EXTRACT = "cement_mill_hours.psv"
COLUMNS = (b"MINE_ID|CURR_MINE_NM|STATE|SUBUNIT_CD|SUBUNIT|CAL_YR|CAL_QTR|FISCAL_YR|FISCAL_QTR|AVG_EMPLOYEE_CNT|"
           b"HOURS_WORKED|COAL_PRODUCTION|COAL_METAL_IND")
FILTER = ("Mines.txt rows with PRIMARY_SIC_CD 324100, CURRENT_MINE_STATUS Active and CURRENT_MINE_TYPE Facility; "
          "MinesProdQuarterly.txt lines for those MINE_IDs with SUBUNIT_CD 30, byte-exact, after its header")
MILL = b'"30"'


def unquote(field):
    return field.decode("latin-1").strip().strip('"')


def facilities(mines_zip):
    """MINE_IDs of the active cement facilities in a Mines.zip."""
    with zipfile.ZipFile(io.BytesIO(mines_zip)) as z, z.open("Mines.txt") as f:
        cols = [unquote(c) for c in f.readline().rstrip(b"\r\n").split(b"|")]
        ix = {c: i for i, c in enumerate(cols)}
        want = {"PRIMARY_SIC_CD": "324100", "CURRENT_MINE_STATUS": "Active", "CURRENT_MINE_TYPE": "Facility"}
        out = set()
        for line in f:
            parts = line.rstrip(b"\r\n").split(b"|")
            if len(parts) != len(cols):
                raise ValueError("Mines.txt line with an unexpected column count")
            if all(unquote(parts[ix[c]]) == v for c, v in want.items()):
                out.add(unquote(parts[ix["MINE_ID"]]))
    return out


def derive(prodq_zip, mines_zip):
    """The extract: ProdQ's header and its subunit-30 lines for the active cement facilities, byte for byte."""
    ids = facilities(mines_zip)
    with zipfile.ZipFile(io.BytesIO(prodq_zip)) as z:
        if z.namelist() != ["MinesProdQuarterly.txt"]:
            raise ValueError("unexpected ProdQ archive members")
        with z.open("MinesProdQuarterly.txt") as f:
            header = f.readline()
            if header.rstrip(b"\r\n") != COLUMNS:
                raise ValueError("unexpected ProdQ header")
            out = [header]
            for line in f:
                parts = line.rstrip(b"\r\n").split(b"|")
                if len(parts) != 13:
                    raise ValueError("ProdQ line with an unexpected column count")
                if parts[3] == MILL and unquote(parts[0]) in ids:
                    out.append(line)
    return b"".join(out)


def quarter(s):
    m = re.fullmatch(r"([0-9]{4})-Q([1-4])", s) if isinstance(s, str) else None
    if not m:
        raise ValueError("expected a quarter YYYY-Qn")
    return int(m[1]) * 4 + int(m[2]) - 1


def label(q):
    return f"{q // 4}-Q{q % 4 + 1}"


def cutoff(target):
    """Q+15d: 15 days after the target quarter's last day, at 00:00Z."""
    nxt = quarter(target) + 1
    return dt.datetime(nxt // 4, nxt % 4 * 3 + 1, 1, tzinfo=dt.timezone.utc) + dt.timedelta(days=14)


def histories(extract):
    """(latest quarter index, {series id: [the 8 latest year-over-year log changes, oldest first]})."""
    lines = extract.split(b"\n")
    if lines[0].rstrip(b"\r") != COLUMNS or lines[-1] != b"":
        raise ValueError("not an extract: header or final newline missing")
    hours = {}
    for line in lines[1:-1]:
        parts = line.rstrip(b"\r").split(b"|")
        if len(parts) != 13 or parts[3] != MILL:
            raise ValueError("extract line that is not a subunit-30 ProdQ line")
        mine, year, qtr, h = unquote(parts[0]), int(parts[5]), int(parts[6]), unquote(parts[10])
        if not 1 <= qtr <= 4 or not re.fullmatch(r"[0-9]{7}", mine):
            raise ValueError("bad MINE_ID or quarter")
        q = year * 4 + qtr - 1
        if q in hours.setdefault(mine, {}):
            raise ValueError(f"{mine}: two rows for {label(q)}")
        hours[mine][q] = int(h) if h else None
    if not hours:
        raise ValueError("empty extract")
    latest = max(q for by_q in hours.values() for q in by_q)
    out = {}
    for mine, by_q in sorted(hours.items()):
        window = [by_q.get(q) for q in range(latest - WINDOW - 3, latest + 1)]  # the 12 latest quarters
        if all(v is not None and v > 0 for v in window):
            with localcontext() as ctx:
                ctx.prec, ctx.rounding = 50, ROUND_HALF_EVEN
                out[f"MSHA mill hours:{mine}"] = [(Decimal(window[i + 4]) / Decimal(window[i])).ln()
                                                  for i in range(WINDOW)]
    return latest, out


def predictions(changes):
    if len(changes) != WINDOW:
        raise ValueError(f"need exactly {WINDOW} year-over-year changes")
    ordered = sorted(changes)
    picks = {
        EMPIRICAL: [ordered[-(-WINDOW * int(q[2:]) // 10) - 1] for q in pl.LEVELS],  # the ceil(8q)-th smallest
        PERSISTENCE: [changes[-1]] * 3,
    }
    out = {}
    for protocol, qs in picks.items():
        rounded = [v.quantize(Decimal("0.000000000001"), rounding=ROUND_HALF_EVEN) for v in qs]
        out[protocol] = [format(v.normalize(), "f") if v else "0" for v in rounded]
    return out


def manifest_rows(manifest):
    with manifest.open("rb") as stream:
        return [pl.parse_json(line) for line in stream]


def capture_row(rows, source, digest):
    """The earliest timestamped successful capture of `digest` from `source`, or a refusal."""
    found = [r for r in rows if r.get("schema") == "first-print-capture/1" and r.get("source_id") == source
             and r.get("sha256") == digest and r.get("fetch_outcome") == "Records"
             and r.get("captured_unix_us") is not None]
    if not found:
        raise Refusal(272, f"no timestamped successful {source} capture for {digest[:16]}")
    row = min(found, key=lambda r: instant(r["captured_at"]))
    micros = (instant(row["captured_at"]) - dt.datetime(1970, 1, 1, tzinfo=dt.timezone.utc)) // dt.timedelta(
        microseconds=1)
    if row["captured_unix_us"] != micros:
        raise ValueError("inconsistent capture timestamps")
    return row


def stored_bytes(row, root):
    """The bytes a manifest row names, checked against its length and SHA-256."""
    if row["store"] == "repo":
        path = (root / row["path"]).resolve()
        if not path.is_relative_to(root.resolve()):
            raise ValueError("snapshot path outside capture repository")
    elif row["store"] == "local" and row["path"].startswith("$BIG_SCRATCH/") and os.environ.get("BIG_SCRATCH"):
        path = Path(os.environ["BIG_SCRATCH"]) / row["path"].removeprefix("$BIG_SCRATCH/")
    else:
        raise Refusal(272, f"bytes of {row['sha256'][:16]} are not available here")
    raw = path.read_bytes()
    if len(raw) != row["bytes"] or sha(raw) != row["sha256"]:
        raise Refusal(222, "capture bytes differ from manifest")
    return raw


def extract_row(rows, digest):
    found = [r for r in rows if r.get("schema") == DERIVED and r.get("sha256") == digest and r.get("lane") == LANE
             and r.get("source_id") == SOURCE and r.get("store") == "repo"]
    if not found:
        raise Refusal(272, "no RL-CON-08 extract for digest")
    return found[0]


def load_snapshot(digest, *, root=pl.ROOT, manifest=pl.MANIFEST):
    """(information time, bytes) of a committed extract. The time is the later of its two parents' captures."""
    if not isinstance(digest, str) or not pl.DIGEST.fullmatch(digest):
        raise ValueError("expected lowercase SHA-256 of an RL-CON-08 extract")
    rows = manifest_rows(manifest)
    row = extract_row(rows, digest)
    parents = row["derived_from"]
    captured = max(instant(capture_row(rows, src, parents[src])["captured_at"]) for src in (SOURCE, IDENTITY))
    return captured, stored_bytes(row, root)


def rederive(digest, *, root=pl.ROOT, manifest=pl.MANIFEST):
    """Rebuild an extract from its parents' bytes and compare; needs the local ProdQ zip."""
    rows = manifest_rows(manifest)
    row = extract_row(rows, digest)
    parents = row["derived_from"]
    built = derive(*(stored_bytes(capture_row(rows, src, parents[src]), root) for src in (SOURCE, IDENTITY)))
    if sha(built) != digest:
        raise Refusal(222, "the extract does not rebuild from its parents")
    return len(built.splitlines()) - 1


def write_extract(prodq, mines, *, root=pl.ROOT, manifest=pl.MANIFEST, now=None):
    """Derive the extract from two captures, publish it under archive/first-print and record it once."""
    rows = manifest_rows(manifest)
    parent = capture_row(rows, SOURCE, prodq)
    built = derive(stored_bytes(parent, root), stored_bytes(capture_row(rows, IDENTITY, mines), root))
    digest = sha(built)
    if any(r.get("schema") == DERIVED and r.get("sha256") == digest for r in rows):
        return digest, False
    rel = Path("archive/first-print", instant(parent["captured_at"]).date().isoformat(), SOURCE, digest, EXTRACT)
    dest = root / rel
    dest.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=dest.parent) as tmp:
        tmp.write(built)
        tmp.flush()
        os.fsync(tmp.fileno())
        os.link(tmp.name, dest)  # refuses to replace an existing file
    when = (now or (lambda: dt.datetime.now(dt.timezone.utc)))()
    row = {"schema": DERIVED, "source_id": SOURCE, "lane": LANE, "tier": parent["tier"], "licence": parent["licence"],
           "derived_from": {SOURCE: prodq, IDENTITY: mines}, "filter": FILTER, "derived_at": stamp(when),
           "bytes": len(built), "sha256": digest, "store": "repo", "path": str(rel)}
    append_row(manifest, row)
    return digest, True


def append_row(manifest, row):
    """Append one manifest row under the lock capture.py uses, in its format."""
    with manifest.open("a+b") as out:
        fcntl.flock(out, fcntl.LOCK_EX)
        if out.seek(0, os.SEEK_END):
            out.seek(-1, os.SEEK_END)
            if out.read(1) != b"\n":
                raise ValueError("manifest ends with an incomplete record")
        out.write((json.dumps(row, sort_keys=True, ensure_ascii=False) + "\n").encode())
        out.flush()
        os.fsync(out.fileno())


def registrations(lane, snapshot, target, recorded, build, load):
    if lane != LANE:
        raise ValueError(f"unknown lane {lane!r}")
    t = quarter(target)
    captured, raw = load(snapshot)
    latest, series = histories(raw)
    if t != latest + 1:
        raise ValueError("target must be the quarter after the extract's latest quarter")
    cut = cutoff(target)
    if captured > recorded or captured >= cut:
        raise ValueError("input unavailable at registration or cutoff")
    if not isinstance(build, str) or not pl.DIGEST.fullmatch(build):
        raise ValueError("invalid build digest")
    if not series:
        raise ValueError("no facility qualified")
    rows = []
    for key in sorted(series):
        for protocol, qs in predictions(series[key]).items():
            p = {
                "schema": "FMT-PRELEDGER-1", "lane": lane, "target_period": target, "series": key,
                "measurand": "ln(H[q]/H[q-4])", "unit": "1", "basis": "MSHA-ProdQ-subunit30-hours-worked",
                "resolution": "subunit-30 HOURS_WORKED for quarter q and q-4 from the first MSHA "
                              "MinesProdQuarterly.zip captured after the cutoff that holds the facility's quarter-q "
                              "row; hours, not tonnage",
                "world": "Shadow", "input_origin": "ObservedPublic", "forecaster": "week1-msha-script",
                "learning_protocol": protocol, "build_sha256": build,
                "input_snapshot_sha256": snapshot, "input_captured_at": stamp(captured),
                "posted_release_at": None, "cutoff_rule": "Q+15d", "information_cutoff": stamp(cut),
                "recorded_at": stamp(recorded), "score": "QuantileScore",
                "quantiles": [{"level": q, "value": v, "weight": "1"} for q, v in zip(pl.LEVELS, qs)],
                "size_receipt": None, "witness_token": None,
                "counted": "Late" if recorded >= cut else "Unwitnessed",
            }
            rows.append({"registration": p, "sha256": sha(canonical(p))})
    return rows


def build_digest():
    """SHA-256 over this script and the two it uses."""
    names = ("msha_preledger.py", "mis_preledger.py", "preledger.py")
    return sha(b"".join((HERE / n).read_bytes() for n in names))


def read_tape(path, load):
    return mis.read_tape(path, load, registrations)


def append(tape, snapshot, target, now, *, load=load_snapshot):
    return mis.append(tape, LANE, snapshot, target, now, load=load, regs=registrations, build=build_digest())


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = parser.add_subparsers(dest="cmd", required=True)
    ext = sub.add_parser("extract", help="derive and record the committed input from two captures")
    ext.add_argument("--prodq", required=True, help="SHA-256 of an MSHA-02 MinesProdQuarterly.zip capture")
    ext.add_argument("--mines", required=True, help="SHA-256 of an MSHA-01 Mines.zip capture")
    write = sub.add_parser("record", help="record two uncounted forecast protocols for every qualifying facility")
    write.add_argument("--target", required=True, help="the quarter after the extract's latest (YYYY-Qn)")
    write.add_argument("--snapshot", required=True, help="SHA-256 of an RL-CON-08 extract in the manifest")
    write.add_argument("tape", type=Path)
    verify = sub.add_parser("verify", help="replay forecasts and verify hashes")
    verify.add_argument("--rederive", action="store_true", help="also rebuild each extract from its parents")
    verify.add_argument("tape", type=Path)
    args = parser.parse_args()
    if args.cmd == "extract":
        digest, added = write_extract(args.prodq, args.mines)
        print(json.dumps({"extract_sha256": digest, "added": added}))
    elif args.cmd == "verify":
        if not args.tape.is_file():
            parser.error("tape file does not exist")
        rows = read_tape(args.tape, functools.lru_cache(maxsize=16)(load_snapshot))
        if not rows:
            raise Refusal(222, "empty forecast tape")
        out = {"verified_rows": len(rows), "skill_count": 0}
        if args.rederive:
            snaps = sorted({r["registration"]["input_snapshot_sha256"] for r in rows.values()})
            out["rederived_extract_lines"] = sum(rederive(s) for s in snaps)
        print(json.dumps(out))
    else:
        added = append(args.tape, args.snapshot, args.target, lambda: dt.datetime.now(dt.timezone.utc))
        print(json.dumps({"added_rows": added, "skill_count": 0}))


if __name__ == "__main__":
    try:
        main()
    except Refusal as exc:
        print(f"msha_preledger: {exc}", file=sys.stderr)
        sys.exit(exc.exit_class)
    except (OSError, ValueError, TypeError, KeyError, IndexError, ArithmeticError, zipfile.BadZipFile) as exc:
        sys.exit(f"msha_preledger: {exc}")
