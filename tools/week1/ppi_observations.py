#!/usr/bin/env python3
"""Inspect witnessed RL-CON-03 registrations and score each observed BLS API vintage descriptively."""

import argparse
from decimal import Decimal, ROUND_HALF_EVEN, localcontext
import fcntl
from fractions import Fraction
import json
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import capture
from export_verified_preledger import read_pinned_tape
import ppi_panel
import preledger as pl
import verify_capture
import witness

SOURCE = "BLS-01..08,14"
ENDPOINT = next(url for source, _, _, _, url in capture.SOURCES if source == SOURCE)


def change(current, previous):
    """The registered ln(PPI[t]/PPI[t-1]) scale, rounded half-even like the forecaster."""
    for value in (current, previous):
        if not isinstance(value, str) or not re.fullmatch(r"[0-9]+(?:\.[0-9]+)?", value) or Decimal(value) <= 0:
            raise ValueError("expected a positive decimal BLS monthly index")
    with localcontext() as ctx:
        ctx.prec, ctx.rounding = 50, ROUND_HALF_EVEN
        value = (Decimal(current) / Decimal(previous)).ln().quantize(Decimal("1e-12"))
        return format(value.normalize(), "f") if value else "0"


def pinball_loss(grid, outcome):
    """Unnormalized sum over the registered grid, matching QuantileForecast::score."""
    loss = Fraction(0)
    for point in grid:
        level = Fraction(point["level"])
        error = Fraction(outcome) - Fraction(point["value"])
        loss += Fraction(point["weight"]) * (level * error if error >= 0 else (level - 1) * error)
    return {"numerator": str(loss.numerator), "denominator": str(loss.denominator)}


def observations(raw, target, release, captured, pairs, states):
    """Extract both months from each series in these exact bytes. Keep other vintages separate."""
    body = pl.parse_json(raw)
    outcome, detail, _ = capture.bls_ok(body)
    if outcome != "Records":
        raise ValueError(f"expected BLS series panel: {detail}")
    by_series = {s["seriesID"]: s["data"] for s in body["Results"]["series"]}
    t = pl.month(target)
    result = {}
    for series, pair in zip(pl.SERIES, pairs, strict=True):
        registered = pair["candidate"]["target"]
        if registered["series"] != series or registered["period"] != target:
            raise ValueError("registration panel series or target mismatch")
        points = {pl.month(p["year"] + "-" + p["period"][1:]): p for p in by_series[series] if p["period"] != "M13"}
        if t not in points:
            result[series] = {"status": "TargetAbsent"}
            continue
        if captured < release:
            raise ValueError("BLS capture shows target before its registered publication time")
        current = points[t]
        if t - 1 not in points:
            result[series] = {"status": "PreviousMonthAbsent"}
            continue
        previous = points[t - 1]
        value = change(current["value"], previous["value"])
        verified_pair = all(states[pair[role]["registration_sha256"]][0] == "Witnessed"
                            for role in ("candidate", "baseline"))
        result[series] = {
            "status": "ObservedVintage", "index": current["value"], "previous_index": previous["value"],
            "preliminary": any(f.get("code") == "P" for f in current.get("footnotes", []) if f),
            "log_change": value,
            "candidate_loss": pinball_loss(pair["candidate"]["quantiles"], value) if verified_pair else None,
            "baseline_loss": pinball_loss(pair["baseline"]["quantiles"], value) if verified_pair else None,
        }
    return result


def api_vintages(target, release, pairs, states):
    with capture.MANIFEST.open("rb") as stream:
        fcntl.flock(stream, fcntl.LOCK_SH)
        manifest = stream.read()
    vintages = []
    for line in manifest.splitlines():
        row = pl.parse_json(line)
        if (row.get("schema") != capture.SCHEMA or row.get("source_id") != SOURCE
                or row.get("lane") != pl.LANE or row.get("captured_unix_us") is None):
            continue
        # A transport failure supplies no observed indices. All eligible stored rows replay.
        verified = verify_capture.verify(row, require_dates=False)
        if verified["fetch_outcome"] != "Records":
            continue
        if (row.get("method") != "POST" or row.get("url") != ENDPOINT or row.get("final_url") != ENDPOINT
                or row.get("http_status") != 200):
            raise ValueError("unexpected source for a BLS PPI response")
        raw = verify_capture.object_path(row).read_bytes()
        if pl.sha(raw) != verified["sha256"]:
            raise pl.Refusal(222, "BLS snapshot changed after verification")
        captured = pl.instant(verified["recorded_at"])
        vintages.append({"captured_at": pl.stamp(captured), "snapshot_sha256": verified["sha256"],
                         "series": observations(raw, target, release, captured, pairs, states)})
    return pl.sha(manifest), sorted(vintages, key=lambda v: (v["captured_at"], v["snapshot_sha256"]))


def assess(path, tape_sha256, target, *, replay=False):
    pl.month(target)
    rows = read_pinned_tape(path, tape_sha256)
    selected = [row for row in rows.values() if row["registration"]["target_period"] == target]
    if not selected:
        raise ValueError(f"no registration batch for {target}")
    panel = ppi_panel.build_panel(selected, {})
    records = witness.read_records(witness.witness_path(path))
    states = witness.status(path, rows=rows, records=records)
    release = pl.instant(selected[0]["registration"]["posted_release_at"])
    manifest_sha, vintages = api_vintages(target, release, panel["pairs"], states)
    # An API response has no immutable original-release identifier. A preliminary flag and a
    # matching release calendar are insufficient to promote any observation to FirstPrint.
    if replay:
        return panel
    return {
        "lane": pl.LANE, "target_period": target, "scheduled_release_at": pl.stamp(release),
        "forecast_tape_sha256": tape_sha256, "manifest_sha256": manifest_sha,
        "witness_sidecar_sha256": pl.sha(b"".join(witness.canonical(r) + b"\n" for r in records)) if records else None,
        "registrations": [{"registration_sha256": row["sha256"], "series": row["registration"]["series"],
                           "protocol": row["registration"]["learning_protocol"], "witness": states[row["sha256"]][0],
                           "witness_t_hi": states[row["sha256"]][1]} for row in selected],
        "settlement": "PendingOriginalRelease", "expected_pairs": str(len(panel["pairs"])),
        "settled_pairs": "0", "skill_count": "0", "api_vintages": vintages,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("tape", type=Path)
    parser.add_argument("tape_sha256")
    parser.add_argument("--target", required=True)
    parser.add_argument("--replay", action="store_true", help="emit the paired panel for fconc forecast replay")
    args = parser.parse_args()
    try:
        print(json.dumps(assess(args.tape, args.tape_sha256, args.target, replay=args.replay), sort_keys=True))
    except (ValueError, OSError, TypeError, KeyError, ArithmeticError) as err:
        parser.exit(getattr(err, "exit_class", 2), f"ppi_observations: {err}\n")


if __name__ == "__main__":
    main()
