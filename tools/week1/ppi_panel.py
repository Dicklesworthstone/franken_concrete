"""Translate one verified registration batch of any lane into a paired FMT-FORECAST-REPLAY-1 scenario."""

from collections import namedtuple
import datetime as dt

import preledger


EPOCH = dt.datetime(1970, 1, 1, tzinfo=dt.timezone.utc)
MICROSECOND = dt.timedelta(microseconds=1)
# The two protocols a lane registers, its series in panel order, and the source id its outcomes come from.
Design = namedtuple("Design", "lane candidate baseline series source")
PPI = Design(preledger.LANE, preledger.EMPIRICAL, preledger.SEASONAL, tuple(preledger.SERIES), "BLS-01..08,14")


def _micros(stamp):
    return (preledger.instant(stamp) - EPOCH) // MICROSECOND


def _registration(row, source):
    p = row["registration"]
    if row["sha256"] != preledger.sha(preledger.canonical(p)):
        raise preledger.Refusal(222, "registration differs from its original SHA-256")
    recorded = _micros(p["recorded_at"])
    cutoff = _micros(p["information_cutoff"])
    captured = _micros(p["input_captured_at"])
    if not captured <= recorded < cutoff:
        raise ValueError("replay requires available inputs and registration strictly before cutoff")
    return {
        "registration_sha256": row["sha256"],
        "author": p["forecaster"],
        "protocol": p["learning_protocol"],
        "build_sha256": p["build_sha256"],
        "target": {
            "lane": p["lane"],
            "series": p["series"],
            "period": p["target_period"],
            "measurand": p["measurand"],
            "unit": p["unit"],
            "support": p["basis"],
            "source": source,
            "vintage": p["resolution"],
        },
        "recorded_at_us": str(recorded),
        "information_cutoff_us": str(cutoff),
        "input_available_at_us": str(captured),
        # Lead from the original registration to the posted release, or to the cutoff where the publisher posts no
        # release time. It never depends on when the outcome was captured.
        "horizon_us": str(_micros(p["posted_release_at"] or p["information_cutoff"]) - recorded),
        "quantiles": [point.copy() for point in p["quantiles"]],
    }


def build_panel(registrations, outcomes, design=PPI):
    """Pair one period of verified tape envelopes with the per-series results of a settlement.

    Both readers verify source bytes upstream. The input snapshot is bound by the original
    registration hash. A resolution carries the SHA-256 of its own first-print source.
    """
    roles = {design.candidate: "candidate", design.baseline: "baseline"}
    pairs = {series: {} for series in design.series}
    batch = None
    for row in registrations:
        p = row["registration"]
        series, protocol = p["series"], p["learning_protocol"]
        if p["lane"] != design.lane or series not in pairs or protocol not in roles:
            raise ValueError(f"unexpected {design.lane} lane, series or protocol")
        identity = tuple(p[field] for field in (
            "target_period", "posted_release_at", "recorded_at", "information_cutoff",
            "input_snapshot_sha256", "input_captured_at", "build_sha256",
        ))
        if batch is not None and batch != identity:
            raise ValueError(f"forecast replay requires a single {design.lane} registration batch")
        batch = identity
        role = roles[protocol]
        if role in pairs[series]:
            raise ValueError(f"duplicate {role} registration for {series}")
        pairs[series][role] = _registration(row, design.source)

    if set(outcomes) - pairs.keys():
        raise ValueError("outcome for a series outside the panel")
    for series, pair in pairs.items():
        if pair.keys() != {"candidate", "baseline"}:
            raise ValueError(f"incomplete registration pair for {series}")
        target = pair["candidate"]["target"]
        if target != pair["baseline"]["target"]:
            raise ValueError(f"paired registration targets disagree for {series}")
        pair["resolution"] = None
        if series not in outcomes or outcomes[series]["status"] == "Unresolved":
            continue
        observed = outcomes[series]
        if observed["status"] != "Resolved":
            raise ValueError(f"unknown resolution status for {series}")
        pair["resolution"] = {
            "target": target.copy(),
            "vintage_kind": "FirstPrint",
            **{field: observed[field] for field in
               ("snapshot_sha256", "published_at_us", "captured_at_us", "outcome")},
        }

    return {
        "schema": "FMT-FORECAST-REPLAY-1",
        "lane": design.lane,
        "candidate_protocol": design.candidate,
        "baseline_protocol": design.baseline,
        "expected_series": list(design.series),
        "expected_periods": [batch[0]],
        "pairs": list(pairs.values()),
    }
