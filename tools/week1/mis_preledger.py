#!/usr/bin/env python3
"""Write and verify the RL-CON-01 and RL-CON-02 forecast tapes from USGS MIS first prints (plan §10.5, BD-002a).

Lanes (plan P5B lane table):
- RL-CON-01: Table 1a portland and blended cement shipments by the 19 origin districts, plus the U.S. total, and
  Table 4 clinker production by district, plus the U.S. total.
- RL-CON-02: Tables 2a + 2b combined (portland plus blended shipments) by destination, plus the total. Table 2a alone
  is never used (B5 T3).

The measurand is the year-over-year log change ln(X[t]/X[t-12]). Both values come from the first MIS report that
publishes month t. Each workbook holds the current year by month and the whole prior year, so one capture gives the
year-over-year changes for January through its latest month.

Two protocols per series:
- `mis-ytd-empirical-yoy-log-v1`: the inverse empirical CDF (order statistic ceil(T*q)) of the T year-over-year
  changes in the capture's current year, at levels 0.1, 0.5 and 0.9;
- `mis-null0-persistence-yoy-log-v1`: the latest month's year-over-year change, as a point mass.

A series is registered only when every month from January to the latest has a positive value in both years.
Withheld (W) or missing cells drop the whole series, and the replay reproduces the same set. The information
cutoff is 00:00 UTC on the 45th day after the target month's last day (the lane table's "M+45d"). MIS releases are
not scheduled, so no posted release time is recorded. Rows may bind the witnessed Day-1 design and its size
receipt before cutoff. witness.py adds the registration's own external witness beside the tape.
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
import xml.etree.ElementTree as ET
import zipfile
from decimal import Decimal, localcontext, ROUND_HALF_EVEN

HERE = Path(__file__).resolve().parent
_spec = importlib.util.spec_from_file_location("preledger", HERE / "preledger.py")
pl = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(pl)
Refusal, sha, canonical, parse_json, instant, stamp, month = (
    pl.Refusal, pl.sha, pl.canonical, pl.parse_json, pl.instant, pl.stamp, pl.month)

ROOT, MANIFEST, LEVELS, DIGEST = pl.ROOT, pl.MANIFEST, pl.LEVELS, pl.DIGEST
SOURCE = "USGS-14"
EMPIRICAL = "mis-ytd-empirical-yoy-log-v1"
PERSISTENCE = "mis-null0-persistence-yoy-log-v1"
MONTHS = ("January", "February", "March", "April", "May", "June", "July", "August", "September", "October",
          "November", "December")
MIN_MONTHS = 6  # the 0.1 and 0.9 order statistics need at least this many changes to differ from min and max
MAX_HORIZON = 3
NS = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"
REL = "{http://schemas.openxmlformats.org/officeDocument/2006/relationships}id"
PKG = "{http://schemas.openxmlformats.org/package/2006/relationships}"
MAX_PART = 50 << 20
# Tables per lane. RL-CON-01 keeps the origin districts and the U.S. total, not imports, the grand total or
# subtotals (Table 4 prints no national total). RL-CON-02 keeps the 58 destinations and the total, not foreign
# countries.
LANES = {"RL-CON-01": (("T1a", ("T1A",)), ("T4", ("T4",))), "RL-CON-02": (("T2a+T2b", ("T2A", "T2B")),)}
SKIP = re.compile(r"District subtotal|Imports|Grand total|Foreign countries")


# --- the workbook ------------------------------------------------------------------------------------------------


def _part(z, name):
    info = z.getinfo(name)
    if info.file_size > MAX_PART:
        raise ValueError(f"{name} is too large")
    return ET.fromstring(z.read(info))


def _strings(z):
    """Shared strings without their superscript runs, which carry footnote markers ("Florida" + superscript "e")."""
    if "xl/sharedStrings.xml" not in z.namelist():
        return []
    out = []
    for si in _part(z, "xl/sharedStrings.xml").findall(f"{NS}si"):
        runs = si.findall(f"{NS}r")
        if not runs:
            out.append("".join(t.text or "" for t in si.iter(f"{NS}t")))
            continue
        text = []
        for r in runs:
            props = r.find(f"{NS}rPr")
            align = props.find(f"{NS}vertAlign") if props is not None else None
            if align is None or align.get("val") != "superscript":
                text.append("".join(t.text or "" for t in r.iter(f"{NS}t")))
        out.append("".join(text))
    return out


def sheets(raw):
    """{sheet name: [[cell text, ...] per row]} for an XLSX workbook."""
    with zipfile.ZipFile(io.BytesIO(raw)) as z:
        strings = _strings(z)
        rels = _part(z, "xl/_rels/workbook.xml.rels")
        targets = {r.get("Id"): r.get("Target") for r in rels.iter(f"{PKG}Relationship")}
        out = {}
        for s in _part(z, "xl/workbook.xml").find(f"{NS}sheets"):
            target = targets[s.get(REL)].lstrip("/")
            target = target if target.startswith("xl/") else "xl/" + target
            rows = []
            for row in _part(z, target).find(f"{NS}sheetData"):
                cells = {}
                for c in row:
                    col = re.match(r"[A-Z]+", c.get("r"))[0]
                    v = c.find(f"{NS}v")
                    if c.get("t") == "inlineStr":
                        text = "".join(t.text or "" for t in c.iter(f"{NS}t"))
                    elif v is None:
                        continue
                    else:
                        text = strings[int(v.text)] if c.get("t") == "s" else v.text
                    cells[col] = (text or "").strip()
                width = max((_col(k) for k in cells), default=-1) + 1
                rows.append([cells.get(_name(i), "") for i in range(width)])
            out[s.get("name")] = rows
        return out


def _col(name):
    n = 0
    for ch in name:
        n = n * 26 + ord(ch) - 64
    return n - 1


def _name(i):
    s = ""
    i += 1
    while i:
        i, r = divmod(i - 1, 26)
        s = chr(65 + r) + s
    return s


def _value(text):
    return Decimal(text) if re.fullmatch(r"[0-9]+(?:\.[0-9]+)?", text) else None


def table(book, prefix):
    """(year, {label: {month index: value or None}}) over the current-year page and the prior-year pages."""
    pages = sorted(n for n in book if re.fullmatch(prefix + r"P[0-9]+", n))
    if not pages:
        raise ValueError(f"no {prefix} table")
    data, years = {}, set()
    for name in pages:
        rows = book[name]
        year = rows[2][1] if len(rows) > 2 and len(rows[2]) > 1 else ""
        if not re.fullmatch(r"20[0-9]{2}", year):
            raise ValueError(f"{name}: year header {year!r}")
        y = int(year)
        years.add(y)
        cols = [(i, MONTHS.index(h)) for i, h in enumerate(rows[3]) if h in MONTHS]
        if not cols:
            raise ValueError(f"{name}: no month header")
        for row in rows[4:]:
            label = row[0] if row else ""
            vals = {y * 12 + m: _value(row[i]) if i < len(row) else None for i, m in cols}
            if not label or SKIP.match(label) or all(row[i] == "" for i, _ in cols if i < len(row)):
                continue
            series = data.setdefault(label, {})
            for t, v in vals.items():
                if t in series:
                    raise ValueError(f"{name}: {label} repeats a month")
                series[t] = v
    if len(years) != 2:
        raise ValueError(f"{prefix}: expected a current and a prior year, found {sorted(years)}")
    return max(years), data


def histories(raw, lane):
    """(latest month index, {series id: [yoy log change for each month from January to the latest]})."""
    book = sheets(raw)
    latest, out = None, {}
    for tag, prefixes in LANES[lane]:
        parts = [table(book, p) for p in prefixes]
        year = parts[0][0]
        if any(y != year for y, _ in parts):
            raise ValueError("tables disagree on the current year")
        labels = set.intersection(*(set(d) for _, d in parts))
        if len(prefixes) > 1 and any(set(d) != labels for _, d in parts):
            raise ValueError(f"{tag}: the tables list different rows")
        current = [t for _, d in parts for s in d.values() for t, v in s.items() if t // 12 == year and v is not None]
        last = max(current, default=None)
        if last is None or (latest is not None and last != latest):
            raise ValueError(f"{tag}: latest month missing or inconsistent")
        latest = last
        for label in sorted(labels):
            vals = {t: sum_or_none(d[label].get(t) for _, d in parts) for t in range(year * 12, last + 1)}
            prior = {t: sum_or_none(d[label].get(t - 12) for _, d in parts) for t in vals}
            if all(v and v > 0 for v in vals.values()) and all(v and v > 0 for v in prior.values()):
                with localcontext() as ctx:
                    ctx.prec, ctx.rounding = 50, ROUND_HALF_EVEN
                    out[f"{tag}:{label}"] = [(vals[t] / prior[t]).ln() for t in sorted(vals)]
    return latest, out


def sum_or_none(values):
    values = list(values)
    return None if any(v is None for v in values) else sum(values)


# --- forecasts and the tape ------------------------------------------------------------------------------------


def predictions(changes):
    if len(changes) < MIN_MONTHS:
        raise ValueError(f"need at least {MIN_MONTHS} year-over-year changes")
    ordered, n = sorted(changes), len(changes)
    # Inverse empirical CDF: the ceil(n*q)-th smallest change, with q in tenths so the ceiling is exact.
    picks = {EMPIRICAL: [ordered[-(-n * int(q[2:]) // 10) - 1] for q in LEVELS], PERSISTENCE: [changes[-1]] * 3}
    out = {}
    for protocol, qs in picks.items():
        rounded = [v.quantize(Decimal("0.000000000001"), rounding=ROUND_HALF_EVEN) for v in qs]
        out[protocol] = [format(v.normalize(), "f") if v else "0" for v in rounded]
    return out


def cutoff(target):
    year, mon = divmod(month(target) + 1, 12)
    first_after = dt.datetime(year, mon + 1, 1, tzinfo=dt.timezone.utc)
    return first_after - dt.timedelta(days=1) + dt.timedelta(days=45)


def load_snapshot(digest, *, root=ROOT, manifest=MANIFEST):
    """The bytes and capture time of an exact, timestamped MIS workbook capture."""
    if not isinstance(digest, str) or not DIGEST.fullmatch(digest):
        raise ValueError("expected lowercase SHA-256 of an MIS snapshot")
    with manifest.open("rb") as stream:
        rows = [r for r in map(parse_json, stream)
                if r.get("sha256") == digest and r.get("lane") == "RL-CON-01/02" and r.get("store") == "repo"
                and r.get("source_id") == SOURCE and r.get("schema") == "first-print-capture/1"
                and r.get("fetch_outcome") == "Records" and r.get("captured_unix_us") is not None
                and str(r.get("path", "")).endswith(".xlsx")]
    if not rows:
        raise Refusal(272, "no timestamped successful MIS workbook capture for digest")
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
    if lane not in LANES:
        raise ValueError(f"unknown lane {lane!r}")
    t = month(target)
    captured, raw = load(snapshot)
    latest, series = histories(raw, lane)
    if not 1 <= t - latest <= MAX_HORIZON:
        raise ValueError(f"target must be 1 to {MAX_HORIZON} months after the capture's latest month")
    cut = cutoff(target)
    if captured > recorded or captured >= cut:
        raise ValueError("input unavailable at registration or cutoff")
    if not isinstance(build, str) or not DIGEST.fullmatch(build):
        raise ValueError("invalid build digest")
    rows = []
    for key in sorted(series):
        for protocol, qs in predictions(series[key]).items():
            p = {
                "schema": "FMT-PRELEDGER-1", "lane": lane, "target_period": target, "series": key,
                "measurand": "ln(X[t]/X[t-12])", "unit": "1", "basis": "USGS-MIS-first-print",
                "resolution": "first USGS MIS cement report that publishes month t; X[t] and X[t-12] from that report",
                "world": "Shadow", "input_origin": "ObservedPublic", "forecaster": "week1-mis-script",
                "learning_protocol": protocol, "build_sha256": build,
                "input_snapshot_sha256": snapshot, "input_captured_at": stamp(captured),
                "posted_release_at": None, "cutoff_rule": "M+45d", "information_cutoff": stamp(cut),
                "recorded_at": stamp(recorded), "score": "QuantileScore",
                "quantiles": [{"level": q, "value": v, "weight": "1"} for q, v in zip(LEVELS, qs)],
                "size_receipt": None, "witness_token": None,
                "counted": "Late" if recorded >= cut else "Unwitnessed",
            }
            rows.append({"registration": p, "sha256": sha(canonical(p))})
    if not rows:
        raise ValueError("no series qualified")
    return rows


def key(row):
    p = row["registration"]
    return p["lane"], p["target_period"], p["learning_protocol"], p["series"]


def bind_day1(rows, lane, recorded, timeline):
    """Attach the exact sealed design that existed when this MIS batch was recorded."""
    if lane not in LANES:
        raise Refusal(222, f"{lane} has no MIS Day-1 test")
    spec = pl.effective_spec(timeline(lane), recorded)
    if spec is None:
        raise Refusal(222, f"no witnessed Day-1 record effective at registration for {lane}")
    registration = rows[0]["registration"]
    if registration["target_period"] < spec["first_target"]:
        raise Refusal(222, "target precedes the first registered Day-1 period")
    if registration["counted"] == "Late":
        raise Refusal(222, "test specification cannot be attached at or after the information cutoff")
    return pl.bind(rows, spec, spec["size_receipt"]["sha256"])


def read_tape(path, load, regs=None, *, authority=pl.day1_timeline):
    """Check canonical bytes, recompute every forecast and reject duplicate or incomplete batches. `regs` is the
    lane script's registrations function (this module's by default; c30_preledger.py passes its own)."""
    regs = registrations if regs is None else regs
    existing = {}
    if not path.exists():
        return existing

    timeline = functools.lru_cache(maxsize=len(LANES))(authority)

    @functools.lru_cache(maxsize=16)
    def reproduce(lane, snapshot, target, recorded, build, bound):
        at = instant(recorded)
        rows = regs(lane, snapshot, target, at, build, load)
        if bound:
            bind_day1(rows, lane, at, timeline)
        return {key(row): row for row in rows}

    batches = {}
    bound_lanes = set()
    with path.open("rb") as stream:
        for n, line in enumerate(stream, 1):
            try:
                row = parse_json(line)
                p = row["registration"]
                bound = p["size_receipt"] is not None
                if bound:
                    bound_lanes.add(p["lane"])
                elif p["lane"] in bound_lanes:
                    raise ValueError("a continuing tape must preserve its registered inference design")
                batch = (p["lane"], p["input_snapshot_sha256"], p["target_period"], p["recorded_at"],
                         p["build_sha256"], bound)
                k = key(row)
                expected = reproduce(*batch).get(k)
                if expected is None or k in existing or line != canonical(expected) + b"\n":
                    raise ValueError("duplicate, noncanonical, or unreproducible row")
                batches.setdefault(batch, set()).add(k)
                existing[k] = row
            except Refusal:
                raise
            except (ValueError, TypeError, KeyError, AttributeError) as err:
                raise Refusal(222, f"invalid pre-ledger row {n}: {err}") from err
    if any(keys != set(reproduce(*batch)) for batch, keys in batches.items()):
        raise Refusal(222, "incomplete forecast batch")
    return existing


def build_digest():
    """SHA-256 over this script and preledger.py, whose helpers it uses."""
    return sha(Path(__file__).read_bytes() + (HERE / "preledger.py").read_bytes())


def append(tape, lane, snapshot, target, now, *, load=load_snapshot, regs=None, build=None, day1=False):
    """Serialize writers and atomically publish one complete batch for a lane and target."""
    regs = registrations if regs is None else regs
    tape = tape.resolve()
    tape.parent.mkdir(parents=True, exist_ok=True)
    build = build_digest() if build is None else build
    if day1:
        build = sha(canonical({"mis_build": build, "day1_testspec.py": sha((HERE / "day1_testspec.py").read_bytes()),
                               "witness.py": sha((HERE / "witness.py").read_bytes())}))
    load = functools.lru_cache(maxsize=16)(load)
    timeline = functools.lru_cache(maxsize=len(LANES))(pl.day1_timeline)
    with tape.with_name(tape.name + ".lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        existing = read_tape(tape, load, regs, authority=timeline)
        prior = [r for r in existing.values() if r["registration"]["lane"] == lane
                 and r["registration"]["target_period"] == target]
        if prior:
            if any(r["registration"]["input_snapshot_sha256"] != snapshot
                   or (r["registration"]["size_receipt"] is not None) != day1 for r in prior):
                raise Refusal(222, "target already registered with different inputs or Day-1 binding")
            return 0
        if not day1 and any(r["registration"]["lane"] == lane and r["registration"]["size_receipt"] is not None
                            for r in existing.values()):
            raise Refusal(222, "a continuing tape must preserve its registered inference design")
        recorded = now()
        rows = regs(lane, snapshot, target, recorded, build, load)
        if day1:
            bind_day1(rows, lane, recorded, timeline)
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
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = parser.add_subparsers(dest="cmd", required=True)
    write = sub.add_parser("record", help="record two uncounted forecast protocols for every qualifying series")
    write.add_argument("--lane", required=True, choices=sorted(LANES))
    write.add_argument("--target", required=True, help="reference month to forecast (YYYY-MM)")
    write.add_argument("--snapshot", required=True, help="SHA-256 of an MIS workbook in the capture manifest")
    write.add_argument("--day1", action="store_true", help="bind the witnessed lane test and its size receipt")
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
        added = append(args.tape, args.lane, args.snapshot, args.target, lambda: dt.datetime.now(dt.timezone.utc),
                       day1=args.day1)
        print(json.dumps({"added_rows": added, "skill_count": 0}))


if __name__ == "__main__":
    try:
        main()
    except Refusal as exc:
        print(f"mis_preledger: {exc}", file=sys.stderr)
        sys.exit(exc.exit_class)
    except (OSError, ValueError, TypeError, KeyError, IndexError, ArithmeticError, zipfile.BadZipFile,
            ET.ParseError) as exc:
        sys.exit(f"mis_preledger: {exc}")
