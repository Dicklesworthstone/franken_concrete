#!/usr/bin/env python3
"""Write and verify the RL-CON-07 forecast tapes from Statistics Canada first prints (plan §10.5, BD-002a).

The lane (plan P5B lane table: "StatCan 23-10-0216 rail (E/W) + 16-10-0048 RMX (4 prov)") is two tables:
- 16-10-0048, sales of goods manufactured, dollars, unadjusted, NAICS 3273 ready-mix concrete, for Quebec,
  Ontario, Alberta and British Columbia (capture CA-02). It is released with the Monthly Survey of Manufacturing.
- 23-10-0216, railway carloadings of cement, tonnes, Eastern and Western divisions (capture CA-10).
Each table has its own release and capture, so each goes on its own tape (rl-con-07-rmx, rl-con-07-rail).

The measurand is the year-over-year log change ln(X[t]/X[t-12]), because neither series is seasonally adjusted.
Both values come from the release that first publishes month t.

Two protocols per series:
- `statcan-12m-empirical-yoy-log-v1`: the inverse empirical CDF (order statistic ceil(12q)) of the 12 latest
  year-over-year changes, at levels 0.1, 0.5 and 0.9;
- `statcan-null0-persistence-yoy-log-v1`: the latest change, as a point mass.

A series is registered only when each of its 24 latest months has a positive value graded normal or A to E.
Grade F ("too unreliable to be published") and missing cells drop the series, and the replay drops it the same
way. The target is the month after the capture's latest. Its posted release time comes from RELEASES, and the
cutoff is two days before it ("T−2d"). Rows are Unwitnessed or Late, with no size receipt, so the skill count is
0. The tape engine (replay, complete batches, atomic append) is mis_preledger.py's.
"""

import argparse
import datetime as dt
import functools
import importlib.util
import json
from pathlib import Path
import re
import sys
from decimal import Decimal, localcontext, ROUND_HALF_EVEN

HERE = Path(__file__).resolve().parent
_spec = importlib.util.spec_from_file_location("mis_preledger", HERE / "mis_preledger.py")
mis = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(mis)
pl = mis.pl
Refusal, sha, canonical, instant, stamp, month = pl.Refusal, pl.sha, pl.canonical, pl.instant, pl.stamp, pl.month

LANE = "RL-CON-07"
EMPIRICAL = "statcan-12m-empirical-yoy-log-v1"
PERSISTENCE = "statcan-null0-persistence-yoy-log-v1"
WINDOW = 12
# StatCan point status codes (WDS getCodeSets): 0 normal; 3..7 data quality A (excellent) to E (use with caution).
# 8 is F (too unreliable to be published); 1, 2, 9 and 10 mark values that are not available or not exact.
USABLE = frozenset({0, 3, 4, 5, 6, 7})
# Per capture source: the table, the measurand's basis, and {vector id: (coordinate, series id)}. Coordinates are
# geography.statistic.adjustment.NAICS for 16-10-0048 and geography.component.estimate for 23-10-0216.
TABLES = {
    "CA-02": ("16-10-0048", "StatCan-16100048-first-print", {
        805431: ("5.1.1.183.0.0.0.0.0.0", "RMX sales:Quebec"),
        805891: ("6.1.1.183.0.0.0.0.0.0", "RMX sales:Ontario"),
        807271: ("9.1.1.183.0.0.0.0.0.0", "RMX sales:Alberta"),
        807733: ("10.1.1.183.0.0.0.0.0.0", "RMX sales:British Columbia"),
    }),
    "CA-10": ("23-10-0216", "StatCan-23100216-first-print", {
        783548: ("2.48.2.0.0.0.0.0.0.0", "Rail cement tonnes:Eastern division"),
        783691: ("3.48.2.0.0.0.0.0.0.0", "Rail cement tonnes:Western division"),
    }),
}
# Posted release times (UTC) by (capture source, reference month). StatCan releases at 08:30 ET: 13:30 UTC under
# EST, 12:30 UTC under EDT (2027-03-14 to 2027-11-07). The 16-10-0048 dates are the Monthly Survey of Manufacturing
# releases on StatCan's key-indicator schedule
# (https://www150.statcan.gc.ca/n1/dai-quo/ssi/homepage/schedule-key_indicators-eng.json, read 2026-12-01).
# Railway carloadings is not on that schedule, and the all-releases schedule ran only to 2026-12-11 on that day, so
# no CA-10 date is posted yet. Add each one when StatCan posts it.
RELEASES = {
    ("CA-02", "2026-10"): "2026-12-14T13:30:00Z",
    ("CA-02", "2026-11"): "2027-01-15T13:30:00Z",
    ("CA-02", "2026-12"): "2027-02-12T13:30:00Z",
    ("CA-02", "2027-01"): "2027-03-15T12:30:00Z",
}


def parse(raw):
    """JSON with exact decimals; duplicate keys are refused."""
    return json.loads(raw, object_pairs_hook=pl.unique, parse_float=Decimal)


def histories(raw, source):
    """(latest month index, {series id: [the 12 latest year-over-year log changes, oldest first]})."""
    _, _, vectors = TABLES[source]
    seen, latest, out = set(), None, {}
    for item in parse(raw):
        if item.get("status") != "SUCCESS":
            raise ValueError("a vector request did not succeed")
        obj = item["object"]
        vid = obj["vectorId"]
        if vid not in vectors:
            continue
        coordinate, sid = vectors[vid]
        if obj["coordinate"] != coordinate or vid in seen:
            raise ValueError(f"vector {vid}: unexpected coordinate or repeated")
        seen.add(vid)
        points = {}
        for p in obj["vectorDataPoint"]:
            m = re.fullmatch(r"([0-9]{4})-([0-9]{2})-01", p["refPer"])
            t = month(f"{m[1]}-{m[2]}") if m else None
            if t is None or t in points:
                raise ValueError(f"vector {vid}: bad or repeated reference period")
            v, status = p.get("value"), p["statusCode"]
            if isinstance(v, bool) or (v is not None and not isinstance(v, (Decimal, int))):
                raise ValueError(f"vector {vid}: non-numeric value")
            usable = v is not None and type(status) is int and status in USABLE and v > 0
            points[t] = Decimal(v) if usable else None
        last = max(points)
        if latest is not None and last != latest:
            raise ValueError("vectors end in different months")
        latest = last
        window = [points.get(t) for t in range(last - WINDOW - 11, last + 1)]  # the 24 latest months
        if all(v is not None for v in window):
            with localcontext() as ctx:
                ctx.prec, ctx.rounding = 50, ROUND_HALF_EVEN
                out[sid] = [(window[i + 12] / window[i]).ln() for i in range(WINDOW)]
    if seen != set(vectors):
        raise ValueError(f"capture lacks vectors {sorted(set(vectors) - seen)}")
    return latest, out


def predictions(changes):
    if len(changes) != WINDOW:
        raise ValueError(f"need exactly {WINDOW} year-over-year changes")
    ordered = sorted(changes)
    picks = {
        EMPIRICAL: [ordered[-(-WINDOW * int(q[2:]) // 10) - 1] for q in pl.LEVELS],  # the ceil(12q)-th smallest
        PERSISTENCE: [changes[-1]] * 3,
    }
    out = {}
    for protocol, qs in picks.items():
        rounded = [v.quantize(Decimal("0.000000000001"), rounding=ROUND_HALF_EVEN) for v in qs]
        out[protocol] = [format(v.normalize(), "f") if v else "0" for v in rounded]
    return out


def load_snapshot(digest, *, root=pl.ROOT, manifest=pl.MANIFEST):
    """(source id, capture time, bytes) of an exact, timestamped StatCan capture of one of the lane's tables."""
    if not isinstance(digest, str) or not pl.DIGEST.fullmatch(digest):
        raise ValueError("expected lowercase SHA-256 of a StatCan snapshot")
    with manifest.open("rb") as stream:
        rows = [r for r in map(pl.parse_json, stream)
                if r.get("sha256") == digest and r.get("lane") == LANE and r.get("store") == "repo"
                and r.get("source_id") in TABLES and r.get("schema") == "first-print-capture/1"
                and r.get("fetch_outcome") == "Records" and r.get("captured_unix_us") is not None]
    if not rows:
        raise Refusal(272, "no timestamped successful StatCan capture for digest")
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
    return row["source_id"], captured, raw


def registrations(lane, snapshot, target, recorded, build, load):
    if lane != LANE:
        raise ValueError(f"unknown lane {lane!r}")
    t = month(target)
    source, captured, raw = load(snapshot)
    table, basis, _ = TABLES[source]
    latest, series = histories(raw, source)
    if t != latest + 1:
        raise ValueError("target must be the month after the capture's latest month")
    if (source, target) not in RELEASES:
        raise ValueError(f"no posted release time for table {table}, {target}")
    release = instant(RELEASES[(source, target)])
    cut = release - dt.timedelta(days=2)
    if captured > recorded or captured >= cut:
        raise ValueError("input unavailable at registration or cutoff")
    if not isinstance(build, str) or not pl.DIGEST.fullmatch(build):
        raise ValueError("invalid build digest")
    if not series:
        raise ValueError("no series qualified")
    rows = []
    for key in sorted(series):
        for protocol, qs in predictions(series[key]).items():
            p = {
                "schema": "FMT-PRELEDGER-1", "lane": lane, "target_period": target, "series": key,
                "measurand": "ln(X[t]/X[t-12])", "unit": "1", "basis": basis,
                "resolution": f"StatCan table {table} as first released with month t; X[t] and X[t-12] from that "
                              "release",
                "world": "Shadow", "input_origin": "ObservedPublic", "forecaster": "week1-statcan-script",
                "learning_protocol": protocol, "build_sha256": build,
                "input_snapshot_sha256": snapshot, "input_captured_at": stamp(captured),
                "posted_release_at": stamp(release), "cutoff_rule": "T-2d", "information_cutoff": stamp(cut),
                "recorded_at": stamp(recorded), "score": "QuantileScore",
                "quantiles": [{"level": q, "value": v, "weight": "1"} for q, v in zip(pl.LEVELS, qs)],
                "size_receipt": None, "witness_token": None,
                "counted": "Late" if recorded >= cut else "Unwitnessed",
            }
            rows.append({"registration": p, "sha256": sha(canonical(p))})
    return rows


def build_digest():
    """SHA-256 over this script and the two it uses."""
    names = ("statcan_preledger.py", "mis_preledger.py", "preledger.py")
    return sha(b"".join((HERE / n).read_bytes() for n in names))


def read_tape(path, load):
    return mis.read_tape(path, load, registrations)


def append(tape, snapshot, target, now, *, load=load_snapshot):
    return mis.append(tape, LANE, snapshot, target, now, load=load, regs=registrations, build=build_digest())


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = parser.add_subparsers(dest="cmd", required=True)
    write = sub.add_parser("record", help="record two uncounted forecast protocols for every qualifying series")
    write.add_argument("--target", required=True, help="the month after the capture's latest (YYYY-MM)")
    write.add_argument("--snapshot", required=True, help="SHA-256 of a CA-02 or CA-10 capture in the manifest")
    write.add_argument("tape", type=Path, help="one tape per table: rl-con-07-rmx.jsonl or rl-con-07-rail.jsonl")
    verify = sub.add_parser("verify", help="replay forecasts and verify hashes")
    verify.add_argument("tape", type=Path)
    args = parser.parse_args()
    if args.cmd == "verify":
        if not args.tape.is_file():
            parser.error("tape file does not exist")
        rows = read_tape(args.tape, functools.lru_cache(maxsize=16)(load_snapshot))
        if not rows:
            raise Refusal(222, "empty forecast tape")
        print(json.dumps({"verified_rows": len(rows), "skill_count": 0}))
    else:
        added = append(args.tape, args.snapshot, args.target, lambda: dt.datetime.now(dt.timezone.utc))
        print(json.dumps({"added_rows": added, "skill_count": 0}))


if __name__ == "__main__":
    try:
        main()
    except Refusal as exc:
        print(f"statcan_preledger: {exc}", file=sys.stderr)
        sys.exit(exc.exit_class)
    except (OSError, ValueError, TypeError, KeyError, IndexError, ArithmeticError) as exc:
        sys.exit(f"statcan_preledger: {exc}")
