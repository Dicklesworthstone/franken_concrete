#!/usr/bin/env python3
"""Tests of the plant table (GATE-TWIN-TABLE-01, FX-TWIN-TABLE-01; plan §44.13).

The checks read the source files again in their own way: raw lines by number, and distances by integrating the
geodesic's equations instead of Vincenty's series.
"""

import collections
import copy
import csv
from decimal import Decimal
from fractions import Fraction
import html
import importlib.util
import json
import math
from pathlib import Path
import re
import shutil
import tempfile
import unittest
from unittest import mock
import zipfile

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("plant_table", HERE / "plant_table.py")
pt = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pt)

TABLE = json.loads(pt.TABLE.read_text(encoding="utf-8"))
PLANTS = {p["msha_id"]: p for p in TABLE["plants"]}
ROWS = pt.mines()
QUARRY_TYPED = "2300134 2300188 2302171 2302434 1200063 3300161 3400023 3401289 0203243 1300125 0400034".split()


def spot(place):
    return float(place["latitude"]), float(place["longitude"])


def geodesic_by_integration(a, b):
    """Metres between two points in degrees: shoot a geodesic from `a`, and correct its bearing and length until it
    ends at `b`. The path follows dlat/ds = cos(h)/M, dlon/ds = sin(h)/(N cos lat), dh/ds = tan(lat) sin(h)/N."""
    e2 = (2 - 1 / 298.257223563) / 298.257223563
    lat1, lon1, lat2, lon2 = map(math.radians, (*a, *b))

    def slope(lat, h):
        w = 1 - e2 * math.sin(lat) ** 2
        n = 6378137.0 / math.sqrt(w)
        m = n * (1 - e2) / w
        return math.cos(h) / m, math.sin(h) / (n * math.cos(lat)), math.tan(lat) * math.sin(h) / n

    def end(h, length):
        lat, lon, step = lat1, lon1, length / 60
        for _ in range(60):
            k1 = slope(lat, h)
            k2 = slope(lat + step / 2 * k1[0], h + step / 2 * k1[2])
            k3 = slope(lat + step / 2 * k2[0], h + step / 2 * k2[2])
            k4 = slope(lat + step * k3[0], h + step * k3[2])
            lat, lon, h = (v + step / 6 * (p + 2 * q + 2 * r + s)
                           for v, p, q, r, s in zip((lat, lon, h), k1, k2, k3, k4))
        return lat, lon

    east = lon2 - lon1
    h = math.atan2(math.sin(east) * math.cos(lat2),
                   math.cos(lat1) * math.sin(lat2) - math.sin(lat1) * math.cos(lat2) * math.cos(east))
    length = 6371000.0 * 2 * math.asin(math.sqrt(
        math.sin((lat2 - lat1) / 2) ** 2 + math.cos(lat1) * math.cos(lat2) * math.sin(east / 2) ** 2))
    for _ in range(12):
        lat, lon = end(h, length)
        miss = lat2 - lat, lon2 - lon
        if max(map(abs, miss)) < 1e-12:
            break
        (la, oa), (lb, ob) = end(h + 1e-6, length), end(h, length + 1.0)
        j = (la - lat) / 1e-6, lb - lat, (oa - lon) / 1e-6, ob - lon
        det = j[0] * j[3] - j[1] * j[2]
        h += (miss[0] * j[3] - j[1] * miss[1]) / det
        length += (j[0] * miss[1] - j[2] * miss[0]) / det
    return length


class Rebuild(unittest.TestCase):
    def test_the_table_is_what_the_archived_files_give_byte_for_byte(self):
        self.assertEqual(pt.encode(pt.build(ROWS)), pt.TABLE.read_bytes())

    def test_every_msha_id_coded_as_cement_and_not_abandoned_is_there(self):
        by_code = [p for p in TABLE["plants"] if p["listed_by"] == "MSHA industry code"]
        status = {s: sum(p["status"] == s for p in by_code) for s in {p["status"] for p in by_code}}
        self.assertEqual(status, {"Active": 96, "Temporarily Idled": 2, "Intermittent": 1})
        self.assertEqual(len({p["state"] for p in by_code}), 34)

    def test_the_eleven_plants_that_msha_types_by_their_quarry_are_shown_as_plants(self):
        for mine in QUARRY_TYPED:
            with self.subTest(mine):
                self.assertNotEqual(PLANTS[mine]["mine_type"], "Facility")
                self.assertEqual(PLANTS[mine]["shown_as"], "cement plant")

    def test_newberry_is_found_by_its_kiln_report_though_msha_codes_it_as_limestone(self):
        added = [p for p in TABLE["plants"] if p["listed_by"] == "EPA kiln report"]
        self.assertEqual([(p["msha_id"], p["name"], p["industry"]) for p in added],
                         [("0801277", "Newberry Cement Plant", "Crushed, Broken Limestone NEC")])

    def test_every_kiln_that_reported_in_2023_is_explained_and_no_carbon_is_lost(self):
        published = {i: tonnes for i, (_, tonnes) in pt.carbon().items()}
        used = [(p["epa"]["E-GGRT"]["id"], p["co2_2023_t"]["tonnes"]) for p in TABLE["plants"] if p["co2_2023_t"]]
        used += [(c["ghgrp_id"], c["co2_2023_t"]["tonnes"]) for c in TABLE["kilns_closed"]]
        self.assertEqual(len(published), 91)
        self.assertEqual(TABLE["kiln_reports_without_a_plant"], [])
        self.assertEqual(sorted(used), sorted(published.items()))


class Trace(unittest.TestCase):
    """Every cell is in the source row that it names, read here without the tool's own reader."""

    def test_msha_cells(self):
        with zipfile.ZipFile(pt.MINES_ZIP) as z:
            lines = z.read("Mines.txt").decode("latin-1").split("\n")
        head = lines[0].strip().split("|")
        for p in TABLE["plants"]:
            row = dict(zip(head, [c.strip('"') for c in lines[int(p["row"]) - 1].strip().split("|")], strict=True))
            for cell, field in (("msha_id", "MINE_ID"), ("operator", "CURRENT_OPERATOR_NAME"), ("state", "STATE"),
                                ("controller", "CURRENT_CONTROLLER_NAME"), ("county", "FIPS_CNTY_NM"),
                                ("nearest_town", "NEAREST_TOWN"), ("latitude", "LATITUDE"), ("longitude", "LONGITUDE"),
                                ("mine_type", "CURRENT_MINE_TYPE"), ("status", "CURRENT_MINE_STATUS"),
                                ("status_date", "CURRENT_STATUS_DT"), ("industry", "PRIMARY_SIC")):
                self.assertEqual(p[cell], row[field], (p["msha_id"], cell))
            self.assertEqual(p["name"].split(), row["CURRENT_MINE_NAME"].split())

    def test_hours_and_epa_cells(self):
        def extract(name):
            lines = (pt.EXTRACT / name).read_text(encoding="utf-8").split("\n")[1:-1]
            return dict(line.split("\t", 1) for line in lines)

        hours, sites, programs = map(extract, ("msha_mill_hours.psv", "frs_facility.csv", "frs_program.csv"))
        seen = 0
        for p in TABLE["plants"]:
            for quarter, worked, people, row in p["mill_hours"]:
                c = hours[row].rstrip("\r").replace('"', "").split("|")
                self.assertEqual((c[0], c[3], f"{c[5]}Q{c[6]}", c[10], c[9]),
                                 (p["msha_id"], "30", quarter, worked, people))
                seen += 1
            for program, e in p["epa"].items():
                line = programs[e["rows"]["program"]]
                self.assertTrue(line.startswith(f'"{program}","{e["id"]}","{e["registry_id"]}","{e["name"]}"'), line)
                site = sites[e["rows"]["facility"]]
                self.assertIn(f'"{e["registry_id"]}"', site)
                self.assertIn(f'"{e["latitude"] or ""}","{e["longitude"] or ""}"', site)
        self.assertGreater(seen, 1400)

    @unittest.skipUnless(pt.HOURS_ZIP.exists(), "MSHA-02 is only in the object store (tools/week1/objects.py)")
    def test_the_hours_extract_is_the_original_file_line_for_line(self):
        with open(pt.EXTRACT / "msha_mill_hours.psv", encoding="utf-8", newline="") as f:
            kept = {int(n): line for n, line in (x.split("\t", 1) for x in list(f)[1:])}
        with zipfile.ZipFile(pt.HOURS_ZIP) as z, z.open("MinesProdQuarterly.txt") as f:
            same = sum(line.decode("latin-1") == kept[n] for n, line in enumerate(f, 1) if n in kept)
        self.assertEqual(same, len(kept))


    def test_emissions_cells(self):
        with open(pt.EXTRACT / "nei_facility.csv", encoding="utf-8", newline="") as f:
            head, lines = next(csv.reader([f.readline()])), dict(line.split("\t", 1) for line in f)
        seen = 0
        for p in TABLE["plants"]:
            for e in p["emissions_2023"]:
                r = dict(zip(head, next(csv.reader([lines[e["row"]]])), strict=True))
                self.assertEqual((r["eis facility id"], r["pollutant code"], r["pollutant desc"], r["emissions uom"]),
                                 (p["epa"]["EIS"]["id"], e["pollutant"], e["name"], e["unit"]))
                self.assertEqual(Decimal(r["total emissions"]), Decimal(e["amount"]))
                self.assertEqual((r["reporting period"], r["data set"]), ("A", "2023NEI"))
                self.assertEqual(r["outlier?"], e["outlier"]["flag"] if e["outlier"] else "No")
                seen += 1
        self.assertEqual(seen, 895)

    @unittest.skipUnless(pt.INVENTORY_ZIP.exists(), "EPA-16 is only in the object store (tools/week1/objects.py)")
    def test_the_inventory_extract_is_every_line_of_the_original_for_cement(self):
        with open(pt.EXTRACT / "nei_facility.csv", encoding="utf-8", newline="") as f:
            kept = {int(n): line.encode("latin-1") for n, line in (x.split("\t", 1) for x in list(f)[1:])}
        same = missed = 0
        with zipfile.ZipFile(pt.INVENTORY_ZIP) as z, z.open(pt.INVENTORY_CSV) as f:
            head = next(csv.reader([f.readline().decode("latin-1")]))
            industry, pollutant = head.index("primary naics code"), head.index("pollutant code")
            for n, line in enumerate(f, 2):
                if n in kept:
                    same += line == kept[n]
                elif b"327310" in line:
                    cells = next(csv.reader([line.decode("latin-1")]))
                    missed += cells[industry] == "327310" and cells[pollutant] in pt.POLLUTANTS
        self.assertEqual((same, missed), (len(kept), 0))


class Inventory(unittest.TestCase):
    """EPA's 2023 inventory: whose emissions a plant is given, and what happens when the file is wrong."""

    def build_with(self, change):
        """The plants by id, built with `change` made to every row of the inventory's extract."""
        with tempfile.TemporaryDirectory(prefix="fconc-plants-") as folder:
            shutil.copytree(pt.EXTRACT, folder, dirs_exist_ok=True)
            path = Path(folder) / "nei_facility.csv"
            with open(path, encoding="utf-8", newline="") as f:
                first, lines = f.readline(), list(f)
            head = next(csv.reader([first]))
            with open(path, "w", encoding="utf-8", newline="") as f:
                f.write(first)
                for line in lines:
                    number, _, text = line.partition("\t")
                    r = dict(zip(head, next(csv.reader([text])), strict=True))
                    change(r)
                    f.write(number + "\t")
                    csv.writer(f, lineterminator="\n").writerow(r.values())
            with mock.patch.object(pt, "EXTRACT", Path(folder)):
                return {p["msha_id"]: p for p in pt.build(ROWS)["plants"]}

    def test_every_kiln_has_its_emissions(self):
        kilns = [p for p in TABLE["plants"] if p["kiln"] == "observed"]
        self.assertEqual(len(kilns), 87)
        total = dict.fromkeys(("NOX", "SO2", "PM25-PRI", "7439976"), Decimal(0))
        for p in kilns:
            listed = {e["pollutant"]: Decimal(e["amount"]) for e in p["emissions_2023"]}
            for code in total:
                self.assertGreater(listed[code], 0, (p["name"], code))
                total[code] += listed[code]
        self.assertEqual([round(t) for t in total.values()], [97942, 28798, 10494, 2962])

    def test_a_flagged_amount_is_outside_the_limit_shown(self):
        flagged = [e for p in TABLE["plants"] for e in p["emissions_2023"] if e["outlier"]]
        self.assertEqual(len(flagged), 17)
        for e in flagged:
            amount, limit = Decimal(e["amount"]), Decimal(e["outlier"]["limit"])
            self.assertTrue(amount < limit if e["outlier"]["flag"] == "Low" else amount > limit, e)

    def test_the_toxics_id_in_the_inventory_decides_four_links_that_names_got_wrong_or_missed(self):
        decided = {"0500344": "1082911", "1400034": "8066411", "4100026": "4852711", "4100283": "4929011"}
        for mine, eis in decided.items():
            self.assertEqual(PLANTS[mine]["epa"]["EIS"]["id"], eis)
            self.assertEqual(PLANTS[mine]["epa"]["EIS"]["evidence"][0], "toxics id")
        others = [i for i, p in PLANTS.items() if i not in decided and "EIS" in p["epa"]]
        self.assertEqual(sum("toxics id" in PLANTS[i]["epa"]["EIS"]["evidence"] for i in others), 85)

        without = self.build_with(lambda r: r.update({"tri facility id": ""}))
        self.assertEqual([without[i]["epa"].get("EIS", {}).get("id") for i in decided],
                         ["794311", "16605411", None, None])
        for i in others:  # confirmed by the toxics id, and found without it
            self.assertEqual(without[i]["epa"]["EIS"]["id"], PLANTS[i]["epa"]["EIS"]["id"])

    def test_a_place_that_only_received_waste_is_no_plants_toxics_id(self):
        self.assertFalse([p["name"] for p in TABLE["plants"] if "OFFSITE" in p["epa"].get("TRIS", {}).get("id", "")])
        self.assertEqual(PLANTS["3600006"]["epa"]["TRIS"]["id"], "18083HRCLS501CE")

    def test_a_toxics_id_that_two_facilities_claim_is_refused(self):
        def claim(r):
            if r["eis facility id"] == "8066411":  # Chanute claims Midlothian's
                r["tri facility id"] = "76065GFFRDPOBOX"

        with self.assertRaisesRegex(pt.Refusal, "toxics id 76065GFFRDPOBOX to EIS 4852711 and to EIS 8066411"):
            self.build_with(claim)

    def test_a_pollutant_listed_twice_and_an_amount_of_another_year_are_refused(self):
        def twice(r):
            if r["pollutant code"] == "SO2" and r["eis facility id"] == "4852711":
                r["pollutant code"] = "NOX"

        with self.assertRaisesRegex(pt.Refusal, "lists NOX of EIS 4852711 twice"):
            self.build_with(twice)
        with self.assertRaisesRegex(pt.Refusal, "is not a yearly amount for 2023"):
            self.build_with(lambda r: r.update({"data set": "2020NEI"}))


class Districts(unittest.TestCase):
    """USGS counts clinker plants by district from its own survey, so its table 5 is an outside check on this one."""

    ROWS = {d["district"]: d for d in TABLE["districts"]}

    def yearbook(self):
        """{row number: {column: text}} of table 5, read with regular expressions."""
        with zipfile.ZipFile(pt.YEARBOOK_XLSX) as z:
            book, shared = z.read("xl/workbook.xml").decode(), z.read("xl/sharedStrings.xml").decode()
            rel = re.search(r'<sheet name="T5"[^>]*r:id="(\w+)"', book)[1]
            target = re.search(rf'<Relationship Id="{rel}"[^>]*Target="([^"]+)"', z.read(
                "xl/_rels/workbook.xml.rels").decode())[1]
            page = z.read("xl/" + target).decode()
        strings = [html.unescape("".join(re.findall(r"<t(?: [^>]*)?>([^<]*)</t>", item)))
                   for item in re.findall(r"<si>(.*?)</si>", shared, re.S)]
        return {n: {c: strings[int(v)] if 't="s"' in kind else v
                    for c, kind, v in re.findall(r'<c r="([A-Z]+)\d+"([^>/]*)>(?:<f>[^<]*</f>)?<v>([^<]*)</v>', row)}
                for n, row in re.findall(r'<row r="(\d+)"[^>]*>(.*?)</row>', page, re.S)}

    def test_every_cell_is_usgss_and_the_districts_add_up_to_its_totals(self):
        page = self.yearbook()
        for d in self.ROWS.values():
            cells = page[d["row"]]
            self.assertEqual(cells["A"], d["district"])
            for column, field in (("I", "plants"), ("K", "kilns"), ("Q", "capacity_kt"), ("S", "clinker_kt")):
                self.assertEqual(cells[column], d[f"usgs_{field}"] or "W", d["district"])
        total, grand = ({r["A"]: r for r in page.values() if "A" in r}[name] for name in ("Total10", "Grand total10"))
        states = [d for d in self.ROWS.values() if d["district"] != "Puerto Rico"]
        self.assertEqual(sum(int(d["usgs_plants"]) for d in self.ROWS.values()), int(grand["I"]))
        self.assertEqual(sum(int(d["usgs_kilns"]) for d in self.ROWS.values()), int(grand["K"]))
        # USGS rounds each district, and says its totals may differ for that reason.
        self.assertLessEqual(abs(sum(int(d["usgs_clinker_kt"]) for d in states) - int(total["S"])), 9)

    def test_each_kiln_report_is_counted_once_and_no_carbon_is_lost(self):
        everyone = [*PLANTS.values(), *TABLE["kilns_closed"]]
        reported = {p["msha_id"]: p["co2_2023_t"] for p in everyone if p["co2_2023_t"]}
        counted = [i for d in self.ROWS.values() for i in d["reported_by"]]
        self.assertEqual(sorted(counted), sorted(reported))
        self.assertEqual(sum(Decimal(d["co2_2023_t"]) for d in self.ROWS.values()),
                         sum(Decimal(c["tonnes"]) for c in reported.values()))
        for d in self.ROWS.values():
            self.assertEqual(Decimal(d["co2_2023_t"]), sum(Decimal(reported[i]["tonnes"]) for i in d["reported_by"]))
            self.assertEqual(int(d["kiln_reports"]), len(d["reported_by"]))
            if d["usgs_clinker_kt"]:
                ratio = float(d["co2_2023_t"]) / 1000 / float(d["usgs_clinker_kt"])
                self.assertLess(abs(ratio - float(d["co2_per_clinker"])), 0.000501)

    def test_usgs_and_epa_count_the_same_plants_in_every_district_but_two(self):
        gaps = {d["district"]: int(d["usgs_plants"]) - int(d["kiln_reports"]) for d in self.ROWS.values()}
        self.assertEqual({k: v for k, v in gaps.items() if v}, {"Illinois": 1, "Florida": 1})

    def test_the_plants_that_stopped_reporting_are_in_epas_history_and_not_in_2023(self):
        seen = {}
        for r in raw(pt.HISTORY_JSON):
            if r["ghg_name"] == "Carbon Dioxide":
                seen.setdefault(str(r["facility_id"]), {})[r["reporting_year"]] = float(r["ghg_quantity"])
        stopped = {p["ghgrp_id"]: p for d in self.ROWS.values() for p in d["stopped_reporting"]}
        self.assertEqual(sorted(stopped), sorted(i for i, years in seen.items() if 2023 not in years))
        for i, p in stopped.items():
            burned = [y for y, tonnes in seen[i].items() if tonnes > 0]
            self.assertEqual((int(p["last_report"]), p["last_co2"]),
                             (max(seen[i]), str(max(burned)) if burned else None))
        there = {k: [(p["name"], p["last_report"]) for p in self.ROWS[k]["stopped_reporting"]]
                 for k in ("Illinois", "Florida")}
        self.assertEqual(there, {"Illinois": [("ST MARYS CEMENT INC-DIXON PLANT", "2020")],
                                 "Florida": [("BROOKSVILLE NORTH CEMENT PLANT", "2016")]})

    def test_a_kiln_moved_to_another_state_breaks_the_match(self):
        plants = copy.deepcopy(TABLE["plants"])
        kiln = next(p for p in plants if p["name"] == "Amrize Ste Genevieve Plant")
        kiln["state"] = "IL"
        rows = {d["district"]: d for d in pt.compare(pt.clinker()[0], plants, TABLE["kilns_closed"], [])}
        self.assertEqual((rows["Missouri"]["kiln_reports"], rows["Illinois"]["kiln_reports"]), ("4", "3"))
        self.assertEqual(rows["Illinois"]["co2_per_clinker"], "3.382")  # no kiln emits that much
        kiln["state"], kiln["county"] = "TX", "Harris"
        with self.assertRaisesRegex(pt.Refusal, "no USGS district is known for Harris County, Texas"):
            pt.compare(pt.clinker()[0], plants, TABLE["kilns_closed"], [])

    def test_a_renamed_heading_and_a_lost_district_are_refused(self):
        rows = list(pt.sheet(pt.YEARBOOK_XLSX, pt.CLINKER_SHEET))
        self.assertEqual(len(pt.clinker(rows)[0]), 19)
        for n, column, new, why in ((5, "S", "Shipments", "the headings of USGS's table 5 are"),
                                    (14, "A", "Missouri and Iowa", "table 5 holds the districts")):
            spoiled = [(r, cells | {column: new} if r == n else cells) for r, cells in rows]
            with self.subTest(new), self.assertRaisesRegex(pt.Refusal, why):
                pt.clinker(spoiled)


def raw(path):
    return json.loads(path.read_text())


class Kilns(unittest.TestCase):
    """EPA's rows per stack and quarter, read again and compared with the table."""

    REPORTING = [p for p in [*TABLE["plants"], *TABLE["kilns_closed"]] if p["co2_2023_t"]]

    @staticmethod
    def ghgrp(p):
        return p["ghgrp_id"] if "ghgrp_id" in p else p["epa"]["E-GGRT"]["id"]

    def test_every_row_of_epas_stacks_is_used_once_and_every_cell_is_epas(self):
        rows, used = raw(pt.STACKS_JSON), []
        for p in self.REPORTING:
            for k in p["stacks_2023"]:
                for q, (n, tonnes) in enumerate(zip(k["rows"], k["co2_by_quarter_t"], strict=True)):
                    r = rows[int(n)]
                    used.append(int(n))
                    self.assertEqual(str(r["facility_id"]), self.ghgrp(p))
                    self.assertEqual(r["cems_co2_emissions_by_quarter"],
                                     f"{('First', 'Second', 'Third', 'Fourth')[q]} Quarter-{tonnes} Metric Tons")
                    self.assertEqual(
                        [k[f] for f in ("stack", "units", "hours", "co2_t", "biogenic_co2_t", "fuels", "from", "to")],
                        [r["cml_name"], r["unit_names"], r["cml_total_operating_hours"], r["cems_co2_emissions"],
                         r["cems_biogenic_co2_emissions"], r["cems_fuel"], r["cems_methodology_start_date"],
                         r["cems_methodology_end_date"]])
        self.assertEqual(sorted(used), list(range(len(rows))))

    def test_stacks_add_up_to_the_kiln_report_and_only_mitchell_ran_kilns_without_a_monitor(self):
        for p in self.REPORTING:
            stacks = sum(Decimal(k["co2_t"]) - Decimal(k["biogenic_co2_t"]) for k in p["stacks_2023"])
            rest = p["unmonitored_2023"]
            self.assertLessEqual(abs(stacks + Decimal(rest["co2_t"] if rest else 0)
                                     - Decimal(p["co2_2023_t"]["tonnes"])), 1, p["name"])
            self.assertTrue(all(0 <= int(k["hours"]) <= 8760 for k in p["stacks_2023"]))
        self.assertEqual({p["name"]: p["unmonitored_2023"]["kilns"] for p in self.REPORTING if p["unmonitored_2023"]},
                         {"Mitchell Plant": ["Kiln #1", "Kiln #2", "Kiln #3"]})

    def test_quarters_that_do_not_add_up_are_said_so(self):
        off = {(p["name"], k["stack"]) for p in self.REPORTING for k in p["stacks_2023"]
               if abs(sum(map(Decimal, k["co2_by_quarter_t"])) - Decimal(k["co2_t"])) > 1}
        noted = {(p["name"], n.split(" add up to ")[0].removeprefix("the quarters of stack "))
                 for p in self.REPORTING for n in p["notes"] if n.startswith("the quarters of stack ")}
        self.assertEqual(noted, off)
        self.assertEqual(len(off), 11)

    def test_the_history_is_epas_and_its_2023_is_the_report_in_the_table(self):
        years = {}
        for r in raw(pt.HISTORY_JSON):
            if r["ghg_name"] == "Carbon Dioxide":
                years.setdefault(str(r["facility_id"]), {})[str(r["reporting_year"])] = r["ghg_quantity"]
        for p in self.REPORTING:
            self.assertEqual(dict(p["co2_by_year_t"]), years[self.ghgrp(p)])
            self.assertEqual(Decimal(p["co2_by_year_t"][-1][1]), Decimal(p["co2_2023_t"]["tonnes"]))

    def test_a_lost_stack_a_repeated_row_and_a_changed_hour_are_refused(self):
        ste_genevieve = 1007563
        rows = raw(pt.STACKS_JSON)
        mine = [n for n, r in enumerate(rows) if r["facility_id"] == ste_genevieve]
        stack = [n for n in mine if rows[n]["cml_name"] == rows[mine[0]]["cml_name"]]
        changed = [dict(r) for r in rows]
        changed[stack[1]]["cml_total_operating_hours"] = "8760"
        cases = (
            ([r for n, r in enumerate(rows) if n not in stack], "the stacks of 1007563 miss its kiln report by"),
            ([r for n, r in enumerate(rows) if n != stack[2]], "has no row for every quarter"),
            ([*rows, rows[stack[0]]], "contradicts or repeats another row"),
            (changed, "contradicts or repeats another row"),
        )
        for spoiled, why in cases:
            text = json.dumps(spoiled)
            with self.subTest(why), tempfile.TemporaryDirectory() as folder:
                path = Path(folder) / "stacks.json"
                path.write_text(text)
                with mock.patch.multiple(pt, STACKS_JSON=path, STACKS=pt.sha256(path)):
                    with self.assertRaisesRegex(pt.Refusal, why):
                        found = pt.stacks()
                        pt.kiln_facts("1007563", "2960358.3", found, {}, pt.history())


class Nation(unittest.TestCase):
    """The CO2 balance of §34.9, worked out again in fractions."""

    def test_the_balance_is_0_850_less_0_527_leaves_0_323(self):
        n = TABLE["nation"]
        process = Fraction(65, 100) * Fraction(785, 1000) + Fraction(15, 1000) * Fraction(1092, 1000)
        ratio = Fraction("65269611.0") / 1000 / 76789
        self.assertEqual((n["co2_2023_t"], n["usgs_clinker_kt"]), ("65269611.0", "76789"))
        self.assertEqual([n[k] for k in ("co2_per_clinker", "process_co2_per_clinker", "left_for_fuel")],
                         [f"{float(x):.3f}" for x in (ratio, process, ratio - process)])
        self.assertEqual([n["co2_per_clinker"], n["process_co2_per_clinker"], n["left_for_fuel"]],
                         ["0.850", "0.527", "0.323"])
        for fuel, kg in (("petroleum coke", "102.41"), ("bituminous coal", "93.28"), ("natural gas", "53.06")):
            heat = (ratio - process) * 1000 / (Fraction(kg) / Fraction("1.055056"))
            self.assertEqual(n["gj_per_t_if"][fuel], f"{float(heat):.2f}")

    def test_what_the_balance_leaves_out_is_epas(self):
        kilns = {str(r["facility_id"]) for r in raw(pt.CARBON_JSON)}
        biomass = sum(Fraction(r["ghg_quantity"]) for r in raw(pt.CARBON_JSON)
                      if r["ghg_name"] == "Biogenic Carbon dioxide")
        self.assertLessEqual(abs(biomass - Fraction(TABLE["nation"]["biogenic_co2_2023_t"])), 1)
        fuel = sum(Decimal(str(r["ghg_quantity"])) for name in pt.FUEL_PAGES.values() for r in raw(pt.GHGRP / name)
                   if str(r["facility_id"]) in kilns and r["ghg_gas_name"] == "Carbon Dioxide")
        self.assertEqual(fuel, Decimal(TABLE["nation"]["other_fuel_co2_2023_t"]))


class Distances(unittest.TestCase):
    def test_shown_distances_agree_with_an_integration_of_the_geodesic_to_a_metre(self):
        ids, checked = TABLE["distances_m"]["between"], 0
        self.assertEqual(ids, list(PLANTS))
        for i, row in enumerate(TABLE["distances_m"]["rows"]):
            self.assertEqual(len(row), i)
            for j in range(i % 7, i, 7):  # every seventh pair; the Rust test of `fconc twin plants` does them all
                if row[j] is not None:
                    a, b = (spot(PLANTS[k]["stands"]) for k in (ids[i], ids[j]))
                    self.assertLess(abs(geodesic_by_integration(a, b) - int(row[j])), 1.0, (ids[i], ids[j]))
                    checked += 1
        self.assertGreater(checked, 600)

    def test_distances_to_epa_sites_agree_too(self):
        for p in TABLE["plants"]:
            for program, e in p["epa"].items():
                if e["latitude"]:
                    apart = geodesic_by_integration(spot(p), spot(e))
                    self.assertLess(abs(apart - int(e["metres_from_msha"])), 1.0, (p["name"], program))

    def test_a_plant_stands_where_epa_registers_it_and_else_at_mshas_point(self):
        order, whence, meant, shared = ("EIS", "TRIS", "E-GGRT"), collections.Counter(), collections.Counter(), 0
        with open(pt.EXTRACT / "frs_facility.csv", encoding="utf-8", newline="") as f:
            head, sites = next(csv.reader([f.readline()])), dict(line.split("\t", 1) for line in f)
        for p in TABLE["plants"]:
            at = p["stands"]
            source = next((x for x in order if x in p["epa"] and p["epa"][x]["latitude"]), "MSHA")
            self.assertEqual((source, spot(p["epa"].get(source, p))), (at["from"], spot(at)), p["name"])
            whence[source] += 1
            shared += len(p["epa"]) == 3 and len({e["registry_id"] for e in p["epa"].values()}) == 1
            if source != "MSHA":
                row = dict(zip(head, next(csv.reader([sites[p["epa"][source]["rows"]["facility"]]])), strict=True))
                meant[row["REF_POINT_DESC"]] += 1
        # The text of plant_table.py gives these counts.
        self.assertEqual(whence, {"EIS": 93, "TRIS": 1, "MSHA": 6})
        self.assertEqual(meant, {"CENTER OF A FACILITY OR STATION": 87, "CENTER OF FACILITY": 1,
                                 "ENTRANCE POINT OF A FACILITY OR STATION": 5, "POINT WHERE SUBSTANCE IS RELEASED": 1})
        self.assertEqual(shared, 52)
        far = [p["msha_id"] for p in TABLE["plants"] if geodesic_by_integration(spot(p), spot(p["stands"])) > 5000]
        self.assertEqual(far, [p["msha_id"] for p in TABLE["plants"] if p["position"] == "disputed"])
        self.assertEqual(len(far), 12)


class PlantedMistakes(unittest.TestCase):
    """FX-TWIN-TABLE-01: a swapped coordinate pair, a duplicated id, an abandoned id and two ids in one spot."""

    def test_swapped_coordinates_are_refused(self):
        rows = copy.deepcopy(ROWS)
        line, r = next(x for x in rows if x[1]["MINE_ID"] == "0100016")
        r["LATITUDE"], r["LONGITUDE"] = r["LONGITUDE"], r["LATITUDE"]
        with self.assertRaisesRegex(pt.Refusal, "0100016.*swapped"):
            pt.build(rows)

    def test_a_duplicated_id_is_refused(self):
        line, r = next(x for x in ROWS if x[1]["MINE_ID"] == "0100016")
        with self.assertRaisesRegex(pt.Refusal, f"0100016 appears twice, at lines {line} and 99999999"):
            pt.build(ROWS + [(99999999, dict(r))])

    def test_an_abandoned_id_is_left_out_and_its_kiln_report_is_shown_as_closed(self):
        self.assertFalse([p for p in TABLE["plants"] if p["status"].startswith("Abandoned")])
        self.assertEqual([(c["msha_id"], c["state"]) for c in TABLE["kilns_closed"]],
                         [("1200066", "IN"), ("1700022", "ME"), ("3000585", "NY")])
        rows = copy.deepcopy(ROWS)
        next(r for _, r in rows if r["MINE_ID"] == "2300284")["CURRENT_MINE_STATUS"] = "Abandoned"
        table = pt.build(rows)
        self.assertNotIn("2300284", [p["msha_id"] for p in table["plants"]])
        self.assertIn("2300284", [c["msha_id"] for c in table["kilns_closed"]])

    def test_two_ids_in_one_spot_have_no_distance_and_say_why(self):
        a, b = "3800007", "3800305"
        self.assertAlmostEqual(geodesic_by_integration(spot(PLANTS[a]), spot(PLANTS[b])), 26, delta=1)
        ids = TABLE["distances_m"]["between"]
        i, j = sorted((ids.index(a), ids.index(b)), reverse=True)
        # MSHA gives both plants one point. EPA has a site for each, so they have a distance all the same.
        self.assertEqual(TABLE["distances_m"]["rows"][i][j], "2087")
        self.assertEqual(sum(d is None for row in TABLE["distances_m"]["rows"] for d in row), 0)
        sites = pt.epa_sites()
        one, other = (sites[f"EIS:{PLANTS[k]['epa']['EIS']['id']}"] for k in (a, b))
        other["at"], other["position"] = one["at"], one["position"]
        with mock.patch.object(pt, "epa_sites", return_value=sites):
            rows = pt.build(ROWS)["distances_m"]["rows"]
        self.assertIsNone(rows[i][j])
        self.assertEqual(sum(d is None for row in rows for d in row), 1)
        for one, other in ((a, b), (b, a)):
            self.assertIn(f"MSHA id {other} has the same position to within 1 km", PLANTS[one]["notes"])


class Links(unittest.TestCase):
    def test_a_near_neighbour_of_another_company_is_not_a_link(self):
        """These four EPA sites are the nearest to a plant and are not the plant."""
        names = [e["name"] for p in TABLE["plants"] for e in p["epa"].values()]
        for wrong in ("ORCHARD SUPPLY HARDWARE", "SERVICE ROCK PRODUCTS", "CR MINERALS", "CHARTER WASTE LANDFILL"):
            self.assertFalse([n for n in names if wrong in n], wrong)

    def test_no_epa_id_is_used_twice(self):
        ids = [(q, e["id"]) for p in TABLE["plants"] for q, e in p["epa"].items()]
        self.assertEqual(len(ids), len(set(ids)))

    def test_two_plants_that_only_the_county_connects_to_a_site_stay_unlinked(self):
        rows = copy.deepcopy(ROWS)
        for mine in ("0400281", "0405701"):  # CEMEX's two sites in San Bernardino County, without their towns
            next(r for _, r in rows if r["MINE_ID"] == mine)["NEAREST_TOWN"] = ""
        table = {p["msha_id"]: p for p in pt.build(rows)["plants"]}
        for mine in ("0400281", "0405701"):
            self.assertNotIn("E-GGRT", table[mine]["epa"])
            self.assertIn("EPA E-GGRT 1002308 may be this plant", table[mine]["notes"])
        self.assertEqual(PLANTS["0405701"]["epa"]["E-GGRT"]["id"], "1002308")

    def test_an_unlisted_controller_is_refused_rather_than_left_without_links(self):
        rows = copy.deepcopy(ROWS)
        next(r for _, r in rows if r["MINE_ID"] == "0100016")["CURRENT_CONTROLLER_NAME"] = "A New Owner"
        with self.assertRaisesRegex(pt.Refusal, "0100016.*A New Owner"):
            pt.build(rows)

    def test_assignment_prefers_more_links_then_less_distance(self):
        self.assertEqual(pt.assign({("a", "x"): 1, ("a", "y"): 9, ("b", "x"): 2}), {"a": "y", "b": "x"})
        self.assertEqual(pt.assign({("a", "x"): 5, ("a", "y"): 1, ("b", "x"): 1, ("b", "y"): 5}), {"a": "y", "b": "x"})


if __name__ == "__main__":
    unittest.main()
