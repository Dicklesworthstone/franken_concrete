#!/usr/bin/env python3
"""The second implementation of `fconc yield causes`: its fixtures, tables and known answers, and how often it is right.

    python3 -I tools/batch/test_causes.py
"""

import re
import sys
import unittest
from fractions import Fraction as F
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import causes as C  # noqa: E402

ROOT = HERE.parents[1]


class Causes(unittest.TestCase):
    def test_the_stored_plants_and_answers_follow_from_the_script(self):
        for name, text in C.stored().items():
            self.assertEqual((C.FIXTURES / name).read_text(), text, name)

    def test_the_program_uses_the_same_tables(self):
        source = (ROOT / "crates/fconc-core/src/yield_causes.rs").read_text()

        def table(name):
            numbers = re.search(rf"const {name}: \[i128; 34\] = \[(.*?)\];", source, re.S).group(1)
            return [int(number.replace("_", "")) for number in re.findall(r"[\d_]+", numbers)]

        self.assertEqual(table("STEPS"), C.STEPS)
        self.assertEqual([F(value, 1000) for value in table("T")], C.T)
        self.assertEqual([F(value, 1000) for value in table("CHI")], C.CHI)

    def test_the_tables_are_those_of_the_distributions(self):
        try:
            from scipy import stats
        except ImportError:
            self.skipTest("SciPy is not here")
        for at, freedom in enumerate(C.STEPS):
            self.assertAlmostEqual(float(C.T[at]), stats.t.ppf(0.995, freedom), delta=6e-4)
            self.assertAlmostEqual(float(C.CHI[at]), stats.chi2.ppf(0.9, freedom), delta=6e-4)

    def test_readings_without_error_give_back_what_was_planted(self):
        """A scale that shows 100 for each 99, and cement that weighs 5/4 of what its level is taken for."""
        rows, stock = [{"day": "2026-09-01", "stock_lb": "160000"}], 160_000
        moved = zip((100, 0, 150, 50, 0, 200, 0, 100), (60, 75, 90, 40, 85, 70, 95, 55))
        for day, (truck, batch) in enumerate(moved, 2):
            stock += (truck - batch) * 800 + batch * 8
            rows.append({"day": f"2026-09-{day:02d}", "stock_lb": str(stock), "received_lb": str(truck * 1000),
                         "batched_lb": str(batch * 1000), "designed_lb": str(batch * 1000)})
        found = C.patterns(rows)
        self.assertEqual(found["with_batching"][:4], [F(1, 99)] * 3 + ["Above"])
        self.assertEqual(found["with_stock"][:4], [F(1, 4)] * 3 + ["Above"])
        self.assertEqual(found["variance"], 0)

    def test_two_gallons_of_water_make_concrete_lighter_by_what_the_weights_say(self):
        test = {"pcf": "142.8", "air_percent": "4", "airfree_pcf": "150"}
        self.assertEqual(C.decimal(C.extra_water(test), 4), "2.8068")

    def test_a_scale_is_judged_only_where_it_was_tested(self):
        test = C.plant("test", days=22, scale=0.007, test=True)["scale_test"]
        low, high = C.scale_error(test)
        self.assertTrue(F(6, 1000) < low < F(7, 1000) < high < F(8, 1000))
        for change in (
            {"test_weights_lb": "999"}, {"batches_to_lb": "8001"}, {"evidence": " "}, {"batches_from_lb": "0"},
            {"error_lb": "4000"},
        ):
            with self.assertRaises(C.Refused) as caught:
                C.scale_error({**test, **change})
            self.assertEqual(caught.exception.code, 110)

    def test_a_test_speaks_for_its_day(self):
        """Deliveries are short and the scale is right, but one test cannot tell this from a scale off on other days."""
        doc = C.plant("days", short=0.012, test=True)
        test = doc["scale_test"]

        def states(**change):
            return C.causes({**doc, "scale_test": {**test, **change}})["causes"]

        once, twice = states(), states(same_on=doc["readings"][-1]["day"])
        for cause in ("scale", "deliveries_or_losses", "dosing"):
            self.assertEqual(once[cause], "Indeterminate", cause)
        self.assertEqual([twice[cause] for cause in ("scale", "deliveries_or_losses", "dosing")],
                         ["RuledOut", "Indeterminate", "RuledOut"])
        for change in ({"adjusted_in_period": True}, {"same_on": "2026-09-18"}, {"same_on": "2027-09-18"}):
            with self.assertRaises(C.Refused) as caught:
                states(**change)
            self.assertEqual(caught.exception.code, 171, change)

    def test_a_scale_that_changed_unnoticed_leaves_the_truth_in_the_range(self):
        """It shows 1.4% too much for the first half, then nothing: the batches lack about 0.7% over the whole."""
        for run in range(3):
            doc = C.plant(f"changed/{run}", scale=0.014, test=True, until=22)
            for test in (doc["scale_test"], C.plant("right", test=True)["scale_test"]):
                answer = C.causes({**doc, "scale_test": test})
                low, high = float(answer["dosing"]["low"]), float(answer["dosing"]["high"])
                self.assertTrue(low <= -0.7 <= high, (low, high))
                self.assertNotEqual(answer["causes"]["dosing"], "RuledOut")

    def test_the_meter_shows_only_what_is_beyond_its_error(self):
        doc = C.plant("meter", tests=2, meter=True)

        def state(counted, error, pcf=None):
            rows = [{**row, "metered_gal_per_yd3": counted, "metered_error_gal_per_yd3": error,
                     **({"pcf": pcf} if pcf else {})} for row in doc["fresh_tests"]]
            return C.causes({**doc, "fresh_tests": rows})["causes"]["field_water"]

        self.assertEqual(state("0", "0.1"), "RuledOut")
        self.assertEqual(state("0.4", "0.5"), "NotSeen")
        self.assertEqual(state("0.9", "0.5"), "Shown")
        # A meter at 0 does not explain why the concrete is light: a hose on the site has no meter.
        self.assertEqual(state("0", "0.1", pcf="138"), "Indeterminate")
        # Nor do meters alone rule water out.
        rows = [{key: value for key, value in row.items() if key not in ("pcf", "air_percent", "airfree_pcf")}
                | {"metered_gal_per_yd3": "0"} for row in doc["fresh_tests"]]
        self.assertEqual(C.causes({**doc, "fresh_tests": rows})["causes"]["field_water"], "NotSeen")
        del rows[0]["metered_error_gal_per_yd3"]
        with self.assertRaises(C.Refused):
            C.causes({**doc, "fresh_tests": rows})

    def test_drawn_cement_stands_in_the_book(self):
        doc = C.plant("silo as assumed, drawn down", drawn=True)
        drawn = doc["draw_down"]
        rows = [row for row in doc["readings"] if row.get("other_lb")]
        self.assertEqual([(row["day"], row["other_lb"]) for row in rows], [("2026-09-28", drawn["weighed_lb"])])
        self.assertEqual(C.causes(doc)["causes"]["silo"], "RuledOut")
        self.assertEqual(C.causes({key: value for key, value in doc.items() if key != "draw_down"})["causes"]["silo"],
                         "NotSeen")

    def test_ranges_hold_the_truth_and_nothing_is_shown_without_its_measurement(self):
        """Forty plants with a scale off by 0.7% in silos whose cement is up to a third off: 99 in 100 should hold."""
        held = 0
        for run in range(40):
            density = (-0.35, -0.1, 0.0, 0.1, 0.2)[run % 5]
            answer = C.plant(f"held/{run}", scale=0.007, density=density, reading=0.005)
            found = C.patterns(answer["readings"])
            held += found["with_batching"][1] <= F(7, 1000) <= found["with_batching"][2]
            held += found["with_stock"][1] <= F(density).limit_denominator(100) <= found["with_stock"][2]
            self.assertNotIn("Shown", C.causes(answer)["causes"].values())
        self.assertGreaterEqual(held, 77)


if __name__ == "__main__":
    unittest.main()
