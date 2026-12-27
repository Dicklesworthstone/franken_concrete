#!/usr/bin/env python3
"""Tests of tools/twin/kiln_line.py: the heat that a whole kiln line takes."""

from fractions import Fraction
import hashlib
import importlib.util
import json
from pathlib import Path
import random
import sys
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("kiln_line", HERE / "kiln_line.py")
x = importlib.util.module_from_spec(spec)
sys.modules["kiln_line"] = x
spec.loader.exec_module(x)

TABLE = json.loads(x.TABLE.read_text(encoding="utf-8"))
GIVEN = json.loads((x.HOME / "enthalpy.json").read_text(encoding="utf-8"))
SOURCES = json.loads((x.HOME / "lines.json").read_text(encoding="utf-8"))
LINES = {row["id"]: row["line"] for row in SOURCES["lines"]}
H = x.Heats(TABLE["heats"])
PAPERS = Path.home() / ".local/share/franken_concrete/papers"


def solved(line, gain=None):
    return x.solve(H, x.settings(H, line), gain)


class Heats(unittest.TestCase):
    def test_known_reactions_at_25_degrees(self):
        """Heats of reaction that any handbook has, from the table's own numbers, in kJ per kilogram."""
        at = lambda name: TABLE["heats"]["mj_per_kg"][x.NAMES.index(name)][0]  # noqa: E731
        mol = lambda name: TABLE["heats"]["mg_per_mol"][x.NAMES.index(name)]  # noqa: E731
        calcite = (at("CaO") * mol("CaO") + at("CO2") * mol("CO2") - at("CaCO3") * mol("CaCO3")) / mol("CaCO3") / 10**6
        self.assertAlmostEqual(calcite, 1786, delta=5)      # 178.8 kJ/mol
        magnesite = (at("MgO") * mol("MgO") + at("CO2") * mol("CO2") - at("MgCO3") * mol("MgCO3")) / mol("MgCO3") / 10**6
        self.assertAlmostEqual(magnesite, 1402, delta=5)    # 118.2 kJ/mol
        self.assertAlmostEqual((at("H2O") - TABLE["heats"]["water_mj_per_kg"]) / 10**6, 2443, delta=3)
        alite = (at("C3S") * mol("C3S") - 3 * at("CaO") * mol("CaO") - at("SiO2") * mol("SiO2")) / mol("C3S") / 10**6
        self.assertAlmostEqual(alite, -515, delta=10)       # -117.6 kJ/mol

    def test_the_printed_rows_run_smoothly(self):
        """A misread digit would break the row of heat capacities that the steps of the printed column give."""
        for row in GIVEN["substances"]:
            held = [Fraction(p) * t if p else None for p, t in zip(row["printed_j_per_mol_k"], GIVEN["temperatures_k"])]
            steps = [float(b - a) for a, b in zip(held, held[1:]) if a is not None and b is not None]
            jumps = [abs(b / a - 1) for a, b in zip(steps, steps[1:])]
            # Quartz changes its form at 844 K, hematite its magnetism at 955 K, and quartz melts at 1700 K. Larnite's
            # last row is another form's.
            most = {"SiO2": 1.4, "C2S": 1.1, "Fe2O3": 0.14}.get(row["id"], 0.13)
            self.assertLess(max(jumps), most, row["id"])

    def test_temperature_undoes_heat(self):
        rng = random.Random(1)
        for _ in range(200):
            flow = [rng.randrange(0, 10**9) for _ in x.NAMES]
            at = rng.randrange(260 * x.K, 1900 * x.K)
            self.assertLessEqual(abs(H.temperature(flow, H.of(flow, at)) - at), 2)

    def test_gases_hold_what_the_janaf_tables_say(self):
        """Another table's heat from 298.15 to 1200 K, in kJ/mol."""
        for kind, want in ((x.N2, 28.109), (x.O2, 29.761), (x.CO2, 44.473), (x.H2O, 34.506)):
            flow = x.only(kind, x.KG)
            rise = (H.of(flow, 1200 * x.K) - H.of(flow, x.T0)) / 10**6 * H.mol[kind] / 10**6
            self.assertAlmostEqual(rise / want, 1, delta=0.003)

    def test_the_clinker_holds_what_plants_count_for_it(self):
        """0.186 + 0.000054 T kcal/kg C, in the audit of ELIZABETH, at 1450 C; the liquid's heat was set by it."""
        want = 4.1868 * (1450 * (0.186 + 0.000054 * 1450) - 25 * (0.186 + 0.000054 * 25))
        for name, line in LINES.items():
            p = x.settings(H, line)
            whole, _ = x.calcine(H, p["meal"], 10**6)
            clinker = x.phases(H, x.times(whole, x.KG, x.five(whole)), p["free_lime"])
            held = (x.between(H.curve(clinker, x.MELT), x.MELTS[1], 0) - H.of(clinker, x.T0)) / 10**6
            self.assertAlmostEqual(held, want, delta=8, msg=name)


class Parts(unittest.TestCase):
    def test_carbon_burns_as_it_should(self):
        gas, ash, oxygen, heat = x.burn(H, x.fuel({"c": "100", "gj_per_t": "32.8"}), x.KG)
        self.assertAlmostEqual(gas[x.CO2] / x.KG, 3.664, places=3)
        self.assertAlmostEqual(oxygen / x.KG, 2.664, places=3)
        self.assertEqual((sum(ash), heat), (0, 32_800_000_000))

    def test_the_air_leaves_the_oxygen_that_was_asked_for(self):
        fuel = x.fuel(LINES["CEMCAP-GS"]["kiln_fuel"])
        gas, _, oxygen, _ = x.burn(H, fuel, x.KG)
        for percent in (0, 20_000, 100_000):
            kg = x.air_for(H, gas, oxygen, percent)
            rest, left = x.dry(H, x.add(gas, x.spent(kg, oxygen)))
            self.assertAlmostEqual(left / (rest + left), percent / 10**6, places=6)
        # By hand, for 69% C, 4% H, 0.5% S and 9% O: 0.69 x 2.664 + 0.04 x 7.937 + 0.005 - 0.09 = 2.071 kg of oxygen,
        # and moist air is 22.91% oxygen.
        self.assertAlmostEqual(x.air_for(H, gas, oxygen, 0) / x.KG, 2.071 / 0.2291, delta=0.02)

    def test_bogue_by_hand(self):
        ox = [0] * 16
        for kind, percent in ((x.CAO, "66"), (x.SIO2, "22"), (x.AL2O3, "5"), (x.FE2O3, "3"), (x.MGO, "1.5")):
            ox[kind] = x.part(percent) * 1000
        found = x.phases(H, ox, 10**7)
        # 4.071 (CaO - free) - 7.600 SiO2 - 6.718 Al2O3 - 1.430 Fe2O3, and so on.
        for kind, want in ((x.C3S, 59.5), (x.C2S, 18.2), (x.C3A, 8.2), (x.C4AF, 9.1)):
            self.assertAlmostEqual(found[kind] / 10**7, want, delta=0.15)
        self.assertAlmostEqual(sum(found) / 10**7, 97.5, delta=0.01)
        with self.assertRaises(x.NoLine):
            x.phases(H, x.add(ox, x.only(x.SIO2, 10**8)), 10**7)

    def test_a_tower_of_two_stages_by_hand(self):
        """The top catches 90%, the calciner's cyclone 80%. What the kiln takes went once through each, and round."""
        down, up, fed = x.tower([900_000, 800_000])
        unit = 10**12
        self.assertAlmostEqual(down[1][1] / unit, 1, places=9)
        self.assertAlmostEqual(up[1][1] / unit, 0.25, places=9)             # 20 for each 80 caught
        self.assertAlmostEqual((down[0][0] + down[0][1]) / unit, 1.25, places=9)
        self.assertAlmostEqual((up[0][0] + up[0][1]) / unit, 1.25 / 9, places=9)
        self.assertAlmostEqual(fed / unit, 1 + 1.25 / 9, places=9)          # what is fed leaves for the kiln or the air

    def test_a_cooler_without_exchange_and_with_much(self):
        p = x.settings(H, LINES["CEMCAP-GS"])
        clinker = x.phases(H, x.calcine(H, p["meal"], 10**6)[0], 0)
        idle = x.cooler(H, p, clinker, x.KG, 0)
        self.assertEqual(idle["air_c"], p["air_c"])
        before = x.between(H.curve(clinker, x.MELT), p["burning_c"], 0) - p["cooler_loss"]
        self.assertEqual(idle["clinker"], before)
        busy = x.cooler(H, p, clinker, x.KG, 500_000_000)
        # Heat is only handed over.
        cold = H.of(x.air(p["cooling_air_kg"]), p["air_c"])
        warm = H.of(x.air(x.KG), busy["air_c"])
        self.assertLess(abs(before + cold - busy["clinker"] - busy["vent"] - warm), 10**4)
        self.assertLess(busy["clinker_c"], 60 * x.K + x.ZERO_C)


class Line(unittest.TestCase):
    def test_heat_mass_and_carbon_are_kept(self):
        """What goes in comes out, on 24 lines drawn at random. The balance is worked out from the formation heats and is
        no part of the search for the steady line."""
        rng, div, done = random.Random(44), x.div, 0
        for _ in range(36):
            line = dict(LINES[rng.choice(list(LINES))])
            n = rng.randint(2, 7)
            line["cyclones_pct"] = [str(rng.randint(70, 97)) for _ in range(n)]
            line["false_air_kg"] = [str(rng.randint(0, 60)) for _ in range(n)]
            line["calcined_pct"] = str(rng.randint(60, 98))
            line["kiln_o2_pct"] = str(rng.randint(1, 5))
            line["calciner_o2_pct"] = str(rng.randint(3, 6))
            line["meal_water_pct"] = str(rng.randint(0, 3))
            line["clinker_out_c"] = str(rng.randint(100, 300))
            line["kiln_dust_kg"] = str(rng.randint(0, 200))
            line["losses_mj"] = {name: str(rng.randint(0, 150)) for name in x.LOSSES}
            p = x.settings(H, line)
            try:
                r = x.solve(H, p, None)
            except x.NoLine:
                continue
            done += 1
            self.assertLess(abs(sum(v for _, v in r["comes"]) - sum(v for _, v in r["goes"])), 3 * 10**4)
            came = (r["fed"] + div(r["fed"] * p["meal_water"], 10**6) + r["kiln_kg"] + r["calciner_kg"]
                    + p["cooling_air_kg"] + p["kiln_primary"] + p["calciner_primary"] + sum(p["false_air"]))
            # The meal's and the fuels' analyses don't come to 100%: that part is no flow.
            missing = 10**6 - (sum(p["meal"]) // 1000 + p["clay_water"])
            came -= div(r["fed"] * missing, 10**6)
            for fuel, kg in ((p["kiln_fuel"], r["kiln_kg"]), (p["calciner_fuel"], r["calciner_kg"])):
                whole = sum(fuel[k] for k in x.ELEMENTS) - fuel["ash"] + fuel["ash"] * sum(fuel["ash_oxides"]) // 10**6
                came -= div(kg * (10**6 - whole), 10**6)
            went = x.KG + sum(r["exhaust"]) + r["dust"] + r["cooler"]["vent_kg"]
            self.assertLess(abs(came - went), x.KG // 200_000)
            # The gas has the carbon dioxide of the clinker's meal, and of the calcined meal that is lost at the top.
            stone = div(r["meal"] * p["meal"][x.CACO3], x.KG) * 44_010 // 100_087 + div(r["meal"] * p["meal"][x.MGCO3], x.KG) * 44_010 // 84_314
            _, up, _ = x.tower(p["cyclones"])
            self.assertTrue(stone * 0.9999 < r["stone"] <= stone * (1.0001 + up[0][1] / 10**12), line)
        self.assertGreaterEqual(done, 24)

    def test_the_four_lines(self):
        """The fuel within 3% of what others found, and the misses that the answer admits."""
        for row in TABLE["checks"]["lines"]:
            self.assertLessEqual(abs(Fraction(row["error_pct"])), 3, row["id"])
            if row["air_c"]:
                self.assertTrue(100 <= int(row["air_c"]) - int(row["told_air_c"]) <= 250, row)
        by = {row["id"]: row for row in TABLE["checks"]["lines"]}
        for name in ("ELIZABETH", "MUGHER"):
            self.assertTrue(130 <= -int(by[name]["exhaust_off_mj"]) <= 160, by[name])
            self.assertTrue(90 <= abs(int(by[name]["vent_off_mj"])) <= 135, by[name])
        self.assertLess(int(by["MUGHER"]["vent_off_mj"]) * int(by["ELIZABETH"]["vent_off_mj"]), 0)
        for row in by.values():
            self.assertTrue(22.5 <= Fraction(row["told_kiln_share_pct"]) < 28.5)

    def test_a_stage_more_or_less(self):
        """The European reference document, which nothing here was fitted to."""
        for row in TABLE["checks"]["stages"]:
            self.assertLessEqual(abs(int(row["told_mj_per_t"]) - int(row["bref_mj_per_t"])), 10, row)
        self.assertEqual([row["stages"] for row in TABLE["checks"]["stages"]], ["3", "4", "6"])

    def test_each_part_answers_the_right_way(self):
        line = LINES["CEMCAP-GS"]
        first = solved(line)
        heat = lambda **more: solved({**line, **more}, first["gain"])["heat"] - first["heat"]  # noqa: E731
        # More oxygen behind the calciner is more gas. In the kiln alone it only takes the calciner's air.
        self.assertGreater(heat(calciner_o2_pct="5"), 10 * 10**6)
        self.assertLess(abs(heat(kiln_o2_pct="4")), 10**6)
        self.assertGreater(heat(false_air_kg=["0", "0", "0", "0", "100"]), heat(false_air_kg=["100", "0", "0", "0", "0"]))
        self.assertGreater(heat(kiln_primary_air_kg="200"), 0)
        self.assertGreater(heat(meal_water_pct="1"), 0)
        self.assertLess(heat(cyclones_pct=["95.2", "90", "90", "90", "85"]), 0)
        more = {**line["losses_mj"], "kiln": "230"}
        # Heat lost in the kiln costs more fuel than it is worth, for that fuel makes more gas.
        self.assertGreater(heat(losses_mj=more), 50 * 10**6)

    def test_a_line_that_cannot_run(self):
        line = LINES["CEMCAP-GS"]
        for more, words in (({"cooling_air_kg": "900"}, "more air than"), ({"kiln_primary_air_kg": "900"}, "no hot air"),
                            ({"clinker_out_c": "20", "air_c": "30"}, "clinker_out_c"), ({"meal_water_pct": "15"}, "colder than 100"),
                            ({"cyclones_pct": ["95", "76"]}, "each stage")):
            with self.assertRaises(x.NoLine) as refused:
                solved({**line, **more})
            self.assertIn(words, str(refused.exception))
        with self.assertRaisesRegex(x.NoLine, "loses more heat"):
            solved({**line, "losses_mj": {**line["losses_mj"], "cooler": "1800"}}, solved(line)["gain"])


class Files(unittest.TestCase):
    def test_what_is_written_is_what_is_built(self):
        table = x.build()
        self.assertEqual(x.encode(table), x.TABLE.read_text(encoding="utf-8"))
        self.assertEqual(x.answers(table), x.ANSWERS.read_text(encoding="utf-8"))

    def test_the_papers_are_the_ones_that_were_read(self):
        kept = {row["sha256"] for row in SOURCES["lines"]} | {SOURCES["bref"]["sha256"], GIVEN["bulletin"]["sha256"], GIVEN["fitted"]["sha256"]}
        self.assertEqual(len(kept), 6)
        if not PAPERS.is_dir():
            self.skipTest("the papers are kept on one machine")
        here = {hashlib.sha256(p.read_bytes()).hexdigest() for p in PAPERS.glob("*.pdf")}
        self.assertEqual(kept - here, set())


if __name__ == "__main__":
    unittest.main()
