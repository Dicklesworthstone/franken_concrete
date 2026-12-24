#!/usr/bin/env python3
"""What the forecast tapes owe next: each registration and capture, its window and its state (BD-092; plan §44.3).

A first print that is not captured in time, or a target that is not registered before its cutoff, is lost for good.
Run this at the start of a session. It is offline, and the clock is an argument: evidence later than the clock (a
capture, a registration, a timestamp, a miss record) is ignored, so a past date shows what was owed on that date.

    python3 -I tools/week1/tape_due.py [--now 2027-01-12T13:29:59Z] [--json]
    python3 -I tools/week1/tape_due.py --record-miss rl-con-03 capture 2026-11 --cause "why it was missed"

Windows come from the writers' own calendars, so a date is corrected in one place (the writer):

- `register`: opens when the previous target's window closes or its release is out; closes at the target's
  information cutoff. Done when every registration of the target is witnessed by the writers' rule.
- `capture`, scheduled: opens at the posted release. PPI closes at the end of release day in New York, because the
  settlement rule accepts only an edition captured that day. C30 and ready-mix close at the next release, which
  replaces the page.
- `capture`, unscheduled (USGS, MSHA): no closing time exists. The act asks for a poll every 7 days until the
  publisher posts the period.
- `capture`, Caltrans's bids: opens 45 days after the month ends. The first capture from then on settles the month.

States: `NotYetPosted` (no posted release time, or a recent poll found the period absent), `Upcoming`, `Due`, `Done`,
`Missed`. Exit 8: a missed act has no record, or a lane missed more than one act in six months. Exit 4: an act is due
within 3 days, or a poll is overdue. Exit 0 otherwise.

Misses are appended to archive/forecasts/tape-ops/misses.jsonl and never removed. A record must name an act that the
calendar and the archive agree was missed. A missed act counts against the lane's planned number of months.

At the machine's own clock it also checks the captures kept outside git (objects.py) and exits 8 when one is missing,
truncated or altered with no loss record. A replay with --now leaves that out, since the store has no past state.

Not checked: that a writer's calendar still matches the publisher's page. Read the page before each act.
"""

import argparse
import datetime as dt
import fcntl
import json
import os
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import objects
import bids_preledger as bids
import c30_preledger as c30
import mis_pages
import mis_poll
import msha_preledger as msha
import ppi_observations as ppi
import statcan_preledger as statcan
import witness
import wx_preledger as wx

wx.join(bids.join(witness))
mis = mis_poll.mis
pl = mis.pl
ROOT = pl.ROOT
FORECASTS = ROOT / "archive/forecasts"
MISSES = FORECASTS / "tape-ops/misses.jsonl"
SCHEMA, MISS_SCHEMA = "tape-due/1", "tape-miss/1"
UTC = dt.timezone.utc
START = dt.datetime(2026, 11, 30, tzinfo=UTC)  # the first Week-1 capture; nothing was owed before it
SOON = dt.timedelta(days=3)
POLL = dt.timedelta(days=7)
MISS_FIELDS = {"schema", "lane", "tape", "act", "target", "opened_at", "closed_at", "cause", "recorded_at"}


def shift(target, k):
    """The target period `k` periods later: YYYY-MM or YYYY-Qn."""
    if "Q" in target:
        return msha.label(msha.quarter(target) + k)
    n = pl.month(target) + k
    return f"{n // 12:04d}-{n % 12 + 1:02d}"


def months_later(t, k):
    n = t.year * 12 + t.month - 1 + k
    return t.replace(year=n // 12, month=n % 12 + 1, day=1) + dt.timedelta(days=t.day - 1)


class Scheduled:
    """A lane whose release times the publisher posts in advance; its cutoff is two days before the release."""

    def __init__(self, lane, tape, first, releases, same_day=False):
        self.lane, self.tape, self.first, self.releases, self.same_day = lane, tape, first, releases, same_day

    def release(self, target):
        posted = self.releases.get(target)
        return pl.instant(posted) if posted else None

    def register(self, target):
        release = self.release(target)
        if release is None:
            return None, None
        return max(START, self.release(shift(target, -1)) or START), release - dt.timedelta(days=2)

    def capture(self, target):
        release = self.release(target)
        if release is None or not self.same_day:
            return release, self.release(shift(target, 1))
        day = release.astimezone(ppi.capture.edition.NY).date() + dt.timedelta(days=1)
        return release, dt.datetime.combine(day, dt.time(), ppi.capture.edition.NY).astimezone(UTC)


class Polled:
    """A lane whose publisher posts no release time; `cutoff` is the writer's rule."""

    def __init__(self, lane, tape, first, cutoff, opens):
        self.lane, self.tape, self.first, self.cutoff, self.opens = lane, tape, first, cutoff, opens

    def register(self, target):
        return max(START, self.cutoff(shift(target, -1))), self.cutoff(target)


def after_month(target):
    n = pl.month(target) + 1
    return dt.datetime(n // 12, n % 12 + 1, 1, tzinfo=UTC)


def rows_of(source):
    return {target: at for (table, target), at in statcan.RELEASES.items() if table == source}


LANES = (
    Polled("RL-CON-01", "rl-con-01", "2026-10", mis.cutoff, after_month),
    Polled("RL-CON-02", "rl-con-02", "2026-10", mis.cutoff, after_month),
    Scheduled("RL-CON-03", "rl-con-03", "2026-11", pl.RELEASES, same_day=True),
    Scheduled("RL-CON-04", "rl-con-04", "2026-11", c30.RELEASES),
    Scheduled("RL-CON-07", "rl-con-07-rmx", "2026-10", rows_of("CA-02")),
    Scheduled("RL-CON-07", "rl-con-07-rail", "2026-11", rows_of("CA-10")),
    # The outcome is read from the first hours file captured after the cutoff that holds the quarter.
    Polled("RL-CON-08", "rl-con-08", "2026-Q4", msha.cutoff, msha.cutoff),
    Polled(bids.LANE, "rl-con-bid-01", "2027-01", bids.cutoff, bids.readable_from),
    Polled("RL-CON-01-WX", "rl-con-01-wx", "2026-11", mis.cutoff, after_month),
    Polled("RL-CON-02-WX", "rl-con-02-wx", "2026-11", mis.cutoff, after_month),
)


class Archive:
    """The committed evidence as it stood at `now`. Every byte it relies on is re-verified by the lane's own reader."""

    def __init__(self, now, *, forecasts=FORECASTS, manifest=pl.MANIFEST):
        self.now, self.forecasts, self.manifest = now, forecasts, manifest
        self.rows = [r for r in msha.manifest_rows(manifest) if r.get("captured_unix_us") is not None
                     and r.get("fetch_outcome") == "Records" and pl.instant(r["captured_at"]) <= now]
        self.derived = [r for r in msha.manifest_rows(manifest) if r.get("schema") == msha.DERIVED
                        and pl.instant(r["derived_at"]) <= now]
        self.tapes = {}

    def registered(self, lane, target):
        """When the target's last registration was witnessed, or None while any is missing or unwitnessed."""
        if lane.tape not in self.tapes:
            tape = self.forecasts / f"{lane.tape}.jsonl"
            rows = witness.tape_rows(tape) if tape.is_file() else {}
            states = witness.status(tape, rows=rows) if rows else {}
            by_target = {}
            for row in rows.values():
                p = row["registration"]
                if pl.instant(p["recorded_at"]) <= self.now:
                    by_target.setdefault(p["target_period"], []).append(states[row["sha256"]][1])
            self.tapes[lane.tape] = by_target
        times = self.tapes[lane.tape].get(target)
        if not times or None in times:
            return None
        last = max(map(witness.utc, times)) + witness.GEN_RESOLUTION
        return last if last <= self.now else None

    def captured(self, lane, target, opens, closes):
        """The time of the capture that can settle the target, or None."""
        if lane.lane == "RL-CON-03":
            rows = [r for r in ppi.archive_rows()[1] if pl.instant(r["captured_at"]) <= self.now]
            found, _ = ppi.original_edition(rows, target, opens)
            if found["status"] != "VerifiedEdition":
                return None
            return max(pl.instant(found[part]["captured_at"]) for part in ("notice", "workbook"))
        times = [at for at, latest in self.periods(lane) if at >= opens and (closes is None or at < closes)
                 and latest(target)]
        return min(times, default=None)

    def periods(self, lane):
        """(capture time, does it hold this target?) for each capture of the lane's source."""
        base = wx.BASE.get(lane.lane, lane.lane)
        if base in mis.LANES:
            for r in self.rows:
                if r.get("lane") == "RL-CON-01/02" and str(r.get("path", "")).endswith(".xlsx"):
                    latest = mis_pages.newest(mis.load_snapshot(r["sha256"], manifest=self.manifest)[1], base)
                    yield pl.instant(r["captured_at"]), lambda t, latest=latest: pl.month(t) == latest
        elif lane.lane == "RL-CON-04":
            for r in self.rows:
                if r.get("lane") == "RL-CON-04" and str(r.get("path", "")).endswith("release.xlsx"):
                    latest = c30.histories(c30.load_snapshot(r["sha256"], manifest=self.manifest)[1])[0]
                    yield pl.instant(r["captured_at"]), lambda t, latest=latest: pl.month(t) == latest
        elif lane.lane == "RL-CON-07":
            source = "CA-02" if lane.tape == "rl-con-07-rmx" else "CA-10"
            for r in self.rows:
                if r.get("lane") == "RL-CON-07" and r.get("source_id") == source:
                    raw = statcan.load_snapshot(r["sha256"], manifest=self.manifest)[2]
                    latest = statcan.histories(raw, source)[0]
                    yield pl.instant(r["captured_at"]), lambda t, latest=latest: pl.month(t) == latest
        elif lane.lane == bids.LANE:
            for r in self.derived:
                if r["lane"] == bids.LANE:
                    pages, _, (first, last) = bids.stored(r, pl.ROOT)
                    yield min(bids.times(pages)), lambda t, a=first, z=last: a <= pl.month(t) // 12 <= z
        elif lane.lane == "RL-CON-08":
            for r in (r for r in self.derived if r["lane"] == lane.lane):
                at, raw = msha.load_snapshot(r["sha256"], manifest=self.manifest)
                latest = msha.histories(raw)[0]
                yield at, lambda t, latest=latest: msha.quarter(t) <= latest

    def polled(self, lane):
        """(time of the newest poll, does it list this target?); (None, ...) before the first poll."""
        if wx.BASE.get(lane.lane, lane.lane) in mis.LANES:
            polls = [p for p in mis_poll.observations(self.manifest) if pl.instant(p["captured_at"]) <= self.now]
            last = max(polls, key=lambda p: p["captured_at"], default=None)
            if last is not None:
                return pl.instant(last["captured_at"]), lambda t: t <= last["latest_listed_period"]
        elif lane.lane == "RL-CON-08":
            times = [pl.instant(r["captured_at"]) for r in self.rows if r.get("source_id") == msha.SOURCE]
            if times:
                return max(times), lambda t: False  # the file's latest quarter is known only once it is extracted
        return None, lambda t: False


def state(now, opens, closes, done):
    if done is not None:
        return "Done"
    if opens is None:
        return "NotYetPosted"
    if now < opens:
        return "Upcoming"
    return "Missed" if closes is not None and now >= closes else "Due"


def poll_state(now, opens, last, listed, done):
    """(state, poll by) for a source with no posted release time."""
    if done is not None or now < opens:
        return state(now, opens, None, done), None
    if last is not None and last >= opens:
        if listed:
            return "Due", last  # posted, and not captured
        return ("NotYetPosted" if now < last + POLL else "Due"), last + POLL
    return "Due", opens + POLL


def acts(evidence, now, lanes=LANES):
    """Every act of every lane, from its first target to the first one whose registration has not opened."""
    out = []
    for lane in lanes:
        target = lane.first
        for _ in range(240):
            opens, closes = lane.register(target)
            done = evidence.registered(lane, target)
            here = state(now, opens, closes, done)
            note = None
            if opens is None:
                note = "no release time in the writer's calendar; read the publisher's schedule"
            out.append(act(lane, "register", target, here, opens, closes, done, note))
            if isinstance(lane, Scheduled):
                opens, closes = lane.capture(target)
                done = evidence.captured(lane, target, opens, closes) if opens is not None and now >= opens else None
                out.append(act(lane, "capture", target, state(now, opens, closes, done), opens, closes, done, note))
            else:
                opens = lane.opens(target)
                done = evidence.captured(lane, target, opens, None) if now >= opens else None
                last, lists = evidence.polled(lane)
                listed = last is not None and lists(target)
                status, by = poll_state(now, opens, last, listed, done)
                note = None
                if done is None and now >= opens:
                    note = ("posted; capture it now" if listed else
                            f"no release time is posted; last poll {pl.stamp(last)[:16] if last else 'never'}")
                    if lane.lane == bids.LANE:
                        note = "bids_preledger.py fetch and keep; the same capture registers the next month"
                    if lane.lane == "RL-CON-08":
                        # settle.py takes the first file captured after the cutoff and refuses one dated before it.
                        note += "; first check that the file's Last-Modified date is not before the cutoff"
                out.append(act(lane, "capture", target, status, opens, by, done, note))
            if here in ("Upcoming", "NotYetPosted"):
                break
            target = shift(target, 1)
        else:
            raise ValueError(f"{lane.tape}: more than 240 targets")
    return out


def act(lane, kind, target, here, opens, closes, done, note):
    at = {"opens_at": opens, "closes_at": closes, "done_at": done}
    return {"lane": lane.lane, "tape": lane.tape, "act": kind, "target": target, "state": here, "note": note,
            **{k: pl.stamp(v) if v is not None else None for k, v in at.items()}}


def key(row):
    return row["tape"], row["act"], row["target"]


def read_misses(path, now, owed):
    """The recorded misses as of `now`. Each must match an act that was missed, with its window."""
    out = {}
    if not path.is_file():
        return out
    by_key = {key(a): a for a in owed}
    for n, line in enumerate(path.read_bytes().splitlines(), 1):
        row = pl.parse_json(line)
        if not isinstance(row, dict) or set(row) != MISS_FIELDS or row["schema"] != MISS_SCHEMA \
                or pl.canonical(row) != line or not isinstance(row["cause"], str) or not row["cause"].strip():
            raise ValueError(f"misses line {n}: not a canonical {MISS_SCHEMA} record with a cause")
        if pl.instant(row["recorded_at"]) > now:
            continue
        a = by_key.get(key(row))
        if a is None or a["state"] != "Missed" or row["lane"] != a["lane"] \
                or (row["opened_at"], row["closed_at"]) != (a["opens_at"], a["closes_at"]):
            raise ValueError(f"misses line {n}: {' '.join(key(row))} is not a missed act with that window")
        if key(row) in out:
            raise ValueError(f"misses line {n}: {' '.join(key(row))} is recorded twice")
        out[key(row)] = row
    return out


def upcoming(owed):
    """Each tape's earliest registration and earliest capture still open."""
    first = {}
    for a in owed:
        if a["state"] not in ("Done", "Missed"):
            first.setdefault((a["tape"], a["act"]), a)
    return list(first.values())


def report(evidence, now, misses=MISSES, lanes=LANES):
    owed = acts(evidence, now, lanes)
    recorded = read_misses(misses, now, owed)
    missed = [a for a in owed if a["state"] == "Missed"]
    for a in missed:
        a["note"] = f"recorded: {recorded[key(a)]['cause']}" if key(a) in recorded else "NOT RECORDED"
    soon = [a for a in upcoming(owed) if a["state"] == "Due" and a["closes_at"]
            and pl.instant(a["closes_at"]) - now <= SOON]
    over = set()
    for lane in {a["lane"] for a in missed}:
        closed = sorted(pl.instant(a["closes_at"]) for a in missed if a["lane"] == lane)
        if any(b < months_later(a, 6) for a, b in zip(closed, closed[1:])):
            over.add(lane)
    unrecorded = [" ".join(key(a)) for a in missed if key(a) not in recorded]
    return {"schema": SCHEMA, "as_of": pl.stamp(now), "acts": owed, "due_within_3_days": [" ".join(key(a)) for a in soon],
            "missed": str(len(missed)), "missed_unrecorded": unrecorded, "over_miss_limit": sorted(over),
            "exit": 8 if unrecorded or over else 4 if soon else 0}


def record_miss(tape, kind, target, cause, now, *, evidence=None, misses=MISSES, lanes=LANES):
    owed = acts(evidence or Archive(now), now, lanes)
    a = next((a for a in owed if key(a) == (tape, kind, target)), None)
    if a is None or a["state"] != "Missed":
        raise ValueError(f"{tape} {kind} {target} is {a['state'] if a else 'not an act'}, not Missed")
    if not cause.strip():
        raise ValueError("a miss needs a cause")
    misses.parent.mkdir(parents=True, exist_ok=True)
    with misses.open("a+b") as out:
        fcntl.flock(out, fcntl.LOCK_EX)
        if key(a) in read_misses(misses, now, owed):
            raise ValueError(f"{tape} {kind} {target} is already recorded")
        row = {"schema": MISS_SCHEMA, "lane": a["lane"], "tape": tape, "act": kind, "target": target,
               "opened_at": a["opens_at"], "closed_at": a["closes_at"], "cause": cause.strip(),
               "recorded_at": pl.stamp(now)}
        out.write(pl.canonical(row) + b"\n")
        out.flush()
        os.fsync(out.fileno())
    return row


def text(doc):
    done = sum(a["state"] == "Done" for a in doc["acts"])
    lines = [f"as of {doc['as_of'][:19]}Z: {done} acts done, {doc['missed']} missed"]
    shown = [a for a in doc["acts"] if a["state"] == "Missed"] + upcoming(doc["acts"])
    for a in sorted(shown, key=lambda a: a["closes_at"] or a["opens_at"] or "9"):
        window = f"{(a['opens_at'] or 'no date')[:16]} to {(a['closes_at'] or 'open')[:16]}"
        lines.append(f"  {a['state']:<12} {a['tape']:<15} {a['act']:<8} {a['target']:<8} {window:<36} {a['note'] or ''}".rstrip())
    for label, items in (("due within 3 days", doc["due_within_3_days"]), ("missed, no record", doc["missed_unrecorded"]),
                         ("more than one miss in six months", doc["over_miss_limit"]),
                         ("captures outside git", doc.get("archive_problems"))):
        if items:
            lines.append(f"{label}: {'; '.join(items)}")
    return "\n".join(lines)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--now", help="the clock, UTC (YYYY-MM-DDTHH:MM:SSZ); default: this machine's clock")
    parser.add_argument("--json", action="store_true", help="one JSON object instead of a table")
    parser.add_argument("--record-miss", nargs=3, metavar=("TAPE", "ACT", "TARGET"), help="append a miss record")
    parser.add_argument("--cause", help="why the act was missed (with --record-miss)")
    args = parser.parse_args(argv)
    clock = dt.datetime.now(UTC)
    if args.record_miss:
        if args.now or not args.cause:
            parser.error("--record-miss needs --cause and uses this machine's clock")
        print(json.dumps(record_miss(*args.record_miss, args.cause, clock), sort_keys=True))
        return 0
    now = pl.instant(args.now) if args.now else clock
    doc = report(Archive(now), now)
    if not args.now:
        bad = [o for o in objects.verify(now)["objects"] if o["state"] == "Bad"]
        doc["archive_problems"] = [f"{o['source_id']} {o['name']}: {'; '.join(o['problems'])}" for o in bad]
        doc["exit"] = 8 if bad else doc["exit"]
    print(json.dumps(doc, sort_keys=True) if args.json else text(doc))
    return doc["exit"]


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (ValueError, OSError, TypeError, KeyError, ArithmeticError) as err:
        print(f"tape_due: {err}", file=sys.stderr)
        sys.exit(getattr(err, "exit_class", 3))
