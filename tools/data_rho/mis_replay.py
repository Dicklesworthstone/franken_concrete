#!/usr/bin/env python3
"""What the two USGS lanes' forecast rule would have done in every month since 2005 (GATE-DATA-RHO-01; BD-009).

    python3 -I tools/data_rho/mis_replay.py --write      the two files of REPLAYS and SUMMARY
    python3 -I tools/data_rho/mis_replay.py --check      the committed files are what the archive gives

    fconc forecast calibration --input archive/forecasts/replays/rl-con-01.json

RL-CON-01 forecasts how cement shipments and clinker of each origin district change over a year, RL-CON-02 the
shipments to each destination. Their rule (mis_preledger.py) takes the changes of the year's months in one USGS report;
it needs six of them and reaches at most three months ahead. mis_vintages.jsonl holds each report as it was issued, so
the rule can be replayed on what was public before each cutoff, against the numbers first printed.

For each target month this takes the newest report that a forecaster could use: saved before the cutoff, one to three
months older than the target, with at least six months of its year. April, May and June never have one.

Three forecasts are scored on the same months with the lanes' registered score:
- `rule`: the registered forecaster, the 0.1, 0.5 and 0.9 quantiles of this year's changes;
- `point`: the registered baseline, the latest change at every level. It has no width;
- `climate`: the same quantiles of the series' first-printed changes in the last 36 reports before the cutoff, scored
  once 24 of them have one.

A forecast's loss is the sum of its pinball losses at the three levels, averaged over the month's series and then over
the months. The rows are the lane's own: no imports, no foreign countries and no subtotals.

SUMMARY also puts the lanes' sealed test (24 months, its statistic and its critical value from lanes.json) on every
span of 24 months that starts in an October, as the lanes' own does: how often it would have found that the rule beats
the point, and how often that it beats the climate.

SUMMARY also holds what planning needs: the correlation between series of the loss differential (point less rule), and
its correlation from one month to the next, each with a 95% upper bound from resampling whole years.

This is a replay and no forecast: nobody wrote these ranges down in advance. It counts for no skill, and it changes
nothing in the lanes' registered tests.
"""

import argparse
import datetime as dt
import hashlib
import importlib.util
import json
import math
import random
import sys
from decimal import Decimal
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
REPLAYS = {lane: ROOT / f"archive/forecasts/replays/{lane.lower()}.json" for lane in ("RL-CON-01", "RL-CON-02")}
SUMMARY = ROOT / "archive/forecasts/data_rho/mis_replay.json"
CLIMATE = 36  # reports behind the climate range
DRAWS = 2000

spec = importlib.util.spec_from_file_location("mis_archive", HERE / "mis_archive.py")
arc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(arc)
mis = arc.mis
size = arc._load("forecast_size", ROOT / "tools/week1/forecast_size.py")
LANES = ROOT / "archive/forecasts/lanes.json"
LEVELS = [float(q) for q in mis.LEVELS]


# --- what each report said ---------------------------------------------------------------------------------------------


def changes(issue, lane, month):
    """{series: ln X[month]/X[month - 12]} in one report; a series with a withheld or empty cell or no shipments is out.

    A destination that took no unblended cement counts with its blended cement alone, as in the lane's reader. USGS
    prints "0" there since 2024 and printed "--" before.
    """
    out = {}
    for tag, prefixes in mis.LANES[lane]:
        tables = [issue[prefix[1:]] for prefix in prefixes]
        for label in set.intersection(*map(set, tables)):
            if mis.SKIP.match(label) or label in ("Foreign imports", "Mountain:"):
                continue
            now, then = ([table[label].get(at, "") for table in tables] for at in (month, month - 12))
            if all(text.isdigit() for text in (*now, *then)) and sum(map(int, now)) and sum(map(int, then)):
                out[f"{tag}:{label}"] = math.log(sum(map(int, now)) / sum(map(int, then)))
    return out


class Archive:
    def __init__(self):
        issues = json.loads(arc.ISSUES.read_text())
        text = arc.VINTAGES.read_bytes()
        if hashlib.sha256(text).hexdigest() != issues["vintages"]["sha256"]:
            raise ValueError("mis_issues.json names other vintages")
        lines = [json.loads(line) for line in text.splitlines()]
        self.saved = {arc.index(row["month"]): dt.date.fromisoformat(row["saved_on"]) for row in issues["issues"]}
        self.issues = {at: arc.as_issued(lines, arc.name(at)) for at in self.saved}
        self.joint = {arc.index(month): arc.index(report) for month, report in issues["joint"].items()}

    def first(self, lane):
        """{month: {series: change}} as first printed; October 2007 came out with November."""
        reports = {**{at: at for at in self.issues}, **self.joint}
        return {at: changes(self.issues[report], lane, at) for at, report in reports.items()}


def cutoff(target):
    return mis.cutoff(arc.name(target)).date()


# --- the replay --------------------------------------------------------------------------------------------------------


def quantiles(values):
    """The rule's own inverse empirical quantiles, for any number of values."""
    return [float(v) for v in mis.predictions([Decimal(repr(v)) for v in values])[mis.EMPIRICAL]]


def loss(levels, outcome):
    return sum(max(q * (outcome - v), (q - 1) * (outcome - v)) for q, v in zip(LEVELS, levels))


def replay(archive, lane):
    """{target: {series: (did the rule's range hold, loss of rule, of point, of climate or None)}}, {target: report}."""
    first, out, used = archive.first(lane), {}, {}
    for target in sorted(first):
        cut = cutoff(target)
        known = [at for at, day in archive.saved.items() if day < cut and at < target]
        usable = [at for at in known if at >= target - mis.MAX_HORIZON and at % 12 + 1 >= mis.MIN_MONTHS]
        if not usable:
            continue
        report = used[target] = max(usable)
        year = [changes(archive.issues[report], lane, at) for at in range(report // 12 * 12, report + 1)]
        for series in sorted(set.intersection(*map(set, year)) & set(first[target])):
            outcome, path = first[target][series], [month[series] for month in year]
            low, middle, high = quantiles(path)
            past = [first[at][series] for at in sorted(known)[-CLIMATE:] if series in first[at]]
            out.setdefault(target, {})[series] = (
                low <= outcome <= high, loss((low, middle, high), outcome), loss([path[-1]] * 3, outcome),
                loss(quantiles(past), outcome) if len(past) >= CLIMATE * 2 // 3 else None)
    return out, used


# --- dependence --------------------------------------------------------------------------------------------------------


def dependence(cells):
    """(rho, phi, upper bound of rho, upper bound of phi, series) of the loss differentials, point less rule.

    Each series with 24 months or more is put on mean 0 and deviation 1. rho is then the mean product of two series in
    a month, and phi the mean product of the panel's monthly mean with that of the month before, over its variance.
    """
    values = {}
    for target, row in cells.items():
        for series, (_, rule, point, _) in row.items():
            values.setdefault(series, {})[target] = point - rule
    scaled = {}
    for series, path in values.items():
        if len(path) >= 24:
            mean = sum(path.values()) / len(path)
            spread = math.sqrt(sum((v - mean) ** 2 for v in path.values()) / len(path))
            scaled[series] = {target: (v - mean) / spread for target, v in path.items()}
    months = {}
    for path in scaled.values():
        for target, v in path.items():
            months.setdefault(target, []).append(v)
    center = {target: sum(row) / len(row) for target, row in months.items()}
    years = {}
    for target, row in months.items():
        # The forecast season runs from July to March, so a "year" starts in April.
        year = years.setdefault((target - 3) // 12, [0.0] * 6)
        year[0] += sum(row) ** 2 - sum(v * v for v in row)
        year[1] += len(row) * (len(row) - 1)
        if target - 1 in center:
            year[2] += center[target] * center[target - 1]
            year[3] += 1
        year[4] += center[target] ** 2
        year[5] += 1

    def estimate(some):
        total = [sum(year[i] for year in some) for i in range(6)]
        return total[0] / total[1], (total[2] / total[3]) / (total[4] / total[5])

    rng, blocks = random.Random(1), [years[y] for y in sorted(years)]
    draws = [estimate([rng.choice(blocks) for _ in blocks]) for _ in range(DRAWS)]
    upper = [sorted(d[i] for d in draws)[math.ceil(0.95 * DRAWS) - 1] for i in range(2)]
    rho, phi = estimate(blocks)
    return rho, phi, upper[0], upper[1], len(scaled)


# --- the files ---------------------------------------------------------------------------------------------------------


def micros(day):
    return str(int(dt.datetime(day.year, day.month, day.day, tzinfo=dt.timezone.utc).timestamp()) * 1_000_000)


def document(archive, lane, cells):
    """The replay as `fconc forecast calibration` reads it.

    Its alarm needs periods that do not overlap. So a target is left out where the last one kept was still open at its
    cutoff, which depends on dates alone. SUMMARY counts every target.
    """
    parts = [tag for tag, _ in mis.LANES[lane]] if len(mis.LANES[lane]) > 1 else []
    periods = []
    for target, row in cells.items():
        if periods and int(micros(cutoff(target))) < int(periods[-1]["resolved_us"]):
            continue
        held = {}
        for part in parts or ["all"]:
            some = [cell[0] for series, cell in row.items() if not parts or series.startswith(part + ":")]
            if some:
                held[part] = [str(sum(some)), str(len(some))]
        report = archive.joint.get(target, target)
        periods.append({"issued_us": micros(cutoff(target)),
                        "resolved_us": micros(max(archive.saved[report], cutoff(target) + dt.timedelta(1))),
                        "held": held})
    return {
        "schema": "FMT-CALIBRATION-IN-1",
        "subject": f"Replay of {lane}'s rule {mis.EMPIRICAL} on USGS cement surveys as issued: the range from level "
                   "0.1 to 0.9 for each series",
        "level": "0.8",
        "confidence": "0.9",
        "claim": None,
        "independent_periods": False,
        "least_periods": "20",
        "strata": [{"name": part, "least_periods": "20"} for part in parts],
        "monitor": {
            "filtration": "every report saved before the target's cutoff",
            "increments": "the share of a month's series whose range held, less the promised share",
            "budget": "0.01",
            "instance": "1",
            "restart": "a changed rule gets the next instance number and a smaller budget",
        },
        "periods": periods,
    }


def encode(data):
    """One period a line."""
    head = json.dumps({**data, "periods": []}, indent=1)
    assert head.endswith('"periods": []\n}')
    return head[:-len("[]\n}")] + "[\n  " + ",\n  ".join(map(json.dumps, data["periods"])) + "\n ]\n}\n"


def mean_by_month(cells, what):
    rows = {t: [what(cell) for cell in row.values() if cell[3] is not None] for t, row in cells.items()}
    return {t: sum(row) / len(row) for t, row in rows.items() if row}


def sealed_test(lane, cells):
    """The lane's Day-1 test on past spans of its own length: {baseline: how many it would have passed}, and spans."""
    record = next(row for row in json.loads(LANES.read_text())["lanes"] if row["lane"] == lane)["day1"]["record"]
    record = record.get("registration", record)
    months, critical = int(record["time_units_at_analysis"]), float(record["critical_value"])
    if (record["test"], int(record["hac_lag"])) != ("DM-HAC", size.LAG):
        raise ValueError(f"{lane}: the sealed test is another one")
    start = arc.index(record["first_target"]) % 12
    spans = [at for at in range(min(cells), max(cells) - months + 2) if at % 12 == start]
    passed = {}
    for name, i in (("point", 2), ("climate", 3)):
        # The registered loss is the mean over every series that has both forecasts.
        rows = {t: [cell[i] - cell[1] for cell in row.values() if cell[i] is not None] for t, row in cells.items()}
        path = {t: sum(row) / len(row) for t, row in rows.items() if row}
        values = [size.statistic([path.get(t) for t in range(at, at + months)]) for at in spans
                  if name == "point" or all(t in path for t in range(at, at + months) if t in cells)]
        passed[name] = {"spans": len(values), "passed": sum(v > critical for v in values),
                        "median_statistic": f"{sorted(values)[len(values) // 2]:.2f}"}
    return {"months": months, "critical_value": f"{critical:.3f}", "against": passed}


def compare(path):
    """The mean of a monthly path, its standard error with 12 lags (Newey and West), and its size in deviations."""
    values, n = list(path.values()), len(path)
    mean = sum(values) / n
    off = [v - mean for v in values]
    lag = [sum(a * b for a, b in zip(off, off[k:])) / n for k in range(13)]
    return {"mean": f"{mean:.4f}", "se": f"{math.sqrt((lag[0] + 2 * sum((1 - k / 13) * lag[k] for k in range(1, 13))) / n):.4f}",
            "in_monthly_sd": f"{mean / math.sqrt(lag[0] * n / (n - 1)):.2f}"}


def summary(archive, lane, cells, used):
    rho, phi, rho_upper, phi_upper, series = dependence(cells)
    every = [t for t in archive.first(lane) if min(cells) <= t <= max(cells)]
    whole = [cell for row in cells.values() for cell in row.values()]
    losses = {name: mean_by_month(cells, lambda cell, i=i: cell[i]) for i, name in ((1, "rule"), (2, "point"), (3, "climate"))}
    ahead = [target - report for target, report in used.items() if target in cells]
    return {
        "lane": lane,
        "targets": {"from_month": arc.name(min(cells)), "to_month": arc.name(max(cells)), "forecast": len(cells),
                    "of": len(every), "months_ahead": {str(h): ahead.count(h) for h in sorted(set(ahead))}},
        "ranges": {"promised": "0.8", "held": sum(cell[0] for cell in whole), "of": len(whole),
                   "share": f"{sum(cell[0] for cell in whole) / len(whole):.3f}"},
        "loss_months": len(losses["rule"]),
        "loss": {name: f"{sum(path.values()) / len(path):.4f}" for name, path in losses.items()},
        "point_less_rule": compare({t: losses["point"][t] - losses["rule"][t] for t in losses["rule"]}),
        "climate_less_rule": compare({t: losses["climate"][t] - losses["rule"][t] for t in losses["rule"]}),
        "sealed_test_on_past_spans": sealed_test(lane, cells),
        "dependence": {"series": series, "rho_d": f"{rho:.3f}", "rho_d_upper": f"{rho_upper:.3f}",
                       "phi": f"{phi:.3f}", "phi_upper": f"{phi_upper:.3f}"},
    }


def build():
    archive, files, lanes = Archive(), {}, []
    for lane, path in REPLAYS.items():
        cells, used = replay(archive, lane)
        files[path] = encode(document(archive, lane, cells))
        lanes.append(summary(archive, lane, cells, used))
    files[SUMMARY] = json.dumps({
        "schema": "MIS-REPLAY-1",
        "vintages_sha256": hashlib.sha256(arc.VINTAGES.read_bytes()).hexdigest(),
        "note": "A replay on archived reports. Planning quantities only: nothing here changes a registered test, and "
                "nothing here is evidence of skill.",
        "lanes": lanes,
    }, indent=1) + "\n"
    return files


def main():
    a = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    what = a.add_mutually_exclusive_group(required=True)
    what.add_argument("--write", action="store_true")
    what.add_argument("--check", action="store_true")
    args = a.parse_args()
    files = build()
    print(files[SUMMARY], end="")
    if args.write:
        for path, text in files.items():
            path.write_text(text)
        return 0
    stale = [str(path.relative_to(ROOT)) for path, text in files.items() if not path.is_file() or path.read_text() != text]
    print("stale: " + ", ".join(stale) + "; run --write" if stale else "the committed replays are what the archive gives")
    return 8 if stale else 0


if __name__ == "__main__":
    sys.exit(main())
