#!/usr/bin/env python3
"""Build an offline catalog of the committed public forecasts and their verified timestamp witnesses."""
import argparse
from collections import defaultdict
import datetime as dt
import hashlib
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import bids_preledger
import bids_testspec
import day1_testspec
import mis_poll
import settle
import witness
import wx_preledger
import wx_testspec

wx_preledger.join(bids_preledger.join(witness))
ARCHIVE = HERE.parents[1] / "archive/forecasts"
CATALOG = ARCHIVE / "lanes.json"
# The tapes that hold sealed tests.
SEALS = {seal.TAPE.name: seal for seal in (day1_testspec, bids_testspec, wx_testspec)}

# Plan §10.5. Lane membership in the plan is distinct from having a committed tape.
LANES = {
    "RL-CON-01": ("primary", "USGS cement shipments by origin and clinker production"),
    "RL-CON-02": ("primary", "USGS cement shipments by destination (Tables 2a + 2b)"),
    "RL-CON-03": ("primary", "BLS cement and concrete producer price indices"),
    "RL-CON-04": ("monitor", "Census C30 construction spending"),
    "RL-CON-05": ("calibration", "Quarterly public cement issuer tons and price per ton"),
    "RL-CON-06": ("calibration", "Annual facility greenhouse gas emissions"),
    "RL-CON-07": ("monitor", "Statistics Canada ready-mix sales and rail cement"),
    "RL-CON-08": ("activity_covariate", "MSHA mill hours"),
    "RL-CON-BID-01": ("experimental", "Caltrans winning bids for concrete in place, like for like"),
    "RL-CON-01-WX": ("second_registration", "The months of RL-CON-01, forecast from their weather and working days"),
    "RL-CON-02-WX": ("second_registration", "The months of RL-CON-02, forecast from their weather and working days"),
}
LISTED = {*mis_poll.mis.LANES, *wx_preledger.BASE}  # the lanes whose months USGS's listings show


def line_digest(rows):
    """Digest the exact canonical lines the source or timestamp verifier admitted, in file order."""
    digest = hashlib.sha256()
    for row in rows:
        digest.update(witness.canonical(row) + b"\n")
    return digest.hexdigest()


def summarize(registrations):
    """Summarize one lane, protocol and build, retaining the separate targets and their clocks."""
    targets = defaultdict(list)
    for reg, status in registrations:
        targets[(reg["target_period"], reg["basis"], reg["information_cutoff"])].append((reg, status))
    periods = []
    for (period, basis, cutoff), entries in sorted(targets.items()):
        late = sum(reg["counted"] == "Late" for reg, _ in entries)
        witnessed = sum(status == "Witnessed" for _, status in entries)
        periods.append({
            "target_period": period, "basis": basis, "information_cutoff": cutoff,
            "snapshot_digests": sorted({reg["input_snapshot_sha256"] for reg, _ in entries}),
            "registrations": str(len(entries)), "witnessed_before_cutoff": str(witnessed),
            "late": str(late), "unwitnessed_on_time": str(len(entries) - witnessed - late),
        })
    return periods


def settled(tape, rows, statuses):
    """The recorded settlements of one tape, recomputed from the archive, as one summary per target."""
    root = tape.resolve().parents[2]
    where = {"forecasts": tape.parent, "root": root, "manifest": root / "archive/first-print/MANIFEST.jsonl"}
    settle.verify(tape.stem, rows=rows, states=statuses, **where)
    log = settle.read_log(tape.parent / "settlements" / tape.name).values()
    out = []
    for target in sorted({row["target_period"] for row in log}):
        pairs = [row for row in log if row["target_period"] == target]
        registered = sum(row["registration"]["target_period"] == target for row in rows.values()) // 2
        doc = settle.summary(tape.stem, target, pairs)
        del doc["pairs"]
        out.append({**doc, "registered_pairs": str(registered), "open_pairs": str(registered - len(pairs)),
                    "settled_at": max(row["settled_at"] for row in pairs)})
    return out


def catalog(directory):
    if not directory.is_dir():
        raise ValueError(f"forecast archive is missing: {directory}")
    tapes = sorted(p for p in directory.glob("*.jsonl") if not p.name.endswith(".witness.jsonl"))
    expected = {witness.witness_path(p) for p in tapes}
    orphaned = set(directory.glob("*.witness.jsonl")) - expected
    if orphaned:
        raise ValueError(f"witness sidecar has no tape: {min(orphaned).name}")

    groups = defaultdict(list)
    mis_rows, mis_states = [], {}
    designs = {}
    settlements = defaultdict(list)
    inputs = []
    seen = set()
    epoch = dt.datetime(1970, 1, 1, tzinfo=dt.timezone.utc)
    through = epoch
    for tape in tapes:
        seal = SEALS.get(tape.name)
        is_day1 = seal is not None
        if is_day1:
            root = directory.resolve().parent.parent
            if root / seal.TAPE != tape.resolve():
                raise ValueError("Day-1 evidence must be under archive/forecasts with its bound inputs")
            rows = seal.read_tape(tape, root=root)
            if any("size_receipt" in row["registration"] for row in rows.values()):
                if day1_testspec.sha((root / day1_testspec.HARNESS).read_bytes()) != day1_testspec.HARNESS_SHA256:
                    raise ValueError("Day-1 size harness differs from its sealed digest")
        else:
            rows = witness.tape_rows(tape)
        if not rows:
            raise ValueError(f"empty tape: {tape.name}")
        sidecar = witness.witness_path(tape)
        records = witness.read_records(sidecar)
        statuses = witness.status(tape, rows=rows, records=sorted(records, key=lambda r: witness.utc(r["t_hi"])))
        for record in records:
            through = max(through, witness.utc(record["t_hi"]) + witness.GEN_RESOLUTION)
        inputs.append({
            "tape": tape.name, "tape_sha256": line_digest(rows.values()),
            "witness_file": sidecar.name if sidecar.exists() else None,
            "witness_sha256": line_digest(records) if sidecar.exists() else None,
        })
        if not is_day1 and (directory / "settlements" / tape.name).is_file():
            for result in settled(tape, rows, statuses):
                settlements[next(iter(rows.values()))["registration"]["lane"]].append(result)
                through = max(through, witness.utc(result["settled_at"]))
        for row in rows.values():
            reg = row["registration"]
            through = max(through, witness.utc(reg["recorded_at"]))
            if is_day1:
                status, t_hi = statuses[row["sha256"]]
                design = designs.setdefault(reg["lane"], {"record": None, "amendment": None})
                design["amendment" if "amends" in reg else "record"] = {
                    "registration": reg, "sha256": row["sha256"], "witness_status": status, "t_hi": t_hi,
                }
                continue
            if reg.get("schema") in witness.SCHEMAS:
                raise ValueError(f"unexpected {reg['schema']} tape: {tape.name}")
            lane, protocol = reg["lane"], reg["learning_protocol"]
            if lane in LISTED:
                mis_rows.append(row)
                mis_states[row["sha256"]] = statuses[row["sha256"]]
            key = (lane, protocol, reg["target_period"], reg["series"])
            if key in seen:
                raise ValueError(f"duplicate registration across tapes: {key}")
            seen.add(key)
            if lane not in LANES or reg["counted"] not in {"Unwitnessed", "Late"}:
                raise ValueError(f"unsupported lane or inference evidence on {tape.name}; review the catalog reader")
            receipt, spec = reg["size_receipt"], reg.get("test_spec")
            if (receipt is None) != (spec is None) or (
                    spec is not None and not any(lane in s.TESTED for s in SEALS.values())):
                raise ValueError(f"unsupported inference evidence on {tape.name}")
            # Different procedures may reference the same size rehearsal. Keep their registrations separate.
            groups[(lane, protocol, reg["build_sha256"], witness.canonical([receipt, spec]))].append(
                (reg, statuses[row["sha256"]][0])
            )

    manifest = directory.resolve().parent / "first-print/MANIFEST.jsonl"
    polls = mis_poll.observations(manifest) if mis_rows and manifest.is_file() else []
    for poll in polls:
        through = max(through, witness.utc(poll["captured_at"]))
    timings = defaultdict(list)
    for result in mis_poll.summarize(mis_rows, mis_states, polls)["targets"]:
        timings[result["lane"]].append(result)
    lanes = []
    for lane, (role, subject) in LANES.items():
        versions = []
        for (group_lane, protocol, build, binding), registrations in sorted(groups.items()):
            if group_lane == lane:
                receipt, spec = json.loads(binding)
                versions.append({
                    "protocol": protocol, "forecaster_version": build,
                    "targets": summarize(registrations),
                    "counted": "0" if receipt is None else None,
                    "size_receipt": receipt, "test": spec, "verdict": None,
                })
        summary = {"lane": lane, "role": role, "subject": subject, "day1": designs.get(lane), "versions": versions,
                   "settlements": settlements.get(lane, [])}
        if lane in LISTED:
            summary["registration_timing"] = timings[lane]
        lanes.append(summary)
    return {
        "scope": "Committed public forecasts and Day-1 designs with source replay and timestamp verification",
        "last_evidence_us": str((through - epoch) // dt.timedelta(microseconds=1)),
        "counting_basis": "A lane's Day-1 record and amendment each have their own witness status. "
                          "Registrations without a bound test and size receipt count zero. "
                          "Bound registrations await admission. A null count or verdict means unassessed.",
        "mis_listing_source": mis_poll.LISTING if polls else None,
        "inputs": inputs, "lanes": lanes,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    action = parser.add_mutually_exclusive_group()
    action.add_argument("--write", action="store_true", help="replace the compiled catalog after verification")
    action.add_argument("--check", action="store_true", help="compare the compiled catalog against verified inputs")
    args = parser.parse_args()
    text = json.dumps(catalog(ARCHIVE), indent=2, ensure_ascii=False) + "\n"
    if args.check:
        if not CATALOG.is_file() or CATALOG.read_text(encoding="utf-8") != text:
            raise ValueError("compiled catalog differs; run forecast_lanes.py --write")
    elif args.write:
        CATALOG.write_text(text, encoding="utf-8")
    else:
        sys.stdout.write(text)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, TypeError) as exc:
        sys.exit(f"forecast lanes: {exc}")
