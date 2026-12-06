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


def archive_rows():
    with capture.MANIFEST.open("rb") as stream:
        fcntl.flock(stream, fcntl.LOCK_SH)
        manifest = stream.read()
    rows = [pl.parse_json(line) for line in manifest.splitlines()]
    return pl.sha(manifest), [row for row in rows
                              if row.get("schema") == capture.SCHEMA and row.get("source_id") == SOURCE
                              and row.get("lane") == pl.LANE and row.get("captured_unix_us") is not None]


def verified_bytes(row, *, url, method):
    verified = verify_capture.verify(row, require_dates=False)
    if verified["fetch_outcome"] != "Records":
        return None
    if (row.get("method") != method or row.get("url") != url or row.get("final_url") != url
            or row.get("http_status") != 200 or (method == "GET" and row.get("request_sha256") is not None)):
        raise ValueError("unexpected source for a BLS PPI response")
    raw = verify_capture.object_path(row).read_bytes()
    if pl.sha(raw) != verified["sha256"]:
        raise pl.Refusal(222, "BLS snapshot changed after verification")
    return raw


def api_vintages(rows, target, release, pairs, states):
    vintages = []
    for row in rows:
        if row.get("url") != ENDPOINT:
            continue
        raw = verified_bytes(row, url=ENDPOINT, method="POST")
        if raw is not None:
            captured = pl.instant(row["captured_at"])
            vintages.append({"captured_at": pl.stamp(captured), "snapshot_sha256": row["sha256"],
                             "series": observations(raw, target, release, captured, pairs, states)})
    return sorted(vintages, key=lambda v: (v["captured_at"], v["snapshot_sha256"]))


def original_edition(rows, target, release):
    """Reconstruct the dated report and its matching release notice from verified archive objects."""
    workbook_url, notice_url = capture.edition.urls(target, release)
    notices, workbooks = {}, {}
    excluded = []
    for row in sorted(rows, key=lambda r: (pl.instant(r["captured_at"]), r.get("sha256") or "")):
        url = row.get("url")
        if url not in (workbook_url, notice_url):
            continue
        raw = verified_bytes(row, url=url, method="GET")
        if raw is None:
            continue
        captured = pl.instant(row["captured_at"])
        if captured < release:
            raise ValueError("dated PPI edition captured before its publication clock")
        evidence = {"snapshot_sha256": row["sha256"], "captured_at": pl.stamp(captured), "url": url}
        if url == notice_url:
            capture.edition.check_notice(raw, target, release)
            notices.setdefault(row["sha256"], evidence)
            continue
        # A dated URL can serve corrected bytes. Require release-day publisher version evidence.
        refreshed = capture.refresh_time(row.get("last_modified"))
        if (refreshed is None or pl.instant(refreshed) > captured or
                pl.instant(refreshed).astimezone(capture.edition.NY).date() != release.astimezone(capture.edition.NY).date()):
            excluded.append({**evidence, "reason": "WorkbookVersionOutsideReleaseDayOrUnknown"})
            continue
        values = capture.edition.indices(capture.mis.sheets(raw), target, release, pl.SERIES)
        workbooks.setdefault(row["sha256"], {**evidence, "last_modified": refreshed, "series": values})

    # The HTML container itself may change; every accepted notice independently states the same
    # title and clock. Conflicting eligible workbook bytes have no automatic first-version ordering.
    notice = next(iter(notices.values()), None)
    if len(workbooks) > 1:
        return {"status": "ConflictingEditionVersions", "notice": notice,
                "workbooks": list(workbooks.values()), "excluded": excluded}, {}
    workbook = next(iter(workbooks.values()), None)
    evidence = {"status": "VerifiedEdition" if workbook and notice else "PendingOriginalRelease",
                "notice": notice, "workbook": workbook, "excluded": excluded}
    outcomes = {}
    if workbook and notice:
        if pl.instant(workbook["captured_at"]).astimezone(capture.edition.NY).date() != release.astimezone(capture.edition.NY).date():
            evidence["status"] = "RetrospectiveEdition"
            return evidence, {}
        available = workbook["captured_at"]
        for series, pair in workbook["series"].items():
            if None not in (pair["index"], pair["previous_index"]):
                outcomes[series] = {"status": "Resolved", "snapshot_sha256": workbook["snapshot_sha256"],
                                    "published_at_us": str(ppi_panel._micros(pl.stamp(release))),
                                    "captured_at_us": str(ppi_panel._micros(available)),
                                    "outcome": change(pair["index"], pair["previous_index"])}
    return evidence, outcomes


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
    manifest_sha, archived = archive_rows()
    edition, outcomes = original_edition(archived, target, release)
    eligible = {pair["candidate"]["target"]["series"] for pair in panel["pairs"]
                if all(states[pair[role]["registration_sha256"]][0] == "Witnessed"
                       for role in ("candidate", "baseline"))}
    paired = {key: value for key, value in outcomes.items() if key in eligible}
    if replay:
        return ppi_panel.build_panel(selected, paired)
    vintages = api_vintages(archived, target, release, panel["pairs"], states)
    return {
        "lane": pl.LANE, "target_period": target, "scheduled_release_at": pl.stamp(release),
        "forecast_tape_sha256": tape_sha256, "manifest_sha256": manifest_sha,
        "witness_sidecar_sha256": pl.sha(b"".join(witness.canonical(r) + b"\n" for r in records)) if records else None,
        "registrations": [{"registration_sha256": row["sha256"], "series": row["registration"]["series"],
                           "protocol": row["registration"]["learning_protocol"], "witness": states[row["sha256"]][0],
                           "witness_t_hi": states[row["sha256"]][1]} for row in selected],
        "settlement": ("Resolved" if len(paired) == len(panel["pairs"]) else
                       "PartialOrUnwitnessed" if edition["status"] == "VerifiedEdition" else edition["status"]),
        "expected_pairs": str(len(panel["pairs"])), "settled_pairs": str(len(paired)),
        "first_print": edition, "resolved_outcomes": paired, "skill_count": "0", "api_vintages": vintages,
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
