#!/usr/bin/env python3
"""Tests of what a change in demand or a stopped kiln does to US cement (plan §44.30, BD-117).

The table is built again and compared with the archived one, and its last year with the table of USGS's newest report,
which another program read. The measuring is tried on made-up months whose answer is known.
`crates/fconc-cli/tests/twin_shock.rs` asks the command for the answers in `ANSWERS` and `MOVES`.
"""

import importlib.util
import json
import math
from pathlib import Path
import random
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("shock_table", HERE / "shock_table.py")
st = importlib.util.module_from_spec(spec)
spec.loader.exec_module(st)

TABLE = json.loads(st.TABLE.read_text(encoding="utf-8"))
MARKET = json.loads((st.ROOT / "archive/twin/market.json").read_text(encoding="utf-8"))
HAUL = json.loads(st.ht.TABLE.read_text(encoding="utf-8"))
YEAR = [MARKET["months"].index(month) for month in TABLE["year"]]
PLANTS = [d for d in st.LABELS if d != st.IMPORTS]
ORIGIN = {o["name"]: o for o in TABLE["origins"]}
# (district, kilns, first month, months) and what follows: clinker lost, shipped less by month, their range.
ANSWERS = {
    ("Kansas", 1, "2026-03", 2): ([32533, 54234], [2676, 7573, 7492, 5676, 4610, 4012, 2372], [24972, 43850]),
}
# (state, percent, first month, months) and what each origin ships more, in the table's order.
MOVES = {
    ("TX", -10, "2026-03", 2): [-11, -590, -361, -49, -699, -9305, -8271, -512, -363, -117, -4988, -17271, -109096,
                                -86780, -2920, -193, -2552, -174, -82079],
}


def made_up(rate, noise=0.0, seed=7):
    """Months in which demand never changes and shipments follow lost clinker at the given rates."""
    draw = random.Random(seed)
    n = len(st.MONTHS)
    shipped, clinker = {st.IMPORTS: [1000.0] * n}, {st.IMPORTS: [None] * n}
    for d in PLANTS:
        made = [1000 + draw.uniform(-300, 300) for _ in range(n)]
        clinker[d] = made
        shipped[d] = [5000 + sum(r * made[t - k] for k, r in enumerate(rate) if t >= k) + draw.gauss(0, noise)
                      if t >= len(rate) else None for t in range(n)]
    return shipped, clinker


class Archived(unittest.TestCase):
    def test_the_table_is_what_the_archive_gives(self):
        self.assertEqual(st.encode(st.build()), st.TABLE.read_bytes())

    def test_the_last_year_is_what_the_newest_report_says(self):
        """`market.json` was read from USGS's workbook of August 2026 by another program."""
        # USGS names two districts differently in its table of clinker.
        other = {"Indiana, Ohio": "Indiana and Ohio", "Idaho, Montana, Nevada, Oregon, Utah, Washington": PLANTS[-1]}
        made = {other.get(d["district"], d["district"]): d["months"] for d in MARKET["clinker_made"]}
        shipped = {d["district"]: d["months"] for d in MARKET["shipped_from"]}
        for d in PLANTS:
            self.assertEqual(ORIGIN[d]["shipped"], [shipped[d][i] for i in YEAR], d)
            self.assertEqual(ORIGIN[d]["clinker"], [made[d][i] for i in YEAR], d)
        taken = {d["destination"]: [str(int(d["portland"][i]) + int(d["blended"][i])) for i in YEAR]
                 for d in MARKET["destinations"]}
        for area in TABLE["areas"]:
            self.assertEqual(area["taken"], taken[area["name"]], area["name"])

    def test_the_map_keeps_everybodys_totals(self):
        months = [TABLE["year"].index(m) for m in TABLE["year"] if m.startswith("2026")]
        sent = [0.0] * len(TABLE["origins"])
        for area in TABLE["areas"]:
            shares = [int(x) for x in area["from"]]
            self.assertEqual(sum(shares), st.MILLION, area["name"])
            tons = sum(int(area["taken"][t]) for t in months)
            sent = [s + tons * share / st.MILLION for s, share in zip(sent, shares)]
        want = {o["name"]: int(o["tons"]) for o in HAUL["origins"]}
        want[st.IMPORTS] = sum(t for name, t in want.items() if name.startswith(st.ht.PORT))
        for origin, tons in zip(TABLE["origins"], sent):
            self.assertAlmostEqual(tons / want[origin["name"]], 1, delta=0.0005, msg=origin["name"])

    def test_the_stocks_add_up_to_the_yearbooks_own_totals(self):
        """Its totals: 5,320,000 t of clinker; 8,430,000 t of cement, of which importers hold 380,000 and Alaska and
        Hawaii 54,000. It rounds a total to three digits."""
        self.assertAlmostEqual(sum(int(ORIGIN[d]["clinker_stock"]) for d in PLANTS), 5_320_000, delta=5_000)
        self.assertAlmostEqual(sum(int(ORIGIN[d]["cement_stock"]) for d in PLANTS), 7_996_000, delta=5_000)
        self.assertEqual(sum(ORIGIN[d]["kilns"] for d in PLANTS), 125)
        self.assertAlmostEqual(sum(ORIGIN[d]["tons_a_day"] for d in PLANTS), 311_200, delta=200)

    def test_what_the_table_claims(self):
        demand, loss = TABLE["checks"]["demand"], TABLE["checks"]["loss"]
        errors = {name: float(x) for name, x in demand["from_2016"].items()}
        self.assertLess(errors["map"], errors["nation"])
        self.assertLess(errors["nation"], errors["year_before"])
        self.assertEqual(min(demand["tried_to_2015"], key=lambda k: float(demand["tried_to_2015"][k])),
                         TABLE["reach_km"])
        self.assertLess(float(loss["unseen"]["error_with"]), float(loss["unseen"]["error_without"]))
        # The texts say that the map cannot tell who steps in. A coin is ahead in 8 of 11 years in one of 9 tries.
        self.assertEqual(loss["neighbours"]["years"], "11")
        self.assertLess(int(loss["neighbours"]["years_ahead"]), 8)
        kilns = TABLE["checks"]["kilns"]
        self.assertEqual((kilns["months"], kilns["over_capacity"]), (str(18 * 44), "0"))
        self.assertGreater(float(kilns["rank_correlation_of_jumps_with_few_kilns"]), float(kilns["needed"]))


class Reading(unittest.TestCase):
    def cells(self, *rows):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "rows.jsonl"
            path.write_text("\n".join(json.dumps(r) for r in rows), encoding="utf-8")
            return st.read_archive(path)

    def test_the_newest_report_decides(self):
        found = self.cells(
            {"table": "4", "label": "Kansas", "cells": {"2006-01": [["2006-10", "5"], ["2006-11", "7"]]}},
            {"table": "4", "label": "Mountain:", "cells": {"2006-01": [["2006-10", "190043"], ["2006-11", ""]]}},
            {"table": "4", "label": "Ohio", "cells": {"2006-01": [["2006-10", "3"], ["2006-11", "W"]]}},
            {"table": "4", "label": "Iowa", "cells": {"2026-08": [["2026-08", "3"], ["2026-09", "9"]],
                                                      "2026-09": [["2026-09", "9"]]}})
        self.assertEqual(found, {("4", "Kansas"): {"2006-01": 7}, ("4", "Ohio"): {"2006-01": None},
                                 ("4", "Iowa"): {"2026-08": 3}})

    def small(self, **changes):
        cells = {("4", label): dict.fromkeys(st.MONTHS, 10) for label in ("Kansas", "Indiana", "Ohio", "Puerto Rico")}
        cells["4", "Grand total"] = dict.fromkeys(st.MONTHS, 40)
        for label, value in changes.items():
            cells["4", label.replace("_", " ")]["2010-05"] = value
        return st.by_district(cells, "4")

    def test_districts_are_merged_and_must_add_up(self):
        at = st.MONTHS.index("2010-05")
        self.assertEqual(self.small()["Indiana and Ohio"][at], 20)
        with self.assertRaisesRegex(st.Refusal, "do not add up in 2010-05"):
            self.small(Kansas=50)
        with self.assertRaisesRegex(st.Refusal, "do not add up in 2010-05"):
            self.small(Grand_total=60)

    def test_a_withheld_district_is_left_out_and_the_others_stay(self):
        at = st.MONTHS.index("2010-05")
        found = self.small(Ohio=None)
        self.assertIsNone(found["Indiana and Ohio"][at])
        self.assertEqual((found["Kansas"][at], found["Indiana and Ohio"][at + 1]), (10, 20))
        # USGS counted Ohio with Indiana in some reports: then the month adds up and nothing is missing.
        self.assertEqual(self.small(Ohio=None, Indiana=20)["Indiana and Ohio"][at], 20)

    def test_a_row_of_no_district_is_refused(self):
        with self.assertRaisesRegex(st.Refusal, "belong to no district"):
            st.by_district({("4", "Grand total"): {}, ("4", "Atlantis"): {}}, "4")


class Measuring(unittest.TestCase):
    def test_the_map_keeps_totals_and_falls_with_distance(self):
        cost, reach = [[100, 400, 250], [300, 50, 200]], 150
        sent = st.supply(cost, [70, 30], [40, 25, 35], reach, [0, 1, 2], 3, st.SETTLED)
        for row, tons in zip(sent, (70, 30)):
            self.assertAlmostEqual(sum(row), tons, places=2)
        for column, tons in zip(zip(*sent), (40, 25, 35)):
            self.assertAlmostEqual(sum(column), tons, places=6)
        odds = sent[0][0] * sent[1][1] / (sent[0][1] * sent[1][0])
        self.assertAlmostEqual(odds, math.exp(-(100 + 50 - 400 - 300) / reach), places=6)

    def test_equations(self):
        for x in st.solve([[0, 2], [4, 1]], [6, 11]), st.Sums.fit([self.sums([2, 3])]):
            self.assertAlmostEqual(x[0], 2)
            self.assertAlmostEqual(x[1], 3)
        with self.assertRaises(st.Refusal):
            st.solve([[1, 2], [2, 4]], [1, 2])

    def sums(self, true):
        found = st.Sums(2)
        for x in ([1.0, 0.5], [0.2, 2.0], [-1.0, 1.0]):
            found.row(x, sum(map(lambda a, b: a * b, true, x)))
        return found

    def test_a_known_loss_is_found_again(self):
        rate = [0.3, 0.1, 0.05, 0.0, -0.02, 0.2]
        even = [[1.0]] * len(st.LABELS)
        shipped, clinker = made_up(rate)
        shares = [[1.0 + i] for i in range(len(st.LABELS))]
        found, spread, checks = st.check_loss(shipped, clinker, [[50.0] * len(st.MONTHS)], shares)
        self.assertEqual(found, [round(r * st.MILLION) for r in rate])
        self.assertEqual((spread, checks["unseen"]["squares_explained"], checks["before"]), (0, "100.0", "0.00"))
        shipped, clinker = made_up([0.0] * 6, noise=100)
        found, spread, checks = st.check_loss(shipped, clinker, [[50.0] * len(st.MONTHS)], even)
        self.assertLess(abs(sum(found)), 4 * spread)
        self.assertLess(float(checks["unseen"]["squares_explained"]), 1.0)

    def test_the_range_holds_the_truth(self):
        """Made-up shipments follow the real clinker, with new noise every month and in every district."""
        cells = st.read_archive()
        clinker, steady = st.by_district(cells, "4"), {d: [1000] * len(st.MONTHS) for d in st.LABELS}
        odd = {d: ([0.0] * len(st.MONTHS), [None if t < st.YEAR or None in (row[t], row[t - st.YEAR])
                                           else row[t] - row[t - st.YEAR] for t in range(len(st.MONTHS))])
               for d, row in clinker.items() if d != st.IMPORTS}
        rows = {d: st.loss_rows(steady, {**dict.fromkeys(odd, ([None] * len(st.MONTHS),) * 2), d: pair},
                                st.CUT, len(st.MONTHS)) for d, pair in odd.items()}
        rate, tries, held = [0.08, 0.1, 0.07, 0.06, 0.05, 0.04], 150, 0
        draw = random.Random(1)
        size = {d: sum(filter(None, clinker[d])) / len(st.MONTHS) / 1000 for d in odd}
        for _ in range(tries):
            made = []
            for d, own in rows.items():
                noise = [draw.gauss(0, 0.05) for _ in st.MONTHS]
                made += [(t, [v / size[d] for v in x],
                          sum(r * v / size[d] for r, v in zip(rate, x)) + noise[t] - noise[t - st.YEAR])
                         for t, x, _ in own]
            found, spread = st.fit(made)
            held += abs(sum(found) - sum(rate)) <= st.WIDTH * spread
        # 90% of 150 tries is 135; fewer than 126 would come once in a hundred.
        self.assertGreaterEqual(held, 126)

    def test_a_loss_handed_over_by_the_map_is_told_apart(self):
        """If neighbours did step in as the map says, the check would show it."""
        share = [[math.exp(-abs(i - 5 * a) / 2) for a in range(4)] for i in range(len(st.LABELS))]
        turn = st.stand_ins(share)
        _, clinker = made_up([0.0] * 6)
        flat = [0.0] * len(st.MONTHS)
        odd = {d: (flat, [None if m is None else m - 1000 for m in clinker[d]]) for d in PLANTS}
        net, _ = st.handed_over(odd, turn)
        odd = {d: ([None if None in net[d][1][max(t - 1, 0):t + 1] else 0.4 * net[d][1][t] + 0.1 * net[d][1][t - 1]
                    for t in range(len(st.MONTHS))], odd[d][1]) for d in PLANTS}
        found = st.check_neighbours({d: [5000] * len(st.MONTHS) for d in st.LABELS}, odd, turn)
        self.assertEqual((found["squares_explained"], found["years_ahead"]), ("100.0", "11"))
        self.assertLess(float(found["loss_alone"]), 99)

    def test_the_reach_that_made_the_months_is_found(self):
        draw = random.Random(3)
        n = len(st.MONTHS)
        demand = [[1000 * (1 + 0.3 * draw.random()) for _ in range(n)] for _ in range(4)]
        maps = {}
        for reach in (100, 200, 400):
            maps[reach] = [[math.exp(-abs(i - 6 * a) * 60 / reach) for a in range(4)] for i in range(len(st.LABELS))]
        total = [sum(column) for column in zip(*maps[200])]
        shipped = {d: [sum(x / whole * row[t] for x, whole, row in zip(maps[200][i], total, demand)) for t in range(n)]
                   for i, d in enumerate(st.LABELS)}
        best = st.best_reach(shipped, demand, maps)
        checks = st.check_demand(shipped, demand, maps, best)
        self.assertEqual((best, checks["from_2016"]["map"], checks["months_ahead"]), (200, "0.00", str(n - st.CUT)))
        self.assertGreater(float(checks["from_2016"]["nation"]), 0)

    def test_everybody_else_takes_over(self):
        share = [[8, 0], [1, 5], [1, 5]]
        turn = st.stand_ins(share)
        self.assertEqual([row[0] for row in turn], [0, 0.5, 0.5])
        for d in range(3):
            self.assertAlmostEqual(sum(row[d] for row in turn), 1)

    def test_equal_ranks(self):
        self.assertAlmostEqual(st.rank_correlation([1, 2, 3], [10, 20, 90]), 1)
        self.assertAlmostEqual(st.rank_correlation([1, 1, 2, 2], [5, 5, 1, 1]), -1)
        self.assertAlmostEqual(st.rank_correlation([1, 1, 2], [1, 2, 3]), math.sqrt(3) / 2)


class Asking(unittest.TestCase):
    def test_stopped_kilns(self):
        for (district, kilns, start, months), (lost, less, wide) in ANSWERS.items():
            found = st.kilns_down(TABLE, district, kilns, start, months)
            self.assertEqual((found["clinker_lost"], found["shipped_less"], found["range"]), (lost, less, wide))
        # By hand: a third of 97,599 t is 32,533 t, and 82,264 of a million of those are 2,676 t.
        self.assertEqual([st.half_up(97_599, 3), st.half_up(32_533 * 82_264, st.MILLION)], [32_533, 2_676])
        whole = st.kilns_down(TABLE, "Kansas", 3, TABLE["year"][0], 12)
        self.assertEqual(whole["clinker_lost"], [int(x) for x in ORIGIN["Kansas"]["clinker"]])
        self.assertEqual(len(whole["shipped_less"]), 17)

    def test_a_change_in_demand_loses_no_ton(self):
        texas = [a for a in TABLE["areas"] if a["state"] == "TX"]
        first = TABLE["year"].index("2026-03")
        tons = [sum(int(x) for x in a["taken"][first:first + 2]) for a in texas]
        found = st.demand_moves(TABLE, "TX", -10, "2026-03", 2)
        self.assertEqual({("TX", -10, "2026-03", 2): found}, MOVES)
        self.assertEqual(sum(found), -sum(st.half_up(t, 10) for t in tons))
        self.assertEqual([-x for x in found], st.demand_moves(TABLE, "TX", 10, "2026-03", 2))
        self.assertEqual(sum(map(bool, st.demand_moves(TABLE, "TX", 0, "2026-03", 2))), 0)

    def test_what_cannot_be_asked(self):
        for ask in (lambda: st.kilns_down(TABLE, "Kansas", 4, "2026-03", 1),
                    lambda: st.kilns_down(TABLE, "Kansas", 0, "2026-03", 1),
                    lambda: st.kilns_down(TABLE, st.IMPORTS, 1, "2026-03", 1),
                    lambda: st.kilns_down(TABLE, "Kansas", 1, "2026-08", 2),
                    lambda: st.kilns_down(TABLE, "Kansas", 1, "2025-08", 1),
                    lambda: st.kilns_down(TABLE, "Kansas", 1, "2026-03", 0),
                    lambda: st.demand_moves(TABLE, "AK", 5, "2026-03", 1),
                    lambda: st.demand_moves(TABLE, "TX", -101, "2026-03", 1)):
            with self.assertRaises(st.Refusal):
                ask()


if __name__ == "__main__":
    unittest.main()
