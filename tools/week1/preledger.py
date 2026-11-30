#!/usr/bin/env python3
"""Write and verify the RL-CON-03 unwitnessed forecast tape (plan §10.5, BD-002a)."""

import argparse
import datetime as dt
import fcntl
import functools
import hashlib
import json
import os
from pathlib import Path
import re
import sys
import tempfile
from decimal import Decimal, localcontext, ROUND_HALF_EVEN

ROOT = Path(__file__).resolve().parents[2]
MANIFEST = ROOT / "archive/first-print/MANIFEST.jsonl"
LANE = "RL-CON-03"
SERIES = ("WPU1322", "WPU1331", "WPU1332", "WPU1333", "WPU1334", "WPU1335")
LEVELS = ("0.1", "0.5", "0.9")
EMPIRICAL = "bls-12m-empirical-log-mom-v1"
SEASONAL = "bls-null0-seasonal-naive-log-mom-v1"
DIGEST = re.compile(r"[0-9a-f]{64}")


class Refusal(ValueError):
    """Wire refusal code and exit class for the Week-1 script."""
    def __init__(self, code, message):
        self.exit_class = {175: 3, 222: 8, 272: 8}[code]
        super().__init__(f"FCONC-REF-{code}: {message}")


def sha(data):
    return hashlib.sha256(data).hexdigest()


def canonical(obj):
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), allow_nan=False).encode("ascii")


def unique(pairs):
    obj = dict(pairs)
    if len(obj) != len(pairs):
        raise Refusal(175, "duplicate JSON key")
    return obj


def parse_json(data):
    return json.loads(data, object_pairs_hook=unique)


def instant(s):
    if not isinstance(s, str) or not re.fullmatch(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d{1,6})?Z", s, re.ASCII):
        raise ValueError("expected UTC timestamp YYYY-MM-DDThh:mm:ss[.ffffff]Z")
    return dt.datetime.fromisoformat(s[:-1] + "+00:00")


def stamp(d):
    return d.astimezone(dt.timezone.utc).isoformat(timespec="microseconds").replace("+00:00", "Z")


def month(s):
    if not isinstance(s, str) or not re.fullmatch(r"[0-9]{4}-(0[1-9]|1[012])", s) or s[:4] == "0000":
        raise ValueError("expected YYYY-MM")
    return int(s[:4]) * 12 + int(s[5:]) - 1


def load_snapshot(digest, *, root=ROOT, manifest=MANIFEST):
    """Resolve an exact capture; date-only research samples cannot establish an information cutoff."""
    if not isinstance(digest, str) or not DIGEST.fullmatch(digest):
        raise ValueError("expected lowercase SHA-256 of BLS snapshot")
    with manifest.open("rb") as stream:
        rows = [r for r in map(parse_json, stream)
                if r.get("sha256") == digest and r.get("lane") == LANE and r.get("store") == "repo"
                and r.get("source_id") == "BLS-01..08,14" and r.get("schema") == "first-print-capture/1"
                and r.get("fetch_outcome") == "Records" and r.get("captured_unix_us") is not None]
    if not rows:
        raise Refusal(272, "no timestamped successful BLS capture for digest")
    row = min(rows, key=lambda r: instant(r["captured_at"]))
    captured = instant(row["captured_at"])
    micros = (captured - dt.datetime(1970, 1, 1, tzinfo=dt.timezone.utc)) // dt.timedelta(microseconds=1)
    if row["captured_unix_us"] != micros:
        raise ValueError("inconsistent capture timestamps")
    path = (root / row["path"]).resolve()
    if not path.is_relative_to(root.resolve()):
        raise ValueError("snapshot path outside capture repository")
    raw = path.read_bytes()
    if len(raw) != row["bytes"] or sha(raw) != digest:
        raise Refusal(222, "capture bytes differ from manifest")
    obj = parse_json(raw)
    if obj["status"] != "REQUEST_SUCCEEDED":
        raise ValueError("unsuccessful BLS result")
    history = {}
    for series in obj["Results"]["series"]:
        key = series["seriesID"]
        if key not in SERIES:
            continue
        if key in history:
            raise ValueError(f"duplicate series {key}")
        points = {}
        for obs in series["data"]:
            if obs["period"] == "M13":  # BLS annual average
                continue
            if not re.fullmatch(r"M(0[1-9]|1[012])", obs["period"]):
                raise ValueError("invalid BLS monthly period")
            t = month(obs["year"] + "-" + obs["period"][1:])
            v = obs["value"]
            if t in points or not isinstance(v, str) or not re.fullmatch(r"[0-9]+(?:\.[0-9]+)?", v):
                raise ValueError(f"duplicate period or invalid index in {key}")
            points[t] = Decimal(v)
            if points[t] <= 0:
                raise ValueError(f"nonpositive index in {key}")
        history[key] = points
    if set(history) != set(SERIES):
        raise ValueError("required WPU series missing")
    return captured, history


def predictions(target, points):
    """Forecast exactly the next month. Gaps cannot masquerade as one-month changes."""
    if not points or max(points) != target - 1 or any(t not in points for t in range(target - 13, target)):
        raise ValueError("need 13 consecutive indices ending one month before target")
    with localcontext() as ctx:
        ctx.prec, ctx.rounding = 50, ROUND_HALF_EVEN
        changes = [(points[t] / points[t - 1]).ln() for t in range(target - 12, target)]
        # Inverse empirical CDF of twelve trailing log changes: ceil(12*q) for each level.
        ordered = sorted(changes)
        values = {EMPIRICAL: [ordered[i] for i in (1, 5, 10)], SEASONAL: [changes[0]] * 3}
        for protocol, qs in values.items():
            rounded = [v.quantize(Decimal("0.000000000001")) for v in qs]
            values[protocol] = [format(v.normalize(), "f") if v else "0" for v in rounded]
        return values


def registrations(snapshot, target, release, recorded, build, load):
    target_month = month(target)
    if month(release.strftime("%Y-%m")) <= target_month:
        raise ValueError("posted release must follow the reference month")
    cutoff = release - dt.timedelta(days=2)
    captured, history = load(snapshot)
    if captured > recorded or captured >= cutoff:
        raise ValueError("input unavailable at registration or cutoff")
    if not isinstance(build, str) or not DIGEST.fullmatch(build):
        raise ValueError("invalid build digest")
    rows = []
    for key in SERIES:
        for protocol, qs in predictions(target_month, history[key]).items():
            p = {
                "schema": "FMT-PRELEDGER-1", "lane": LANE, "target_period": target, "series": key,
                "measurand": "ln(PPI[t]/PPI[t-1])", "unit": "1", "basis": "BLS-WPU-first-print",
                "resolution": "BLS first published monthly PPI release, both indices from that vintage",
                "world": "Shadow", "input_origin": "ObservedPublic", "forecaster": "week1-bls-script",
                "learning_protocol": protocol, "build_sha256": build,
                "input_snapshot_sha256": snapshot, "input_captured_at": stamp(captured),
                "posted_release_at": stamp(release), "information_cutoff": stamp(cutoff),
                "recorded_at": stamp(recorded), "score": "QuantileScore",
                "quantiles": [{"level": q, "value": v, "weight": "1"} for q, v in zip(LEVELS, qs)],
                "size_receipt": None, "witness_token": None,
                "counted": "Late" if recorded >= cutoff else "Unwitnessed",
            }
            rows.append({"registration": p, "sha256": sha(canonical(p))})
    return rows


def key(row):
    p = row["registration"]
    return p["target_period"], p["learning_protocol"], p["series"]


def read_tape(path, load):
    """Check canonical bytes, recompute both forecasts and reject duplicate or incomplete batches."""
    existing = {}
    if not path.exists():
        return existing

    @functools.lru_cache(maxsize=16)
    def reproduce(snapshot, target, release, recorded, build):
        return {key(r): r for r in registrations(snapshot, target, instant(release), instant(recorded), build, load)}

    batches = {}
    with path.open("rb") as stream:
        for n, line in enumerate(stream, 1):
            try:
                row = parse_json(line)
                p = row["registration"]
                batch = (p["input_snapshot_sha256"], p["target_period"], p["posted_release_at"],
                         p["recorded_at"], p["build_sha256"])
                k = key(row)
                if canonical(row) + b"\n" != line or k in existing or row != reproduce(*batch).get(k):
                    raise ValueError("duplicate, noncanonical, or unreproducible row")
                batches[batch] = batches.get(batch, 0) + 1
                existing[k] = row
            except Refusal:
                raise
            except (ValueError, TypeError, KeyError, AttributeError) as err:
                raise Refusal(222, f"invalid pre-ledger row {n}: {err}") from err
    if any(n != len(SERIES) * 2 for n in batches.values()):
        raise Refusal(222, "incomplete forecast batch")
    return existing


def append(tape, snapshot, target, release, now, *, load=load_snapshot):
    """Serialize writers and atomically publish a complete pair of forecasts across six series."""
    tape = tape.resolve()
    tape.parent.mkdir(parents=True, exist_ok=True)
    build = sha(Path(__file__).read_bytes())
    load = functools.lru_cache(maxsize=16)(load)
    with tape.with_name(tape.name + ".lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        existing = read_tape(tape, load)
        rows = registrations(snapshot, target, release, now(), build, load)
        prior = existing.get(key(rows[0]))
        if prior is not None:
            p = prior["registration"]
            if p["input_snapshot_sha256"] != snapshot or p["posted_release_at"] != stamp(release):
                raise Refusal(222, "target already registered with different inputs")
            return 0
        tmp = None
        try:
            with tempfile.NamedTemporaryFile(dir=tape.parent, prefix=".preledger-", delete=False) as stream:
                tmp = Path(stream.name)
                for row in existing.values():
                    stream.write(canonical(row) + b"\n")
                for row in rows:
                    stream.write(canonical(row) + b"\n")
                stream.flush()
                os.fsync(stream.fileno())
            os.replace(tmp, tape)
            directory = os.open(tape.parent, os.O_RDONLY | os.O_DIRECTORY)
            try:
                os.fsync(directory)
            finally:
                os.close(directory)
        finally:
            if tmp is not None:
                tmp.unlink(missing_ok=True)
    return len(rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="cmd", required=True)
    write = sub.add_parser("record", help="record two uncounted forecast protocols for all six WPU series")
    write.add_argument("--target", required=True, help="next unpublished reference month (YYYY-MM)")
    write.add_argument("--snapshot", required=True, help="SHA-256 from the first-print capture manifest")
    write.add_argument("--release-at", required=True, help="posted BLS release time for this target, UTC")
    write.add_argument("tape", type=Path)
    sub.add_parser("verify", help="replay forecasts and verify hashes").add_argument("tape", type=Path)
    args = parser.parse_args()
    if args.cmd == "verify":
        if not args.tape.is_file():
            parser.error("tape file does not exist")
        rows = read_tape(args.tape, functools.lru_cache(maxsize=16)(load_snapshot))
        if not rows:
            raise Refusal(222, "empty forecast tape")
        print(json.dumps({"verified_rows": len(rows), "skill_count": 0}))
    else:
        added = append(args.tape, args.snapshot, args.target, instant(args.release_at),
                       lambda: dt.datetime.now(dt.timezone.utc))
        print(json.dumps({"added_rows": added, "skill_count": 0}))


if __name__ == "__main__":
    try:
        main()
    except Refusal as exc:
        print(f"preledger: {exc}", file=sys.stderr)
        sys.exit(exc.exit_class)
    except (OSError, ValueError, TypeError, KeyError, ArithmeticError) as exc:
        sys.exit(f"preledger: {exc}")
