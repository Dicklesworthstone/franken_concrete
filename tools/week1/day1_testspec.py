#!/usr/bin/env python3
"""Seal and verify each forecast lane's Day-1 TestSpec with its size receipt (GATE-FCST-01, GATE-FCST-SIZE-01).

GATE-FCST-01 wants each lane's efficacy test fixed before any of its resolutions exist. A Day-1 record fixes:
- the covariance-aware TestSpec (ADR-FCST-04);
- the TestFamily with its analysis month;
- α_i and its ledger index (ADR-FCST-05);
- δ_min, the futility rule (ADR-FCST-06) and the nuisance re-estimation months;
- the lane's FX-INF-NULL-01 size receipt, run before the record seals (GATE-FCST-SIZE-01).

The owner ruled on 2026-12-01 (registries/owner_decisions.toml, FCST-DAY1-SEAL) to seal as the plan sets out:
- the three primary lanes (RL-CON-01, 02, 03) register a one-sided fixed-look DM-HAC test at month 24, at
  α_i = 0.025/3 = 1/120;
- δ_min is 0.3 SD of the per-period loss differential, which is the size harness's registered alternative;
- there is no interim futility rule, and nuisance re-estimation is at months 12 and 18;
- a test that over-rejects at its normal critical value registers the worst-regime calibrated value, and the
  receipt labels any power shortfall;
- RL-CON-08 is an activity covariate lane, so its record states it makes no skill claim and spends no α.

The loss differential compares each series' forecaster protocol with the baseline (NULL-0) protocol the lane
registered beside it. It is the cross-sectional mean per target month, so the month is the sample unit.

Each record binds the exact prefix of the lane's registration tape that existed when it sealed (length and
SHA-256), and the receipt by path and SHA-256. `verify` rebuilds every record from that prefix and the receipt.
`--rerun` also re-runs each receipt from its seed with the frozen
harness that made it (HARNESS). The records go in archive/forecasts/day1.jsonl as
`{"registration": spec, "sha256": ...}` rows, so witness.py stamps them like a lane tape. A record counts only if
it is witnessed before the lane's earliest information cutoff.
"""

import argparse
import datetime as dt
import fcntl
import importlib.util
import json
import math
import os
from pathlib import Path
import runpy
import sys
import tempfile

HERE = Path(__file__).resolve().parent
_spec = importlib.util.spec_from_file_location("preledger", HERE / "preledger.py")
pl = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(pl)
Refusal, sha, canonical, instant, stamp = pl.Refusal, pl.sha, pl.canonical, pl.instant, pl.stamp
ROOT = pl.ROOT

SCHEMA = "FCST-DAY1-1"
TAPE = Path("archive/forecasts/day1.jsonl")
RECEIPTS = Path("archive/forecasts/day1")
# The forecast_size.py that made the sealed receipts, frozen by digest beside the other archived harnesses. The
# working-tree harness has changed since (a --design interface), so receipts are made and re-run only from this copy.
HARNESS_SHA256 = "ff6018596e61b67e97848d1a81b093389fadcd886ae6579afca1f913e85e2667"
HARNESS = Path("archive/forecasts/inference-size") / f"{HARNESS_SHA256}.py"
RULING = "FCST-DAY1-SEAL, 2026-12-01 (registries/owner_decisions.toml)"
SEED, ALPHA, ANALYSIS_MONTH, TIME_UNITS, LAG = 1, 120, 24, 24, 3
TESTED = {  # lane: (registration tape, forecaster protocol, baseline protocol)
    "RL-CON-01": ("archive/forecasts/rl-con-01.jsonl", "mis-ytd-empirical-yoy-log-v1",
                  "mis-null0-persistence-yoy-log-v1"),
    "RL-CON-02": ("archive/forecasts/rl-con-02.jsonl", "mis-ytd-empirical-yoy-log-v1",
                  "mis-null0-persistence-yoy-log-v1"),
    "RL-CON-03": ("archive/forecasts/rl-con-03.jsonl", "bls-12m-empirical-log-mom-v1",
                  "bls-null0-seasonal-naive-log-mom-v1"),
}
UNTESTED = {"RL-CON-08": "archive/forecasts/rl-con-08.jsonl"}
LANES = (*TESTED, *UNTESTED)


def tape_facts(lane, path, prefix):
    """(first target, earliest information cutoff, {series: protocols}) of a registration tape's prefix."""
    regs = [pl.parse_json(line)["registration"] for line in prefix.splitlines()]
    if not regs or any(p["lane"] != lane for p in regs):
        raise ValueError(f"{path}: no registrations, or a row for another lane")
    protocols = {}
    for p in regs:
        protocols.setdefault(p["series"], set()).add(p["learning_protocol"])
    first = min(p["target_period"] for p in regs)
    return first, min(instant(p["information_cutoff"]) for p in regs), protocols


def receipt_bytes(series):
    """The FX-INF-NULL-01 receipt for a lane, exactly as the frozen harness prints it."""
    path = ROOT / HARNESS
    if sha(path.read_bytes()) != HARNESS_SHA256:
        raise Refusal(222, f"{HARNESS} does not hash to its name")
    harness = runpy.run_path(str(path))
    receipt = harness["rehearse"](SEED, ALPHA, harness["REPS"], TIME_UNITS, series, LAG)
    return (json.dumps(receipt, separators=(",", ":"), sort_keys=True, allow_nan=False) + "\n").encode()


def build(lane, prefix, receipt, recorded):
    """The Day-1 record for `lane` from its tape prefix, its receipt (None for an untested lane) and a time."""
    path = TESTED[lane][0] if lane in TESTED else UNTESTED[lane]
    first, cut, protocols = tape_facts(lane, path, prefix)
    spec = {"schema": SCHEMA, "lane": lane, "owner_ruling": RULING,
            "registrations_tape": path, "registrations_tape_bytes": len(prefix),
            "registrations_tape_sha256": sha(prefix), "first_target": first,
            "recorded_at": stamp(recorded), "information_cutoff": stamp(cut)}
    if lane in UNTESTED:
        if receipt is not None:
            raise ValueError(f"{lane} makes no skill claim and has no size receipt")
        return {**spec, "claim": "NoSkillClaim",
                "reason": "activity covariate lane (P5B lane table): no efficacy test and no alpha spent; its "
                          "registrations are scored descriptively only"}
    _, forecaster, baseline = TESTED[lane]
    if any(ps != {forecaster, baseline} for ps in protocols.values()):
        raise ValueError(f"{lane}: every series needs exactly the forecaster and baseline protocols")
    r = json.loads(receipt)
    want = {"fixture": "FX-INF-NULL-01", "seed": str(SEED), "alpha": f"1/{ALPHA}", "months": TIME_UNITS,
            "districts_per_month": len(protocols), "hac_lag": LAG, "script_sha256": HARNESS_SHA256}
    if {k: r.get(k) for k in want} != want or not r["fresh_null_within_band"]:
        raise ValueError(f"{lane}: the receipt is not this lane's FX-INF-NULL-01 run, or it fails its band")
    regimes = r["regimes"]
    return {**spec, "claim": "SkillTest", "forecaster_protocol": forecaster, "baseline_protocol": baseline,
            "loss_differential": "d_t = mean over the lane's series s of QS(baseline, s, t) - QS(forecaster, s, t), "
                                 "QS the registered QuantileScore; t the target month",
            "test": "DM-HAC", "sided": "one-sided: the forecaster scores better", "hac_kernel": "Bartlett",
            "hac_lag": LAG, "sample_unit": "calendar_month", "time_units_at_analysis": TIME_UNITS,
            "series_per_time_unit": len(protocols),
            "test_family": {"FixedSingleLook": {"analysis_month": ANALYSIS_MONTH}},
            "alpha_i": f"1/{ALPHA}", "alpha_ledger_index": 1,
            "alpha_family": "primary public lanes RL-CON-01/02/03: FWER 0.025 by Bonferroni (ADR-FCST-05)",
            "delta_min": "0.3", "delta_min_unit": "SD of the per-period loss differential d_t",
            "futility": None, "nuisance_reestimation_months": [12, 18],
            "critical_value": repr(r["critical"]),
            "critical_value_basis": ("calibrated: the worst regime's (1 - alpha_i) null quantile" if r["calibrated"]
                                     else "normal (1 - alpha_i) quantile"),
            "size_receipt": {"path": str(RECEIPTS / f"{lane}.size.json"), "sha256": sha(receipt),
                             "script_sha256": r["script_sha256"]},
            "power_at_delta_min": {k: repr(v["power"]) for k, v in sorted(regimes.items())},
            "power_shortfall": any(v["power_shortfall"] for v in regimes.values())}


NUISANCE = {
    "estimates": "rho_d, the cross-sectional correlation of the lane's per-series loss differentials; phi, their "
                 "lag-1 autocorrelation; n_eff (plan App. D) and n_req at delta_min, computed from them",
    "data": "the witnessed first-print resolutions accrued by the re-estimation month; revised series only as "
            "ExploratoryRevised dependence sensitivity, never to confirm",
    "use": "planning labels only (P5B lane plan; GATE-DATA-RHO-01): no re-estimate changes the test, critical value, "
           "alpha_i, delta_min, futility rule or analysis month sealed in the lane's Day-1 record",
}


def amendment(base, recorded):
    """The amendment that adds the nuisance re-estimation procedure to a tested lane's Day-1 record.

    The records sealed on 2026-12-01 fix the re-estimation months but not the procedure GATE-FCST-01 also names. A
    sealed record is never rewritten, so the procedure follows as one amendment per tested lane. It binds the
    record's digest, adds only a field the record lacks, and must itself be sealed before the lane's cutoff."""
    p = base["registration"]
    if p["claim"] != "SkillTest":
        raise ValueError(f"{p['lane']} has no test, so no nuisance re-estimation")
    return {"schema": SCHEMA, "lane": p["lane"], "amends": base["sha256"], "recorded_at": stamp(recorded),
            "information_cutoff": p["information_cutoff"],
            "nuisance_reestimation_procedure": {**NUISANCE, "months": p["nuisance_reestimation_months"]}}


def testspec(rows, lane):
    """A lane's Day-1 TestSpec: its record with the fields its amendment adds."""
    spec = dict(rows[(lane,)]["registration"])
    extra = rows.get((lane, "amendment"))
    if extra is not None:
        spec.update({k: v for k, v in extra["registration"].items() if k not in spec})
    return spec


def read_tape(path=None, load=None, *, root=ROOT):
    """Every Day-1 record, rebuilt from the bound tape prefix and receipt, and every amendment, rebuilt from its
    record; at most one of each per lane, and each sealed before the lane's earliest information cutoff."""
    del load  # witness.py passes a snapshot loader to lane tapes; Day-1 records bind their inputs themselves
    path = root / TAPE if path is None else path
    out = {}
    if not path.exists():
        return out
    seen = set()
    with path.open("rb") as stream:
        for n, line in enumerate(stream, 1):
            try:
                row = pl.parse_json(line)
                p = row["registration"]
                if canonical(row) + b"\n" != line or row["sha256"] != sha(canonical(p)) or p["schema"] != SCHEMA:
                    raise ValueError("noncanonical row, wrong digest or unknown schema")
                if "amends" in p:
                    base = out.get((p["lane"],))
                    if base is None or (p["lane"], "amendment") in out:
                        raise ValueError(f"an amendment for {p['lane']} without its record, or a second one")
                    if amendment(base, instant(p["recorded_at"])) != p:
                        raise ValueError("the amendment does not rebuild from the record it amends")
                    if instant(p["recorded_at"]) >= instant(p["information_cutoff"]):
                        raise ValueError("sealed at or after the lane's earliest information cutoff")
                    out[(p["lane"], "amendment")] = row
                    continue
                if p["lane"] in seen:
                    raise ValueError(f"a second Day-1 record for {p['lane']}")
                seen.add(p["lane"])
                prefix = (root / p["registrations_tape"]).read_bytes()[:p["registrations_tape_bytes"]]
                receipt = None
                if p["claim"] == "SkillTest":
                    receipt = (root / p["size_receipt"]["path"]).read_bytes()
                if build(p["lane"], prefix, receipt, instant(p["recorded_at"])) != p:
                    raise ValueError("the record does not rebuild from its tape prefix and receipt")
                if instant(p["recorded_at"]) >= instant(p["information_cutoff"]):
                    raise ValueError("sealed at or after the lane's earliest information cutoff")
                out[(p["lane"],)] = row
            except Refusal:
                raise
            except (ValueError, TypeError, KeyError, AttributeError, OSError) as err:
                raise Refusal(222, f"invalid Day-1 record {n}: {err}") from err
    return out


def load_snapshot(digest):
    raise ValueError("Day-1 records bind their inputs; there is no snapshot to load")


RERUN_REL_TOL = 1e-9


def departures(sealed, fresh, path=""):
    """Where a re-run receipt departs from the sealed one: any count, flag, string or key that differs, or a float
    more than RERUN_REL_TOL away. The harness draws Gaussians through the platform's libm (log, cos, sin), so a
    re-run on another platform can differ in the last bits of a float. Those errors are about 1e-15, far below the
    tolerance. A count or flag that changed would be a different result."""
    if isinstance(sealed, dict) and isinstance(fresh, dict):
        if sealed.keys() != fresh.keys():
            return [path or "keys"]
        return [d for k in sorted(sealed) for d in departures(sealed[k], fresh[k], f"{path}.{k}" if path else k)]
    if type(sealed) is float and type(fresh) is float:
        return [] if math.isclose(sealed, fresh, rel_tol=RERUN_REL_TOL, abs_tol=0.0) else [path]
    return [] if type(sealed) is type(fresh) and sealed == fresh else [path]


def rerun(rows, *, root=ROOT):
    """Re-run each sealed receipt from its seed. The script digest may differ; every count, flag and string must
    match, and every float must agree to RERUN_REL_TOL (`departures`)."""
    for row in rows.values():
        p = row["registration"]
        if "amends" in p or p["claim"] != "SkillTest":
            continue
        sealed = json.loads((root / p["size_receipt"]["path"]).read_bytes())
        fresh = json.loads(receipt_bytes(p["series_per_time_unit"]))
        sealed.pop("script_sha256")
        fresh.pop("script_sha256")
        moved = departures(sealed, fresh)
        if moved:
            raise Refusal(222, f"{p['lane']}: the size receipt does not re-run from its seed: {', '.join(moved)}")


def write_new(path, data):
    """Create `path` with `data`; an existing file must already hold exactly those bytes."""
    if path.exists():
        if path.read_bytes() != data:
            raise Refusal(222, f"{path.name} exists with other bytes")
        return
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=path.parent) as tmp:
        tmp.write(data)
        tmp.flush()
        os.fsync(tmp.fileno())
        os.link(tmp.name, path)


def append_row(tape, spec):
    with tape.open("ab") as out:
        out.write(canonical({"registration": spec, "sha256": sha(canonical(spec))}) + b"\n")
        out.flush()
        os.fsync(out.fileno())


def seal(lanes, now, *, root=ROOT):
    """Append one Day-1 record per lane that has none, then the amendment of each tested lane that has none. Nothing
    sealed is ever rewritten."""
    tape = root / TAPE
    tape.parent.mkdir(parents=True, exist_ok=True)
    added = []
    with tape.with_name(tape.name + ".lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        existing = read_tape(tape, root=root)
        for lane in lanes:
            if (lane,) in existing:
                continue
            path = TESTED[lane][0] if lane in TESTED else UNTESTED[lane]
            prefix = (root / path).read_bytes()
            receipt = receipt_bytes(len(tape_facts(lane, path, prefix)[2])) if lane in TESTED else None
            spec = build(lane, prefix, receipt, now())
            if instant(spec["recorded_at"]) >= instant(spec["information_cutoff"]):
                raise Refusal(222, f"{lane}: its earliest information cutoff has passed; Day 1 is over")
            if receipt is not None:
                write_new(root / RECEIPTS / f"{lane}.size.json", receipt)
            append_row(tape, spec)
            added.append(lane)
        existing = read_tape(tape, root=root)
        for lane in lanes:
            if lane not in TESTED or (lane, "amendment") in existing:
                continue
            spec = amendment(existing[(lane,)], now())
            if instant(spec["recorded_at"]) >= instant(spec["information_cutoff"]):
                raise Refusal(222, f"{lane}: its earliest information cutoff has passed; Day 1 is over")
            append_row(tape, spec)
            added.append(f"{lane} amendment")
    read_tape(tape, root=root)
    return added


def summary(rows):
    """Counts for `verify`; a tested lane whose TestSpec lacks the nuisance re-estimation procedure is refused."""
    lanes = sorted(k[0] for k in rows if len(k) == 1)
    tested = [lane for lane in lanes if rows[(lane,)]["registration"]["claim"] == "SkillTest"]
    for lane in tested:
        if "nuisance_reestimation_procedure" not in testspec(rows, lane):
            raise Refusal(222, f"{lane}: its Day-1 TestSpec declares no nuisance re-estimation procedure")
    return {"records": len(lanes), "amendments": len(rows) - len(lanes), "skill_tests": tested}


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = parser.add_subparsers(dest="cmd", required=True)
    s = sub.add_parser("seal", help="seal each lane's Day-1 record and each tested lane's amendment, if missing")
    s.add_argument("--lane", action="append", choices=LANES, help="limit to these lanes (default: all four)")
    v = sub.add_parser("verify", help="rebuild every record from its tape prefix and receipt")
    v.add_argument("--rerun", action="store_true", help="also re-run each size receipt from its seed")
    args = parser.parse_args()
    if args.cmd == "seal":
        added = seal(args.lane or LANES, lambda: dt.datetime.now(dt.timezone.utc))
        print(json.dumps({"sealed": added}))
    else:
        rows = read_tape()
        if not rows:
            raise Refusal(222, "no Day-1 records")
        if args.rerun:
            rerun(rows)
        print(json.dumps({**summary(rows), "receipts_rerun": bool(args.rerun)}))


if __name__ == "__main__":
    try:
        main()
    except Refusal as exc:
        print(f"day1_testspec: {exc}", file=sys.stderr)
        sys.exit(exc.exit_class)
    except (OSError, ValueError, TypeError, KeyError) as exc:
        sys.exit(f"day1_testspec: {exc}")
