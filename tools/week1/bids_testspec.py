#!/usr/bin/env python3
"""Seal the test of RL-CON-BID-01 before its first month begins (plan P2 §10.7, ADR-FCST-05; P5B §33.9).

    python3 -I tools/week1/bids_testspec.py seal
    python3 -I tools/week1/bids_testspec.py stamp
    python3 -I tools/week1/bids_testspec.py verify [--rerun]

The design is the one that day1_testspec.py sealed for the three primary lanes, made and checked by the same code: one
look at month 24, a one-sided DM-HAC test on calendar months at 0.025/3, the critical value from the lane's own size
run, δ_min of 0.3 SD, and no futility rule. The owner ruled that design for the primary lanes, not for this one; the
record says so. Only the family differs: this lane shares its 0.025 with the other two IW-11 lanes.

The records have a tape and a schema of their own. day1_testspec.py's bytes are part of the primary lanes' version
digest, and its reader refuses a lane it does not know.

The test will most likely settle nothing. A lead of 0.3 SD a month would pass it in at most 4 of 100 tries, and over
the 274 months since 2004 the candidate's lead was 0.12 SD. It is sealed because a test chosen after the first outcome
could never count.
"""

import argparse
import datetime as dt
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
LANE = "RL-CON-BID-01"
FAMILY = ("IW-11 experimental lanes RL-CON-BID-01, RL-CON-AML-01 and RL-CON-ASH-01: FWER 0.025 by Bonferroni "
          "(ADR-FCST-05)")
SCHEMA = d1.SCHEMA = "FCST-DAY1-IW11-1"
TAPE = d1.TAPE = Path("archive/forecasts/day1-iw11.jsonl")
TESTED = d1.TESTED = {
    LANE: ("archive/forecasts/rl-con-bid-01.jsonl", "bids-half-drift-6m-v1", "bids-null0-usual-miss-v1")}
d1.UNTESTED, d1.LANES = {}, (LANE,)
d1.RULING = ("none for this lane; the plan's alpha (ADR-FCST-05) with the design of FCST-DAY1-SEAL, which the owner "
             "ruled for RL-CON-01, 02 and 03 on 2026-12-01")
Refusal, testspec, load_snapshot = d1.Refusal, d1.testspec, d1.load_snapshot
_primary = d1.build


def build(lane, prefix, receipt, recorded):
    """day1_testspec's record with this lane's own family."""
    return {**_primary(lane, prefix, receipt, recorded), "alpha_family": FAMILY}


d1.build = build  # d1.read_tape and d1.seal look it up when they run
read_tape = d1.read_tape


def join(witness):
    """Let a witness module read this tape; its own table stays as it is, like the lane's (bids_preledger.join)."""
    witness.SCHEMAS.setdefault(SCHEMA, Path(__file__).name)
    return witness


def timeline(lane=LANE, *, root=None):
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


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = parser.add_subparsers(dest="cmd", required=True)
    sub.add_parser("seal", help="seal the lane's record and its amendment, if missing")
    sub.add_parser("stamp", help="witness each sealed row that has no DigiCert token yet")
    v = sub.add_parser("verify", help="rebuild both rows from the tape prefix and receipt, and check their tokens")
    v.add_argument("--rerun", action="store_true", help="also re-run the size receipt from its seed")
    args = parser.parse_args()
    if args.cmd == "seal":
        print(json.dumps({"sealed": d1.seal([LANE], lambda: dt.datetime.now(dt.timezone.utc))}))
    elif args.cmd == "stamp":
        print(json.dumps({"added_witnesses": join(_load("witness")).stamp_tape(d1.ROOT / TAPE, "digicert")}))
    else:
        rows, effective = read_tape(), timeline()[1][0]
        if args.rerun:
            d1.rerun(rows)
        print(json.dumps({**d1.summary(rows), "effective_from": d1.stamp(effective), "receipts_rerun": args.rerun}))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, TypeError, KeyError) as exc:
        print(f"bids_testspec: {exc}", file=sys.stderr)
        sys.exit(getattr(exc, "exit_class", 3))
