#!/usr/bin/env python3
"""Settle a registered forecast batch against the first print its registration named (BD-093; plan §44.4).

    python3 -I tools/week1/settle.py show TAPE TARGET [--now UTC] [--replay]
    python3 -I tools/week1/settle.py record TAPE TARGET
    python3 -I tools/week1/settle.py verify [TAPE ...]

`TAPE` is a tape's name, such as rl-con-07-rmx. Every registered pair gets one status; none is dropped:

- `Resolved`: both operands come from the edition that first published the target period.
- `PendingOriginalRelease`: no archived capture holds that edition yet.
- `Missed`: no capture holds it, and tape-ops/misses.jsonl records that its window closed.
- `RetrospectiveEdition`: only a later edition, or a late capture of a page that may have changed, holds the period.
- `ConflictingEditionVersions`: two captured versions of the edition disagree about this series. For PPI, whose rule
  asks for one unambiguous edition, any two versions leave the whole batch open.
- `ValueUnavailable`: the edition prints no positive number for an operand. `printed` shows what it does print.
- `SeriesAbsent`: the edition does not list the series.
- `NotWitnessed`: a registration of the pair has no verified timestamp before its cutoff.
- `AbsenceAtCutoffNotShown`: the archive does not show that the outcome was still unpublished at the cutoff.

The outcome is the registered transform, ln(X[t]/X[base]), rounded half-even to 12 decimals. Each forecast is scored
with its registered quantile score in exact rational arithmetic, and `difference` is the baseline's score less the
candidate's, so a positive number means the candidate did better. One period says nothing about skill: the skill count
is 0 until the lane's registered analysis.

What decides the edition, per publisher:

- BLS PPI: the dated workbook and notice captured on release day (ppi_observations.py).
- Census C30: the workbook whose newest month is the target.
- StatCan: the target month's own release stamp equals the posted release time.
- USGS: the workbook whose newest month is the target. USGS posts no release times, so an archived listing must show
  the report absent at or after the cutoff.
- MSHA: the first hours file captured after the cutoff that holds the facility's row, by the registered rule. The
  file's own date must not precede the cutoff.
- Caltrans: the first capture asked for 45 days or more after the month's end. `printed` shows the price of the middle
  bid and what the registered input says its like cost.

`record` appends the final statuses to archive/forecasts/settlements/TAPE.jsonl with the clock it ran at. `verify`
recomputes each recorded row from the evidence that existed at that clock. `--replay` prints the batch for
`fconc forecast replay`.
"""

import argparse
import datetime as dt
import fcntl
from fractions import Fraction
import io
import json
import os
from pathlib import Path
import re
import sys
import zipfile
from zoneinfo import ZoneInfo

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bids_preledger as bids
import c30_preledger as c30
import capture
import mis_poll
import msha_preledger as msha
import ppi_observations as ppi
import ppi_panel
import statcan_preledger as statcan
import witness

bids.join(witness)
mis = mis_poll.mis
pl = mis.pl
FORECASTS = pl.ROOT / "archive/forecasts"
SCHEMA = "tape-settlement/1"
UTC = dt.timezone.utc
# A pending or retrospective pair may still be settled by a better capture, so neither is ever recorded.
FINAL = {"Resolved", "Missed", "ConflictingEditionVersions", "ValueUnavailable", "SeriesAbsent", "NotWitnessed",
         "AbsenceAtCutoffNotShown"}
PROTOCOLS = {
    "RL-CON-01": (mis.EMPIRICAL, mis.PERSISTENCE), "RL-CON-02": (mis.EMPIRICAL, mis.PERSISTENCE),
    "RL-CON-03": (pl.EMPIRICAL, pl.SEASONAL), "RL-CON-04": (c30.EMPIRICAL, c30.ZERO),
    "RL-CON-07": (statcan.EMPIRICAL, statcan.PERSISTENCE), "RL-CON-08": (msha.EMPIRICAL, msha.PERSISTENCE),
    bids.LANE: (bids.DRIFT, bids.ZERO),
}


def number(text):
    """A positive decimal as printed, or None for a withheld, blank, zero or non-numeric cell."""
    value = mis._value(text) if isinstance(text, str) else None
    return value if value is not None and value > 0 else None


# --- one reader per publisher -----------------------------------------------------------------------------------------
# Each takes an edition's bytes and returns {series: (cells at the target, cells at the base)}, where the cells are the
# printed texts whose sum is the operand. A series without a row is left out.


def mis_texts(book, prefix):
    """{row label: {month index: printed cell}} over a table's pages."""
    out = {}
    for name in sorted(n for n in book if re.fullmatch(prefix + r"P[0-9]+", n)):
        year = int(book[name][2][1])
        columns = [(i, year * 12 + mis.MONTHS.index(h)) for i, h in enumerate(book[name][3]) if h in mis.MONTHS]
        for row in book[name][4:]:
            label = row[0] if row else ""
            cells = {t: row[i] if i < len(row) else "" for i, t in columns}
            if label and any(cells.values()) and not mis.SKIP.match(label):
                if out.setdefault(label, {}).keys() & cells.keys():
                    raise ValueError(f"{name}: {label} repeats a month")
                out[label].update(cells)
    return out


def read_mis(raw, lane, target, series):
    book, t = mis.sheets(raw), pl.month(target)
    tables = {prefix: mis_texts(book, prefix) for _, prefixes in mis.LANES[lane] for prefix in prefixes}
    parts = dict(mis.LANES[lane])
    out = {}
    for name in series:
        tag, label = name.split(":", 1)
        rows = [tables[prefix].get(label) for prefix in parts[tag]]
        if None not in rows:
            out[name] = tuple([r.get(m, "") for r in rows] for m in (t, t - 12))
    return out


def read_c30(raw, target, series):
    rows, t = mis.sheets(raw)["Table1"], pl.month(target)
    head = next(r for r in rows if r and r[0] == "Type of Construction")
    columns = {}
    for i, cell in enumerate(head[1:], 1):
        m = re.fullmatch(r"(" + "|".join(c30.MONTHS) + r")\s+([0-9]{4})", cell)
        if m:
            # The month a year earlier appears again among the percent changes: keep the first column.
            columns.setdefault(int(m[2]) * 12 + c30.MONTHS.index(m[1]), i)
    wanted = {(section, label): sid for sid, section, label in c30.SERIES if sid in series}
    section, out = None, {}
    for r in rows:
        section = c30.SECTIONS.get(r[0] if r else "", section)
        sid = wanted.get((section, r[0])) if r else None
        if sid is not None:
            if sid in out:
                raise ValueError(f"{sid} appears twice")
            out[sid] = tuple([r[columns[m]] if m in columns and columns[m] < len(r) else ""] for m in (t, t - 1))
    return out


def statcan_points(raw, source):
    """{series: {month index: the point}} for one StatCan table."""
    out = {}
    for item in statcan.parse(raw):
        obj = item["object"]
        if item.get("status") == "SUCCESS" and obj["vectorId"] in statcan.TABLES[source][2]:
            coordinate, sid = statcan.TABLES[source][2][obj["vectorId"]]
            if obj["coordinate"] != coordinate or sid in out:
                raise ValueError(f"vector {obj['vectorId']}: unexpected coordinate or repeated")
            out[sid] = {pl.month(p["refPer"][:7]): p for p in obj["vectorDataPoint"]}
    return out


def statcan_stamp(point):
    """A point's own release time; StatCan stamps it in Ottawa's clock."""
    return dt.datetime.strptime(point["releaseTime"], "%Y-%m-%dT%H:%M").replace(tzinfo=ZoneInfo("America/Toronto"))


def statcan_cell(point):
    if point is None:
        return ""
    if point["value"] is None or point["statusCode"] not in statcan.USABLE or point["securityLevelCode"] != 0:
        return f"status {point['statusCode']}, security level {point['securityLevelCode']}, value {point['value']}"
    return str(point["value"])


def read_msha(raw, target, series):
    """The registered facilities' subunit-30 hours at the target quarter and the one four quarters before."""
    want = {name.rsplit(":", 1)[1].encode(): name for name in series}
    q, out = msha.quarter(target), {}
    with zipfile.ZipFile(io.BytesIO(raw)) as z, z.open("MinesProdQuarterly.txt") as f:
        if f.readline().rstrip(b"\r\n") != msha.COLUMNS:
            raise ValueError("unexpected ProdQ header")
        for line in f:
            if line[1:8] not in want:
                continue
            parts = line.rstrip(b"\r\n").split(b"|")
            when = int(parts[5]) * 4 + int(parts[6]) - 1
            if parts[3] == msha.MILL and when in (q, q - 4):
                cells = out.setdefault(want[line[1:8]], {})
                if when in cells:
                    raise ValueError(f"{line[1:8].decode()}: two rows for {msha.label(when)}")
                cells[when] = msha.unquote(parts[10])
    return {name: ([cells[q]], [cells.get(q - 4, "")]) for name, cells in out.items() if q in cells}


# --- the evidence -----------------------------------------------------------------------------------------------------


def edition(row, cells, published, basis):
    return {"snapshot_sha256": row["sha256"], "captured_at": pl.stamp(pl.instant(row["captured_at"])),
            "published_at": published, "published_at_basis": basis, "cells": cells}


def captures(manifest, now, source, suffix=""):
    """The timestamped successful captures of a source that existed at `now`, oldest first."""
    rows = [r for r in msha.manifest_rows(manifest) if r.get("schema") == capture.SCHEMA
            and r.get("source_id") == source and r.get("fetch_outcome") == "Records"
            and r.get("captured_unix_us") is not None and str(r.get("path") or "").endswith(suffix)
            and pl.instant(r["captured_at"]) <= now]
    for r in rows:
        if r["captured_unix_us"] != ppi_panel._micros(r["captured_at"]):
            raise ValueError("inconsistent capture timestamps")
    return sorted(rows, key=lambda r: (r["captured_unix_us"], r["sha256"]))


def editions(lane, target, series, release, cut, inputs, *, root, manifest, now):
    """(eligible editions, whether only a later edition holds the target, a refusal that applies to every series)."""
    found, later = [], False
    if lane == bids.LANE:
        return bids.editions(target, series, inputs, root=root, manifest=manifest, now=now), False, None
    if lane == "RL-CON-03":
        rows = [r for r in captures(manifest, now, ppi.SOURCE) if r.get("lane") == lane]
        evidence, _ = ppi.original_edition(rows, target, release)
        refusal = None
        if evidence["status"] == "ConflictingEditionVersions":
            books, refusal = evidence["workbooks"], evidence["status"]
        elif evidence["status"] == "VerifiedEdition":
            books = [evidence["workbook"]]
        else:
            return [], evidence["status"] == "RetrospectiveEdition" or bool(evidence["excluded"]), None
        for book in books:
            cells = {s: ([v["index"] or ""], [v["previous_index"] or ""]) for s, v in book["series"].items()}
            found.append(edition({"sha256": book["snapshot_sha256"], "captured_at": book["captured_at"]}, cells,
                                 pl.stamp(release), "posted release time"))
        return found, False, refusal
    elif lane == "RL-CON-04":
        for r in captures(manifest, now, c30.SOURCE, "release.xlsx"):
            raw = msha.stored_bytes(r, root)
            latest = newest_c30(raw)
            later |= latest > pl.month(target)
            if latest == pl.month(target):
                if pl.instant(r["captured_at"]) < release:
                    raise ValueError("the edition was captured before its posted release")
                found.append(edition(r, read_c30(raw, target, series), pl.stamp(release), "posted release time"))
    elif lane == "RL-CON-07":
        source = "CA-02" if series[0].startswith("RMX") else "CA-10"
        t = pl.month(target)
        for r in captures(manifest, now, source):
            points = statcan_points(msha.stored_bytes(r, root), source)
            held = {s: p for s, p in points.items() if s in series and t in p}
            stamps = {statcan_stamp(p[t]) for p in held.values()}
            if not stamps:
                continue
            if stamps != {release}:
                if min(stamps) < release:
                    raise ValueError("StatCan stamps the target month before its posted release")
                later = True
                continue
            if any(t - 12 in p and statcan_stamp(p[t - 12]) > release for p in held.values()):
                later = True
                continue
            cells = {s: ([statcan_cell(p.get(t))], [statcan_cell(p.get(t - 12))]) for s, p in held.items()}
            found.append(edition(r, cells, pl.stamp(release), "the release stamp StatCan puts on the month"))
    elif lane in mis.LANES:
        for r in captures(manifest, now, mis.SOURCE, ".xlsx"):
            raw = msha.stored_bytes(r, root)
            latest = mis.histories(raw, lane)[0]
            later |= latest > pl.month(target)
            if latest == pl.month(target):
                found.append(edition(r, read_mis(raw, lane, target, series), None, "the last listing that lacked it"))
        if found:
            polls = [p for p in mis_poll.observations(manifest) if pl.instant(p["captured_at"]) <= now]
            absent, _ = mis_poll.bounds(polls, target)
            bound = pl.instant(absent["absence_bound_at"]) if absent else None
            if bound is None or bound < cut:
                return found, later, "AbsenceAtCutoffNotShown"
            for e in found:
                e["published_at"] = pl.stamp(bound)
    else:
        for r in captures(manifest, now, msha.SOURCE, ".zip"):
            if pl.instant(r["captured_at"]) < cut:
                continue
            cells = read_msha(msha.stored_bytes(r, root), target, series)
            if cells:
                modified = capture.refresh_time(r.get("last_modified"))
                found.append(edition(r, cells, modified, "the file's Last-Modified date"))
                if set(cells) == set(series):
                    break  # each facility takes the first file that holds its row
    return found, later, None


def newest_c30(raw):
    head = next(r for r in mis.sheets(raw)["Table1"] if r and r[0] == "Type of Construction")
    m = re.fullmatch(r"(" + "|".join(c30.MONTHS) + r")\s+([0-9]{4})", head[1])
    if not m:
        raise ValueError("Table1 does not open with a month")
    return int(m[2]) * 12 + c30.MONTHS.index(m[1])


# --- settling ---------------------------------------------------------------------------------------------------------


def total(cells):
    values = [number(c) for c in cells]
    return None if None in values else sum(values)


def settle_series(lane, name, found, later, refusal, missed, cut):
    """(status, the edition used, printed operands, outcome) of one registered series."""
    holding = [e for e in found if name in e["cells"]]
    if not found:
        return ("RetrospectiveEdition" if later else "Missed" if missed else "PendingOriginalRelease"), None, None, None
    if not holding:
        # MSHA lists only the operators that have filed, so a missing row may still arrive.
        return ("PendingOriginalRelease" if lane == "RL-CON-08" else "SeriesAbsent"), found[0], None, None
    first = holding[0]
    printed = first["cells"][name]
    if refusal:
        return refusal, first, printed, None
    if lane != "RL-CON-08" and any(e["cells"][name] != printed for e in holding[1:]):
        return "ConflictingEditionVersions", first, printed, None
    now, base = total(printed[0]), total(printed[1])
    if now is None or base is None:
        return "ValueUnavailable", first, printed, None
    if first["published_at"] is None or pl.instant(first["published_at"]) < cut:
        return "AbsenceAtCutoffNotShown", first, printed, None
    return "Resolved", first, printed, ppi.change(format(now, "f"), format(base, "f"))


def batch(tape, target, *, forecasts=FORECASTS, rows=None, states=None):
    """A target's registrations, their witness states and the lane's panel design."""
    path = forecasts / f"{tape}.jsonl"
    if rows is None:
        rows = witness.tape_rows(path)
        states = witness.status(path, rows=rows)
    selected = [r for r in rows.values() if r["registration"]["target_period"] == target]
    if not selected:
        raise ValueError(f"{tape} registers nothing for {target}")
    lane = selected[0]["registration"]["lane"]
    source = {"RL-CON-03": ppi_panel.PPI.source, "RL-CON-04": c30.SOURCE, "RL-CON-08": msha.SOURCE,
              bids.LANE: bids.SOURCE,
              "RL-CON-07": "CA-02" if tape.endswith("rmx") else "CA-10"}.get(lane, mis.SOURCE)
    names = {r["registration"]["series"] for r in selected}
    series = tuple(s for s in pl.SERIES if s in names) if lane == "RL-CON-03" else tuple(sorted(names))
    return selected, states, ppi_panel.Design(lane, *PROTOCOLS[lane], series, source)


def settle(tape, target, now, *, root=pl.ROOT, manifest=pl.MANIFEST, forecasts=FORECASTS, rows=None, states=None):
    """Every registered pair of one target, settled on the evidence that existed at `now`."""
    selected, states, design = batch(tape, target, forecasts=forecasts, rows=rows, states=states)
    panel = ppi_panel.build_panel(selected, {}, design)
    registration = selected[0]["registration"]
    cut = pl.instant(registration["information_cutoff"])
    release = pl.instant(registration["posted_release_at"]) if registration["posted_release_at"] else None
    found, later, refusal = editions(design.lane, target, design.series, release, cut,
                                     registration["input_snapshot_sha256"], root=root, manifest=manifest, now=now)
    log = forecasts / "tape-ops/misses.jsonl"
    missed = log.is_file() and any(
        (m["tape"], m["act"], m["target"]) == (tape, "capture", target) and pl.instant(m["recorded_at"]) <= now
        for m in map(pl.parse_json, log.read_bytes().splitlines()))
    out, outcomes = [], {}
    for name, pair in zip(design.series, panel["pairs"], strict=True):
        status, used, printed, outcome = settle_series(design.lane, name, found, later, refusal, missed, cut)
        hashes = {role: pair[role]["registration_sha256"] for role in ("candidate", "baseline")}
        if any(states[h][0] != "Witnessed" for h in hashes.values()):
            status, outcome = "NotWitnessed", None
        row = {"schema": SCHEMA, "tape": tape, "lane": design.lane, "target_period": target, "series": name,
               "candidate_sha256": hashes["candidate"], "baseline_sha256": hashes["baseline"], "status": status,
               "printed": {"target": printed[0], "base": printed[1]} if printed else None, "outcome": outcome,
               "snapshot_sha256": None, "captured_at": None, "published_at": None, "published_at_basis": None,
               "candidate_score": None, "baseline_score": None, "difference": None, "settled_at": pl.stamp(now)}
        if used:
            row.update({k: used[k] for k in ("snapshot_sha256", "captured_at", "published_at", "published_at_basis")})
        if status == "Resolved":
            scores = {role: ppi.pinball_loss(pair[role]["quantiles"], outcome) for role in ("candidate", "baseline")}
            gain = fraction(scores["baseline"]) - fraction(scores["candidate"])
            row.update({"candidate_score": scores["candidate"], "baseline_score": scores["baseline"],
                        "difference": {"numerator": str(gain.numerator), "denominator": str(gain.denominator)}})
            outcomes[name] = {"status": "Resolved", "snapshot_sha256": used["snapshot_sha256"], "outcome": outcome,
                              "published_at_us": str(ppi_panel._micros(used["published_at"])),
                              "captured_at_us": str(ppi_panel._micros(used["captured_at"]))}
        out.append(row)
    if 2 * len(out) != len(selected):
        raise ValueError(f"{tape} {target}: {len(selected)} registrations but {len(out)} settled pairs")
    return out, ppi_panel.build_panel(selected, outcomes, design)


def fraction(value):
    return Fraction(int(value["numerator"]), int(value["denominator"]))


def summary(tape, target, rows):
    counts = {}
    for r in rows:
        counts[r["status"]] = counts.get(r["status"], 0) + 1
    resolved = [r for r in rows if r["status"] == "Resolved"]
    mean = sum(fraction(r["difference"]) for r in resolved) / len(resolved) if resolved else None
    return {"tape": tape, "target_period": target, "registered_pairs": str(len(rows)),
            "statuses": {k: str(v) for k, v in sorted(counts.items())},
            "candidate_better": str(sum(fraction(r["difference"]) > 0 for r in resolved)),
            "baseline_better": str(sum(fraction(r["difference"]) < 0 for r in resolved)),
            "mean_difference": {"numerator": str(mean.numerator), "denominator": str(mean.denominator)}
            if resolved else None,
            "skill_count": "0", "pairs": rows}


# --- the settlement log -----------------------------------------------------------------------------------------------


def key(row):
    return row["tape"], row["target_period"], row["series"]


def read_log(path):
    out = {}
    if path.is_file():
        for n, line in enumerate(path.read_bytes().splitlines(), 1):
            row = pl.parse_json(line)
            if row.get("schema") != SCHEMA or row["status"] not in FINAL or pl.canonical(row) != line:
                raise ValueError(f"{path.name} line {n}: not a canonical final {SCHEMA} row")
            if key(row) in out:
                raise ValueError(f"{path.name} line {n}: {' '.join(key(row))} is settled twice")
            out[key(row)] = row
    return out


def record(tape, target, now, *, forecasts=FORECASTS, **where):
    """Append the target's final rows that are not recorded yet."""
    rows, _ = settle(tape, target, now, forecasts=forecasts, **where)
    path = forecasts / "settlements" / f"{tape}.jsonl"
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("a+b") as out:
        fcntl.flock(out, fcntl.LOCK_EX)
        known = read_log(path)
        new = [r for r in rows if r["status"] in FINAL and key(r) not in known]
        out.write(b"".join(pl.canonical(r) + b"\n" for r in new))
        out.flush()
        os.fsync(out.fileno())
    return len(new), len(rows) - len(new) - sum(key(r) in known for r in rows)


def verify(tape, *, forecasts=FORECASTS, **where):
    """Recompute every recorded row from the evidence that existed when it was recorded."""
    known = read_log(forecasts / "settlements" / f"{tape}.jsonl")
    if any(k[0] != tape for k in known):
        raise ValueError(f"{tape}: a row belongs to another tape")
    for target, at in sorted({(r["target_period"], r["settled_at"]) for r in known.values()}):
        again = {key(r): r for r in settle(tape, target, pl.instant(at), forecasts=forecasts, **where)[0]}
        for k, row in known.items():
            if (row["target_period"], row["settled_at"]) == (target, at) and again.get(k) != row:
                raise pl.Refusal(222, f"{' '.join(k)} does not recompute from the archive")
    return len(known)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = parser.add_subparsers(dest="cmd", required=True)
    show = sub.add_parser("show", help="settle one target and print it")
    write = sub.add_parser("record", help="append the target's final rows to the settlement log")
    for p in (show, write):
        p.add_argument("tape")
        p.add_argument("target")
    show.add_argument("--now", help="ignore evidence later than this UTC clock")
    show.add_argument("--replay", action="store_true", help="print the batch for `fconc forecast replay`")
    check = sub.add_parser("verify", help="recompute every recorded settlement")
    check.add_argument("tape", nargs="*")
    args = parser.parse_args(argv)
    if args.cmd == "verify":
        tapes = args.tape or sorted(p.stem for p in (FORECASTS / "settlements").glob("*.jsonl"))
        print(json.dumps({"verified_rows": {t: str(verify(t)) for t in tapes}}))
        return
    now = pl.instant(args.now) if args.cmd == "show" and args.now else dt.datetime.now(UTC)
    if args.cmd == "record":
        added, waiting = record(args.tape, args.target, now)
        print(json.dumps({"added_rows": str(added), "still_pending": str(waiting)}))
        return
    rows, panel = settle(args.tape, args.target, now)
    print(json.dumps(panel if args.replay else summary(args.tape, args.target, rows), sort_keys=True))


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, TypeError, KeyError, ArithmeticError, zipfile.BadZipFile) as err:
        print(f"settle: {err}", file=sys.stderr)
        sys.exit(getattr(err, "exit_class", 3))
