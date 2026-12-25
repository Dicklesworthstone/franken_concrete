#!/usr/bin/env python3
"""Tests of the table of closing coal units (plan §44.41).

The joins and the record are tried on small extracts written here, whose answers were worked out by hand. The shipped
extracts are held against the archived workbooks by a second reader, against each other, and against closings that are
known from elsewhere.
"""

import collections
import csv
import html
import importlib.util
import io
import json
from pathlib import Path
import re
import tempfile
import unittest
from unittest import mock
import zipfile

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("closings_table", HERE / "closings_table.py")
ct = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ct)

TABLE = json.loads(ct.TABLE.read_text(encoding="utf-8"))
PLANTS = {p["eia_id"]: p for p in TABLE["plants"]}
COUNTIES = ct.county_places()
OLD, NEW = ct.JUDGE[-1], ct.NOW
HEADS = {"needs.csv": "edition,sheet,row,plant,unit,mw,due,to_gas,dropped", "burned.csv": "year,plant,unit,mmbtu",
         "listed.csv": "year,plant,unit", "plants.csv": "plant,name,state,reports,mmbtu_2025,mmbtu_2026,latitude,longitude",
         "names.csv": "plant,unit,eia_plant,boiler,generator"}


def asked(**args):
    return ct.answer(TABLE, COUNTIES, {key.replace("_", "-"): value for key, value in args.items()})


def tons(text):
    return round(10 * float(text))


class Small(unittest.TestCase):
    """Runs on extracts of a few lines."""

    def world(self, **files):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        for name, heads in HEADS.items():
            lines = files.get(name.removesuffix(".csv"), "").split()
            Path(folder.name, name).write_text("\n".join([heads, *lines]) + "\n", encoding="utf-8")
        for patch in (mock.patch.object(ct, "EXTRACT", Path(folder.name)), mock.patch.object(ct, "ash", lambda: [])):
            patch.start()
            self.addCleanup(patch.stop)
        return ct.World()


class Plans(Small):
    def test_a_unit_is_due_when_it_closes_or_turns_to_gas_whichever_is_first(self):
        found = self.world(needs=f"""
            {NEW},Active,3,1,A,100,2031,2028,  {NEW},Active,4,1,B,100,2027,2029,  {NEW},Active,5,1,C,100,9999,2030,
            {NEW},Active,6,1,D,100,2033,,      {NEW},Active,7,1,E,100,9999,,      {NEW},Active,8,1,F,100,9999,9999,
            """).plans[NEW]
        self.assertEqual({unit: due for (_, unit), (_, due) in found.items()},
                         {"A": 2028, "B": 2027, "C": 2030, "D": 2033, "E": None, "F": None})

    def test_units_dropped_without_a_year_stay_in_the_newest_edition_without_one(self):
        plans = self.world(needs=f"""
            {OLD},Dropped,3,1,A,100,2028,,by  {OLD},Dropped,4,1,B,200,2027,,in  {OLD},Dropped,5,1,C,300,2028,,by
            {NEW},Active,3,1,C,310,2026,,     2023-08-07,Dropped,3,1,D,400,2028,,by""").plans
        self.assertEqual(plans[NEW], {("1", "A"): (100, None), ("1", "C"): (310, 2026)})
        self.assertEqual(plans[OLD], {("1", "A"): (100, 2028), ("1", "B"): (200, 2027), ("1", "C"): (300, 2028)})

    def test_a_limit_gives_way_to_the_year_that_the_last_edition_before_had(self):
        # A: 2025 in 2023. B: 2029 then, after the limit. C: 2023, before the edition. D: a year in 2022 and none in
        # 2023. E: a limit in 2023 too, and 2026 in 2022. F: a real year in a sheet of dropped units stays. H: the later of
        # two editions counts.
        plans = self.world(needs=f"""
            2023-08-07,Active,3,1,A,1,2025,, 2023-08-07,Active,4,1,B,1,2029,, 2023-08-07,Active,5,1,C,1,2023,,
            2022-10-14,Active,3,1,D,1,2027,, 2023-08-07,Active,6,1,D,1,9999,,
            2022-10-14,Active,4,1,E,1,2026,, 2023-08-07,Dropped,3,1,E,1,2028,,by
            2023-08-07,Active,7,1,F,1,2025,, {OLD},Dropped,8,1,F,1,2027,,in
            2022-10-14,Active,5,1,H,1,2027,, 2023-08-07,Active,8,1,H,1,2026,,
            """ + " ".join(f"{OLD},Dropped,{n},1,{unit},1,2028,,by" for n, unit in enumerate("ABCDEGH"))).plans
        self.assertEqual({unit: due for (_, unit), (_, due) in plans[OLD].items()},
                         {"A": 2025, "B": 2028, "C": 2028, "D": 2027, "E": 2026, "F": 2027, "G": 2028, "H": 2026})

    def test_a_unit_that_stops_before_its_year_was_on_time(self):
        world = self.world(needs="""2022-10-14,Active,3,1,A,100,2024,, 2022-10-14,Active,4,1,B,300,2023,,
                                    2022-10-14,Active,5,1,C,600,2030,, 2023-08-07,Active,3,1,B,300,2023,,""",
                           burned="2022,1,A,20000 2022,1,B,20000 2023,1,B,20000 2025,1,B,20000 2022,1,C,20000")
        due, once, part = ct.on_time(world, ("2022-10-14", "2023-08-07"), 2025)
        self.assertEqual((due, once, part), (700, 400, 100 / 700))

    def test_only_a_year_that_the_newest_edition_lost_and_that_is_ahead_counts_as_announced(self):
        world = self.world(needs=f"""
            {OLD},Active,3,1,A,100,2029,, {OLD},Active,4,1,B,100,2029,, {OLD},Active,5,1,C,100,2025,,
            {OLD},Active,6,1,D,100,9999,, {NEW},Active,3,1,B,100,2027,,""")
        found = {unit: ct.announced(world, ("1", unit), due) for unit, due in
                 (("A", None), ("B", 2027), ("C", None), ("D", None), ("E", None))}
        self.assertEqual(found, {"A": "2029", "B": None, "C": None, "D": None, "E": None})

    def test_the_main_sheet_goes_before_the_dropped_one(self):
        plans = self.world(needs=f"{NEW},Dropped,9,1,A,100,2026,,in {NEW},Active,3,1,A,120,2029,,").plans
        self.assertEqual(plans[NEW], {("1", "A"): (120, 2029)})


class Names(Small):
    def years(self, unit, **files):
        world = self.world(needs=f"{NEW},Active,3,1,{unit},100,9999,, {NEW},Active,4,1,X9,100,9999,,", **files)
        return world.years[NEW]["1", unit]

    def test_a_boiler_is_found_by_its_own_name_or_by_the_generator_it_feeds(self):
        self.assertEqual(self.years("B1", burned="2025,1,B1,50000"), {2025})
        names = "7,U1,1,B1,G1"
        self.assertEqual(self.years("G1", burned="2025,1,B1,50000", names=names), {2025})
        self.assertEqual(self.years("G1", burned="2023,7,U1,50000", names=names), {2023})
        self.assertEqual(self.years("B1", burned="2023,7,U1,50000", names=names), {2023})
        self.assertEqual(self.years("G2", burned="2025,1,B1,50000", names=names), set())

    def test_another_spelling_counts_only_if_it_can_mean_one_unit(self):
        self.assertEqual(self.years("01-A", burned="2025,1,1A,50000"), {2025})
        self.assertEqual(self.years("01-A", burned="2025,2,1A,50000"), set())
        world = self.world(needs=f"{NEW},Active,3,1,01,100,9999,, {NEW},Active,4,1,001,100,9999,,",
                           burned="2025,1,1,50000")
        self.assertEqual({k: v for k, v in world.years[NEW].items() if v}, {})
        self.assertEqual(world.not_joined[NEW], 100)

    def test_one_name_may_mean_another_unit_in_another_edition(self):
        world = self.world(needs=f"{OLD},Active,3,1,G1,100,9999,, {NEW},Active,3,1,B1,100,9999,,", names="1,B1,1,B1,G1",
                           burned="2025,1,B1,50000")
        self.assertEqual(world.years[OLD]["1", "G1"], {2025})
        self.assertEqual(world.years[NEW]["1", "B1"], {2025})

    def test_epas_list_counts_for_2024_only_beside_a_year_in_which_coal_was_burned(self):
        listed = "2024,1,B1"
        self.assertEqual(self.years("B1", listed=listed), set())
        self.assertEqual(self.years("B1", listed=listed, burned="2022,1,B1,50000"), {2022})
        self.assertEqual(self.years("B1", listed=listed, burned="2023,1,B1,50000"), {2023, 2024})
        self.assertEqual(self.years("B1", listed=listed, burned="2025,1,B1,50000"), {2024, 2025})

    def test_2026_comes_from_eia_and_from_epa_only_for_plants_that_report_once_a_year(self):
        monthly, yearly = "1,Name,XX,M,50000,0,40,-90", "1,Name,XX,A,50000,,40,-90"
        burned, listed = "2025,1,B1,50000", "2026,1,B1"
        self.assertEqual(self.years("B1", plants=monthly, burned=burned, listed=listed), {2025})
        self.assertEqual(self.years("B1", plants=yearly, burned=burned, listed=listed), {2025, 2026})
        self.assertEqual(self.years("B1", plants=yearly, burned="2022,1,B1,50000", listed=listed), {2022})
        # EPA lists another unit of the plant: then this one has stopped.
        self.assertEqual(self.years("B1", plants=yearly, burned=burned, listed="2026,1,X9"), {2025})
        # EPA does not list the plant at all: nothing tells, and it counts as running.
        self.assertEqual(self.years("B1", plants=yearly, burned=burned), {2025, 2026})
        # One that reports each month and burned none has stopped, whether EPA lists it or not.
        self.assertEqual(self.years("B1", plants=monthly, burned=burned), {2025})


class Record(Small):
    def world_of_four(self, part=1):
        """Edition 2022: A due 2022 and stops, B due 2022 and stops in 2023, C has no plan and stops in 2023, D runs."""
        burned = [f"{year},1,{unit},50000" for unit, last in (("A", 2022), ("B", 2023), ("C", 2023), ("D", 2026))
                  for year in range(2022, last + 1)]
        units = (("A", 100, 2022), ("B", 300, 2022), ("C", 500, 9999), ("D", 1100, 2030))
        listed = " ".join(f"2022-10-14,Active,{n},1,{unit},{mw * part},{due},," for n, (unit, mw, due) in enumerate(units))
        return self.world(needs=listed,
                          burned="\n".join(burned), plants="1,Name,XX,M,50000,50000,40,-90")

    def test_the_part_that_stops_is_counted_by_capacity_and_year(self):
        world = self.world_of_four()
        part, at = ct.counted(world, ["2022-10-14"], 2025)
        self.assertEqual(part["due"], 100 / 400)
        self.assertEqual((part["overdue"], at["overdue"]), (1, 300))
        # C runs through 2022 and stops in 2023.
        self.assertEqual((part["no_plan"], at["no_plan"]), (500 / 1000, 1000))
        self.assertEqual((part["early"], at["early"]), (0, 4 * 1100))
        self.assertEqual(part["any"], (100 + 300 + 500) / (100 + 2 * 300 + 2 * 500 + 4 * 1100))

    def judged(self, world):
        """Judged near four cement plants, 111, 0, 355 and 444 km north of the power plant; the second has no kiln."""
        plants = json.dumps({"plants": [{"kiln": "observed", "latitude": "41", "longitude": "-90"},
                                        {"kiln": "none reported", "latitude": "40", "longitude": "-90"},
                                        {"kiln": "observed", "latitude": "43.2", "longitude": "-90"},
                                        {"kiln": "observed", "latitude": "44", "longitude": "-90"}]})
        with tempfile.TemporaryDirectory() as folder:
            Path(folder, "plants.json").write_text(plants, encoding="utf-8")
            with mock.patch.object(ct, "TWIN", Path(folder)), mock.patch.object(ct, "JUDGE", ("2022-10-14",)):
                told = ct.ways({"due": 0.5, "overdue": 0, "early": 0, "no_plan": 0, "any": 0.1})
                return ct.judged(world, told, 2023)

    def test_a_place_with_little_coal_is_not_judged(self):
        # 800 MW are too few; the single units count all the same.
        cell = self.judged(self.world_of_four(0.4))["as_planned"][0]
        self.assertEqual((cell[1], cell[2]), (800, []))

    def test_misses_are_told_for_single_units_and_near_a_cement_plant(self):
        found = self.judged(self.world_of_four())
        plans, chances = found["as_planned"], found["chances"]
        # End of 2022: B was told gone and ran. End of 2023: C was not told gone and was.
        self.assertEqual([plans[ahead][0] for ahead in (0, 1)], [300, 500])
        self.assertEqual([plans[ahead][1] for ahead in (0, 1)], [2000, 2000])
        # 300 of 2,000 MW too few told to be left, then 500 too many. Only one kiln is within 300 km.
        self.assertEqual([plans[ahead][2] for ahead in (0, 1)], [[-15], [25]])
        self.assertEqual(chances[0][0], 100 * 0.25 + 300 * 0.25)
        self.assertAlmostEqual(found["one_rate"][1][0], 900 * 0.81**2 + 1100 * 0.19**2)
        self.assertEqual(found["nobody_stops"][1][2], [100 * 900 / 2000])

    def test_a_chance_grows_with_the_years(self):
        by_kind = ct.ways({"due": 0.8, "overdue": 0.5, "early": 0.1, "no_plan": 0.02, "any": 0.1})["chances"]
        self.assertAlmostEqual(by_kind(2022, 2023, 2024), 1 - 0.9 * 0.2 * 0.5)
        self.assertAlmostEqual(by_kind(2022, None, 2023), 1 - 0.98**2)

    def test_no_rule_beats_the_plans_as_they_stand_in_both_measures(self):
        # This is why the command tells the plans and no chances: a rule had to win both, as was written before.
        for ends in ("2022 to 2025", "2022 to 2024"):
            rows = {r["way"]: r for r in TABLE["record"]["judged"] if r["ends"] == ends}
            self.assertEqual(set(rows), set(ct.WAYS))
            plans = rows.pop("as_planned")
            for way, row in rows.items():
                self.assertLess(float(plans["near_percent"]), float(row["near_percent"]), (ends, way))
                if way != "chances":
                    self.assertLess(float(plans["unit_error"]), float(row["unit_error"]), (ends, way))
            # On single units the plans and the chances are level.
            self.assertAlmostEqual(float(plans["unit_error"]), float(rows["chances"]["unit_error"]), delta=0.003)

    def test_the_lists_mostly_told_too_much_coal_left_and_more_the_farther_ahead(self):
        ahead = {r["edition"][:4]: [float(x) for x in r["mean_percent_by_years_ahead"]]
                 for r in TABLE["record"]["by_edition"]}
        self.assertEqual({e: len(x) for e, x in ahead.items()},
                         {"2018": 5, "2019": 5, "2020": 5, "2021": 5, "2022": 4, "2023": 3, "2024": 2})
        every = [x for means in ahead.values() for x in means]
        self.assertGreater(sum(x > 0 for x in every), 0.8 * len(every))
        for means in ahead.values():
            if len(means) == 5:
                self.assertGreater(means[4], means[1])

    def test_the_newest_edition_has_lost_far_more_years_than_any_before(self):
        # This is why the command gives a second reading.
        plans, lost = ct.plans(), {}
        for before, after in zip((*ct.FIT, *ct.JUDGE), (*ct.FIT[1:], *ct.JUDGE, ct.NOW)):
            gone = [plans[before][unit] for unit, (_, due) in plans[after].items()
                    if due is None and plans[before].get(unit, (0, None))[1] is not None]
            lost[after] = sum(mw for mw, _ in gone), sum(mw for mw, due in gone if due <= 2030)
        whole, soon = lost.pop(ct.NOW)
        self.assertEqual((round(whole / 1000), int(soon / 1000)), (70, 25))
        self.assertLess(max(whole for whole, _ in lost.values()), 10_000)

    def test_most_of_the_coal_that_was_burned_is_in_the_editions(self):
        self.assertEqual([r["edition"] for r in TABLE["record"]["editions"]], [*ct.FIT, *ct.JUDGE, ct.NOW])
        for row in TABLE["record"]["editions"]:
            if row["edition"] != "2024-06-06":
                self.assertLess(float(row["heat_not_joined_percent"]), 7, row)


class Shipped(unittest.TestCase):
    def test_the_table_and_its_answers_are_what_the_extracts_give_byte_for_byte(self):
        table = ct.build()
        self.assertEqual(ct.encode(table), ct.TABLE.read_bytes())
        self.assertEqual(ct.answers(table), ct.ANSWERS.read_bytes())

    def test_known_closings(self):
        world = ct.World()
        plan = lambda edition, plant: {unit: due for (p, unit), (_, due) in world.plans[edition].items() if p == plant}
        # Navajo in Arizona burned its last coal in November 2019, as planned.
        self.assertEqual(plan("2018-11-30", "4941"), {"2": 2019, "3": 2019})
        # Stanton 1 in Florida: 2025 in August 2023, and only "by 06/2028" in June 2024.
        self.assertEqual(plan("2024-06-06", "564")["1"], 2025)
        for unit in "23":
            self.assertFalse(world.stopped("2018-11-30", ("4941", unit), 2018))
            self.assertTrue(world.stopped("2018-11-30", ("4941", unit), 2019))
        # Comanche 1 in Colorado closed at the end of 2022. Comanche 2, due in 2025, was kept on.
        self.assertTrue(world.stopped("2021-10-25", ("470", "1"), 2022))
        self.assertFalse(world.stopped("2021-10-25", ("470", "1"), 2021))
        units = {u[0]: u[2:] for u in PLANTS["470"]["units"]}
        self.assertEqual(units, {"2": ["2025", True, None], "3": [None, True, "2031"]})
        # Centralia in Washington and Intermountain in Utah stopped in 2025.
        for plant, count in (("3845", 1), ("6481", 2)):
            self.assertEqual([u[2:] for u in PLANTS[plant]["units"]], [["2025", False, None]] * count)

    def test_boilers_and_plants_tell_of_the_same_coal(self):
        by_boiler = collections.Counter()
        for r in ct.rows("burned.csv"):
            if r["year"] in ("2025", "2026"):
                by_boiler[r["year"], r["plant"]] += int(r["mmbtu"])
        for year in ("2025", "2026"):
            by_plant = {r["plant"]: int(r["mmbtu_" + year] or 0) for r in ct.rows("plants.csv")}
            # EIA's page by boiler leaves out plants with small boilers.
            both = [p for y, p in by_boiler if y == year]
            self.assertGreater(len(both), 170)
            self.assertAlmostEqual(sum(by_boiler[year, p] for p in both) / sum(by_plant[p] for p in both), 1, delta=0.01)
            self.assertGreater(sum(by_plant[p] for p in both) / sum(by_plant.values()), 0.97)

    def test_every_archived_file_is_named_once_with_its_digest(self):
        files = ct.files()
        self.assertEqual(collections.Counter(f["source"] for f in files),
                         {"EPA-NEEDS": 8, "EPA-EGRID": 6, "EPA-CAMPD": 2, "EPA-CROSSWALK": 1})
        self.assertEqual({f["of"] for f in files if f["source"] == "EPA-NEEDS"}, {*ct.FIT, *ct.JUDGE, ct.NOW})
        self.assertEqual(len({s["sha256"] for s in TABLE["sources"]}), len(files) + 2)
        for source in TABLE["sources"]:
            self.assertRegex(source["sha256"], "^[0-9a-f]{64}$")
            self.assertRegex(source["url"], "^https://")

    def test_no_name_or_address_of_a_person_came_along(self):
        for path in ct.EXTRACT.glob("*.csv"):
            self.assertNotRegex(path.read_text(encoding="utf-8"), r"@|\(\d{3}\) ?\d{3}")

    def second_reader(self, data, sheet_name):
        """{row number: {column: text}} of a sheet, found with regular expressions."""
        with zipfile.ZipFile(io.BytesIO(data)) as z:
            book = z.read("xl/workbook.xml").decode()
            link = next(m[2] for m in re.finditer(r'<sheet [^>]*?name="([^"]*)"[^>]*?r:id="([^"]*)"', book)
                        if html.unescape(m[1]).strip() == sheet_name)
            target = next(m for m in re.findall(r"<Relationship [^>]*>", z.read("xl/_rels/workbook.xml.rels").decode())
                          if f'Id="{link}"' in m)
            sheet = z.read("xl/" + re.search(r'Target="(?:/xl/)?([^"]*)"', target)[1]).decode()
            shared = z.read("xl/sharedStrings.xml").decode()
        strings = [html.unescape("".join(re.findall(r"<t(?: [^>]*)?>([^<]*)</t>", item)))
                   for item in re.findall(r"<si>(.*?)</si>", shared, re.S)]
        found = {}
        for row in re.finditer(r'<row [^>]*?r="(\d+)"[^>]*>(.*?)</row>', sheet, re.S):
            cells = re.finditer(r'<c r="([A-Z]+)\d+"([^>/]*)>(?:<f[^>]*/>|<f.*?</f>)?<v>([^<]*)</v></c>', row[2], re.S)
            found[int(row[1])] = {c[1]: strings[int(c[3])] if 't="s"' in c[2] else html.unescape(c[3]) for c in cells}
        return found

    def test_two_editions_hold_these_units_and_no_others(self):
        for edition in (OLD, NEW):
            file = next(f for f in ct.files() if f["of"] == edition)
            if not (ct.OBJECTS / file["sha256"] / file["file"]).exists():
                self.skipTest("the archived workbooks are not on this machine")
            kept = [r for r in ct.rows("needs.csv") if r["edition"] == edition]
            data = ct.archived(file["sha256"], file["file"])
            for sheet in sorted({r["sheet"] for r in kept}):
                rows = self.second_reader(data, sheet)
                heads = next({v.strip(): k for k, v in rows[n].items()} for n in sorted(rows)
                             if "ORIS Plant Code" in {v.strip() for v in rows[n].values()})
                top = min(n for n in rows if "ORIS Plant Code" in {v.strip() for v in rows[n].values()})
                kind = heads.get("PlantType") or heads["Plant Type"]
                mine = {int(r["row"]): r for r in kept if r["sheet"] == sheet}
                for n, cells in ((n, cells) for n, cells in rows.items() if n > top):
                    get = lambda name: cells.get(heads.get(name), "").strip()
                    is_coal = cells.get(kind, "").strip() == "Coal Steam"
                    if n not in mine:
                        if is_coal and "ropped" in sheet:
                            self.assertNotRegex(get("Notes"), r"Planned Retirement by \d", (sheet, n))
                            self.assertIn(get("Retirement Year"), ("", "9999"), (sheet, n))
                        else:
                            self.assertFalse(is_coal or get("C2G"), (sheet, n))
                        continue
                    r = mine.pop(n)
                    self.assertEqual((r["plant"], r["unit"]), (get("ORIS Plant Code"), get("Unit ID")))
                    self.assertAlmostEqual(float(r["mw"]), float(get("Capacity (MW)")), places=5)
                    if r["dropped"] != "by":
                        self.assertEqual((r["due"], r["to_gas"]), (get("Retirement Year"), get("C2G Online Year")))
                    else:
                        self.assertIn(f"by 06/{r['due']}", get("Notes"))
                self.assertEqual(mine, {}, sheet)


class Answers(unittest.TestCase):
    def test_the_nation_counts_every_plant_that_sold_ash_from_coal(self):
        said = asked()
        sellers = [p for p in ct.ash() if p["sold"] and float(p["sold"]) > 0 and p["main_coal"]]
        self.assertEqual(tons(said["sold_2025"]), sum(tons(p["sold"]) for p in sellers))
        self.assertEqual(said["sellers"], str(len(sellers)))
        self.assertEqual(sum(tons(row["sold_2025"]) for row in said["by_coal"]), tons(said["sold_2025"]))
        self.assertEqual(int(said["others"]) + len(sellers), len(TABLE["plants"]))

    def test_what_is_left_can_be_worked_out_from_the_plants(self):
        for args in ({"near": "17031"}, {"near": "08031", "within_km": "500", "late": "2"}, {"near": "48309"}):
            said = asked(**args)
            for row in said["left"]:
                for name, kinds in (("sold", {"due", "idle"}), ("sold_if_announced", {"due", "idle", "announced"})):
                    expected = 0
                    for p in said["plants"]:
                        gone = sum(int(part) for year, part, why in p["stops"]
                                   if int(year) <= int(row["end_of"]) and why in kinds)
                        expected += float(p["sold_2025"]) * (100 - gone) / 100
                    # The parts are rounded to a percent of each plant.
                    self.assertAlmostEqual(float(row[name]), expected, delta=0.005 * float(said["sold_2025"]) + 0.1)

    def test_one_plant_by_hand(self):
        # Comanche near Pueblo in Colorado sold 13.3 thousand short tons from two units of 335 and 750 MW.
        said = asked(near="08101", within_km="30", late="0")
        [plant] = said["plants"]
        self.assertEqual((plant["name"], plant["sold_2025"]), ("Comanche (CO)", "13.3"))
        self.assertTrue(plant["coal_in_epa_list"])
        self.assertEqual((plant["overdue_percent"], said["overdue_sold_2025"]), ("31", "4.1"))
        self.assertEqual(plant["stops"], [["2031", "69", "announced"]])
        self.assertEqual({row[name] for row in said["left"] for name in ("sold", "sold_if_announced")}, {"13.3"})

    def test_a_closing_that_was_only_announced_counts_in_the_second_reading_alone(self):
        # Limestone in Texas had 2029 in June 2024 and has no year in the newest edition.
        said = asked(near="48289", within_km="30")
        plant = next(p for p in said["plants"] if "Limestone" in p["name"])
        self.assertEqual(plant["stops"], [["2029", "100", "announced"]])
        self.assertEqual((plant["left_2030"], plant["left_2030_if_announced"]), (plant["sold_2025"], "0.0"))
        rows = {row["end_of"]: tons(row["sold"]) - tons(row["sold_if_announced"]) for row in said["left"]}
        self.assertEqual(rows["2028"], 0)
        self.assertEqual(rows["2029"], tons(plant["sold_2025"]))
        for row in asked()["left"]:
            self.assertLessEqual(tons(row["sold_if_announced"]), tons(row["sold"]))
        self.assertLess(tons(asked()["left"][-1]["sold_if_announced"]), tons(asked()["left"][-1]["sold"]) - 5000)

    def test_later_plans_leave_more(self):
        for near in (None, "17031", "13121"):
            before = None
            for late in range(6):
                said = asked(late=str(late), **({"near": near} if near else {}))
                left = [tons(row["sold_if_announced"]) for row in said["left"]]
                self.assertEqual(left, sorted(left, reverse=True))
                if before:
                    # So many years later, the same is left as a year sooner with plans a year earlier.
                    self.assertEqual(left[2:], before[1:-1])
                    self.assertGreaterEqual(left[-1], before[-1])
                before = left

    def test_idle_units_are_told_apart_from_those_that_were_due(self):
        plants = {p["name"]: p for p in asked()["plants"]}
        self.assertEqual(plants["Sandy Creek Energy Station"]["stops"], [["2025", "100", "idle"]])
        centralia = next(p for name, p in plants.items() if "Centralia" in name)
        self.assertEqual(centralia["stops"], [["2025", "100", "due"]])
        # It stopped when it was due, so it is not overdue.
        self.assertEqual(centralia["overdue_percent"], "0")
        said = asked()
        gone = tons(said["sold_2025"]) - tons(said["left"][0]["sold"])
        due = sum(float(p["sold_2025"]) * int(part) for p in said["plants"] for year, part, why in p["stops"]
                  if why == "due" and year == "2025") / 100
        self.assertAlmostEqual(gone / 10, due + float(said["idle_sold_2025"]), delta=0.5)

    def test_the_nation_lists_only_plants_in_doubt(self):
        for p in asked()["plants"]:
            self.assertTrue(p["overdue_percent"] != "0" or any(int(year) <= 2030 for year, *_ in p["stops"]), p)
        # W A Parish near Houston has no plan to stop, Elm Road near Milwaukee one for 2035.
        near = {p["name"]: p["stops"] for county in ("48201", "55079") for p in asked(near=county)["plants"]}
        self.assertEqual(near["W A Parish"], [])
        self.assertGreater(int(near["Elm Road Generating Station"][0][0]), 2030)
        self.assertFalse({"W A Parish", "Elm Road Generating Station"} & {p["name"] for p in asked()["plants"]})

    def test_near_means_the_straight_line(self):
        said = asked(near="17031", within_km="300")
        far = [int(p["km"]) for p in said["plants"]]
        self.assertEqual(far, sorted(far))
        self.assertLessEqual(far[-1], 300)
        self.assertEqual(len(far), int(said["sellers"]))
        wider = asked(near="17031", within_km="301")
        self.assertGreaterEqual(int(wider["sellers"]), int(said["sellers"]))
        # R M Schahfer near Wheatfield, Indiana, is about 60 miles from Chicago.
        schahfer = next(p for p in said["plants"] if p["name"] == "R M Schahfer")
        self.assertTrue(80 <= int(schahfer["km"]) <= 110, schahfer["km"])
        self.assertEqual({p["state"] for p in asked(near="53033")["plants"]}, {"WA"})
        self.assertEqual((asked(near="06037")["sellers"], asked(near="06037")["left"][0]["percent"]), ("0", None))

    def test_a_plant_without_units_in_epas_list_counts_whole(self):
        said = asked(near="31055", within_km="60")
        omaha = next(p for p in said["plants"] if p["name"] == "North Omaha")
        self.assertEqual((omaha["stops"], omaha["left_2030"]), ([], omaha["sold_2025"]))
        self.assertFalse(omaha["coal_in_epa_list"])
        self.assertTrue(PLANTS[omaha["eia_id"]]["coal_in_2026"])

    def test_plants_without_a_sale_are_named_with_what_they_made(self):
        said = asked(near="17031")
        others = {p["name"]: p for p in said["other_plants"]}
        self.assertEqual((len(others), said["others"]), (len(said["other_plants"]), str(len(others))))
        self.assertIn("Powerton", others)
        self.assertNotIn("Powerton", {p["name"] for p in said["plants"]})
        self.assertEqual(tons(said["others_made_2025"]), sum(tons(p["made_2025"]) for p in others.values() if p["made_2025"]))
        far = [int(p["km"]) for p in said["other_plants"]]
        self.assertEqual(far, sorted(far))
        # H L Spurlock in Kentucky accounted for 852.2 thousand short tons and left the field for sales empty; Gavin in
        # Ohio has a sale of 0.
        near = {p["name"]: (p["made_2025"], p["sold_2025"]) for code in ("21161", "39053")
                for p in asked(near=code)["other_plants"]}
        self.assertEqual((near["H L Spurlock"], near["Gavin Power, LLC"]), (("852.2", None), ("380.6", "0")))
        self.assertIsNone(asked()["other_plants"])

    def test_the_two_lists_of_counties_go_together(self):
        self.assertEqual(len(COUNTIES), 3108)
        self.assertEqual([c[:3] for c in COUNTIES if c[0] == "17031"], [("17031", "IL", "Cook")])


if __name__ == "__main__":
    unittest.main()
