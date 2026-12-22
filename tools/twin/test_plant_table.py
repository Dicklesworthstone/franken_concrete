#!/usr/bin/env python3
"""Tests of the plant table (GATE-TWIN-TABLE-01, FX-TWIN-TABLE-01; plan §44.13).

The checks read the source files again in their own way: raw lines by number, and distances by integrating the
geodesic's equations instead of Vincenty's series.
"""

import copy
import csv
from decimal import Decimal
import importlib.util
import json
import math
from pathlib import Path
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


class Distances(unittest.TestCase):
    def test_shown_distances_agree_with_an_integration_of_the_geodesic_to_a_metre(self):
        ids, checked = TABLE["distances_m"]["between"], 0
        self.assertEqual(ids, list(PLANTS))
        for i, row in enumerate(TABLE["distances_m"]["rows"]):
            self.assertEqual(len(row), i)
            for j in range(i % 7, i, 7):  # every seventh pair; the Rust test of `fconc twin plants` does them all
                if row[j] is not None:
                    a, b = ((float(PLANTS[k]["latitude"]), float(PLANTS[k]["longitude"])) for k in (ids[i], ids[j]))
                    self.assertLess(abs(geodesic_by_integration(a, b) - int(row[j])), 1.0, (ids[i], ids[j]))
                    checked += 1
        self.assertGreater(checked, 600)

    def test_distances_to_epa_sites_agree_too(self):
        for p in TABLE["plants"]:
            for program, e in p["epa"].items():
                if e["latitude"]:
                    a, b = ((float(x["latitude"]), float(x["longitude"])) for x in (p, e))
                    apart = geodesic_by_integration(a, b)
                    self.assertLess(abs(apart - int(e["metres_from_msha"])), 1.0, (p["name"], program))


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
        at = [(float(PLANTS[i]["latitude"]), float(PLANTS[i]["longitude"])) for i in (a, b)]
        self.assertAlmostEqual(geodesic_by_integration(*at), 26, delta=1)
        ids = TABLE["distances_m"]["between"]
        i, j = sorted((ids.index(a), ids.index(b)), reverse=True)
        self.assertIsNone(TABLE["distances_m"]["rows"][i][j])
        self.assertEqual(sum(d is None for row in TABLE["distances_m"]["rows"] for d in row), 1)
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
