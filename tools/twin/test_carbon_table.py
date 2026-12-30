#!/usr/bin/env python3
"""carbon_table.py against the rule's text, and kiln_carbon.py on sums done by hand and on the plan's known answers."""

import contextlib
from fractions import Fraction as F
import json
from pathlib import Path
import re
import shutil
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import carbon_table as ct

TABLE = json.loads(ct.TABLE.read_text(encoding="utf-8"))
FUELS = {row["name"]: row for row in TABLE["fuels"]}
KC = ct.reference()
RULE = KC.Rule(TABLE)
AVERAGE, TWO = (json.loads((ct.ROOT / "fixtures/kiln_carbon" / name).read_text(encoding="utf-8"))
                for name in ct.EXAMPLES)


def small(**more):
    """A kiln that made 2,205 short tons of clinker in January, which are 2,000 t, and nothing after it."""
    clinker = [{"month": f"{m:02d}", "short_tons": "0"} for m in range(1, 13)]
    clinker[0] = {"month": "01", "short_tons": "2205", "cao_pct": "65.5", "uncalcined_cao_pct": "0.5", "mgo_pct": "1.5"}
    return {"schema": "fconc.kiln.carbon.v1", "year": "2025", "cement_short_tons": "4410", "kilns": [{
        "name": "one", "clinker": clinker, "dust_not_returned": [],
        "raw_materials": [{"name": "feed", "dry_short_tons": "4410"}], "fuels": [], **more}]}


@contextlib.contextmanager
def a_copy():
    """The archived files in a folder of their own, where a test may spoil them."""
    with tempfile.TemporaryDirectory(prefix="fconc-carbon-") as where:
        root = Path(where).resolve()
        for path in [*ct.EXTRACT.iterdir(), ct.OLD_FUEL]:
            to = root / path.relative_to(ct.ROOT)
            to.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, to)
        moved = {name: root / getattr(ct, name).relative_to(ct.ROOT)
                 for name in ("EXTRACT", "FILES", "CEMENT", "FUEL", "OLD_FUEL", "SHEET")}
        words = tuple((name, moved["CEMENT" if path == ct.CEMENT else "FUEL"], text) for name, path, text in ct.WORDS)
        with mock.patch.multiple(ct, ROOT=root, WORDS=words, **moved):
            yield moved


def change(path, old, new):
    text = path.read_text(encoding="utf-8")
    if old not in text:
        raise AssertionError(f"{old!r} is not in {path}")
    path.write_text(text.replace(old, new, 1), encoding="utf-8")


class Table(unittest.TestCase):
    def test_it_is_what_the_archived_files_give(self):
        table = ct.build()
        self.assertEqual(ct.encode(table), ct.TABLE.read_bytes())
        self.assertEqual(ct.answers(table), ct.ANSWERS.read_bytes())
        with a_copy():
            self.assertEqual(ct.build(), table)

    def test_known_rows_of_the_rules_tables(self):
        rows = {name: [FUELS[name][key] for key in ("unit", "mmbtu_per_unit", "kg_co2_per_mmbtu", "kg_ch4_per_mmbtu",
                                                    "kg_n2o_per_mmbtu", "biogenic_pct")]
                for name in ("Bituminous", "Natural gas", "Tires", "Municipal Solid Waste")}
        self.assertEqual(rows, {
            "Bituminous": ["short tons", "24.93", "93.28", "0.011", "0.0016", "0"],
            "Natural gas": ["scf", "0.001026", "53.06", "0.001", "0.0001", "0"],
            "Tires": ["short tons", "28", "85.97", "0.032", "0.0042", "24"],
            "Municipal Solid Waste": ["short tons", "9.95", "90.7", "0.032", "0.0042", "60"]})
        self.assertEqual(len(FUELS), len(TABLE["fuels"]))
        self.assertEqual(sum(row["biogenic_pct"] == "100" for row in FUELS.values()),
                         sum(row["under"].startswith("Biomass") for row in FUELS.values()))

    def test_powers_of_ten(self):
        self.assertEqual(ct.power("1.026 × 10 −3"), F("0.001026"))
        self.assertEqual(ct.power("3.2 × 10 −02"), F("0.032"))
        self.assertEqual(ct.power("93.28"), F("93.28"))
        with self.assertRaises(ct.Refusal):
            ct.power("see note")

    def test_a_changed_document_is_refused(self):
        with a_copy() as files:
            change(files["CEMENT"], "portland cement", "Portland cement")
            with self.assertRaisesRegex(ct.Refusal, "is not the file that was fetched"):
                ct.build()
        with a_copy() as files:
            change(files["OLD_FUEL"], "93.28", "93.29")
            with self.assertRaisesRegex(ct.Refusal, "another one in the Code of 2023"):
                ct.build()
        with a_copy() as files:
            change(files["SHEET"], "ninety-two", "ninety-three")
            with self.assertRaisesRegex(ct.Refusal, "fact sheet"):
                ct.build()


class Arithmetic(unittest.TestCase):
    def test_the_plans_known_answers(self):
        """KA-B6-CO2-01 to -03 and KAT-CON-24."""
        one = {"cao_pct": "65.5", "uncalcined_cao_pct": "0.5", "mgo_pct": "1.5"}
        two = {"cao_pct": "65.0", "mgo_pct": "2.0"}
        self.assertEqual([KC.factor(row, RULE) for row in (one, two)], [F("0.52663"), F("0.53209")])
        self.assertEqual(KC.by_factor("830000", "525"), 435_750)

    def test_a_small_kiln_by_hand(self):
        plant = KC.answer(small(), TABLE)
        [kiln] = plant["kilns"]
        # 2,000 t at 0.52663; 4,410 short tons of feed are 4,000 t, 0.2% of them carbon, and 44/12 of that is CO2.
        self.assertEqual(kiln["clinker_co2_t"], "1053.3")
        self.assertEqual(kiln["organic_co2_t"], "29.3")
        self.assertEqual(plant["plant"]["co2_t"], "1082.6")
        self.assertEqual(plant["plant"]["clinker_pct_of_cement"], "50.0")
        self.assertEqual(plant["plant"]["one_point_less_clinker_t"], "21.7")  # 40 t of cement at 0.5413
        self.assertEqual([(row["what"], row["one_point_co2_t"]) for row in plant["assumed"]],
                         [("uncalcined MgO in the clinker", "-21.8"), ("organic carbon in feed", "146.7")])

    def test_dust_is_counted_by_its_own_factor(self):
        dust = [{"quarter": "1", "short_tons": "220.5", "cao_pct": "44", "uncalcined_cao_pct": "34", "mgo_pct": "0"},
                *({"quarter": q, "short_tons": "0"} for q in "234")]
        [kiln] = KC.answer(small(dust_not_returned=dust), TABLE)["kilns"]
        self.assertEqual((kiln["dust_factors"], kiln["dust_co2_t"]), (["0.0785", None, None, None], "15.7"))

    def test_fuels_by_heat_by_carbon_and_by_a_bill(self):
        fuels = [{"fuel": "Bituminous", "unit": "short tons", "amount": "1000"},
                 {"fuel": "Petroleum Coke", "unit": "short tons", "amount": "300", "carbon_pct": "88"},
                 {"fuel": "Natural gas", "unit": "mmbtu", "amount": "10000"},
                 {"fuel": "Tires", "unit": "short tons", "amount": "100"}]
        answer = KC.answer(small(fuels=fuels), TABLE)
        rows = {row["fuel"]: row for row in answer["kilns"][0]["fuels"]}
        self.assertEqual(rows["Bituminous"]["co2_t"], "2325.5")  # 24,930 million Btu at 93.28 kg
        self.assertEqual(rows["Petroleum Coke"]["co2_t"], "880.9")  # 300 x 0.88 x 44/12 x 0.91
        self.assertEqual(rows["Natural gas"]["co2_t"], "530.6")
        self.assertEqual((rows["Tires"]["co2_t"], rows["Tires"]["biogenic_co2_t"]), ("240.7", "57.8"))
        self.assertEqual([row["way"] for row in rows.values()],
                         ["the rule's heat", "measured carbon", "heat of a bill", "the rule's heat"])
        self.assertEqual({row["still_wanted"] for row in rows.values() if row["way"] != "measured carbon"}, {None})
        plant = answer["plant"]
        coal, coke, gas, tires = F("2325.4704"), F("880.88"), F("530.6"), F("240.716")
        self.assertEqual(plant["fuel_co2_t"], ct.places(coal + coke + gas + tires * F("0.76"), 1))
        self.assertEqual(F(plant["co2_t"]), F(plant["stone_co2_t"]) + F(plant["fuel_co2_t"]))

    def test_the_stack_replaces_the_sum_and_loses_its_biogenic_part(self):
        fuels = [{"fuel": "Tires", "unit": "short tons", "amount": "100"}]
        answer = KC.answer(small(fuels=fuels, measured_co2_t="1500"), TABLE)
        self.assertEqual(answer["plant"]["co2_t"], "1442.2")
        self.assertEqual(answer["kilns"][0]["measured_less_worked_out_t"], "176.7")  # 1,500 - 1,082.6 - 240.7
        self.assertEqual({row["paragraph"][:8] for row in answer["report"]}, {"98.86(a)"})

    def test_what_a_large_kiln_still_has_to_measure(self):
        """98.33(b)(1)(v), (b)(2)(ii), (b)(3)(iv) and (b)(1)(iv): which fuels may be taken by the rule's numbers."""
        def wanted(size, **amounts):
            fuels = [{"fuel": {"coal": "Bituminous", "gas": "Natural gas", "tires": "Tires", "waste": "Municipal Solid "
                               "Waste", "wood": "Wood and Wood Residuals (dry basis)"}[name],
                      "unit": "mmbtu" if name == "bill" else ("scf" if name == "gas" else "short tons"),
                      "amount": str(round(F(heat) / F(FUELS["Natural gas" if name == "gas" else {
                          "coal": "Bituminous", "tires": "Tires", "waste": "Municipal Solid Waste",
                          "wood": "Wood and Wood Residuals (dry basis)"}[name]]["mmbtu_per_unit"])))}
                     for name, heat in amounts.items()]
            kiln = small(fuels=fuels, rated_mmbtu_per_hour=size)
            return [row["still_wanted"] for row in KC.answer(kiln, TABLE)["kilns"][0]["fuels"]]
        carbon, heat, nothing = "its measured carbon", "its measured heat", "nothing"
        self.assertEqual(wanted("250", coal=10**6, gas=10**6), [nothing, nothing])
        self.assertEqual(wanted("251", coal=10**6, gas=10**6), [carbon, heat])
        self.assertEqual(wanted("251", coal=91 * 10**4, gas=9 * 10**4), [carbon, nothing])
        self.assertEqual(wanted("251", coal=89 * 10**4, tires=11 * 10**4), [carbon, carbon])
        self.assertEqual(wanted("251", coal=5 * 10**5, waste=2 * 10**5, wood=3 * 10**5), [carbon, nothing, nothing])

    def test_halves_go_away_from_zero(self):
        for number, digits, want in ((F(1, 4), 1, "0.3"), (F(-1, 4), 1, "-0.3"), (F(-1, 25), 1, "0.0"),
                                     (F(25, 2), 0, "13")):
            self.assertEqual(KC.places(number, digits), want)


class Report(unittest.TestCase):
    # What stands in the rule beside each number that the answer gives. The third column of the pairs is the rule's word.
    SAYS = {"cement production": "cement production", "number of kilns": "Number of kilns",
            "number of operating kilns": "number of operating kilns", "clinker production": "Annual clinker production",
            "clinker's factor": "Annual average clinker CO 2 emission factor", "dust's factor": "Annual average CKD CO 2",
            "dust not returned, short tons": "Annual facility CKD not recycled",
            "raw materials": "amount of raw kiln feed consumed"}

    def paragraphs(self):
        text = ct.CEMENT.read_text(encoding="utf-8")
        text = text[text.index("98.86</SECTNO>") if "98.86</SECTNO>" in text else text.rindex("§ 98.86"):]
        found, letter = {}, None
        for part in re.findall(r"<P>(.*?)</P>", text, re.S):
            words = " ".join(re.sub(r"<[^>]+>", " ", part).split())
            top, below = re.match(r"\(([a-c])\) If", words), re.match(r"\((\d+)\) (.*)", words)
            if top and top[1] in {of[6] for of in found}:
                break  # the next section
            letter = top[1] if top else letter
            if below:
                found[f"98.86({letter})({below[1]})"] = below[2]
        return found

    def test_each_number_stands_at_its_paragraph(self):
        rule = self.paragraphs()
        self.assertGreater(len(rule), 25)
        both = json.loads(json.dumps(TWO))
        both["kilns"][1]["measured_co2_t"] = "430000"
        seen = 0
        for given in (AVERAGE, TWO, both):
            for row in KC.answer(given, TABLE)["report"]:
                says, what = rule[row["paragraph"]], row["what"]
                mean = re.fullmatch(r"mean (.*) in the (clinker|dust not returned), weight fraction", what)
                if mean:
                    place = {"clinker": "of clinker", "dust not returned": "of CKD not recycled"}[mean[2]]
                    self.assertIn(f"average of {mean[1]} content {place}", says)
                else:
                    self.assertIn(next(says_ for start, says_ in self.SAYS.items() if what.startswith(start)), says)
                seen += 1
        self.assertEqual(seen, 16 + 16 + 8)


if __name__ == "__main__":
    unittest.main()
