#!/usr/bin/env python3
"""Tests of tools/twin/clinker_table.py: what the ash of a kiln's fuels does to its clinker."""

from fractions import Fraction
import hashlib
import importlib.util
import json
from pathlib import Path
import random
import sys
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("clinker_table", HERE / "clinker_table.py")
x = importlib.util.module_from_spec(spec)
sys.modules["clinker_table"] = x
spec.loader.exec_module(x)

TABLE = json.loads(x.TABLE.read_text(encoding="utf-8"))
CHECKS = TABLE["checks"]
COALS = {c["id"]: c for c in TABLE["coals"]}
EXAMPLE = json.loads(x.EXAMPLE.read_text(encoding="utf-8"))
PAPERS = Path.home() / ".local/share/franken_concrete/papers"


def ask(feed, heat, fuels, **more):
    q = {"heat_gj_per_t": heat, "feed": dict(zip(x.OXIDES, feed)), "fires": [{"id": "one", "fuels": fuels}], **more}
    return x.answer(TABLE, q)["fires"][0]


class Rule(unittest.TestCase):
    def test_an_ash_worked_by_hand(self):
        # 3 GJ/t from a fuel of 30 GJ/t with 20% ash: 100 kg of fuel and 20 of ash in a tonne of clinker.
        fuel = {"id": "coal", "heat_share_pct": "100", "gj_per_t": "30", "ash_pct": "20",
                "ash": dict(zip(x.OXIDES, ("0", "60", "30", "10", "0")))}
        said = ask(("70", "20", "6", "4", "0"), "3", [fuel], major_pct="100")
        self.assertEqual((said["ash_kg_per_t"], said["fuels"][0]["fuel_kg_per_t"]), ("20.0", "100.0"))
        self.assertEqual(said["clinker"], {"cao": "68.60", "sio2": "20.80", "al2o3": "6.48", "fe2o3": "4.12", "mgo": "0.00"})
        self.assertEqual((said["lsf"], said["sm"], said["am"]), ("100.1", "1.96", "1.57"))
        self.assertEqual(said["phases"], {"c3s": "71.8", "c2s": "5.5", "c3a": "10.2", "c4af": "12.5"})

    def test_whole_numbers_give_what_fractions_give(self):
        """The rule once more with fractions and without steps in between, on 300 random questions."""
        rng = random.Random(45)
        for _ in range(300):
            feed = [Fraction(rng.randint(a, b), 100) for a, b in ((4000, 6600), (1200, 2300), (250, 600), (150, 400), (0, 400))]
            heat, major = Fraction(rng.randint(28, 90), 10), Fraction(rng.randint(950, 995), 10)
            fuels = []
            for n in range(rng.randint(1, 4)):
                ox = [Fraction(rng.randint(0, 190), 10) for _ in x.OXIDES]
                fuels.append((Fraction(rng.randint(100, 9000), 100), Fraction(rng.randint(1000, 5000), 100),
                              Fraction(rng.randint(0, 300), 10), ox))
            parts = sum(f[0] for f in fuels)
            ash = [sum(heat * s / parts / g * a * ox[i] / 100 for s, g, a, ox in fuels) for i in range(5)]
            room = major - sum(ash)
            clinker = [f * room / sum(feed) + a for f, a in zip(feed, ash)]
            show = lambda v: str(float(v)) if v.denominator == 1 else f"{float(v):.4f}"  # noqa: E731
            q = [{"id": str(n), "heat_share_pct": show(s), "gj_per_t": show(g), "ash_pct": show(a),
                  "ash": {name: show(v) for name, v in zip(x.OXIDES, ox)}} for n, (s, g, a, ox) in enumerate(fuels)]
            said = ask([show(v) for v in feed], show(heat), q, major_pct=show(major))
            for name, exact in zip(x.OXIDES, clinker):
                self.assertLessEqual(abs(Fraction(said["clinker"][name]) - exact), Fraction(501, 10**5), name)
            lsf = 100 * clinker[0] / (Fraction(28, 10) * clinker[1] + Fraction(118, 100) * clinker[2] + Fraction(65, 100) * clinker[3])
            self.assertLessEqual(abs(Fraction(said["lsf"]) - lsf), Fraction(501, 10**4))

    def test_the_told_feed_gives_the_wanted_clinker(self):
        for fire in EXAMPLE["fires"]:
            first = x.answer(TABLE, {**EXAMPLE, "fires": [fire]})["fires"][0]
            feed = {k: Fraction(v) for k, v in EXAMPLE["feed"].items()}
            need = Fraction(first["feed_lsf_for_target"])
            feed["cao"] = need * (280 * feed["sio2"] + 118 * feed["al2o3"] + 65 * feed["fe2o3"]) / 10**4
            again = x.answer(TABLE, {**EXAMPLE, "feed": {k: str(float(v)) for k, v in feed.items()}, "fires": [fire]})
            self.assertAlmostEqual(float(again["fires"][0]["lsf"]), 95, delta=0.1)

    def test_a_wish_that_no_lime_meets_is_null(self):
        limestone = {"id": "limy", "heat_share_pct": "100", "gj_per_t": "5", "ash_pct": "30",
                     "ash": dict(zip(x.OXIDES, ("90", "1", "1", "1", "1")))}
        self.assertIsNone(ask(("43", "13", "3", "2", "2"), "12", [limestone], target_lsf="60")["feed_lsf_for_target"])

    def test_no_phases_with_little_alumina(self):
        gas = {"id": "gas", "heat_share_pct": "100", "gj_per_t": "50", "ash_pct": "0"}
        self.assertIsNone(ask(("39", "13", "1.2", "2", "2"), "4", [gas])["phases"])
        self.assertIsNotNone(ask(("39", "13", "1.3", "2", "2"), "4", [gas])["phases"])
        # Nor with more lime than the silica binds, or with too little for any alite.
        self.assertIsNone(ask(("44", "13", "3", "2", "2"), "4", [gas])["phases"])
        self.assertIsNone(ask(("28", "13", "3", "2", "2"), "4", [gas])["phases"])
        self.assertIsNotNone(ask(("42", "13", "3", "2", "2"), "4", [gas])["phases"])

    def test_alkalis_worked_by_hand(self):
        # The clinker of the first test: 20 kg of ash a tonne with 3% K2O and 1% Na2O; 98.0% of it is left to the feed.
        ash = dict(zip(x.OXIDES + x.ALKALIS, ("0", "60", "30", "10", "0", "3", "1")))
        fuel = {"id": "coal", "heat_share_pct": "100", "gj_per_t": "30", "ash_pct": "20", "ash": ash}
        q = {"heat_gj_per_t": "3", "major_pct": "100", "fires": [{"id": "one", "fuels": [fuel]}],
             "feed": dict(zip(x.OXIDES + x.ALKALIS, ("35", "10", "3", "2", "0", "0.25", "0.1")))}
        said = x.answer(TABLE, q)["fires"][0]["alkalis"]
        # 0.25 x 98/50 + 0.06 = 0.55; 0.1 x 98/50 + 0.02 = 0.216; 0.216 + 0.658 x 0.55 = 0.5779.
        self.assertEqual(said, {"k2o_pct": "0.55", "na2o_pct": "0.22", "na2oeq_pct": "0.58"})
        del q["feed"]["na2o"]
        self.assertIsNone(x.answer(TABLE, q)["fires"][0]["alkalis"])

    def test_halves_go_away_from_zero(self):
        self.assertEqual([x.rounded(Fraction(n, 100), 1) for n in (25, -25, 24, -4, 1005)], ["0.3", "-0.3", "0.2", "0.0", "10.1"])


class Burns(unittest.TestCase):
    def test_thirteen_burns_with_all_their_parts(self):
        found = x.burns()
        self.assertEqual(len(found), 13)
        for b in found:
            shares = sum(Fraction(f["heat_share_pct"]) for f in b["fuels"])
            self.assertLessEqual(abs(shares - 100), Fraction(3, 2), b["burn"])
            for what in ("kiln feed", "clinker"):
                self.assertTrue(all(b[what, "plant"][name] for name in x.OXIDES))
            # Feed keeps about 64% of its weight, and clinker is nearly all oxides.
            self.assertTrue(62 < sum(Fraction(b["kiln feed", "plant"][n]) for n in x.OXIDES) < 66)
            self.assertTrue(95 < sum(Fraction(b["clinker", "plant"][n]) for n in x.OXIDES) < 99)
        self.assertEqual(sum(("clinker", "laboratory") in b for b in found), 5)
        # Two misprints that are mended and three numbers in doubt; a fourth is a feed's.
        self.assertEqual([(b["burn"], f["what"]) for b in found for f in b["fuels"] if f["note"] and "other fuels" not in f["note"]],
                         [("CTP", "plastics"), ("CTS", "tires"), ("FT", x.COKE), ("B-CCTP", "coal"), ("B-CCTP", x.COKE)])
        self.assertEqual([r["burn"] for r in x.measured_cokes()], ["FT", "B-CCP", "RR", "GL"])

    def test_the_ash_explains_most_of_the_level_and_little_of_the_changes(self):
        number = lambda *path: float(self.at(*path))  # noqa: E731
        self.assertLess(abs(number("at_plant_heat", "mean")), number("ash_left_out", "mean") / 3)
        self.assertLess(number("at_plant_heat", "rms"), number("ash_left_out", "rms") / 2)
        self.assertLess(number("at_us_heat", "rms"), number("at_plant_heat", "rms"))
        # What the documents must go on saying: it does not tell one burn from the next. To name the mean is nearer.
        self.assertGreater(number("at_plant_heat", "apart"), 0.8 * number("ash_left_out", "apart"))
        self.assertLess(number("always_the_mean"), number("at_plant_heat", "apart") / 2)

    def test_the_potassium_stays_in_the_kiln(self):
        for heat in ("at_plant_heat", "at_us_heat"):
            number = lambda *path: float(self.at("alkalis", heat, *path))  # noqa: E731
            self.assertTrue(95 <= number("k2o", "found_of_told_pct") <= 100)
            # This does tell one burn from the next, for litter, wood and grass bring some. Sodium does not.
            self.assertLess(number("k2o", "apart"), 0.7 * number("k2o", "always_the_mean"))
            self.assertGreater(number("na2oeq", "apart"), number("na2oeq", "always_the_mean"))
            self.assertLess(number("na2oeq", "rms"), 0.07)

    @staticmethod
    def at(*path):
        found = CHECKS
        for key in path:
            found = found[key]
        return found

    def test_the_plants_heat_is_that_of_the_burn_on_coal_alone(self):
        coal = next(b for b in x.burns() if b["burn"] == "C")["fuels"]
        self.assertEqual([f["heat_share_pct"] for f in coal], ["100"])
        heat = Fraction(19, 180) * Fraction(coal[0]["btu_per_lb"]) * x.GJ_PER_BTU_LB
        self.assertEqual(x.rounded(heat, 1), x.PLANT_HEAT)


class Coals(unittest.TestCase):
    def test_the_files_hold_every_sample_and_delivery(self):
        samples, deliveries = x.rows("coals.csv"), x.rows("deliveries.csv")
        # Means over benches ("AVE 3") have no number of their own. All the others are different samples.
        own = [r["sample"] for r in samples if "AVE" not in r["sample"]]
        self.assertEqual((len(samples), len(own), len(set(own))), (7430, 6523, 6523))
        measured = [tuple(r.values())[1:] for r in samples if float(r["cao"] or 0) > 0]
        self.assertEqual(len(measured), len(set(measured)), "one analysis stands there twice")
        self.assertEqual(len(deliveries), len({r["row"] for r in deliveries}))
        # Coal delivered to U.S. power plants in 2025, in million short tons.
        tons = sum(Fraction(r["short_tons"]) for r in deliveries if r["fuel"] != "PC")
        self.assertTrue(300 < tons / 10**6 < 500, float(tons))

    def test_what_is_known_of_american_coals(self):
        """Powder River coal is limy, coal of the Illinois basin is richer in iron than Utah's, and coke has next to no ash."""
        value = lambda coal, name: float(COALS[coal][name])  # noqa: E731
        self.assertGreater(value("WY-SUB", "cao"), 4 * value("KY-BIT", "cao"))
        self.assertGreater(value("IN-BIT", "fe2o3"), 3 * value("UT-BIT", "fe2o3"))
        self.assertLess(value("PETCOKE", "ash_pct"), 1)
        for coal in COALS.values():
            self.assertLess(sum(float(coal[name]) for name in x.OXIDES), 100, coal["id"])
            self.assertGreaterEqual(int(coal.get("samples_by_weight", 5)), x.FEWEST_SAMPLES)
            self.assertGreaterEqual(int(coal["samples"]), int(coal.get("samples_by_weight", 4)))
            self.assertGreaterEqual(int(coal["plants"]), x.FEWEST_PLANTS)
        # BTU per pound, as the trade speaks of these coals.
        self.assertAlmostEqual(value("WY-SUB", "gj_per_t") / 2.326e-3, 8700, delta=200)
        self.assertAlmostEqual(value("PA-BIT", "gj_per_t") / 2.326e-3, 12900, delta=300)

    def test_utahs_coal_worked_out_in_another_way(self):
        sent = [r for r in x.rows("deliveries.csv") if (r["mine_state"], r["fuel"]) == ("UT", "BIT")]
        plants = {r["plant"] for r in sent}
        means = []
        for plant in plants:
            own = [r for r in sent if r["plant"] == plant]
            tons = sum(float(r["short_tons"]) for r in own)
            means.append([sum(float(r["short_tons"]) * float(r[k]) for r in own) / tons for k in ("ash_pct", "mmbtu_per_ton")])
        # Four plants: the middle is halfway between the second and the third.
        self.assertEqual(len(plants), 4)
        ash, heat = (sum(sorted(m[n] for m in means)[1:3]) / 2 for n in (0, 1))
        self.assertAlmostEqual(ash, float(COALS["UT-BIT"]["ash_pct"]), delta=0.051)
        self.assertAlmostEqual(heat * 1.163, float(COALS["UT-BIT"]["gj_per_t"]), delta=0.0051)
        of = [r for r in x.rows("coals.csv") if (r["state"], r["estrank"]) == ("UTAH", "BITUMINOUS")]
        of = [r for r in of if all(r[n] and float(r[n]) > 0 for n in x.OXIDES) and ash / 2 <= float(r["gsash"]) <= 1.5 * ash]
        tons = {r["mine_county"]: 0.0 for r in sent}
        for r in sent:
            tons[r["mine_county"]] += float(r["short_tons"])
        of = [r for r in of if r["county"] in tons]
        self.assertEqual(str(len(of)), COALS["UT-BIT"]["samples"])
        # A sample's weight is its share of the county's ash, times the county's tons.
        whole = {county: sum(float(r["gsash"]) for r in of if r["county"] == county) for county in tons}
        weights = [tons[r["county"]] * float(r["gsash"]) / whole[r["county"]] for r in of]
        for name in x.OXIDES:
            mean = sum(w * float(r[name]) for w, r in zip(weights, of)) / sum(weights)
            self.assertAlmostEqual(mean, float(COALS["UT-BIT"][name]), delta=0.051)

    def test_one_plant_does_not_speak_for_a_state(self):
        """In Virginia one power plant burns waste coal with a third ash and takes most of the tons."""
        sent = [r for r in x.rows("deliveries.csv") if (r["mine_state"], r["fuel"]) == ("VA", "BIT")]
        tons = sum(float(r["short_tons"]) for r in sent)
        self.assertGreater(sum(float(r["short_tons"]) * float(r["ash_pct"]) for r in sent) / tons, 25)
        self.assertLess(float(COALS["VA-BIT"]["ash_pct"]), 10)

    def test_most_tons_name_a_county_that_the_samples_know(self):
        sampled = {(x.STATES.get(r["state"]), r["county"]) for r in x.rows("coals.csv")}
        sent = [r for r in x.rows("deliveries.csv") if f"{r['mine_state']}-{r['fuel']}" in COALS]
        known = sum(float(r["short_tons"]) for r in sent if (r["mine_state"], r["mine_county"]) in sampled)
        # USGS has no samples of the others, most of them from Marshall and Ohio counties in West Virginia.
        self.assertGreater(known / sum(float(r["short_tons"]) for r in sent), 0.9)
        least = {c["id"]: int(c["tons_from_sampled_counties_pct"]) for c in TABLE["coals"][:-1]}
        self.assertEqual({name for name, share in least.items() if share < 80}, {"WV-BIT", "ND-LIG"})

    def test_the_kilns_of_the_country_leave_half_the_ash_of_2003(self):
        years = {y["year"]: float(y["ash_kg_per_t"]) for y in TABLE["national"]["years"]}
        self.assertLess(years["2023"], 0.55 * years["2003"])
        with_coke = {y["year"]: float(y["ash_kg_per_t_with_the_burns_coke"]) for y in TABLE["national"]["years"]}
        self.assertTrue(all(with_coke[y] > years[y] for y in years))


class File(unittest.TestCase):
    def test_the_table_is_what_the_files_give(self):
        self.assertEqual(x.encode(x.build()), x.TABLE.read_bytes())
        self.assertEqual(x.answers(TABLE), x.ANSWERS.read_bytes())

    def test_usgs_archive_gives_the_file_of_coals(self):
        if not x.COALQUAL.exists():
            self.skipTest("USGS's archive is not on this machine")
        head, *found = x.samples()
        self.assertEqual([dict(zip(head, r)) for r in found], x.rows("coals.csv"))

    def test_the_stored_originals_are_the_ones_that_the_table_names(self):
        named = {"ofr97134.zip": "coals.csv", "akkapeddi_2008.pdf": "akkapeddi-2008", "folta_2010.pdf": "folta-2010"}
        here = {name: key for name, key in named.items() if (PAPERS / name).exists()}
        if not here:
            self.skipTest("the originals are not on this machine")
        for name, key in here.items():
            with (PAPERS / name).open("rb") as source:
                self.assertEqual(hashlib.file_digest(source, "sha256").hexdigest(), TABLE["sources"][key]["sha256"], name)


if __name__ == "__main__":
    unittest.main()
