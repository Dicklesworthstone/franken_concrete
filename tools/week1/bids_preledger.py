#!/usr/bin/env python3
"""Write and verify the RL-CON-BID-01 forecast tape from Caltrans's winning bids (plan §33.9, §44.17; BD-106).

    python3 -I tools/week1/bids_preledger.py fetch FOLDER --target 2027-02      about 60 requests in 4 minutes
    python3 -I tools/week1/bids_preledger.py keep FOLDER                        store the rows, print their SHA-256
    python3 -I tools/week1/bids_preledger.py record --target 2027-02 --snapshot SHA TAPE
    python3 -I tools/week1/bids_preledger.py stamp TAPE                         timestamp it before the month begins
    python3 -I tools/week1/bids_preledger.py verify TAPE

TAPE is archive/forecasts/rl-con-bid-01.jsonl. One capture a month does both jobs: it holds the outcome of a month
that ended 45 days ago, and the input for the next month.

The lane forecasts how the price of concrete in place moves, like for like. Each winning bid is compared with what
Caltrans paid for the same item in jobs of about the same size: the middle price of the 9 bids nearest in quantity,
among those opened in the 12 months that end one month before the target month begins. An item needs 5 such bids. The
outcome of a group of items in month t is the logarithm of the middle one of those ratios, when at least 3 bids have
one. The comparison prices always come from the registered input, so they are fixed before the month begins.

Two protocols per group, each a middle and an equal distance to either side, at levels 0.1, 0.5 and 0.9:
- `bids-null0-usual-miss-v1`, the baseline: no change. The price is last year's for a job of that size, and the
  distance is the 16th smallest of the group's 19 latest misses;
- `bids-half-drift-6m-v1`, the candidate: half the mean outcome of all groups in the 6 latest months, with the 16th
  smallest of the 19 misses that this rule would have made.
A new miss falls below the 16th of 19 in 16 of 20 cases when misses are alike, which is what the levels promise.

On the 1,077 group months from 2004 to November 2026 the ranges held 79% of the outcomes. The candidate's loss was
1.2% below the baseline's, 1.9 standard errors, and it was the best of eight rules tried on those same months. So the
tape, and not that history, is the test. Against a bare point at zero both would have won by a third, only because
they state a range.

A group without 19 outcomes in the 48 months before is not registered. The cutoff is the start of the target month
(UTC), before any of its bids is opened. The outcome is read from the first capture asked for 45 days or more after
the month's end, because Caltrans posts openings about two weeks late. Rows are Unwitnessed or Late, and the skill
count is 0. January 2027 was registered before the lane had a test. Every later row carries the test that
bids_testspec.py sealed. The tape engine (replay, complete batches, atomic append) is mis_preledger.py's.

A snapshot holds the pages' addresses, times and digests and the text of every row. The pages themselves are not
kept: each holds a person's e-mail address.
"""

import argparse
import collections
import datetime as dt
from decimal import Decimal, localcontext, ROUND_HALF_EVEN
import functools
import importlib.util
import json
import os
from pathlib import Path
import sys
import tempfile
from zoneinfo import ZoneInfo

HERE = Path(__file__).resolve().parent


def _load(name, folder=HERE):
    spec = importlib.util.spec_from_file_location(name, folder / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    sys.modules.setdefault(name, module)
    spec.loader.exec_module(module)
    return module


msha = _load("msha_preledger")
bt = _load("bids_table", HERE.parent / "twin")
ts = _load("bids_testspec")
mis = msha.mis
pl = mis.pl
Refusal, sha, canonical, instant, stamp, month = pl.Refusal, pl.sha, pl.canonical, pl.instant, pl.stamp, pl.month

LANE, SOURCE = "RL-CON-BID-01", "DOT-CA-BIDS"
# mis_preledger.py looks both up when it binds a row to its lane's sealed test. RL-CON-08, which shares this copy of
# it, has no test to bind.
mis.LANES, pl.day1_timeline = {**mis.LANES, LANE: ()}, ts.timeline
DRIFT = "bids-half-drift-6m-v1"
ZERO = "bids-null0-usual-miss-v1"
SCHEMA = "bid-snapshot/1"
NEAR, NEEDED, MIDDLE_OF = 9, 5, 3
YEAR, RECENT, MISSES, BACK = 12, 6, 19, 48
COVER = 16  # of the 19 misses in order; a new one falls below it with probability 16/20
# The newest month a forecast uses is t-2. The oldest holds prices compared with, for the drift before the first miss.
REACH = 2 + (BACK - 1) + 2 + (RECENT - 1) + 2 + (YEAR - 1)
WAIT = dt.timedelta(days=45)
CALIFORNIA = ZoneInfo("America/Los_Angeles")
FILTER = ("rows of the awarded bids on Caltrans's concrete items, as the text of their cells; the pages are not "
          "kept, because each holds an e-mail address")
Ratio = collections.namedtuple("Ratio", "value opened contract price like")


def start(m):
    return dt.datetime(m // 12, m % 12 + 1, 1, tzinfo=dt.timezone.utc)


def cutoff(target):
    """The start of the target month: none of its bids has been opened."""
    return start(month(target))


def readable_from(target):
    """45 days after the target month ends. A capture asked for from then on settles the month."""
    return start(month(target) + 1) + WAIT


# --- snapshots ------------------------------------------------------------------------------------------------------


def encode(pages, rows):
    """One file: the pages, then every row on its own line."""
    said = [json.dumps(p, sort_keys=True, separators=(",", ":")) for p in pages]
    texts = [json.dumps(r, separators=(",", ":")) for r in rows]
    return (f'{{"schema":"{SCHEMA}",\n"pages":[\n' + ",\n".join(said) + '],\n"rows":[\n' + ",\n".join(texts)
            + "]}\n").encode("ascii")


def times(pages):
    return [instant(page["captured_at"]) for page in pages]


def read(raw):
    """(pages, bids in cubic yards) of a snapshot, checked as strictly as the table's own extract."""
    book = pl.parse_json(raw)
    if set(book) != {"schema", "pages", "rows"} or book["schema"] != SCHEMA:
        raise ValueError(f"not a {SCHEMA}")
    if encode(book["pages"], book["rows"]) != raw or any(len(r) != len(bt.COLUMNS) for r in book["rows"]):
        raise ValueError("snapshot is not in its canonical form")
    bids, pages, _ = bt.checked(book["pages"], [dict(zip(bt.COLUMNS, r)) for r in book["rows"]])
    asked = collections.defaultdict(list)
    for page in pages:
        first, last = map(int, page["page"].partition("_")[2].split("-"))
        asked[page["page"][:6]] += range(first, last + 1)
    spans = {(min(got), max(got)) for got in asked.values()}
    if len(spans) != 1 or any(sorted(got) != list(range(min(got), max(got) + 1)) for got in asked.values()):
        raise ValueError("the pages do not ask for the same years of every item, once")
    return pages, bids, spans.pop()


def rows_of(manifest):
    return [r for r in msha.manifest_rows(manifest) if r.get("schema") == msha.DERIVED and r.get("lane") == LANE
            and r.get("source_id") == SOURCE]


@functools.lru_cache(maxsize=16)
def opened_file(path, size, digest):
    raw = path.read_bytes()
    if len(raw) != size or sha(raw) != digest:
        raise Refusal(222, "capture bytes differ from manifest")
    return read(raw)


def stored(row, root):
    path = (root / row["path"]).resolve()
    if row.get("store") != "repo" or not path.is_relative_to(root.resolve()):
        raise ValueError("snapshot path outside capture repository")
    return opened_file(path, row["bytes"], row["sha256"])


def load_snapshot(digest, *, root=pl.ROOT, manifest=pl.MANIFEST):
    """(when its last page was asked for, (bids, the years asked for)) of a snapshot in the manifest."""
    if not isinstance(digest, str) or not pl.DIGEST.fullmatch(digest):
        raise ValueError("expected lowercase SHA-256 of a bid snapshot")
    row = next((r for r in rows_of(manifest) if r["sha256"] == digest), None)
    if row is None:
        raise Refusal(272, f"no {LANE} snapshot for digest")
    pages, bids, years = stored(row, root)
    return max(times(pages)), (bids, years)


def keep(folder, **where):
    """Store the rows of the pages in `folder`."""
    kept = bt.extract(folder)
    return publish(json.loads(kept["pages.json"]),
                   [list(r.values()) for r in bt.table_rows(kept["rows.csv"].decode())], **where)


def publish(pages, rows, *, root=pl.ROOT, manifest=pl.MANIFEST, now=None):
    """Store a snapshot under archive/first-print and record it once in the manifest."""
    raw = encode(pages, rows)
    read(raw)
    digest = sha(raw)
    if any(r["sha256"] == digest for r in rows_of(manifest)):
        return digest, False
    day = max(times(pages)).date().isoformat()
    path = Path("archive/first-print", day, SOURCE, digest, "bids.json")
    (root / path).parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=(root / path).parent) as tmp:
        tmp.write(raw)
        tmp.flush()
        os.fsync(tmp.fileno())
        os.link(tmp.name, root / path)  # refuses to replace an existing file
    when = (now or (lambda: dt.datetime.now(dt.timezone.utc)))()
    msha.append_row(manifest, {
        "schema": msha.DERIVED, "source_id": SOURCE, "lane": LANE, "tier": "T1",
        "licence": "California: public domain unless marked otherwise; cite publisher",
        "derived_from": {SOURCE: sha("\n".join(p["sha256"] for p in pages).encode())}, "filter": FILTER,
        "derived_at": stamp(when), "bytes": len(raw), "sha256": digest, "store": "repo", "path": str(path)})
    return digest, True


# --- the outcome ----------------------------------------------------------------------------------------------------


def by_item(bids):
    """{(item, month index): its bids}. Bids for no quantity cannot be compared by size."""
    out = collections.defaultdict(list)
    for b in bids:
        if b["yards"] > 0:
            out[b["code"], month(b["date"][:7])].append(b)
    return out


def middle(values):
    """The middle one of a sorted list; of two middle ones, the lower."""
    return values[(len(values) + 1) // 2 - 1]


def like(bid, known):
    """What was paid for the same item in jobs of about this size, or None with fewer than NEEDED bids to go by."""
    if len(known) < NEEDED:
        return None
    size = bid["yards"]
    near = sorted(known, key=lambda b: (max(b["yards"] / size, size / b["yards"]), b["date"], b["contract"],
                                        b["price"], b["yards"]))[:NEAR]
    return middle(sorted(b["price"] for b in near))


def outcome(group, m, opened, known):
    """The middle ratio of the group's bids opened in month `m` to their like, or None with too few.

    `opened` holds the month's bids. `known` holds the bids to compare with, of which only those opened in the 12
    months m-13 to m-2 are used. Both are by_item() of a snapshot."""
    ratios = []
    for (code, at), bids in opened.items():
        if at != m or bids[0]["group"] != group:
            continue
        year = [b for back in range(2, 2 + YEAR) for b in known.get((code, m - back), ())]
        for b in bids:
            price = like(b, year)
            if price is not None:
                ratios.append(Ratio(b["price"] / price, b["date"], b["contract"], b["price"], price))
    return middle(sorted(ratios)) if len(ratios) >= MIDDLE_OF else None


def histories(bids, t):
    """{group: {month index: ln of its outcome}} for every month that a forecast of month `t` looks at."""
    known, out = by_item(bids), {}
    for group in dict.fromkeys(bt.CHAPTERS.values()):
        found = ((m, outcome(group, m, known, known)) for m in range(t - 1 - BACK - 1 - RECENT, t - 1))
        out[group] = {m: ln(got.value) for m, got in found if got is not None}
    return out


def ln(ratio):
    """The natural logarithm of an exact ratio, to 50 digits."""
    with localcontext() as ctx:
        ctx.prec, ctx.rounding = 50, ROUND_HALF_EVEN
        return (Decimal(ratio.numerator) / Decimal(ratio.denominator)).ln()


def text(value):
    """Half even to 12 decimals, as the settlement writes an outcome."""
    value = value.quantize(Decimal("0.000000000001"), rounding=ROUND_HALF_EVEN)
    return format(value.normalize(), "f") if value else "0"


def half_drift(outcomes, m):
    """Half the mean outcome of all groups in the 6 months m-7 to m-2; none with fewer than 3 outcomes."""
    recent = [by_month[at] for by_month in outcomes.values() for at in range(m - 1 - RECENT, m - 1) if at in by_month]
    return sum(recent) / (2 * len(recent)) if len(recent) >= MIDDLE_OF else Decimal(0)


def predictions(outcomes, t):
    """{group: {protocol: its three quantiles}} for each group with enough past outcomes."""
    out = {}
    with localcontext() as ctx:
        ctx.prec, ctx.rounding = 50, ROUND_HALF_EVEN
        for group, by_month in outcomes.items():
            past = [m for m in range(t - 1 - BACK, t - 1) if m in by_month][-MISSES:]
            if len(past) < MISSES:
                continue
            out[group] = {}
            for protocol, centre in ((DRIFT, functools.partial(half_drift, outcomes)), (ZERO, lambda m: Decimal(0))):
                miss = sorted(abs(by_month[m] - centre(m)) for m in past)[COVER - 1]
                out[group][protocol] = [text(centre(t) + k * miss) for k in (-1, 0, 1)]
    return out


# --- the tape -------------------------------------------------------------------------------------------------------


def registrations(lane, snapshot, target, recorded, build, load):
    if lane != LANE:
        raise ValueError(f"unknown lane {lane!r}")
    t = month(target)
    captured, (bids, (first, last)) = load(snapshot)
    if first > (t - REACH) // 12 or start(t - 1) > captured or last < (t - 1) // 12:
        raise ValueError("the snapshot must be asked for in the month before the target, for every year it needs")
    cut = cutoff(target)
    if captured > recorded or captured >= cut:
        raise ValueError("input unavailable at registration or cutoff")
    if not isinstance(build, str) or not pl.DIGEST.fullmatch(build):
        raise ValueError("invalid build digest")
    series = predictions(histories(bids, t), t)
    if not series:
        raise ValueError("no group qualified")
    rows = []
    for key in sorted(series):
        for protocol, qs in series[key].items():
            p = {
                "schema": "FMT-PRELEDGER-1", "lane": lane, "target_period": target, "series": f"Caltrans:{key}",
                "measurand": "ln of the middle ratio of a winning unit price to its like", "unit": "1",
                "basis": "Caltrans-awarded-bids-concrete-in-place-USD-per-cubic-yard",
                "resolution": "awarded bids opened in month t, from the first capture whose pages were all asked for "
                              "45 days or more after the month's end; each price over the middle price of the 9 bids "
                              "nearest in quantity on the same item, opened in months t-13 to t-2 of the registered "
                              "snapshot, at least 5; the middle ratio, the lower of two, of at least 3",
                "world": "Shadow", "input_origin": "ObservedPublic", "forecaster": "week1-bids-script",
                "learning_protocol": protocol, "build_sha256": build,
                "input_snapshot_sha256": snapshot, "input_captured_at": stamp(captured),
                "posted_release_at": None, "cutoff_rule": "M+0d", "information_cutoff": stamp(cut),
                "recorded_at": stamp(recorded), "score": "QuantileScore",
                "quantiles": [{"level": q, "value": v, "weight": "1"} for q, v in zip(pl.LEVELS, qs)],
                "size_receipt": None, "witness_token": None,
                "counted": "Late" if recorded >= cut else "Unwitnessed",
            }
            rows.append({"registration": p, "sha256": sha(canonical(p))})
    return rows


def dollars(price):
    """An exact price as decimal text; every bid since 2013 is in dollars and cents per cubic yard."""
    cents = price * 100
    if cents.denominator != 1:
        raise ValueError(f"{price} is not a price in cents")
    return format(Decimal(cents.numerator).scaleb(-2), "f")


def editions(target, series, snapshot, *, root, manifest, now):
    """The capture that settles a month, as settle.py's list of editions: empty while there is none.

    `snapshot` is the registered input, whose bids give the prices to compare with."""
    t = month(target)
    found = []
    for row in rows_of(manifest):
        if instant(row["derived_at"]) <= now:
            pages, bids, (first, last) = stored(row, root)
            asked = times(pages)
            if readable_from(target) <= min(asked) and max(asked) <= now and first <= t // 12 <= last:
                found.append((max(asked), row["sha256"], bids))
    if not found:
        return []
    captured, digest, bids = min(found, key=lambda f: f[:2])
    opened = by_item(bids)
    known = by_item(load_snapshot(snapshot, root=root, manifest=manifest)[1][0])
    cells, days = {}, [b["date"] for (_, m), some in opened.items() if m == t for b in some]
    for name in series:
        got = outcome(name.partition(":")[2], t, opened, known)
        cells[name] = ([dollars(got.price)], [dollars(got.like)]) if got else ([""], [""])
    first = dt.datetime.fromisoformat(min(days)).replace(tzinfo=CALIFORNIA) if days else None
    return [{"snapshot_sha256": digest, "captured_at": stamp(captured),
             "published_at": stamp(first) if first else None,
             "published_at_basis": "the first day of the month on which bids were opened", "cells": cells}]


def join(witness):
    """Let a witness module read this lane's tape and its sealed test.

    witness.py's bytes are part of the primary lanes' version digest, so a new lane in its table would look like a new
    forecaster on RL-CON-01, 02 and 03."""
    witness.READERS.setdefault(LANE, Path(__file__).name)
    return ts.join(witness)


def build_digest():
    """SHA-256 over this script and the ones it uses."""
    names = [HERE / f"{n}.py" for n in ("bids_preledger", "msha_preledger", "mis_preledger", "preledger")]
    twin = [HERE.parent / "twin" / f"{n}.py" for n in ("bids_table", "market_table", "plant_table")]
    return sha(b"".join(p.read_bytes() for p in names + twin))


def read_tape(path, load):
    return mis.read_tape(path, load, registrations, authority=ts.timeline)


def append(tape, snapshot, target, now, *, load=load_snapshot, day1=True):
    """Register a month. With `day1`, each row carries the lane's sealed test, which must be in force by then."""
    return mis.append(tape, LANE, snapshot, target, now, load=load, regs=registrations, build=build_digest(),
                      day1=day1)


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = parser.add_subparsers(dest="cmd", required=True)
    ask = sub.add_parser("fetch", help="ask Caltrans for the pages that a target month needs")
    ask.add_argument("--target", required=True, help="the month to forecast next (YYYY-MM)")
    ask.add_argument("folder", type=Path, help="a new folder for the pages")
    store = sub.add_parser("keep", help="store the rows of fetched pages as a snapshot")
    store.add_argument("folder", type=Path)
    write = sub.add_parser("record", help="record two forecast protocols for every qualifying group, with the sealed test")
    write.add_argument("--target", required=True, help="the month after the snapshot was asked for (YYYY-MM)")
    write.add_argument("--snapshot", required=True, help="SHA-256 of a snapshot in the capture manifest")
    write.add_argument("tape", type=Path)
    for name, said in (("stamp", "witness every registration that has no DigiCert token yet"),
                       ("verify", "replay forecasts and verify hashes")):
        sub.add_parser(name, help=said).add_argument("tape", type=Path)
    args = parser.parse_args()
    if args.cmd == "fetch":
        t = month(args.target)
        bt.fetch(args.folder, (t - REACH) // 12, (t - 1) // 12)
    elif args.cmd == "keep":
        digest, added = keep(args.folder)
        print(json.dumps({"snapshot_sha256": digest, "added": added}))
    elif args.cmd == "record":
        added = append(args.tape, args.snapshot, args.target, lambda: dt.datetime.now(dt.timezone.utc))
        print(json.dumps({"added_rows": added, "skill_count": 0}))
    elif not args.tape.is_file():
        parser.error("tape file does not exist")
    elif args.cmd == "stamp":
        print(json.dumps({"added_witnesses": join(_load("witness")).stamp_tape(args.tape, "digicert")}))
    else:
        rows = read_tape(args.tape, functools.lru_cache(maxsize=16)(load_snapshot))
        if not rows:
            raise Refusal(222, "empty forecast tape")
        print(json.dumps({"verified_rows": len(rows), "skill_count": 0}))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, TypeError, KeyError, IndexError, ArithmeticError, bt.Refusal) as exc:
        print(f"bids_preledger: {exc}", file=sys.stderr)
        sys.exit(getattr(exc, "exit_class", 3))
