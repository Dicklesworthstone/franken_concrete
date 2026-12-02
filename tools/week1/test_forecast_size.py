"""Known answers for the fixed-look forecast size rehearsal. Run with python3 -I."""

import json
import math
import subprocess
import sys
import tempfile
import runpy
from pathlib import Path
import unittest

h = runpy.run_path(str(Path(__file__).with_name("forecast_size.py")))


class SizeTests(unittest.TestCase):
    def test_exact_binomial_known_answers(self):
        for denom, k, prob in [(120, 111, .9909), (40, 297, .9910)]:
            band, nominal = h["binomial_band"](10_000, denom)
            self.assertEqual(band, k)
            self.assertAlmostEqual(float(nominal), prob, places=4)

    def test_time_units_hac_and_missing_months(self):
        panel = [[t + j for j in range(19)] for t in range(8)]
        monthly = h["mean_by_month"](panel)
        self.assertEqual(monthly, list(range(9, 17)))
        # Repeating districts does not increase the sample size.
        self.assertEqual(h["mean_by_month"]([r * 10 for r in panel]), monthly)
        self.assertIsNone(h["statistic"]([None, 2, 3, None, 2]))
        self.assertIsNone(h["statistic"]([1] * 8))
        # u=(-1.5, -0.5, 0, 0.5, 1.5); Bartlett total = 5 + 2*(.75*1.5-.5*.25-.25*1.5).
        self.assertAlmostEqual(h["statistic"]([1, 2, None, 3, 4]), 10 / math.sqrt(6.25))

    def test_deterministic_phase_separation(self):
        for regime in h["REGIMES"]:
            screen = h["draw"](25, "screen", regime, 16)
            self.assertEqual(screen, h["draw"](25, "screen", regime, 16))
            self.assertNotEqual(screen, h["draw"](25, "recheck", regime, 16))

    def test_receipt_accounts_for_all_draws_and_power_shortfall(self):
        # Smoke only; the public command always uses the preregistered 10,000 replicates per regime.
        r = h["rehearse"](1, 40, reps=40)
        self.assertEqual(r["small_t_fixture"]["time_units"], 8)
        self.assertEqual(r["small_t_fixture"]["panel_cells"], 152)
        for regime in r["regimes"].values():
            self.assertEqual(regime["power"], regime["alternative_rejections"] / 40)
            self.assertEqual(regime["power_shortfall"], regime["power"] < .8)
        self.assertEqual(r["fresh_null_within_band"],
                         all(s["fresh_null_rejections"] <= r["exact_binomial_max"] for s in r["regimes"].values()))

    def monthly_design(self):
        return {"lane": "RL-CON-01", "series": [f"district-{j}" for j in range(19)],
                "sample_unit": "calendar_month", "analysis_month": 8, "horizon_months": 1,
                "hac_lag": 3, "test": "DM-HAC-Bartlett", "test_family": "FixedSingleLook",
                "alpha": "1/120", "delta_min_sd": "0.4"}

    def test_lane_design_drives_each_phase(self):
        design = self.monthly_design()
        r = h["rehearse"](17, 120, reps=150, design=design)
        self.assertEqual(r["design"], design)
        self.assertEqual((r["months"], r["hac_lag"], r["districts_per_month"]), (8, 3, 19))
        for regime in h["REGIMES"]:
            for phase, shift, key in [("screen", 0, "screen_rejections"), ("alternative", .4, "alternative_rejections"),
                                      ("recheck", 0, "fresh_null_rejections")]:
                draws = h["draw"](17, phase, regime, 150, shift, months=8, districts=19, lag=3)
                threshold = r["normal_critical"] if phase == "screen" else r["critical"]
                self.assertEqual(h["exceed"](draws, threshold), r["regimes"][regime][key])
        for key, value in [("hac_lag", 8), ("horizon_months", 5), ("alpha", "1/40"), ("test", "other"),
                           ("analysis_month", True), ("delta_min_sd", "NaN"), ("series", ["x", "x"])]:
            with self.subTest(key=key), self.assertRaises(ValueError):
                h["rehearse"](1, 120, reps=20, design={**design, key: value})

    def test_monthly_panel_cli_and_sample_unit_refusal(self):
        design = self.monthly_design()
        rows = [{"month": f"2026-{t + 1:02d}", "loss_differences": {s: str(t + j) for j, s in enumerate(design["series"])}}
                for t in range(8)]
        panel = {"lane": "RL-CON-01", "sample_unit": "calendar_month", "time_units": 8, "months": rows}
        with tempfile.TemporaryDirectory() as directory:
            dfile, pfile = Path(directory) / "design", Path(directory) / "panel"
            dfile.write_text(json.dumps(design))
            command = [sys.executable, "-I", h["__file__"], "--design", str(dfile), "--panel", str(pfile)]
            pfile.write_text(json.dumps(panel))
            report = json.loads(subprocess.check_output(command))
            self.assertAlmostEqual(report["statistic"], h["statistic"](list(range(9, 17))))
            self.assertEqual((report["time_units"], report["observed_months"], report["skill_count"]), (8, 8, 0))
            for change in [{"time_units": 152}, {"sample_unit": "district_month"}, {"n_eff": 152}]:
                pfile.write_text(json.dumps({**panel, **change}))
                out = subprocess.run(command, capture_output=True, text=True)
                self.assertEqual(out.returncode, 3, out.stderr)
                self.assertIn("FCONC-REF-246", out.stderr)
        rows[1]["loss_differences"] = None
        result = h["panel_statistic"](design, panel)
        self.assertEqual((result["time_units"], result["observed_months"]), (8, 7))
        self.assertAlmostEqual(result["statistic"], h["statistic"]([9, None, 11, 12, 13, 14, 15, 16]))
        with self.assertRaisesRegex(ValueError, "full analysis window"):
            h["panel_statistic"](design, {**panel, "months": rows[:-1]})
        rows[2]["month"] = rows[3]["month"]
        with self.assertRaisesRegex(ValueError, "consecutive"):
            h["panel_statistic"](design, panel)
        rows[2]["month"] = "2026-03"
        rows[0]["loss_differences"].pop(design["series"][0])
        with self.assertRaisesRegex(ValueError, "complete series"):
            h["panel_statistic"](design, panel)


if __name__ == "__main__":
    unittest.main()
