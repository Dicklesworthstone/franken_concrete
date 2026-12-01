#!/usr/bin/env python3
"""Write and verify the RL-CON-04 forecast tape from Census C30 first prints (plan §10.5, BD-002a).

The lane (plan P5B lane table; R6 line 590 less the total, as claim C079 fixes k = 7) is seven categories of
Table 1 of the C30 release, value put in place at a seasonally adjusted annual rate:
- residential;
- private nonresidential;
- public (total public construction);
- highway and street;
- manufacturing;
- commercial;
- office.
Every category except "private nonresidential" and "public" is the all-owner line.

The measurand is the month-over-month log change ln(X[t]/X[t-1]). Both values come from the release that first
publishes month t. A release workbook shows its month and the four before it, so one capture gives four changes.

Two protocols per series:
- `c30-4m-empirical-log-mom-v1`: the inverse empirical CDF (order statistic ceil(4q)) of those four changes, at
  levels 0.1, 0.5 and 0.9;
- `c30-null0-zero-log-mom-v1`: no change, as a point mass (a random walk in the adjusted level).

The target is the month after the capture's latest. Its posted release time comes from RELEASES, and the
information cutoff is two days before it (the lane table's "T−2d"). Rows are Unwitnessed or Late, with no size
receipt, so the skill count is 0. The tape engine (replay, complete batches, atomic append) is mis_preledger.py's.
"""

import argparse
import datetime as dt
import functools
import importlib.util
import json
from pathlib import Path
import re
import sys
import xml.etree.ElementTree as ET
import zipfile
from decimal import Decimal, localcontext, ROUND_HALF_EVEN

HERE = Path(__file__).resolve().parent
_spec = importlib.util.spec_from_file_location("mis_preledger", HERE / "mis_preledger.py")
mis = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(mis)
pl = mis.pl
Refusal, sha, canonical, parse_json, instant, stamp, month = (
    pl.Refusal, pl.sha, pl.canonical, pl.parse_json, pl.instant, pl.stamp, pl.month)

LANE, SOURCE = "RL-CON-04", "CEN-08"
EMPIRICAL = "c30-4m-empirical-log-mom-v1"
ZERO = "c30-null0-zero-log-mom-v1"
CHANGES = 4
MONTHS = ("Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec")
# (series id, section of Table 1, row label). The section is the block a "Total ... Construction" row opens.
SERIES = (
    ("C30:Residential", "total", "Residential"),
    ("C30:Private nonresidential", "private", "Nonresidential"),
    ("C30:Public", "public", "Total Public Construction"),
    ("C30:Highway and street", "total", "Highway and street"),
    ("C30:Manufacturing", "total", "Manufacturing"),
    ("C30:Commercial", "total", "Commercial"),
    ("C30:Office", "total", "Office"),
)
SECTIONS = {"Total Construction": "total", "Total Private Construction": "private",
            "Total Public Construction": "public"}
# Posted release times (UTC) by reference month, from the Census Bureau's 2027 Economic Indicator Release Schedule
# (https://www.census.gov/economic-indicators/calendar-listview.html, read 2026-12-01). Every release is at
# 10:00 ET, which is 15:00 UTC under EST and 14:00 UTC under EDT (2027-03-14 to 2027-11-07).
RELEASES = {
    "2026-11": "2027-01-04T15:00:00Z", "2026-12": "2027-02-01T15:00:00Z", "2027-01": "2027-03-01T15:00:00Z",
    "2027-02": "2027-04-01T14:00:00Z", "2027-03": "2027-05-03T14:00:00Z", "2027-04": "2027-06-01T14:00:00Z",
    "2027-05": "2027-07-01T14:00:00Z", "2027-06": "2027-08-02T14:00:00Z", "2027-07": "2027-09-01T14:00:00Z",
    "2027-08": "2027-10-01T14:00:00Z", "2027-09": "2027-11-01T14:00:00Z", "2027-10": "2027-12-01T15:00:00Z",
}


def histories(raw):
    """(latest month index, {series id: [the four month-over-month log changes, oldest first]})."""
    rows = mis.sheets(raw)["Table1"]
    head = next((r for r in rows if r and r[0] == "Type of Construction"), None)
    if head is None:
        raise ValueError("Table1 has no header row")
    cols = []
    for i, cell in enumerate(head[1:], 1):
        m = re.fullmatch(r"(" + "|".join(MONTHS) + r")\s+([0-9]{4})", cell)
        if not m:
            break
        cols.append((i, int(m[2]) * 12 + MONTHS.index(m[1])))
    # The leading columns run back one month at a time; the same month a year earlier follows them.
    run = [cols[0]] if cols else []
    for c in cols[1:]:
        if c[1] != run[-1][1] - 1:
            break
        run.append(c)
    if len(run) != CHANGES + 1:
        raise ValueError(f"expected {CHANGES + 1} consecutive months in Table1, found {len(run)}")
    section, found = None, {}
    for r in rows:
        label = r[0] if r else ""
        section = SECTIONS.get(label, section)
        for sid, sec, want in SERIES:
            if section == sec and label == want:
                if sid in found:
                    raise ValueError(f"{sid} appears twice")
                vals = [mis._value(r[i]) if i < len(r) else None for i, _ in reversed(run)]
                if any(v is None or v <= 0 for v in vals):
                    raise ValueError(f"{sid}: missing or nonpositive value")
                with localcontext() as ctx:
                    ctx.prec, ctx.rounding = 50, ROUND_HALF_EVEN
                    found[sid] = [(b / a).ln() for a, b in zip(vals, vals[1:])]
    missing = [sid for sid, _, _ in SERIES if sid not in found]
    if missing:
        raise ValueError(f"Table1 lacks {missing}")
    return run[0][1], found


def predictions(changes):
    if len(changes) != CHANGES:
        raise ValueError(f"need exactly {CHANGES} month-over-month changes")
    ordered = sorted(changes)
    picks = [ordered[-(-CHANGES * int(q[2:]) // 10) - 1] for q in pl.LEVELS]  # the ceil(4q)-th smallest
    rounded = [v.quantize(Decimal("0.000000000001"), rounding=ROUND_HALF_EVEN) for v in picks]
    return {EMPIRICAL: [format(v.normalize(), "f") if v else "0" for v in rounded], ZERO: ["0", "0", "0"]}


def load_snapshot(digest, *, root=pl.ROOT, manifest=pl.MANIFEST):
    """The bytes and capture time of an exact, timestamped C30 release workbook capture."""
    if not isinstance(digest, str) or not pl.DIGEST.fullmatch(digest):
        raise ValueError("expected lowercase SHA-256 of a C30 snapshot")
    with manifest.open("rb") as stream:
        rows = [r for r in map(parse_json, stream)
                if r.get("sha256") == digest and r.get("lane") == LANE and r.get("store") == "repo"
                and r.get("source_id") == SOURCE and r.get("schema") == "first-print-capture/1"
                and r.get("fetch_outcome") == "Records" and r.get("captured_unix_us") is not None
                and str(r.get("path", "")).endswith("release.xlsx")]
    if not rows:
        raise Refusal(272, "no timestamped successful C30 workbook capture for digest")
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
    return captured, raw


def registrations(lane, snapshot, target, recorded, build, load):
    if lane != LANE:
        raise ValueError(f"unknown lane {lane!r}")
    t = month(target)
    captured, raw = load(snapshot)
    latest, series = histories(raw)
    if t != latest + 1:
        raise ValueError("target must be the month after the capture's latest month")
    if target not in RELEASES:
        raise ValueError(f"no posted release time for {target}")
    release = instant(RELEASES[target])
    cut = release - dt.timedelta(days=2)
    if captured > recorded or captured >= cut:
        raise ValueError("input unavailable at registration or cutoff")
    if not isinstance(build, str) or not pl.DIGEST.fullmatch(build):
        raise ValueError("invalid build digest")
    rows = []
    for key in sorted(series):
        for protocol, qs in predictions(series[key]).items():
            p = {
                "schema": "FMT-PRELEDGER-1", "lane": lane, "target_period": target, "series": key,
                "measurand": "ln(X[t]/X[t-1])", "unit": "1", "basis": "Census-C30-first-print-SAAR",
                "resolution": "Census C30 release that first publishes month t (Table 1, SAAR, millions of dollars); "
                              "X[t] and X[t-1] from that release",
                "world": "Shadow", "input_origin": "ObservedPublic", "forecaster": "week1-c30-script",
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
    return sha(b"".join((HERE / n).read_bytes() for n in ("c30_preledger.py", "mis_preledger.py", "preledger.py")))


def read_tape(path, load):
    return mis.read_tape(path, load, registrations)


def append(tape, snapshot, target, now, *, load=load_snapshot):
    return mis.append(tape, LANE, snapshot, target, now, load=load, regs=registrations, build=build_digest())


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = parser.add_subparsers(dest="cmd", required=True)
    write = sub.add_parser("record", help="record two uncounted forecast protocols for the seven categories")
    write.add_argument("--target", required=True, help="the month after the capture's latest (YYYY-MM)")
    write.add_argument("--snapshot", required=True, help="SHA-256 of a C30 release workbook in the capture manifest")
    write.add_argument("tape", type=Path)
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
        print(f"c30_preledger: {exc}", file=sys.stderr)
        sys.exit(exc.exit_class)
    except (OSError, ValueError, TypeError, KeyError, IndexError, ArithmeticError, zipfile.BadZipFile,
            ET.ParseError) as exc:
        sys.exit(f"c30_preledger: {exc}")
