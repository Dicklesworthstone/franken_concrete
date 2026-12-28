#!/usr/bin/env python3
"""Tests of tools/twin/power_table.py and of crates/fconc-world/reference/mill_hours.py, which runs a mill on it."""

import datetime
import importlib.util
import io
import json
from pathlib import Path
import random
import sys
import tempfile
import unittest
from unittest import mock
import zipfile

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("power_table", HERE / "power_table.py")
x = importlib.util.module_from_spec(spec)
sys.modules["power_table"] = x
spec.loader.exec_module(x)

TABLE = json.loads(x.TABLE.read_text(encoding="utf-8"))
MILL = x.reference()


def best_of_all(prices, drawn, rate, kw, level, low, high, on, start, share, barred):
    """The least cost of any pattern of hours, found by trying each."""
    hours = len(prices)
    worth = sorted(prices)[(hours - 1) * share // 100] * kw
    least = None
    for pattern in range(1 << hours):
        was, cost, at = on, 0, level
        for h in range(hours):
            run = pattern >> h & 1
            cost += start if run and not was else 0
            was = run
            at += rate * run - drawn[h]
            if run and (at > high or h in barred):
                break
            cost += prices[h] * kw * run + max(low - at, 0) * MILL.SHORT
        else:
            total = cost * rate - at * worth
            least = total if least is None or total < least else least
    return least


class Prices(unittest.TestCase):
    def test_the_table_is_whole_and_agrees_with_itself(self):
        x.itself(TABLE)
        lengths = [len(row.split()) for _, _, row in TABLE["days"]]
        self.assertEqual(len(lengths), 2 * 1174)
        # Clocks went back on four Sundays and forward on three, in both areas.
        self.assertEqual((lengths.count(25), lengths.count(23)), (2 * 4, 2 * 3))

    def test_the_days_with_another_length_are_the_days_of_the_clock_change(self):
        for area, day, row in TABLE["days"]:
            date, hours = datetime.date.fromisoformat(day), len(row.split())
            if hours != 24:
                self.assertEqual((date.weekday(), date.month), (6, 11 if hours == 25 else 3), (area, day))

    def test_a_year_costs_what_the_operators_monitor_reports(self):
        # The operator's own market monitor: https://www.caiso.com, 2025 annual report. It weighs hours by demand, so
        # its $39 lies above both plain means' middle, and it saw no hour above $250.
        rows = {(row["area"], row["year"]): row for row in TABLE["by_year"]}
        south, north = (float(rows[area, "2025"]["mean_usd_per_mwh"]) for area in ("south", "north"))
        self.assertTrue(33 < south < 39 < north < 42, (south, north))
        self.assertTrue(all(float(rows[area, "2025"]["highest"]) < 250 for area in ("south", "north")))

    def test_cents_are_rounded_half_up(self):
        self.assertEqual([x.cents(word) for word in ("47.30918", "-0.005", "-0.00501", "0.005", "12", "-1.5")],
                         [4731, 0, -1, 1, 1200, -150])

    def test_a_missing_hour_or_a_second_price_is_refused(self):
        head = "INTERVALSTARTTIME_GMT,OPR_DT,NODE,MARKET_RUN_ID,LMP_TYPE,MW\n"
        start = datetime.datetime(2023, 10, 4, 7, tzinfo=datetime.timezone.utc)

        def line(hour, node, price="30.1"):
            at = start + datetime.timedelta(hours=hour)
            day = (at - datetime.timedelta(hours=7)).date()
            return f"{at.isoformat()},{day},{node},DAM,LMP,{price}\n"

        def read(lines):
            with tempfile.TemporaryDirectory() as folder:
                path = Path(folder) / "dam_2023-10-03.zip"
                body = io.BytesIO()
                with zipfile.ZipFile(body, "w") as inside:
                    inside.writestr("a.csv", head + "".join(lines))
                path.write_bytes(body.getvalue())
                return x.read([path])

        whole = [line(hour, node) for _, node, _ in x.AREAS for hour in range(24)]
        for lines, why in ((whole[:5] + whole[6:], "no price in south between"), (whole, "whole days"),
                           (whole + [line(3, "DLAP_SCE-APND", "31")], "another price")):
            with self.assertRaisesRegex(x.Refusal, why):
                read(lines)


class Plans(unittest.TestCase):
    def test_a_plan_is_the_best_of_all_patterns(self):
        rng = random.Random(3)
        for _ in range(120):
            hours, high = rng.randint(1, 9), rng.randint(150, 900)
            case = {
                "prices": [rng.randint(-900, 9000) for _ in range(hours)],
                "drawn": [rng.randint(20, 95) for _ in range(hours)],
                "rate": 100, "kw": rng.choice([800, 6000]), "level": rng.randint(0, high),
                "low": rng.choice([0, high // 3]), "high": high, "on": rng.random() < 0.5,
                "start": rng.choice([0, 20_000_000]), "share": rng.randint(0, 100),
                "barred": {h for h in range(hours) if rng.random() < 0.15},
            }
            chosen, cost = MILL.plan(**case)
            left = case["level"] + 100 * sum(chosen) - sum(case["drawn"])
            worth = sorted(case["prices"])[(hours - 1) * case["share"] // 100] * case["kw"]
            self.assertEqual(cost * 100 - left * worth, best_of_all(**case), case)
            self.assertFalse({h for h, run in enumerate(chosen) if run} & case["barred"])

    def test_a_plan_by_hand(self):
        # Half the hours are needed. The two cheap ones do, and they always leave 50 in the silo.
        run, cost = MILL.plan([5000, 1000, 6000, 1500], [50] * 4, 100, 1000, 100, 50, 400, False, 0, 50)
        self.assertEqual((run, cost), ([0, 1, 0, 1], 2_500_000))
        # At $30 a start the hour between the cheap ones is worth running through, if the mill can.
        run, _ = MILL.plan([5000, 1000, 1100, 1500], [50] * 4, 100, 1000, 100, 50, 400, False, 3_000_000, 50)
        self.assertEqual(run, [0, 1, 1, 0])

    def test_all_ways_meet_the_same_breakdowns_and_keep_the_books(self):
        prices, clock, begin = x.spans(TABLE, "south")
        prices, clock = prices[: begin + 24 * 60], clock[: begin + 24 * 60]
        for way in x.WAYS.values():
            played = MILL.year(prices, clock, begin, way, 75, 3, 6000, 20_000_000, 1)
            self.assertEqual(played["hours"], 24 * 60)
            half = 75 * 24 * 3 // 2
            self.assertEqual(played["level"], half + 100 * played["ran"] - 75 * played["hours"] + played["short"])

    def test_a_broken_mill_stands_even_if_the_silo_runs_empty(self):
        # It breaks at the first try and stands for 19 hours. The silo holds 600 and loses 50 an hour, so it is empty
        # after 12; the 350 of the other 7 hours are lacking. The mill runs the last 5 hours of the day.
        luck = {("stops", 0): 1, ("stop_length", 0): 19}
        with (mock.patch.object(MILL, "draw", lambda _, stream, hour: luck.get((stream, hour), 2)),
              mock.patch.object(MILL, "between", lambda word, low, high: word)):
            played = MILL.year([1000] * 24, list(range(24)), 0, "full", 50, 1, 6000, 0, 0, 100, 10)
        self.assertEqual((played["ran"], played["starts"], played["short"]), (5, 1, 350))

    def test_knowing_the_prices_is_never_dearer_than_guessing_them_by_much(self):
        for row in json.loads(x.ANSWERS.read_text(encoding="utf-8")):
            ways = {way["way"]: float(way["usd_per_mwh"]) for way in row["data"]["ways"]}
            self.assertLess(ways["planned"], ways["until_full"])
            self.assertLess(ways["all_known"], ways["planned"] + 0.05)
            self.assertTrue(all(float(way["not_delivered_percent"]) < 0.2 for way in row["data"]["ways"]))

    def test_the_answers_are_what_the_reference_gives(self):
        # One mill, which takes half a minute; `--answers` works out all of them.
        rows = json.loads(x.ANSWERS.read_text(encoding="utf-8"))
        self.assertEqual([row["args"] for row in rows],
                         [[w for key, value in asked.items() for w in (f"--{key}", value)] for asked in x.ASKED])
        self.assertEqual(x.answer(TABLE, x.ASKED[1]), rows[1]["data"])


if __name__ == "__main__":
    unittest.main()
