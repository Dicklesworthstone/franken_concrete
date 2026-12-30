#!/usr/bin/env python3
"""Tests of crates/fconc-world/reference/kiln_stock.py, which plays a cement plant from today's stock on, and of the
misses of sales that it plays with: do those of some years tell how far other years go?"""

import importlib.util
import json
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("kiln_stock", ROOT / "crates/fconc-world/reference/kiln_stock.py")
x = importlib.util.module_from_spec(spec)
spec.loader.exec_module(x)

TABLE = json.loads(x.TABLE.read_text(encoding="utf-8"))
ANSWERS = json.loads(x.ANSWERS.read_text(encoding="utf-8"))
# One ton of cement is a ton of clinker here, one ton is sold every day, and the kiln makes 1.1 t.
PLANT = {"store": 10_000_000, "silos": 10_000, "mills": 10_000, "factor": 1000, "overhaul": 30}
STOPS = [(1000, 500), (2000, 100)]


def play(clinker, start, bought=()):
    """60 days with 6 t of cement in stock: (short, first day, without room), and the stock on three days."""
    short, first, over, stock = x.course(PLANT, clinker, 6000, dict(bought), [[1_100_000] * 60], [1000] * 60, [start])
    return (short, first, over), [stock[day] for day in (4, 24, 59)]


class Days(unittest.TestCase):
    """The same numbers, with the reasons, as in crates/fconc-world/tests/kiln_stock.rs."""

    def test_an_overhaul_with_little_in_stock(self):
        self.assertEqual(play(2_000_000, 5), ((21_500, 13, 0), [8500, 0, 2500]))

    def test_bought_clinker_helps_when_it_fits(self):
        self.assertEqual(play(2_000_000, 5, [(8, 12_000_000)])[0], (9500, 25, 0))
        self.assertEqual(play(8_000_000, None, [(0, 12_000_000)])[0], (0, None, 6_100_000 + 59 * 100_000))

    def test_an_overhaul_that_is_under_way(self):
        self.assertEqual(play(2_000_000, -20), ((2000, 8, 0), [3000, 1500, 5000]))
        self.assertEqual(play(2_000_000, -30)[0][0], 0)

    def test_one_of_two_kilns_stands(self):
        def short(*starts):
            return x.course(PLANT, 2_000_000, 6000, {}, [[550_000] * 60] * 2, [1000] * 60, starts)[0]
        self.assertEqual([short(-20, None), short(-20, 10), short(-20, 30), short(-20, -20)], [0, 10_000, 8000, 2000])

    def test_the_kiln_goes_on_as_it_is_now(self):
        self.assertEqual(x.rest_of(STOPS, "runs", 1500), [(1500, 100), (1000, 500), (2000, 100)])
        self.assertEqual(x.minutes(x.rest_of(STOPS, "runs", 1500), 0, 2), [1440, 1060])
        self.assertEqual(x.rest_of(STOPS, "stands", 499), [(0, 1), (2000, 100), (1000, 500)])
        self.assertEqual(x.rest_of(STOPS, "stands", 599), [(0, 1), (1000, 500), (2000, 100)])
        self.assertEqual(x.rest_of(STOPS, None, 1200), [(0, 300), (2000, 100), (1000, 500)])


class Answers(unittest.TestCase):
    def test_a_kept_answer_is_of_this_program(self):
        # The others take minutes: `python3 crates/fconc-world/reference/kiln_stock.py --check` does all three.
        names = ["before_the_season.json", "in_the_overhaul.json", "one_of_two_stands.json"]
        self.assertEqual([row["file"] for row in ANSWERS], names)
        file = json.loads((x.EXAMPLES / ANSWERS[1]["file"]).read_text(encoding="utf-8"))
        self.assertEqual(x.supplied(file, TABLE), ANSWERS[1]["data"])

    def test_a_ship_saves_the_plant_in_its_overhaul(self):
        file = json.loads((x.EXAMPLES / ANSWERS[1]["file"]).read_text(encoding="utf-8"))
        plan = x.supplied(file | {"clinker_bought": []}, TABLE)["plan"]
        self.assertEqual((plan["plays_short"], plan["half_short_by"]), ("946", "2027-06-30"))
        self.assertEqual(ANSWERS[1]["data"]["plan"]["plays_short"], "206")

    def test_a_kept_answer_for_two_kilns_is_of_this_program(self):
        # Without its overhauls, which is one of the answers that the example keeps.
        file = json.loads((x.EXAMPLES / ANSWERS[2]["file"]).read_text(encoding="utf-8"))
        file.pop("overhaul")
        plan, kept = x.supplied(file, TABLE)["plan"], ANSWERS[2]["data"]["without_overhaul"]
        self.assertEqual({key: plan[key] for key in kept}, kept)

    def test_the_stock_and_the_plays_that_ran_short_fit_together(self):
        for row in ANSWERS:
            plan = row["data"]["plan"]
            counts = [int(end["plays_short"]) for end in plan["stock"]]
            self.assertEqual(counts, sorted(counts))
            self.assertEqual(counts[-1], int(plan["plays_short"]))
            for end in plan["stock"]:
                low, median, high = (int(end[key]) for key in ("one_in_ten_tons", "median_tons", "nine_in_ten_tons"))
                self.assertTrue(0 <= low <= median <= high, end)
                # By the day on which a tenth had run short, a tenth had run short.
                self.assertEqual(int(end["plays_short"]) >= 100, end["at_end_of"] >= plan["one_in_ten_short_by"])


class Luck(unittest.TestCase):
    """Which of the two real things decides, the kiln's stops or the sales? Tried on the plant in its overhaul."""

    @classmethod
    def setUpClass(cls):
        # Its file says how much of the time the kiln runs, so every record is stretched to the same share.
        cls.file = json.loads((x.EXAMPLES / "in_the_overhaul.json").read_text(encoding="utf-8"))
        assert cls.file["kiln"]["runs_percent"] == ANSWERS[1]["data"]["runs_percent"]

    def short(self, **other):
        plan = x.supplied(self.file, TABLE | other)["plan"]
        return int(plan["plays_short"]), int(plan["short_tons"])

    def test_the_stops_of_another_kiln_change_little(self):
        # Glens Falls, New York, May to September of 2003 to 2018, without its stops of two weeks and more.
        pairs, run = [], 0
        for record in json.loads((ROOT / "archive/twin/stops.json").read_text(encoding="utf-8"))["records"]:
            if record["kiln"] != "Glens Falls" or record["year"] == "2002":
                continue
            at = 0
            for start, length in ((int(a), int(n)) for a, n in record["stops"]):
                run, at = run + start - at, start + length
                if length < 14 * 24:
                    pairs.append([str(run), str(length)])
                    run = 0
            run += int(record["hours"]) - at
        self.assertEqual(len(pairs), 204)
        plays, tons = self.short(kiln=TABLE["kiln"] | {"stops": pairs})
        as_told = ANSWERS[1]["data"]["plan"]
        self.assertEqual((plays, tons), (224, 6319))
        self.assertEqual((as_told["plays_short"], as_told["short_tons"]), ("206", "5420"))

    def test_the_sales_decide(self):
        right = [[name, year, " ".join(["1000"] * 12)] for name, year, _ in TABLE["sales"]]
        self.assertEqual(self.short(sales=right), (0, 0))
        alone = ANSWERS[1]["data"]["one_plant"]["plan"]
        self.assertGreater(int(alone["short_tons"]), 3 * int(ANSWERS[1]["data"]["plan"]["short_tons"]))


class Misses(unittest.TestCase):
    """What a region sold in the next 3, 6 or 12 months, in thousandths of the same months a year before."""

    @classmethod
    def setUpClass(cls):
        cls.share = {row["name"]: [int(part) for part in row["share_ppm"]] for row in TABLE["regions"]}
        cls.rows = {(name, int(year)): [int(part) for part in parts.split()] for name, year, parts in TABLE["sales"]}
        cls.pairs = [(name, year) for name, year in cls.rows if (name, year + 1) in cls.rows]

    def total(self, weights, name, year, first, length):
        months = (self.rows[name, year] + self.rows[name, year + 1])[first:first + length]
        weights = [weights[(first + at) % 12] for at in range(length)]
        return sum(weight * month for weight, month in zip(weights, months)) / sum(weights)

    def within(self, learned, tried, length):
        """Percent of the tried years, begun in each month, between what a tenth and what nine tenths of the learned
        years fall below."""
        inside = count = 0
        for name, weights in self.share.items():
            for first in range(12):
                known = sorted(self.total(weights, *pair, first, length) for pair in self.pairs if pair[1] in learned)
                low, high = known[len(known) // 10], known[len(known) * 9 // 10 - 1]
                for year in tried:
                    if (name, year) in self.pairs:
                        inside += low <= self.total(weights, name, year, first, length) <= high
                        count += 1
        self.assertGreater(count, 1600)
        return round(100 * inside / count)

    def test_early_years_are_wide_enough_for_later_ones_and_not_the_other_way_round(self):
        # 80 would be right. The sales of 2007 to 2010 fell as none have since 2015, so each half alone tells another
        # story, and the command plays with both.
        early, late = range(2006, 2014), range(2015, 2023)
        self.assertEqual([self.within(early, late, length) for length in (3, 6, 12)], [90, 91, 94])
        self.assertEqual([self.within(late, early, length) for length in (3, 6, 12)], [59, 57, 54])


if __name__ == "__main__":
    unittest.main()
