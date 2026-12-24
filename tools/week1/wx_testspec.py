#!/usr/bin/env python3
"""Seal the tests of RL-CON-01-WX and RL-CON-02-WX before their first registration (plan P2 §10.3, ADR-FCST-05).

    python3 -I tools/week1/wx_testspec.py seal
    python3 -I tools/week1/wx_testspec.py stamp
    python3 -I tools/week1/wx_testspec.py verify [--rerun]

RL-CON-01 and RL-CON-02 each have a test since 2026-12-01. A new rule on the same outcome is a later registration on the
same claim: the plan gives it the lane's second share of error, a third of the first, so 1/360. The rest of the design
is the one that day1_testspec.py sealed: one look at month 24, a one-sided DM-HAC test on calendar months, the critical
value from the lane's own size run, δ_min of 0.3 SD, and no futility rule. The same code makes and checks it.

Two things differ. The baseline has a range (wx_preledger.py says why). And the record rests on the snapshot from which
the first month is registered, not on rows already on a tape: the test is sealed first, so the first month counts.

The owner ruled the design for the first registrations, not for these; the record says so. The tapes have a schema of
their own, because day1_testspec.py's bytes are part of the first registrations' version digest.

On the past, the rule beat the baseline in 9 months of 10, but the test at 1/360 would have passed on only about half
(destinations) or a third (origins) of all spans of 24 months. `power_at_delta_min` is far lower still, because it asks
about a lead of 0.3 SD a month, and the past lead was over 1.
"""

import argparse
import datetime as dt
import functools
import importlib.util
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent


def _load(name):
    """A copy of the module that no other program sees."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


d1 = _load("day1_testspec")
RULE, REFERENCE = "mis-weather-ridge-v1", "mis-null0-36-first-prints-v1"
FIRST_TARGET = "2026-11"
FIRST_SNAPSHOT = "f94643d809989d89d1241dde8c4bd259c7491a9dbfd9cd656ed89f9555494b5f"
LEDGER_INDEX = 2
SCHEMA = d1.SCHEMA = "FCST-DAY1-WX-1"
TAPE = d1.TAPE = Path("archive/forecasts/day1-wx.jsonl")
TESTED = d1.TESTED = {lane: (f"archive/forecasts/{lane.lower()}.jsonl", RULE, REFERENCE)
                      for lane in ("RL-CON-01-WX", "RL-CON-02-WX")}
d1.UNTESTED, d1.LANES, d1.ALPHA = {}, tuple(TESTED), 360
d1.RULING = ("none for this registration; the plan's alpha for a second registration (ADR-FCST-05) with the design of "
             "FCST-DAY1-SEAL, which the owner ruled for RL-CON-01, 02 and 03 on 2026-12-01")
Refusal, testspec, load_snapshot = d1.Refusal, d1.testspec, d1.load_snapshot
_primary = d1.build


@functools.lru_cache(maxsize=2)
def _first(lane):
    """(first target, its cutoff, {series: protocols}) of the lane's first registration, from its snapshot."""
    wx = _load("wx_preledger")
    return FIRST_TARGET, wx.mis.cutoff(FIRST_TARGET), {s: {RULE, REFERENCE} for s in wx.series_of(lane)}


def tape_facts(lane, path, prefix):
    """The facts that a record rests on. The tape must still be empty when its test is sealed."""
    if prefix:
        raise ValueError(f"{path} holds rows already; its test must be sealed before the first")
    return _first(lane)


def build(lane, prefix, receipt, recorded):
    """day1_testspec's record at the lane's second share of error, resting on the first snapshot."""
    return {**_primary(lane, prefix, receipt, recorded), "alpha_ledger_index": LEDGER_INDEX,
            "alpha_family": f"second_registration on the claim ledger of {lane[:-3]}: alpha_2 = alpha_1/3 "
                            "(ADR-FCST-05)",
            "loss_weight": "both forecasts of a month carry one weight, fixed at registration: the baseline's mean "
                           "score over the past 5 years over its mean score in this calendar month of them",
            "first_snapshot_sha256": FIRST_SNAPSHOT}


d1.tape_facts, d1.build = tape_facts, build  # d1.read_tape and d1.seal look both up when they run
read_tape = d1.read_tape


def join(witness):
    """Let a witness module read this tape; its own table stays as it is, like the lanes' (bids_preledger.join)."""
    witness.SCHEMAS.setdefault(SCHEMA, Path(__file__).name)
    return witness


def timeline(lane, *, root=None):
    """What preledger.day1_timeline gives for the primary lanes: the sealed record, then the record with its
    amendment, each from the instant its timestamp proves."""
    root = d1.ROOT if root is None else root
    witness, path = join(_load("witness")), root / TAPE
    try:
        rows = read_tape(path, root=root)
        records = sorted(witness.read_records(witness.witness_path(path)), key=lambda r: d1.instant(r["t_hi"]))
        states = witness.status(path, rows=rows, records=records)
        times = []
        for key in ((lane,), (lane, "amendment")):
            state, upper = states[rows[key]["sha256"]]
            if state != "Witnessed":
                raise ValueError("a sealed row has no timestamp before the cutoff")
            times.append(d1.instant(upper) + witness.GEN_RESOLUTION)
        return [(times[0], rows[(lane,)]["registration"]), (max(times), testspec(rows, lane))]
    except (ValueError, OSError, KeyError, TypeError) as err:
        raise Refusal(222, f"no witnessed test for {lane}: {err!r}") from err


def seal(*, root=None):
    """Seal each lane's test, if missing, beside a tape that has no row yet."""
    root = d1.ROOT if root is None else root
    for path, _, _ in TESTED.values():
        (root / path).touch()
    return d1.seal(list(TESTED), lambda: dt.datetime.now(dt.timezone.utc), root=root)


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = parser.add_subparsers(dest="cmd", required=True)
    sub.add_parser("seal", help="seal each lane's record and its amendment, if missing")
    sub.add_parser("stamp", help="witness each sealed row that has no DigiCert token yet")
    v = sub.add_parser("verify", help="rebuild every row from the first snapshot and receipt, and check their tokens")
    v.add_argument("--rerun", action="store_true", help="also re-run each size receipt from its seed")
    args = parser.parse_args()
    if args.cmd == "seal":
        print(json.dumps({"sealed": seal()}))
    elif args.cmd == "stamp":
        print(json.dumps({"added_witnesses": join(_load("witness")).stamp_tape(d1.ROOT / TAPE, "digicert")}))
    else:
        rows = read_tape()
        effective = {lane: d1.stamp(timeline(lane)[1][0]) for lane in TESTED}
        if args.rerun:
            d1.rerun(rows)
        print(json.dumps({**d1.summary(rows), "effective_from": effective, "receipts_rerun": args.rerun}))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, TypeError, KeyError) as exc:
        print(f"wx_testspec: {exc}", file=sys.stderr)
        sys.exit(getattr(exc, "exit_class", 3))
