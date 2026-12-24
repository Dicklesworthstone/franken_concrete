#!/usr/bin/env python3
"""Forecast each month's cement from its weather: the second registration on lanes RL-CON-01 and RL-CON-02 (P2 §10.3).

    python3 -I tools/week1/wx_preledger.py keep                     freeze the inputs, print their SHA-256
    python3 -I tools/week1/wx_preledger.py record --target 2026-12 --snapshot SHA      both lanes, with their tests
    python3 -I tools/week1/wx_preledger.py stamp                    timestamp both tapes before the cutoff
    python3 -I tools/week1/wx_preledger.py verify

The lanes RL-CON-01-WX (origins and clinker) and RL-CON-02-WX (destinations) forecast what RL-CON-01 and RL-CON-02 do,
to the same cutoff (45 days after the month) and with the same outcome: the change on the year that USGS first prints.
Two protocols per series, at levels 0.1, 0.5 and 0.9:
- `mis-weather-ridge-v1`: the rule of wx_model.py, from the month's working days, rain and cold and the past reports;
- `mis-null0-36-first-prints-v1`, the baseline: those levels of the series' own changes in the 36 newest reports.

The first registration on these lanes compares its rule with a bare point. A point pays for having no range, so a win
there says little. This baseline has a range, and it won against that first rule on past months.

Both forecasts of a month carry the same weight, wx_model.month_weight, so that a volatile month counts no more than a
quiet one. The lanes' tests are sealed by wx_testspec.py, before any row was registered.

The inputs are mis_vintages.jsonl (every USGS report since 2005 as issued) and state-weather.jsonl (NOAA). `keep` takes
from them what the rule reads and stores that as one snapshot, so a registration can be replayed after both have grown.
A lane keeps the series that its first registration had; a month in which one of them lacks a figure leaves it out.
Rows are Unwitnessed or Late, and the skill count is 0. The tape engine is mis_preledger.py's.
"""

import argparse
import datetime as dt
from decimal import Decimal, localcontext, ROUND_HALF_EVEN
import functools
import importlib.util
import json
import os
from pathlib import Path
import sys
import tempfile

HERE = Path(__file__).resolve().parent


def _load(name, folder=HERE):
    spec = importlib.util.spec_from_file_location(name, folder / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    sys.modules.setdefault(name, module)
    spec.loader.exec_module(module)
    return module


msha = _load("msha_preledger")
model = _load("wx_model")
calendar = _load("state_weather", HERE.parent / "twin")
ts = _load("wx_testspec")
mis = msha.mis
pl = mis.pl
Refusal, sha, canonical, instant, stamp, month = pl.Refusal, pl.sha, pl.canonical, pl.instant, pl.stamp, pl.month

BASE = {"RL-CON-01-WX": "RL-CON-01", "RL-CON-02-WX": "RL-CON-02"}  # each lane and the one whose outcome it shares
TABLES = {lane: mis.LANES[base] for lane, base in BASE.items()}
TAPES = {lane: f"archive/forecasts/{lane.lower()}.jsonl" for lane in BASE}
# mis_preledger.py looks both up when it binds a row to its lane's sealed test.
mis.LANES, pl.day1_timeline = {**mis.LANES, **{lane: () for lane in BASE}}, ts.timeline
RULE, REFERENCE = ts.RULE, ts.REFERENCE
SOURCE, WEATHER = "USGS-14", "NOAA-NCLIMGRID"
SHARED = "RL-CON-01/02-WX"  # the lane name of a snapshot, which serves both
SCHEMA = "wx-snapshot/1"
VINTAGES, ISSUES, FILES = (pl.ROOT / f"archive/forecasts/data_rho/mis_{n}" for n in
                           ("vintages.jsonl", "issues.json", "files.json"))
FILTER = ("first-printed changes on the year from every USGS report, and NOAA's rain and cold on working days, "
          "modified by this project")


# --- the snapshot -----------------------------------------------------------------------------------------------------


def first_changes(lines, reports, tables):
    """{series: {month index: ln X[t]/X[t-12] in millionths}}, both as printed in the report that first gave month t.

    `reports` maps each month to that report. A series sums its tables, as in mis_preledger.py. It has no change where
    a cell is withheld or empty, or where nothing was shipped."""
    by_table = {}
    for line in lines:
        by_table.setdefault(line["table"], {})[line["label"]] = line["cells"]

    def printed(cells, at, report):
        return next((text for issue, text in reversed(cells.get(model.name(at), ())) if issue <= report), "")

    out = {}
    for tag, prefixes in tables:
        parts = [by_table[prefix[1:]] for prefix in prefixes]
        for label in sorted(set.intersection(*map(set, parts))):
            if mis.SKIP.match(label) or label in ("Foreign imports", "Mountain:"):
                continue
            path = {}
            for t, report in reports.items():
                now, then = ([printed(part[label], at, report) for part in parts] for at in (t, t - 12))
                if all(text.isdigit() for text in (*now, *then)) and sum(map(int, now)) and sum(map(int, then)):
                    path[t] = millionths(sum(map(int, now)), sum(map(int, then)))
            if path:
                out[f"{tag}:{label}"] = path
    return out


def millionths(now, then):
    with localcontext() as ctx:
        ctx.prec, ctx.rounding = 50, ROUND_HALF_EVEN
        return int(((Decimal(now) / Decimal(then)).ln() * 1_000_000).to_integral_value())


def build():
    """The snapshot of the committed inputs, as bytes, and its parents' digests."""
    issues, text = json.loads(ISSUES.read_text()), VINTAGES.read_bytes()
    if sha(text) != issues["vintages"]["sha256"]:
        raise ValueError("mis_issues.json names other vintages")
    saved = {row["month"]: row["saved_on"] for row in issues["issues"]}
    reports = {model.index(m): r for m, r in ({m: m for m in saved} | issues["joint"]).items()}
    lines = [json.loads(line) for line in text.splitlines()]
    first, last = min(reports), max(reports)
    changes = {lane: {s: [path.get(t) for t in range(first, last + 1)]
                      for s, path in first_changes(lines, reports, tables).items()} for lane, tables in TABLES.items()}
    table, rows = calendar.TABLE.read_bytes(), calendar.read()
    states = sorted(next(iter(rows.values()))["rain"])
    parents = {SOURCE: sha(text), WEATHER: sha(table)}
    book = {
        "schema": SCHEMA,
        "captured_at": max(max(f["fetched_at"] for f in json.loads(FILES.read_text())["files"]),
                           max(f["fetched_at"] for r in rows.values() for f in r["files"])),
        "parents": parents, "reports": saved, "months": [model.name(first), model.name(last)],
        "weather_months": [min(rows), max(rows)],
        "preliminary": {m: r["lacks_days"] for m, r in rows.items() if r["status"] == "prelim"},
        "changes": changes,
        **{kind: {s: [r[kind][s] for r in rows.values()] for s in states} for kind in ("rain", "cold")},
    }
    return encode(book), parents


def encode(book):
    """One series on a line."""
    flat = functools.partial(json.dumps, separators=(",", ":"), ensure_ascii=True)

    def lines(paths):
        return "{\n" + ",\n".join(f"{flat(name)}:{flat(paths[name])}" for name in sorted(paths)) + "}"

    head = {k: v for k, v in book.items() if k not in ("changes", "rain", "cold")}
    return (flat(head)[:-1] + ',\n"changes":{' + ",\n".join(f"{flat(lane)}:{lines(book['changes'][lane])}"
                                                           for lane in sorted(book["changes"]))
            + "}" + "".join(f',\n"{kind}":{lines(book[kind])}' for kind in ("rain", "cold")) + "}\n").encode("ascii")


@functools.lru_cache(maxsize=4)
def read(raw):
    """(when the inputs had been loaded, {lane: its panel}) of a snapshot in its canonical form."""
    book = pl.parse_json(raw)
    if book.get("schema") != SCHEMA or encode(book) != raw or set(book["changes"]) != set(BASE):
        raise ValueError(f"not a canonical {SCHEMA}")
    (first, last), (start, end) = (map(model.index, book[k]) for k in ("months", "weather_months"))
    if any(len(path) != last - first + 1 for lane in book["changes"].values() for path in lane.values()) or any(
            len(path) != end - start + 1 for kind in ("rain", "cold") for path in book[kind].values()):
        raise ValueError("a series does not cover the months that the snapshot names")
    weather = {}
    for i, t in enumerate(range(start, end + 1)):
        work, saturdays = calendar.days(model.name(t))
        weather[t] = (len(work), len(saturdays), *({s: path[i] for s, path in book[kind].items()}
                                                   for kind in ("rain", "cold")))
    saved = {model.index(m): dt.date.fromisoformat(day) for m, day in book["reports"].items()}
    return instant(book["captured_at"]), {
        lane: model.Panel({s: {first + i: v / 1e6 for i, v in enumerate(path) if v is not None}
                           for s, path in book["changes"][lane].items()}, saved, weather) for lane in BASE}


def rows_of(manifest):
    return [r for r in msha.manifest_rows(manifest) if r.get("schema") == msha.DERIVED and r.get("lane") == SHARED]


def load_snapshot(digest, *, root=pl.ROOT, manifest=pl.MANIFEST):
    """(when the inputs had been loaded, {lane: its panel}) of a snapshot in the manifest."""
    if not isinstance(digest, str) or not pl.DIGEST.fullmatch(digest):
        raise ValueError("expected lowercase SHA-256 of a snapshot")
    row = next((r for r in rows_of(manifest) if r["sha256"] == digest), None)
    if row is None:
        raise Refusal(272, "no snapshot of cement and weather for digest")
    return read(msha.stored_bytes(row, root))


def keep(*, root=pl.ROOT, manifest=pl.MANIFEST, now=None):
    """Store a snapshot of the inputs under archive/first-print and record it once in the manifest."""
    raw, parents = build()
    captured, _ = read(raw)
    digest = sha(raw)
    if any(r["sha256"] == digest for r in rows_of(manifest)):
        return digest, False
    path = Path("archive/first-print", captured.date().isoformat(), SOURCE, digest, "cement-and-weather.json")
    (root / path).parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=(root / path).parent) as tmp:
        tmp.write(raw)
        tmp.flush()
        os.fsync(tmp.fileno())
        os.link(tmp.name, root / path)  # refuses to replace an existing file
    when = (now or (lambda: dt.datetime.now(dt.timezone.utc)))()
    msha.append_row(manifest, {
        "schema": msha.DERIVED, "source_id": SOURCE, "lane": SHARED, "tier": "T1",
        "licence": "USGS: US public domain. NOAA: public, credit NOAA; its figures are modified here",
        "derived_from": parents, "filter": FILTER, "derived_at": stamp(when), "bytes": len(raw), "sha256": digest,
        "store": "repo", "path": str(path)})
    return digest, True


# --- the tape ---------------------------------------------------------------------------------------------------------


def text(value, places):
    """Half even to `places` decimals."""
    value = Decimal(repr(value)).quantize(Decimal(1).scaleb(-places), rounding=ROUND_HALF_EVEN)
    return format(value.normalize(), "f") if value else "0"


@functools.lru_cache(maxsize=2)
def series_of(lane):
    """The series of the lane's first registration: those that both protocols could forecast then."""
    panel, t = load_snapshot(ts.FIRST_SNAPSHOT)[1][lane], month(ts.FIRST_TARGET)
    able = panel.features(t, panel.newest(t))
    return tuple(s for i, s in enumerate(panel.series) if i in able and s in panel.reference(t))


def registrations(lane, snapshot, target, recorded, build, load):
    if lane not in BASE:
        raise ValueError(f"unknown lane {lane!r}")
    t, cut = month(target), mis.cutoff(target)
    captured, panels = load(snapshot)
    if captured > recorded or captured >= cut:
        raise ValueError("input unavailable at registration or cutoff")
    if not isinstance(build, str) or not pl.DIGEST.fullmatch(build):
        raise ValueError("invalid build digest")
    panel = panels[lane]
    if t not in panel.weather or panel.newest(t) is None:
        raise ValueError(f"the snapshot lacks {target}'s weather or has no USGS report of the {model.OLDEST} months "
                         "before")
    levels = {RULE: panel.forecast(t), REFERENCE: panel.reference(t)}
    weight = text(panel.month_weight(t), 3)
    rows = []
    for series in series_of(lane):
        if not all(series in some for some in levels.values()):
            continue
        for protocol, some in levels.items():
            p = {
                "schema": "FMT-PRELEDGER-1", "lane": lane, "target_period": target, "series": series,
                "measurand": "ln(X[t]/X[t-12])", "unit": "1", "basis": "USGS-MIS-first-print",
                "resolution": "first USGS MIS cement report that publishes month t; X[t] and X[t-12] from that report",
                "world": "Shadow", "input_origin": "ObservedPublic", "forecaster": "week1-wx-script",
                "learning_protocol": protocol, "build_sha256": build,
                "input_snapshot_sha256": snapshot, "input_captured_at": stamp(captured),
                "posted_release_at": None, "cutoff_rule": "M+45d", "information_cutoff": stamp(cut),
                "recorded_at": stamp(recorded), "score": "QuantileScore",
                "quantiles": [{"level": q, "value": text(v, 6), "weight": weight}
                              for q, v in zip(pl.LEVELS, some[series])],
                "size_receipt": None, "witness_token": None,
                "counted": "Late" if recorded >= cut else "Unwitnessed",
            }
            rows.append({"registration": p, "sha256": sha(canonical(p))})
    if not rows:
        raise ValueError("no series qualified")
    return rows


def join(witness):
    """Let a witness module read these lanes' tapes and their sealed tests; its own bytes stay as they are, because
    they are part of the primary lanes' version (bids_preledger.join)."""
    for lane in BASE:
        witness.READERS.setdefault(lane, Path(__file__).name)
    return ts.join(witness)


def build_digest():
    """SHA-256 over this script, the model and the helpers they use."""
    names = [HERE / f"{n}.py" for n in ("wx_preledger", "wx_model", "msha_preledger", "mis_preledger", "preledger")]
    return sha(b"".join(p.read_bytes() for p in (*names, HERE.parent / "twin/state_weather.py")))


def read_tape(path, load):
    return mis.read_tape(path, load, registrations, authority=ts.timeline)


def append(tape, lane, snapshot, target, now, *, load=load_snapshot):
    """Register a month of one lane. Each row carries the lane's sealed test, which must be in force by then."""
    return mis.append(tape, lane, snapshot, target, now, load=load, regs=registrations, build=build_digest(), day1=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = parser.add_subparsers(dest="cmd", required=True)
    sub.add_parser("keep", help="store a snapshot of the reports and the weather in the repository")
    write = sub.add_parser("record", help="record both protocols for every series of both lanes, with the sealed tests")
    write.add_argument("--target", required=True, help="the month to forecast (YYYY-MM), before its 45th day after")
    write.add_argument("--snapshot", required=True, help="SHA-256 of a snapshot in the capture manifest")
    sub.add_parser("stamp", help="witness every registration that has no DigiCert token yet")
    sub.add_parser("verify", help="replay the forecasts and verify hashes")
    args = parser.parse_args()
    tapes = {lane: pl.ROOT / path for lane, path in TAPES.items()}
    if args.cmd == "keep":
        digest, added = keep()
        print(json.dumps({"snapshot_sha256": digest, "added": added}))
    elif args.cmd == "record":
        clock = functools.partial(dt.datetime.now, dt.timezone.utc)
        added = {lane: append(path, lane, args.snapshot, args.target, clock) for lane, path in tapes.items()}
        print(json.dumps({"added_rows": added, "skill_count": 0}))
    elif args.cmd == "stamp":
        witness = join(_load("witness"))
        print(json.dumps({"added_witnesses": {lane: witness.stamp_tape(path, "digicert")
                                              for lane, path in tapes.items()}}))
    else:
        load = functools.lru_cache(maxsize=16)(load_snapshot)
        rows = {lane: len(read_tape(path, load)) for lane, path in tapes.items()}
        if not all(rows.values()):
            raise Refusal(222, "empty forecast tape")
        print(json.dumps({"verified_rows": rows, "skill_count": 0}))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, TypeError, KeyError, IndexError, ArithmeticError) as exc:
        print(f"wx_preledger: {exc}", file=sys.stderr)
        sys.exit(getattr(exc, "exit_class", 3))
