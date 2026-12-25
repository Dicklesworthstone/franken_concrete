#!/usr/bin/env python3
"""The settled forecasts of a tape, as `fconc forecast calibration` reads them (BD-009).

    python3 -I tools/week1/lane_report.py rl-con-07-rmx > report.json
    fconc forecast calibration --input report.json

These are real forecasts, registered before their outcomes, and no replay. A period is one target month or quarter: its
forecasts were made when the last of them was recorded, and it is resolved when the last of its outcomes was captured.
It is open while an outcome is still to come, and then nothing after it counts. An outcome that was missed for good is
in no cell, but in `support`, which counts every forecast that was registered.

The report counts for no skill. Only a lane's registered test, in its registered month, decides on that.
"""

import argparse
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import calibration_in  # noqa: E402
import settle  # noqa: E402

LAGS = {"RL-CON-08": 8}  # quarters; the other lanes are monthly and take 12


def micros(text):
    return str(settle.ppi_panel._micros(text))


def report(tape, *, forecasts=settle.FORECASTS, rows=None):
    rows = settle.witness.tape_rows(forecasts / f"{tape}.jsonl") if rows is None else rows
    by_sha = {row["sha256"]: row["registration"] for row in rows.values()}
    settled = settle.read_log(forecasts / "settlements" / f"{tape}.jsonl")
    lane = next(iter(by_sha.values()))["lane"]
    rule, baseline = settle.PROTOCOLS[lane]
    tags = [tag for tag, _ in settle.mis.LANES.get(settle.wx.BASE.get(lane, lane), ())]
    strata = tags if len(tags) > 1 else []

    targets = {}
    for sha, registration in by_sha.items():
        if registration["learning_protocol"] == rule:
            targets.setdefault(registration["target_period"], {})[registration["series"]] = sha, registration

    periods = []
    for target, series in targets.items():
        made = max(registration["recorded_at"] for _, registration in series.values())
        final = {name: settled.get((tape, target, name)) for name in series}
        is_open = None in final.values()
        cells = {}
        for name, (sha, registration) in sorted(series.items()):
            row = final[name]
            part = name.split(":")[0] if strata else "all"
            if is_open:
                cells.setdefault(part, []).append(None)
            elif row["status"] == "Resolved":
                if row["candidate_sha256"] != sha:
                    raise ValueError(f"{target} {name}: settled against another registration")
                values = [[q["value"] for q in by_sha[h]["quantiles"]] for h in (sha, row["baseline_sha256"])]
                case = calibration_in.case(*values, row["outcome"])
                scores = [settle.fraction(row[key]) for key in ("candidate_score", "baseline_score")]
                if [case["loss"], case["baseline_loss"]] != scores:
                    raise ValueError(f"{target} {name}: the settled scores are other ones")
                cells.setdefault(part, []).append(case)
        if cells:
            known = None if is_open else micros(max(r["captured_at"] for r in final.values() if r["captured_at"]))
            periods.append({"issued_us": micros(made), "resolved_us": known,
                            "cells": {part: calibration_in.unknown(len(some)) if is_open else calibration_in.cell(some)
                                      for part, some in cells.items()}})
    registered = sum(map(len, targets.values()))
    return calibration_in.document(
        f"The registered forecasts of tape {tape} ({lane}, {rule}) and their first prints",
        calibration_in.apart(sorted(periods, key=lambda p: int(p["issued_us"]))), baseline=baseline,
        lags=LAGS.get(lane, 12), filtration="every capture made before the forecasts were recorded",
        support=(registered, registered), strata=strata)


def main():
    a = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    a.add_argument("tape", help="for example rl-con-07-rmx")
    print(calibration_in.encode(report(a.parse_args().tape)), end="")


if __name__ == "__main__":
    main()
