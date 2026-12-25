#!/usr/bin/env python3
"""What the weather rule of RL-CON-01-WX and RL-CON-02-WX would have done in every month since 2009 (BD-009).

    python3 -I tools/data_rho/wx_replay.py --write      the two files of REPLAYS and SUMMARY
    python3 -I tools/data_rho/wx_replay.py --check      the committed files are what the first snapshot gives

    fconc forecast calibration --input archive/forecasts/replays/rl-con-02-wx.json

Every number comes from the snapshot of the lanes' first registration, so it stays the same when new reports come in.
Each month is forecast from the reports saved before its cutoff and scored on what USGS first printed. A loss is the sum
of the pinball losses at the three levels, averaged over the month's series and then over the months.

SUMMARY compares the rule, over the months and series that both forecast, with
- `reference`: the registered baseline, the quantiles of the series' own changes in the 36 newest reports;
- `first_rule`: the rule that RL-CON-01 and RL-CON-02 registered first. It has no forecast for April, May and June;
- `other_years_weather`: the rule itself, fitted and run with the rain and cold of other years. The working days stay
  right. What it loses then is what the weather is worth.

It also puts the sealed test, with the registered weights of the months, on every span of 24 months.

A replay is no forecast. The rule was chosen on 2009 to 2017, but the years after were looked at too before it was
registered, so neither half is a clean test. The registered months are.
"""

import argparse
import hashlib
import importlib.util
import json
import multiprocessing
from pathlib import Path
import sys
import types

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "week1"))
import wx_preledger as wx

spec = importlib.util.spec_from_file_location("mis_replay", HERE / "mis_replay.py")
old = importlib.util.module_from_spec(spec)
spec.loader.exec_module(old)
model, ts, ROOT = wx.model, wx.ts, wx.pl.ROOT
REPLAYS = {lane: ROOT / f"archive/forecasts/replays/{lane.lower()}.json" for lane in wx.BASE}
SUMMARY = ROOT / "archive/forecasts/data_rho/wx_replay.json"
FIRST, CHOSEN = model.index("2009-01"), model.index("2017-12")
YEARS = 2004, 22  # the first year of the weather, and how many whole years there are
TURNS = 5, 11, 16


def replay(panel):
    """{month: {series: (did the range hold, loss of the rule, loss of the reference, the case)}}."""
    out = {}
    for t in range(FIRST, max(panel.saved) + 1):
        rule, reference = panel.forecast(t), panel.reference(t)
        row = {}
        for series in rule.keys() & reference.keys():
            outcome = panel.changes[series].get(t)
            if outcome is not None:
                low, _, high = rule[series]
                row[series] = (low <= outcome <= high, model.score(rule[series], outcome),
                               model.score(reference[series], outcome),
                               old.calibration_in.case(rule[series], reference[series], outcome))
        if row:
            out[t] = dict(sorted(row.items()))
    return out


def turned(weather, by):
    """The same working days, with the rain and cold of the year `by` years later, starting over after the last."""
    first, count = YEARS
    return {t: (*w[:2], *weather[(first + (t // 12 - first + by) % count) * 12 + t % 12][2:]) for t, w in weather.items()}


def by_month(cells, i, only=None):
    """{month: the mean of a loss}, over the series that `only` has too."""
    rows = {t: [c[i] for s, c in row.items() if only is None or s in only.get(t, ())] for t, row in cells.items()}
    return {t: sum(row) / len(row) for t, row in rows.items() if row}


def average(path, first=FIRST, last=10**6):
    some = [v for t, v in path.items() if first <= t <= last]
    return f"{sum(some) / len(some):.4f}"


def held(cells, first=FIRST, last=10**6):
    some = [c[0] for t, row in cells.items() if first <= t <= last for c in row.values()]
    return {"held": sum(some), "of": len(some), "share": f"{sum(some) / len(some):.3f}"}


def one(lane):
    panel = wx.load_snapshot(ts.FIRST_SNAPSHOT)[1][lane]
    cells, base = replay(panel), wx.BASE[lane]
    rule, reference = by_month(cells, 1), by_month(cells, 2)
    lead = {t: reference[t] - rule[t] for t in rule}
    weighted = {t: panel.month_weight(t) * v for t, v in lead.items() if panel.month_weight(t) is not None}
    halves = {"2009_to_2017": (FIRST, CHOSEN), "since_2018": (CHOSEN + 1, max(cells))}

    first_cells, _ = old.replay(old.Archive(), base)
    common = {t: row.keys() & cells.get(t, {}).keys() for t, row in first_cells.items()}
    against = {"months": sum(bool(v) for v in common.values()), "first_rule": average(by_month(first_cells, 1, common)),
               "rule": average(by_month(cells, 1, common)), "reference": average(by_month(cells, 2, common))}

    false = [average(by_month(replay(model.Panel(panel.changes, panel.saved, turned(panel.weather, by))), 1))
             for by in TURNS]

    record = ts.read_tape()[(lane,)]["registration"]
    months, critical = record["time_units_at_analysis"], float(record["critical_value"])
    spans = [[weighted.get(t) for t in range(at, at + months)] for at in range(min(weighted), max(weighted) - months + 2)]
    statistics = sorted(v for v in map(old.size.statistic, spans) if v is not None)
    ages = [t - panel.newest(t) for t in cells]
    summary = {
        "lane": lane,
        "targets": {"from_month": model.name(min(cells)), "to_month": model.name(max(cells)), "months": len(cells),
                    "months_ahead": {str(k): ages.count(k) for k in sorted(set(ages))}},
        "ranges": {"promised": "0.8", **held(cells), **{k: held(cells, *v) for k, v in halves.items()}},
        "loss": {"rule": average(rule), "reference": average(reference),
                 **{k: {"rule": average(rule, *v), "reference": average(reference, *v)} for k, v in halves.items()}},
        "ahead_of_reference_in": f"{sum(v > 0 for v in lead.values())} of {len(lead)} months",
        "reference_less_rule": old.compare(lead),
        "weighted_reference_less_rule": old.compare(weighted),
        "where_the_first_rule_has_a_forecast": against,
        "loss_with_other_years_weather": {f"{by} years on": v for by, v in zip(TURNS, false)},
        "sealed_test_on_past_spans": {"months": months, "critical_value": f"{critical:.3f}", "spans": len(statistics),
                                      "passed": sum(v > critical for v in statistics),
                                      "median_statistic": f"{statistics[len(statistics) // 2]:.2f}"},
    }
    shape = old.document(
        types.SimpleNamespace(joint={}, saved=panel.saved), base, cells,
        rule=f"{lane}'s rule {wx.RULE} on USGS cement surveys as issued and NOAA's weather", baseline=wx.REFERENCE,
        asked=sum(min(cells) <= t <= max(cells) for path in panel.changes.values() for t in path))
    return REPLAYS[lane], old.calibration_in.encode(shape), summary


def build():
    with multiprocessing.get_context("spawn").Pool(2) as pool:
        done = pool.map(one, wx.BASE)
    files = {path: text for path, text, _ in done}
    files[SUMMARY] = json.dumps({
        "schema": "WX-REPLAY-1", "snapshot_sha256": ts.FIRST_SNAPSHOT,
        "model_sha256": hashlib.sha256(Path(model.__file__).read_bytes()).hexdigest(),
        "note": "A replay on archived reports, and no evidence of skill: the rule was chosen after most of these months.",
        "lanes": [s for *_, s in done]}, indent=1) + "\n"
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
    print("stale: " + ", ".join(stale) + "; run --write" if stale else "the committed replays are what the snapshot gives")
    return 8 if stale else 0


if __name__ == "__main__":
    sys.exit(main())
