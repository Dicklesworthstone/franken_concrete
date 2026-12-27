#!/usr/bin/env python3
"""Tests of tools/twin/clinker_mix.py: the cheapest raw mix for a wanted clinker."""

from fractions import Fraction
import importlib.util
import json
from pathlib import Path
import random
import sys
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("clinker_mix", HERE / "clinker_mix.py")
x = importlib.util.module_from_spec(spec)
sys.modules["clinker_mix"] = x
spec.loader.exec_module(x)

ct = x.ct
TABLE = json.loads(ct.TABLE.read_text(encoding="utf-8"))
EXAMPLE = json.loads(x.EXAMPLE.read_text(encoding="utf-8"))
KNOWN = json.loads(x.ANSWERS.read_text(encoding="utf-8"))
ENDS = {"low": 1, "high": -1}


def copy(**more):
    return {**json.loads(json.dumps(EXAMPLE)), **more}


def reached(asked, fire, point):
    """Ratios, MgO and alkalis of the clinker in every member, straight from the burning rule, with fractions only."""
    fuels = [ct.fuel(TABLE, row) for row in fire["fuels"]]
    heat, major = Fraction(asked["heat_gj_per_t"]), Fraction(asked.get("major_pct", TABLE["major_pct"]))
    parts = sum(Fraction(f["share"]) for f in fuels)
    left = [sum(heat * f["share"] / parts * f["ash"] * (f["oxides"] + (f["salts"] or [0, 0]))[n] / f["gj"] for f in fuels)
            / ct.UNIT / 100 for n in range(7)]
    for member in asked["members"]:
        of = {a["lot"]: a for a in member["assays"]}
        drawn = [sum(t * Fraction(of[lot["id"]].get(name, "0")) for t, lot in zip(point, asked["lots"]))
                 for name in (*ct.OXIDES, *ct.ALKALIS)]
        room = major - sum(left[:5])
        c, s, a, f, m, k, n = (d * room / sum(drawn[:5]) + ash for d, ash in zip(drawn, left))
        yield {"lsf": 100 * c / (Fraction("2.8") * s + Fraction("1.18") * a + Fraction("0.65") * f), "sm": s / (a + f),
               "am": a / f, "clinker_mgo_pct": m, "clinker_na2oeq_pct": n + Fraction("0.658") * k,
               "made": sum(drawn[:5]) / room}


class Mix(unittest.TestCase):
    def test_a_mix_worked_by_hand(self):
        """No ash and two stones, lime L and clay C."""
        lots = [{"id": "L", "available_dry_t": "9000", "usd_per_dry_t": "4", "custody": "a", "loi_ref": "b"},
                {"id": "C", "available_dry_t": "9000", "usd_per_dry_t": "10", "custody": "c", "loi_ref": "d"}]
        assays = [{"lot": "L", "cao": "50", "sio2": "0", "al2o3": "0", "fe2o3": "0", "mgo": "0"},
                  {"lot": "C", "cao": "0", "sio2": "60", "al2o3": "20", "fe2o3": "10", "mgo": "0"}]
        asked = copy(lots=lots, members=[{"id": "m", "support": "s", "assays": assays}], limits={}, major_pct="100",
                     clinker_t="1000", fires=EXAMPLE["fires"][-1:],
                     windows={"lsf": {"low": "90", "high": "95"}, "sm": {"low": "1", "high": "3"}, "am": {"low": "1", "high": "3"}})
        # A tonne of clay takes 2.8 x 60 + 1.18 x 20 + 0.65 x 10 = 198.1% of lime at LSF 100, so 1.88195 t at 95: 3.7639 t
        # of L. Together they make 1.88195 + 0.9 = 2.78195 t of clinker. Clay is the dearer one, so lime goes to its limit.
        usd, point, said = x.mix(asked, TABLE, asked["fires"][0], exact=True)
        self.assertEqual([round(float(v), 6) for v in point], [round(3.7639 / 2.78195, 6), round(1 / 2.78195, 6)])
        self.assertEqual(round(float(usd), 6), round((4 * 3.7639 + 10) / 2.78195, 6))
        self.assertEqual([(w["limit"], w["loosened_to"]) for w in said["worth"]], [("windows.lsf.high", "96.0")])
        # At LSF 96 the same sums give 1.90176 t of lime, 3.80352 t of L.
        cheaper = (4 * 3.80352 + 10) / 2.80176
        self.assertEqual(said["worth"][0]["saves_usd_per_t"], f"{float(usd) - cheaper:.3f}")

    def test_every_recipe_keeps_what_was_asked_for(self):
        """The recipes of all known questions, put through the burning rule with fractions and no rounding on the way."""
        seen = 0
        for one in KNOWN:
            asked = one["question"]
            made = Fraction(asked["clinker_t"])
            for fire, said in zip(asked["fires"], one["fires"]):
                usd, point, again = x.mix(asked, TABLE, fire)
                self.assertEqual(said, again)
                if point is None:
                    continue
                seen += 1
                for lot, tonnes in zip(asked["lots"], point):
                    self.assertTrue(0 <= tonnes * made <= Fraction(lot["available_dry_t"]))
                    self.assertEqual(usd, sum(t * Fraction(l["usd_per_dry_t"]) for t, l in zip(point, asked["lots"])))
                limits = asked["limits"]
                for got in reached(asked, fire, point):
                    # The analyses were rounded to a thousandth of a percent.
                    self.assertGreater(got["made"], 1 - Fraction(1, 20_000))
                    for name, window in asked["windows"].items():
                        slack = Fraction(1, 50) if name == "lsf" else Fraction(1, 500)
                        self.assertTrue(Fraction(window["low"]) - slack <= got[name] <= Fraction(window["high"]) + slack)
                    for name in ("clinker_mgo_pct", "clinker_na2oeq_pct"):
                        if name in limits:
                            self.assertLess(got[name], Fraction(limits[name]) + Fraction(1, 500))
        self.assertGreater(seen, 15)

    def test_the_answer_says_what_the_recipe_makes(self):
        for one in KNOWN[:5]:
            for fire, said in zip(one["question"]["fires"], one["fires"]):
                if not said["feasible"]:
                    continue
                point = x.mix(one["question"], TABLE, fire)[1]
                for got, member in zip(reached(one["question"], fire, point), said["members"]):
                    self.assertAlmostEqual(float(member["lsf"]), float(got["lsf"]), delta=0.051)
                    self.assertAlmostEqual(float(member["sm"]), float(got["sm"]), delta=0.0051)
                    self.assertAlmostEqual(float(member["am"]), float(got["am"]), delta=0.0051)
                    self.assertAlmostEqual(float(member["clinker"]["mgo"]), float(got["clinker_mgo_pct"]), delta=0.0051)
                    if member["alkalis"]:
                        self.assertAlmostEqual(float(member["alkalis"]["na2oeq_pct"]), float(got["clinker_na2oeq_pct"]), delta=0.0051)

    def test_rounding_the_analyses_costs_next_to_nothing(self):
        for one in KNOWN:
            for fire in one["question"]["fires"]:
                rounded, whole = (x.cheapest(one["question"], TABLE, fire, exact)[1] for exact in (False, True))
                self.assertEqual(rounded is None, whole is None)
                if whole is not None:
                    self.assertLess(abs(rounded - whole), Fraction(5, 1000))

    def test_no_neighbour_of_the_recipe_is_cheaper(self):
        """A little of one lot for another: whatever is cheaper breaks a limit."""
        rng = random.Random(4)
        for fire in EXAMPLE["fires"]:
            cost, rows, _ = x.program(EXAMPLE, *x.burnt(EXAMPLE, TABLE, fire))
            usd, point, _ = x.mix(EXAMPLE, TABLE, fire)
            for _ in range(3000):
                near = [max(Fraction(0), v + Fraction(rng.randint(-200, 200), 10_000)) for v in point]
                if sum(c * v for c, v in zip(cost, near)) < usd:
                    self.assertTrue(any(sum(a * v for a, v in zip(row, near)) > limit for row, limit in rows))

    def test_a_limit_gives_way_by_the_fewest_steps(self):
        """`enough_alone` lets a mix through, and a step less does not."""
        seen = 0
        for one in KNOWN:
            asked = one["question"]
            for fire, said in zip(asked["fires"], one["fires"]):
                for row in said.get("conflict", []):
                    if row["limit"] == x.IRON:  # the program's own limit, which the question can't loosen
                        self.assertIsNone(row["enough_alone"])
                        continue
                    works = lambda steps: x.cheapest(x.loosened(asked, row["limit"], steps)[0], TABLE, fire)[0] is not None  # noqa: B023,E731
                    if row["enough_alone"] is None:
                        self.assertFalse(works(x.MOST_STEPS))
                        continue
                    seen += 1
                    steps = next(n for n in range(1, x.MOST_STEPS + 1) if x.loosened(asked, row["limit"], n)[1] == row["enough_alone"])
                    self.assertTrue(works(steps))
                    self.assertFalse(works(steps - 1))
        self.assertGreater(seen, 8)

    def test_ash_wants_more_lime_in_the_feed_and_gas_wants_none(self):
        said = {row["id"]: row for row in KNOWN[0]["fires"]}
        gap = {name: [float(m["feed"]["lsf"]) - float(m["lsf"]) for m in row["members"]] for name, row in said.items()}
        self.assertTrue(all(abs(v) < 0.06 for v in gap["natural gas"]))
        self.assertTrue(all(1 < v < 5 for v in gap["Kentucky coal"]))
        # Powder River ash is rich in lime itself.
        self.assertTrue(all(0 < a < b for a, b in zip(gap["Powder River coal"], gap["Kentucky coal"])))
        # Coal ash brings clay, so gas needs more of the lot that is like coal ash.
        share = {name: float(row["recipe"][0]["feed_share_pct"]) for name, row in said.items()}
        self.assertLess(share["Kentucky coal"], share["natural gas"])

    def test_one_recipe_for_all_samples_costs_more_than_one_for_each(self):
        for one in KNOWN:
            for said in one["fires"]:
                alone = [row["alone_usd_per_t"] for row in said["members"]]
                if said["feasible"]:
                    self.assertTrue(all(float(usd) <= float(said["usd_per_t"]) for usd in alone))
                elif len(alone) == 1:
                    self.assertEqual(alone, [None])
        self.assertTrue(all(float(row["alone_usd_per_t"]) < float(said["usd_per_t"]) - 0.5
                            for said in KNOWN[0]["fires"] for row in said["members"]))

    def test_in_windows_half_as_wide_no_recipe_does_for_all_three_months(self):
        half = {name: {"low": low, "high": high} for name, low, high in (("lsf", "95", "97"), ("sm", "2.4", "2.6"), ("am", "1.4", "1.6"))}
        for fire in EXAMPLE["fires"]:
            self.assertIsNone(x.cheapest(copy(windows=half), TABLE, fire)[0])

    def test_the_known_answers_are_varied(self):
        fires = [fire for one in KNOWN for fire in one["fires"]]
        held = {row["limit"].split(".")[-1] if not row["limit"].startswith("windows") else row["limit"]
                for fire in fires for row in fire.get("worth", fire.get("conflict"))}
        self.assertLessEqual({"available_dry_t", "clinker_mgo_pct", "clinker_na2oeq_pct", "feed_so3_pct", "feed_cl_pct",
                              *(f"windows.{ratio}.{end}" for ratio in x.MODULI for end in ENDS)}, held)
        self.assertGreater(sum(not fire["feasible"] for fire in fires), 2)

    def test_the_files_follow_from_the_program(self):
        self.assertEqual(x.ANSWERS.read_bytes(), x.build())


if __name__ == "__main__":
    unittest.main()
