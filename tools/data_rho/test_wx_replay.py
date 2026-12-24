"""The replay of the weather rule: the committed files are what the snapshot gives, and the README says what they hold.

Run with python3 -I; no test touches the network or the object store. The rule itself is tested in test_wx_model.py.
"""

import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import unittest

spec = importlib.util.spec_from_file_location("wx_replay", Path(__file__).with_name("wx_replay.py"))
r = importlib.util.module_from_spec(spec)
spec.loader.exec_module(r)


def less(new, old):
    """By how many percent the first loss is smaller."""
    return round(100 * (1 - float(new) / float(old)))


class Replay(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.lanes = {row["lane"]: row for row in json.loads(r.SUMMARY.read_text())["lanes"]}
        cls.panel = r.wx.load_snapshot(r.ts.FIRST_SNAPSHOT)[1]["RL-CON-02-WX"]

    def test_the_committed_files_are_what_the_snapshot_gives(self):
        done = subprocess.run([sys.executable, "-I", r.__file__, "--check"], capture_output=True, text=True)
        self.assertEqual((done.returncode, done.stderr), (0, ""), done.stdout[-300:])
        self.assertTrue(done.stdout.endswith("the committed replays are what the snapshot gives\n"))

    def test_other_years_weather_keeps_the_calendar_and_every_month_of_weather(self):
        weather = self.panel.weather
        for by in r.TURNS:
            false = r.turned(weather, by)
            self.assertEqual({t: w[:2] for t, w in false.items()}, {t: w[:2] for t, w in weather.items()})
            may = r.model.index("2005-05")
            self.assertEqual(false[may][2:], weather[may + 12 * by][2:])
            # The 22 whole years only change places, so nothing about the weather is new or lost.
            whole = [t for t in weather if t // 12 < 2026]
            self.assertEqual(sorted(map(repr, (false[t][2:] for t in whole))),
                             sorted(map(repr, (weather[t][2:] for t in whole))))
            self.assertTrue(all(false[t][2:] != weather[t][2:] for t in whole))

    def test_each_month_uses_reports_older_than_its_cutoff(self):
        ages = [t - self.panel.newest(t) for t in range(r.FIRST, max(self.panel.saved) + 1)]
        self.assertTrue(all(self.panel.saved[t - age] < r.model.cutoff(t) for t, age in
                            zip(range(r.FIRST, max(self.panel.saved) + 1), ages)))
        self.assertGreaterEqual(min(ages), 1)

    def test_what_the_readme_says(self):
        text = " ".join((r.ROOT / "README.md").read_text().split())
        for lane, name in (("RL-CON-02-WX", "By destination"), ("RL-CON-01-WX", "By origin")):
            row = self.lanes[lane]
            common, turned = row["where_the_first_rule_has_a_forecast"], row["loss_with_other_years_weather"].values()
            cells = (less(common["rule"], common["first_rule"]), less(row["loss"]["rule"], row["loss"]["reference"]),
                     less(row["loss"]["rule"], sorted(turned)[1]))
            self.assertIn(f"| {name} | " + " | ".join(f"{v}%" for v in cells) + " |", text)
            self.assertIn(row["ahead_of_reference_in"], text)
        self.assertIn("in {passed} of {spans} past spans".format(**self.lanes["RL-CON-02-WX"]["sealed_test_on_past_spans"]),
                      text)
        self.assertIn("in {passed} for the origins".format(**self.lanes["RL-CON-01-WX"]["sealed_test_on_past_spans"]), text)
        rows = [json.loads(line)["registration"] for line in
                (r.ROOT / "archive/forecasts/rl-con-02-wx.jsonl").read_text().splitlines()]
        [total] = [row for row in rows if (row["target_period"], row["series"], row["learning_protocol"]) ==
                   ("2026-11", "T2a+T2b:Total shipments", r.wx.RULE)]
        low, middle, high = (100 * (r.old.math.exp(float(q["value"])) - 1) for q in total["quantiles"])
        self.assertIn(f"{middle:.1f}% more cement than in November 2025, with an 80% range from {low:.1f}% to {high:.1f}%",
                      text)


if __name__ == "__main__":
    unittest.main()
