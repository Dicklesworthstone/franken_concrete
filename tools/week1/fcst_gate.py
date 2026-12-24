#!/usr/bin/env python3
"""GATE-FCST-01 (plan P2 §10.7; IR-27 F17; IR-28 G09): print one JSON receipt for `xtask check-fcst`.

"Three primary lanes plus RL-CON-08 are registered with baselines and witnesses; 0 late. Each lane's Day-1
registration fixes its efficacy test before any of its resolutions exist ... and carries the lane's FX-INF-NULL-01
size receipt, run before the registration seals."

Registered. Every registration tape is replayed by its lane's reader, and every token is checked again
(anchor_gate.counted, which also gives GATE-ANCHOR-01's counts). For each lane, the receipt gives:
- its registrations, and those counted (witnessed before the cutoff);
- those recorded at or after their cutoff;
- its series, its earliest information cutoff, and how many series carry each learning protocol.

Day-1. day1_testspec rebuilds each record from the tape prefix and size receipt it binds, and each amendment from
its record. bids_testspec does so for RL-CON-BID-01 and wx_testspec for the second registrations on RL-CON-01 and 02;
their tests are sealed on tapes of their own. They re-run each size receipt from its seed with the frozen harness.
witness.py checks every record's and amendment's token. The receipt gives each lane's TestSpec (record plus amendment)
and the witness state of each row.

This script decides nothing. `xtask check-fcst` holds the pass rule: the lanes the plan names, the α family, the
analysis month, the receipts' digests and the cutoffs.
"""

import importlib.util
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent


def _load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


ag = _load("anchor_gate")
d1 = _load("day1_testspec")
w = ag.w
# Each tape of sealed tests with its reader. The later two keep their own copy of day1_testspec, set to their lanes.
SEALED = {"day1.jsonl": d1, "day1-iw11.jsonl": _load("bids_testspec").d1, "day1-wx.jsonl": _load("wx_testspec").d1}

SCHEMA = "fcst-gate/1"


def lane_facts(rows):
    """{lane: facts} over replayed rows from any number of tapes: registrations, those late, series, series with
    exactly two protocols, the earliest information cutoff, and how many series carry each protocol.

    A row is late when it was recorded at or after its cutoff. The tape's own `counted` marker must agree, so a
    disagreement is refused, not counted either way."""
    lanes = {}
    for row in rows.values():
        reg = row["registration"]
        late = w.utc(reg["recorded_at"]) >= w.utc(reg["information_cutoff"])
        if late != (reg.get("counted") == "Late"):
            raise w.WitnessError(f"{row['sha256']}: marked {reg.get('counted')!r} but recorded "
                                 f"{'at or after' if late else 'before'} its cutoff")
        f = lanes.setdefault(reg["lane"], {"registrations": 0, "late": 0, "cutoffs": set(), "series": {}})
        f["registrations"] += 1
        f["late"] += late
        f["cutoffs"].add(w.utc(reg["information_cutoff"]))
        f["series"].setdefault(reg["series"], set()).add(reg["learning_protocol"])
    out = {}
    for lane, f in sorted(lanes.items()):
        protocols = {}
        for ps in f["series"].values():
            for p in ps:
                protocols[p] = protocols.get(p, 0) + 1
        out[lane] = {"registrations": str(f["registrations"]), "late": str(f["late"]), "series": str(len(f["series"])),
                     "series_with_two_protocols": str(sum(len(ps) == 2 for ps in f["series"].values())),
                     "earliest_cutoff": ag.stamp(min(f["cutoffs"])),
                     "protocols": {p: str(n) for p, n in sorted(protocols.items())}}
    return out


def registered(directory=ag.FORECASTS):
    """Per lane: the facts of all its registration tapes, and its fresh count (every token re-verified)."""
    counts = ag.counted(directory)
    rows = {}
    for tape in ag.registration_tapes(directory):
        rows.update(w.tape_rows(tape))
    out = lane_facts(rows)
    for lane, f in out.items():
        if f["registrations"] != counts[lane]["registrations"]:
            raise w.WitnessError(f"{lane}: {f['registrations']} rows replayed, {counts[lane]['registrations']} counted")
        f["counted"] = counts[lane]["counted"]
    return out


def day1(directory=ag.FORECASTS, *, rerun=True):
    """Per lane with a Day-1 record: its TestSpec and each sealed row's witness state. And the receipts re-run."""
    out, reran = {}, 0
    for name, reader in SEALED.items():
        tape = directory / name
        rows = reader.read_tape(tape)
        if not rows:
            raise d1.Refusal(222, f"no Day-1 records in {name}")
        reader.summary(rows)  # refuses a tested lane whose TestSpec lacks the nuisance re-estimation procedure
        if rerun:
            reader.rerun(rows)
            reran += sum(row["registration"].get("claim") == "SkillTest" for row in rows.values())
        states = w.status(tape)
        for key, row in sorted(rows.items()):
            lane, reg = key[0], row["registration"]
            state, t_hi = states.get(row["sha256"], ("Absent", None))
            on_time = state == "Witnessed" and (
                w.utc(reg["recorded_at"]) < w.utc(t_hi) + w.GEN_RESOLUTION <= w.utc(reg["information_cutoff"]))
            entry = out.setdefault(lane, {"testspec": reader.testspec(rows, lane), "rows": []})
            entry["rows"].append({"kind": "amendment" if len(key) == 2 else "record", "sha256": row["sha256"],
                                  "witness": state, "t_hi": t_hi, "information_cutoff": reg["information_cutoff"],
                                  "before_cutoff": on_time})
    return out, reran


def receipt(directory=ag.FORECASTS, *, rerun=True):
    lanes = registered(directory)
    records, reran = day1(directory, rerun=rerun)
    return {"schema": SCHEMA, "gate": "GATE-FCST-01", "lanes": lanes, "day1": records, "receipts_rerun": str(reran)}


def main():
    print(json.dumps(receipt(), sort_keys=True))


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, TypeError, OSError) as exc:  # WitnessError and every reader's Refusal
        sys.exit(f"fcst_gate: {exc}")
