#!/usr/bin/env python3
"""Tests of the table of cement that moved by rail (plan §44.31, BD-118).

The table is built again and compared with the archived one, and its tons are added up a second way from the extract.
The readers are tried on made-up files whose answer is known, and the standard error on made-up samples.
`crates/fconc-cli/tests/twin_rail.rs` asks the command for the moves in `HOUSTON`.
"""

import collections
import contextlib
import csv
import importlib.util
import io
import json
import math
from pathlib import Path
import random
import re
import tempfile
import unittest
from unittest import mock
import zipfile

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("rail_table", HERE / "rail_table.py")
rt = importlib.util.module_from_spec(spec)
spec.loader.exec_module(rt)

TABLE = json.loads(rt.TABLE.read_text(encoding="utf-8"))
TON = 0.90718474
# Tons of 2024 that ended in Houston's region, from each region that the Board named.
HOUSTON = {"134": 880495, "127": 182596, "020": 1506}


def rows(name):
    with open(rt.EXTRACT / name, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def move(tons, start, end, rebill="0", factor=500, cars=1, miles=100, dollars=0):
    return {"rebill": rebill, "from": start, "to": end, "cars": cars, "tons": tons, "factor": factor, "miles": miles,
            "carried": tons * factor, "billed": dollars * factor, "filled": False}


class Archived(unittest.TestCase):
    def test_the_table_is_what_the_archive_gives(self):
        self.assertEqual(rt.encode(rt.build()), rt.TABLE.read_bytes())

    def test_the_tons_add_up_another_way(self):
        """In floating point, from the text of the extract, with nothing of the table's own code."""
        for year, said in zip(TABLE["years"], TABLE["totals"]):
            lines = rows(f"cement-{year}.csv")
            full = [r for r in lines if r["tons"] != "0"]
            each = (sum(int(r["tons"]) * int(r["factor"]) for r in full)
                    / sum(int(r["cars"]) * int(r["factor"]) for r in full))
            bills = collections.Counter()
            tons, named, square, filled, pairs = 0, 0, 0, 0, collections.Counter()
            for r in lines:
                here = (int(r["tons"]) or int(r["cars"]) * each) * int(r["factor"]) / 100
                bills[r["rebill"]] += here
                if r["rebill"] not in "03":
                    continue
                tons += here
                filled += here * (r["tons"] == "0")
                square += here * here * (1 - 100 / int(r["factor"]))
                if "000" not in (r["from"], r["to"]):
                    named += here
                    if r["rebill"] == "0":
                        pairs[r["from"], r["to"]] += here
            for found, key in ((tons, "tons"), (filled, "filled"), (named, "both_named"), (bills["1"], "first_bills"),
                               (bills["3"], "last_bills"), (sum(pairs.values()), "in_moves")):
                self.assertLess(abs(found * TON - int(said[key])), 20, (year, key))
            self.assertLess(abs(math.sqrt(square) * TON - int(said["error"])), 2, year)
            parts = [int(said[k]) for k in ("both_named", "only_from_named", "only_to_named", "none_named")]
            self.assertLessEqual(abs(sum(parts) - int(said["tons"])), 2, year)
            at = TABLE["years"].index(year)
            shown = {(m["from"], m["to"]): int(m["years"][at]["tons"]) for m in TABLE["moves"] if m["years"][at]}
            self.assertEqual(shown.keys(), pairs.keys(), year)
            for pair, tons in pairs.items():
                self.assertLess(abs(tons * TON - shown[pair]), 2, (year, pair))

    def test_what_the_table_claims(self):
        self.assertEqual(TABLE["years"], ["2021", "2022", "2023", "2024"])
        self.assertEqual((len(TABLE["moves"]), len(TABLE["regions"])), (203, 68))
        at = TABLE["years"].index("2024")
        last = {(m["from"], m["to"]): m["years"][at] for m in TABLE["moves"] if m["years"][at]}
        houston = {a: int(year["tons"]) for (a, b), year in last.items() if b == "131"}
        self.assertEqual(houston, HOUSTON)
        for row in TABLE["totals"]:
            # A third of the tons are in a move, and the sample is good for about 1% of the sum.
            self.assertTrue(0.30 < int(row["in_moves"]) / int(row["tons"]) < 0.39, row)
            self.assertLess(int(row["error"]) / int(row["tons"]), 0.012, row)
            self.assertLess(int(row["filled"]) / int(row["tons"]), 0.025, row)
            self.assertGreater(int(row["last_bills"]), 3 * int(row["first_bills"]), row)
        left = [year for (a, _), year in last.items() if a == "067"]
        filled, tons = (sum(int(year[key]) for year in left) for key in ("filled", "tons"))
        self.assertEqual(round(100 * filled / tons), 83)

    def test_the_checks_say_what_the_texts_say(self):
        usgs = {r["year"]: int(r["sample_tons"]) / int(r["usgs_tons"]) for r in TABLE["checks"]["usgs"]}
        self.assertEqual({k: round(v, 2) for k, v in usgs.items()}, {"2022": 1.28, "2023": 1.07})
        roads = TABLE["checks"]["railroads"]
        self.assertEqual(round(int(roads["sample_tons"]) / int(roads["tons"]), 2), 1.09)
        self.assertEqual((roads["sample_dollars_per_t"], roads["dollars_per_t"]), ("44.77", "35.96"))
        used = TABLE["checks"]["map"]["reach_km"]
        self.assertEqual(used, "200")
        best = {"2021": ["200", "300"], "2022": ["200"], "2023": ["150"], "2024": ["300"]}
        for year in TABLE["checks"]["map"]["years"]:
            beyond = {k: float(v) for k, v in year["beyond_percent"].items()}
            self.assertLess(beyond[used], 10, year)
            self.assertGreater(beyond["any"], 45, year)
            # A quarter of that reach, half of it and four times as much hold fewer of the tons, in every year.
            self.assertGreater(min(beyond["50"], beyond["100"], beyond["800"]), beyond[used], year)
            self.assertEqual([k for k, v in beyond.items() if v == min(beyond.values())], best[year["year"]])
            # Counted by regions that lack tons, a longer reach does better.
            self.assertLess(int(year["ends_beyond"]["400"]), int(year["ends_beyond"][used]), year)

    def test_prices_rise_with_distance_and_cover_the_loads_with_miles(self):
        bands = TABLE["prices"]["bands"]
        price = [float(b["dollars_per_t"]) for b in bands]
        self.assertLess(price[0], price[1])
        self.assertLess(max(price[:4]), price[-1])
        carried = sum(int(r["tons"]) * int(r["factor"]) / 100 for r in rows("cement-2024.csv")
                      if r["rebill"] == "0" and r["miles"] != "0")
        self.assertLess(abs(carried * TON - sum(int(b["tons"]) for b in bands)), 9)

    def test_the_guides_counties_lie_in_the_states_of_their_region(self):
        """The name of a region ends in the states of its counties; the two lists are far apart in the guide."""
        names = {r["code"]: r["name"] for r in rows("names.csv")}
        counties = rows("counties.csv")
        self.assertEqual((len(names), len(counties)), (185, 3076))
        for r in counties:
            self.assertIn(r["state"], re.findall("[A-Z]{2}", names[r["code"]].rpartition(",")[2]), r)

    def test_every_county_has_a_region_and_every_spelling_is_needed(self):
        places = json.loads(rt.ht.TABLE.read_text(encoding="utf-8"))["places"]
        listed = [(r["code"], r["county"], r["state"]) for r in rows("counties.csv")]
        regions = rt.county_regions(places, listed)
        self.assertEqual(len(regions), 3108)
        known = {(state, rt.letters(name)) for _, name, state in listed}
        ours = {(p[0], rt.letters(p[1])) for p in places}
        for (state, name), other in rt.SPELLED.items():
            self.assertIn((state, name), ours)
            self.assertNotIn((state, name), known)
            self.assertIn((state, other), known)
        alone = [p for p in ours - known if p not in rt.SPELLED]
        self.assertEqual({state for state, _ in alone}, {"CO", "VA"})
        self.assertEqual([name for state, name in alone if state == "CO"], ["BROOMFIELD"])
        self.assertTrue(all(len(b) == 3 and int(b) <= rt.AT_HOME for b in regions))

    def test_every_cement_plant_of_the_mainland_is_counted(self):
        places = json.loads(rt.ht.TABLE.read_text(encoding="utf-8"))["places"]
        listed = [(r["code"], r["county"], r["state"]) for r in rows("counties.csv")]
        homes = rt.plant_regions(places, rt.county_regions(places, listed))
        shown = {r["code"]: r["plants"] for r in TABLE["regions"]}
        counted = collections.Counter(homes.values())
        self.assertEqual({c: int(n) for c, n in shown.items() if n is not None},
                         {c: counted[c] for c in shown if int(c) <= rt.AT_HOME})
        self.assertTrue(90 <= len(homes) <= 99)


class Readers(unittest.TestCase):
    def line(self, **cells):
        """A record of the Board's file, each cell at its place in the guide."""
        record = bytearray(b"0" * rt.WIDTH)
        record[35:40] = b"32411"
        for name, value in cells.items():
            a, b = rt.COLUMNS[name]
            record[a - 1:b] = str(value).rjust(b - a + 1, "0").encode()
        return bytes(record)

    def test_only_cement_is_read_and_each_cell_from_its_place(self):
        load = dict(rebill="3", cars=12, tons=1234, dollars=19876, factor=498, miles=310)
        other = bytearray(self.line(**load))
        other[35:40] = b"32412"
        lines = [bytes(other), self.line(**load, **{"from": "067", "to": "051"}), bytes(other)]
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "sample.zip"
            with zipfile.ZipFile(path, "w") as z:
                z.writestr("sample.txt", b"\r\n".join(lines) + b"\r\n")
            found = list(rt.waybills(path))
            self.assertEqual([n for n, _ in found], [2])
            cells = {k: found[0][1][a - 1:b].decode() for k, (a, b) in rt.COLUMNS.items()}
            self.assertEqual({k: int(v) for k, v in cells.items()}, {**{k: int(v) for k, v in load.items()},
                                                                     "from": 67, "to": 51})
            with zipfile.ZipFile(path, "a") as z:
                z.writestr("second.txt", b"")
            with self.assertRaises(rt.Refusal):
                list(rt.waybills(path))

    def test_extracting_and_reading_again_keeps_every_number(self):
        """A made-up year goes through the zip, the extract and the reader."""
        start = {"from": "001", "to": "000"}
        lines = [self.line(rebill="0", cars=2, tons=200, dollars=9, factor=400, miles=90, **start),
                 self.line(rebill="0", cars=3, tons=0, factor=500, miles=90, **{"from": "001", "to": "002"})]
        with tempfile.TemporaryDirectory() as folder:
            folder = Path(folder)
            data = io.BytesIO()
            with zipfile.ZipFile(data, "w") as z:
                z.writestr("s.txt", b"\n".join(lines) + b"\n")
            digest = rt.hashlib.sha256(data.getvalue()).hexdigest()
            (folder / "objects" / digest).mkdir(parents=True)
            (folder / "objects" / digest / "PublicUseWaybillSample2021.zip").write_bytes(data.getvalue())
            guide = "\n".join(f"{n:03} Town {n}, ME" for n in range(1, 186))
            text = f"\nTable 4-4. STB BEA Codes\n{guide}\nTable 4-5. Codes\n001 A ME\n\nTable 4-6. Rest\n"
            out = folder / "out"
            with mock.patch.object(rt, "YEARS", {2021: digest}), mock.patch.object(rt, "EXTRACT", out), \
                    mock.patch.object(rt.pt, "OBJECTS", folder / "objects"), \
                    mock.patch.object(rt, "guide_text", lambda: text), contextlib.redirect_stdout(io.StringIO()):
                rt.extract()
            first, second = rt.loads(2021, out)
            self.assertEqual((first["from"], first["to"], first["miles"], first["filled"]), ("001", "000", 90, False))
            self.assertEqual((first["carried"], first["billed"]), (80_000, 3_600))
            # 200 tons in 2 cars: 100 a car, so three cars that stand for fifteen carried 1,500.
            self.assertEqual((second["carried"], second["filled"]), (150_000, True))
            with mock.patch.object(rt, "YEARS", {2021: digest}), mock.patch.object(rt.pt, "OBJECTS", folder), \
                    mock.patch.object(rt, "EXTRACT", out), self.assertRaisesRegex(rt.Refusal, "FCONC-REF-272"):
                rt.extract()

    def test_the_guide_over_line_and_page_ends(self):
        names = [f"{n:03} Town {n}, ME" for n in range(1, 186)]
        names[2] = "003 Boston-Worcester-\nBrockton, MA-NH-\nRI-VT"
        names[151] = "152 Salt Lake City-Ogden, UT-IDBusiness Services Division 85 Business Services Division"
        text = ("\nTable 4-4. STB BEA Codes\nlist of tables\n\nTable 4-4. STB BEA Codes\n" + "\n".join(names)
                + "\nTable 4-5. Codes\nBEA COUNTY ST\n004 FRANKLIN NY\fBusiness Services Division 86\n"
                  "015 KING > QUEEN VA\n133 MC MULLEN TX\n\nTable 4-6. Rest\n016 X VA\n")
        found, counties = rt.read_guide(text)
        self.assertEqual(found[2], ("003", "Boston-Worcester-Brockton, MA-NH-RI-VT"))
        self.assertEqual(found[151], ("152", "Salt Lake City-Ogden, UT-ID"))
        self.assertEqual(counties,
                         [("004", "FRANKLIN", "NY"), ("015", "KING > QUEEN", "VA"), ("133", "MC MULLEN", "TX")])
        for changed in (text.replace("\n020 Town", "\n02O Town"), text.replace("KING > QUEEN VA", "KING ? QUEEN VA")):
            with self.assertRaises(rt.Refusal):
                rt.read_guide(changed)


class Sums(unittest.TestCase):
    def test_a_load_on_two_bills_counts_once_and_makes_no_move(self):
        loads = [move(100, "001", "002"), move(70, "001", "003", rebill="1"), move(70, "003", "002", rebill="3"),
                 move(30, "000", "002"), move(20, "177", "002"), move(5, "001", "000")]
        got = rt.totals(2024, loads + [move(1, "000", "000")])
        said = {k: rt.metric(500 * tons) for k, tons in {
            "tons": 226, "both_named": 190, "in_moves": 120, "first_bills": 70, "last_bills": 70, "only_from_named": 5,
            "only_to_named": 30, "none_named": 1, "from_abroad": 20, "to_abroad": 0}.items()}
        self.assertEqual({k: int(got[k]) for k in said}, said)
        found = rt.moves({2023: [], 2024: loads}, collections.defaultdict(str))
        self.assertEqual([(m["from"], m["to"]) for m in found], [("001", "002"), ("177", "002")])
        self.assertEqual(found[0]["years"][0], None)
        self.assertEqual(found[0]["years"][1]["waybills"], "1")

    def test_the_error_is_the_spread_of_repeated_samples(self):
        """Loads drawn by chance, and each counted as often as its chance is small."""
        draw = random.Random(3)
        train = [(draw.choice([100, 100, 110, 6000]), draw.choice([500, 500, 200])) for _ in range(400)]
        truth = sum(tons for tons, _ in train)
        off, said = [], []
        for _ in range(600):
            got = rt.estimate([move(tons, "001", "002", factor=f) for tons, f in train if draw.random() < 100 / f])
            off.append(int(got["tons"]) / TON - truth)
            said.append(int(got["error"]) / TON)
        spread = math.sqrt(sum(x * x for x in off) / len(off))
        self.assertLess(abs(sum(off) / len(off)), 3 * spread / math.sqrt(len(off)))
        self.assertLess(abs(math.sqrt(sum(x * x for x in said) / len(said)) / spread - 1), 0.1)
        self.assertEqual(rt.estimate([move(50, "001", "002", factor=100)])["error"], "0")

    def test_prices_are_dollars_a_metric_ton(self):
        loads = [move(100, "001", "002", miles=100, dollars=2000), move(100, "001", "002", miles=100, dollars=4000),
                 move(100, "001", "002", miles=110, dollars=5000), move(1, "001", "002", rebill="3", dollars=99999)]
        found = [b for b in rt.prices(loads + [move(10, "001", "002", miles=9000, dollars=9)]
                                      + [move(1, "001", "002", miles=m, dollars=1) for m in (250, 350, 450, 600, 800)])]
        self.assertEqual(found[0]["dollars_per_t"], f"{30 / TON:.2f}")
        self.assertEqual(found[1]["dollars_per_t"], f"{50 / TON:.2f}")
        self.assertEqual((found[0]["miles_to"], found[-1]["miles_to"]), ("100", None))

    def test_the_floor_takes_regions_of_one_district_together(self):
        # Origin 0 is a district with a plant in regions a and b; origin 1 has one in c.
        starts = {"a": {0}, "b": {0}, "c": {1}}
        of, sent = {"x": 0, "y": 1}, [[100.0, 0.0], [10.0, 50.0]]
        fits = {("a", "x"): 90.0, ("c", "x"): 10.0, ("c", "y"): 50.0}
        self.assertEqual(rt.rail_beyond(sent, of, starts, fits), [])
        # Alone, a and b each fit in the district's 100 tons; together they do not.
        found = rt.rail_beyond(sent, of, starts, {**fits, ("b", "x"): 60.0})
        self.assertEqual(found, [(50.0, "x", ("a", "b"), 150.0, 100.0)])
        found = rt.rail_beyond(sent, of, starts, {("b", "x"): 60.0, ("c", "x"): 25.0, ("a", "y"): 40.0})
        self.assertEqual([row[:3] for row in found], [(40.0, "y", ("a",)), (15.0, "x", ("c",))])

    def test_a_region_that_the_table_does_not_know_is_refused(self):
        some = rt.asked(TABLE, start="134", end="131")
        self.assertEqual([(m["from_name"], m["to_name"]) for m in some],
                         [("San Antonio, TX", "Houston-Galveston-Brazoria, TX")])
        self.assertEqual(len(rt.asked(TABLE)), len(TABLE["moves"]))
        for code in ("999", "001", "Houston"):
            with self.assertRaises(rt.Refusal):
                rt.asked(TABLE, end=code)


if __name__ == "__main__":
    unittest.main()
