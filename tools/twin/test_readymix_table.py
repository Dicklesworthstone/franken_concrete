#!/usr/bin/env python3
"""Tests of the ready-mix places (GATE-TWIN-RMX-01, FX-TWIN-RMX-01; plan §44.27).

The sites are counted again from the archived lines with code that shares no function with the builder, and every
position is compared with the county it is said to be in.
"""

from collections import Counter, defaultdict
import csv
import gzip
import importlib.util
import json
from pathlib import Path
import re
import statistics
import sys
import unittest
from unittest import mock

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("readymix_table", HERE / "readymix_table.py")
rt = importlib.util.module_from_spec(spec)
sys.modules["readymix_table"] = rt  # so that the pool of the extraction finds its function by name
spec.loader.exec_module(rt)

TABLE = json.loads(rt.TABLE.read_text(encoding="utf-8"))
PLACES = [dict(zip(TABLE["columns"], row, strict=True)) for row in TABLE["places"]]
STATES = {row["state"]: row for row in TABLE["states"]}
LINES = [json.loads(line) for line in gzip.decompress(rt.EXTRACT.read_bytes()).splitlines()]
SITES = {line[0]: line for line in LINES}
with open(rt.ht.PEOPLE, encoding="utf-8-sig") as f:
    CENTERS = {r["STATEFP"] + r["COUNTYFP"]: (float(r["LATITUDE"]), float(r["LONGITUDE"])) for r in csv.DictReader(f)}
# Of each state's letters, the two digits that most of its sites' census blocks begin with.
FIPS = {s: Counter(line[8][:2] for line in LINES if line[5] == s and line[8]).most_common(1)[0][0] for s in STATES}


def alive(line):
    """The sign that each record of a site gives, spelled out here once more."""
    words = {"AIR OPERATING": "air", "NPDES EFFECTIVE": "water", "NPDES ADMIN CONTINUED": "water",
             "EIS OPERATING": "emissions", "TRIS ACTIVE": "toxics"}
    return {words[f"{r[0]} {r[3]}"] for r in line[12] if f"{r[0]} {r[3]}" in words}


class Counted(unittest.TestCase):
    def test_every_living_site_is_in_exactly_one_place(self):
        ids = Counter(i for p in PLACES for i in p["epa_ids"])
        self.assertEqual(set(ids.values()), {1})
        elsewhere = {i for i, line in SITES.items() if alive(line) and line[5] in ("GU", "VI", "AS", "MP")}
        self.assertEqual(set(ids), {i for i, line in SITES.items() if alive(line)} - elsewhere)
        self.assertEqual((len(SITES), len(LINES), len(ids)), (23_400, 23_400, int(TABLE["sites"])))
        left = {k: int(v) for k, v in TABLE["left_out"].items()}
        self.assertEqual(left["other_territories"], len(elsewhere))
        self.assertEqual(sum(left.values()) + len(ids), len(SITES))

    def test_a_place_shows_what_its_sites_say(self):
        for p in PLACES:
            lines = [SITES[i] for i in p["epa_ids"]]
            self.assertEqual(p["signs"].split(" "), sorted(set().union(*map(alive, lines))), p["name"])
            self.assertIn([p["name"], p["address"], p["city"]], [line[1:4] for line in lines])
            self.assertEqual({line[5] for line in lines} & {p["state"]}, {p["state"]})
            if p["latitude"]:
                self.assertIn([p["latitude"], p["longitude"]], [line[9:11] for line in lines])
                shown = next(line for line in lines if line[9:11] == [p["latitude"], p["longitude"]])
                self.assertIn(shown[8][:2], ("", FIPS[p["state"]]), p["name"])
            self.assertRegex(p["zip"] or "12345", r"^(?!00000)\d{5}$")
        # Three plants that companies name on their own sites, each by its street.
        found = {(p["state"], p["address"]) for p in PLACES}
        self.assertLessEqual({("GA", "342 ARMOUR DR"), ("CO", "3210 ASTROZON BLVD")}, found)

    def test_the_states_add_up(self):
        self.assertEqual({s: int(r["places"]) for s, r in STATES.items() if r["places"] != "0"},
                         dict(Counter(p["state"] for p in PLACES)))
        self.assertEqual(sum(int(r["portable"]) for r in STATES.values()), sum(p["portable"] for p in PLACES))
        self.assertEqual(sum(int(r["no_position"]) for r in STATES.values()), sum(not p["latitude"] for p in PLACES))
        placed, counties = sum(p["latitude"] is not None for p in PLACES), {p["county"] for p in PLACES} - {None}
        self.assertEqual([int(n) for n in TABLE["checks"]["list"].values()], [len(PLACES), placed, len(counties)])
        self.assertEqual(STATES["PR"]["census"], None)
        self.assertEqual(sum(int(r["census"] or 0) for r in STATES.values()), 6_356)


class Ground(unittest.TestCase):
    def test_no_two_places_are_near_each_other(self):
        cells = defaultdict(list)
        for n, p in enumerate(PLACES):
            for i in p["epa_ids"]:
                line = SITES[i]
                # A plant that one state licensed can stand in another; its position is no evidence then.
                if line[9] and line[8][:2] in ("", FIPS[p["state"]]):
                    at = (float(line[9]), float(line[10]))
                    cells[round(at[0] * 500), round(at[1] * 500)].append((n, at))
        compared = 0
        for (a, b), here in cells.items():
            around = [q for x in (-1, 0, 1) for y in (-1, 0, 1) for q in cells.get((a + x, b + y), ())]
            for n, at in here:
                for m, other in around:
                    if n < m:
                        compared += 1
                        self.assertGreater(rt.pt.geodesic_m(at, other), 99.5, (PLACES[n]["name"], PLACES[m]["name"]))
        self.assertGreater(compared, 100)

    def test_a_position_lies_in_the_county(self):
        away = []
        for p in PLACES:
            if p["latitude"] and p["county"]:
                at = (float(p["latitude"]), float(p["longitude"]))
                away.append((rt.pt.geodesic_m(at, CENTERS[p["county"]]) / 1000, p["name"], p["county"]))
                self.assertEqual(p["county"][:2], FIPS[p["state"]])
        kilometres = [a[0] for a in away]
        self.assertGreater(len(away), 7_000)
        self.assertLess(statistics.median(kilometres), 15)
        # San Bernardino County is 300 km wide; no place is farther from the middle of its county's people than that.
        self.assertLess(max(kilometres), 300, max(away))
        self.assertLess(sum(k > 80 for k in kilometres) / len(kilometres), 0.01)


class Checked(unittest.TestCase):
    def test_oshas_plants_are_looked_up_by_their_addresses(self):
        def key(street, postcode):
            words = re.sub(r"[^A-Z0-9]+", " ", street.upper()).split()
            named = [w for w in words[1:] if w not in rt.LOOSE]
            whole = words and words[0].isdigit() and int(postcode or 0)
            return (postcode, words[0], (named or [""])[0][:4]) if whole else None

        with open(rt.OSHA, encoding="utf-8") as f:
            rows = list(csv.DictReader(f))
        theirs = {key(r["street_address"], r["zip_code"].rjust(5, "0")) for r in rows} - {None}
        ours = {key(SITES[i][2], SITES[i][6][:5]) for p in PLACES for i in p["epa_ids"]}
        checks = TABLE["checks"]["osha"]
        self.assertEqual((len(rows), len(theirs), len(theirs & ours)),
                         tuple(int(checks[k]) for k in ("reports", "addresses", "found")))
        self.assertEqual(sum(int(r["osha_found"]) for r in STATES.values()), len(theirs & ours))
        self.assertTrue(0.42 < len(theirs & ours) / len(theirs) < 0.44)

    def test_the_signs_of_life_tell_working_plants_from_closed_ones(self):
        signs = {k: int(v["at_osha"]) / int(v["sites"]) for k, v in TABLE["checks"]["signs"].items()}
        self.assertEqual(sum(int(v["sites"]) for v in TABLE["checks"]["signs"].values()), len(SITES))
        self.assertGreater(signs["alive"], 10 * signs["shut"])
        self.assertGreater(signs["alive"], 1.5 * signs["neither"])
        self.assertGreater(signs["alive_and_shut"], 5 * signs["shut"])

    def test_census_counts_beside_the_places(self):
        checks = TABLE["checks"]["census"]
        half = [s for s, r in STATES.items() if r["census"] and int(r["places"]) * 2 >= int(r["census"])]
        shown = [int(checks[k]) for k in ("establishments", "states", "states_with_half_as_many_places")]
        self.assertEqual(shown, [6_356, 51, len(half)])
        with open(rt.ht.COUNTY_JOBS, encoding="utf-8") as f:
            large = {r["fipstate"] + r["fipscty"] for r in csv.DictReader(f) if r["naics"] == "327320"}
        self.assertEqual((int(checks["counties_with_three"]), int(checks["of_them_with_a_place"])),
                         (len(large), len(large & {p["county"] for p in PLACES})))


class Planted(unittest.TestCase):
    """FX-TWIN-RMX-01: each mistake is caught, and each odd record is read as described."""

    HEAD = ["REGISTRY_ID", "PRIMARY_NAME", "CITY_NAME", "LATITUDE83"]

    def site(self, **changes):
        row = dict(zip([*rt.FIELDS, "records"], ["1", "A", "1 MAIN ST", "TOWN", "CLAY", "AL", "36251", "01027",
                                                 "010279591001000", "33.27", "-85.83", "STATIONARY", []]))
        return row | changes

    def test_a_line_that_epas_program_broke_off_keeps_what_is_left(self):
        broken = b'"110070793973","THOMAS CONCRETE","TRIS:Invalid UTF-8 start byte 0xbf\n'
        self.assertEqual(rt.cells(broken, self.HEAD), ["110070793973", "THOMAS CONCRETE", "", ""])
        self.assertEqual(len(rt.cells(b'"1","A","B"\n', self.HEAD)), 3)

    def test_a_file_with_other_bytes_is_refused(self):
        with mock.patch.object(rt, "EXTRACT", rt.OSHA), self.assertRaisesRegex(rt.Refusal, "not the archived file"):
            rt.sites()

    def test_a_position_in_another_state_is_left_out(self):
        codes, names = {"AL": "01"}, {"01": {"01027": "Clay", "01115": "St. Clair"}}
        good = ("01027", ("33.27", "-85.83"))
        self.assertEqual(rt.placed(self.site(), codes, names), good)
        self.assertEqual(rt.placed(self.site(CENSUS_BLOCK_CODE="131210001001000"), codes, names), ("01027", None))
        # EPA writes a county's code in three ways; each stands for the same county.
        for stated in ("01115", "AL115", "115"):
            site = self.site(CENSUS_BLOCK_CODE="", FIPS_CODE=stated)
            self.assertEqual(rt.placed(site, codes, names)[0], "01115", stated)
        self.assertEqual(rt.placed(self.site(CENSUS_BLOCK_CODE="", FIPS_CODE="GA115"), codes, names)[0], "01027")
        lost = self.site(CENSUS_BLOCK_CODE="", FIPS_CODE="AL777", COUNTY_NAME="PORTABLE SOURCE")
        self.assertEqual(rt.placed(lost, codes, names)[0], None)

    def test_one_plant_that_epa_has_twice_is_one_place(self):
        def row(address, north):
            return {"address": address, "position": north and (f"{33.27 + north / 110_900:.6f}", "-85.83")}

        self.assertEqual(rt.together([row(None, 1), row(None, 91)]), [[0, 1]])
        self.assertEqual(rt.together([row(None, 1), row(None, 111)]), [[0], [1]])
        self.assertEqual(rt.together([row(("36251", "1", "MAIN"), None), row(("36251", "1", "MAIN"), 9_000)]), [[0, 1]])
        self.assertEqual(rt.together([row(None, None), row(None, None)]), [[0], [1]])

    def test_an_address_is_read_the_same_however_it_is_written(self):
        want = ("30318", "342", "ARMO")
        for street in ("342 Armour Dr", "342 ARMOUR DRIVE NE", "342 N. Armour"):
            self.assertEqual(rt.address(street, "30318-1234"), want)
        self.assertEqual(rt.address("745 U. S HWY.45 S", "38340"), rt.address("745 US Highway 45", "38340-2668"))
        for nowhere in (("SEC 29 T9N R52W", "80751"), ("430 GODLEY ROAD", "00000"), ("430 GODLEY ROAD", "")):
            self.assertEqual(rt.address(*nowhere), None)

    def test_a_plant_that_moves_is_told_by_its_type_its_county_or_its_permit(self):
        permit = ["AIR", "AL0000000177700162", "AIR SYNTHETIC MINOR", "OPERATING"]
        for changes in ({"SITE_TYPE_NAME": "PORTABLE"}, {"COUNTY_NAME": "PORTABLE SOURCE"}, {"FIPS_CODE": "AL777"},
                        {"records": [permit]}):
            self.assertTrue(rt.moves(self.site(**changes), "01"), changes)
        still = ["AIR", "AL0000000102700162", "AIR SYNTHETIC MINOR", "OPERATING"]
        gone = [*permit[:3], "PERMANENTLY CLOSED"]
        self.assertFalse(rt.moves(self.site(records=[still, gone]), "01"))

    @unittest.skipUnless(rt.pt.SITES_ZIP.exists(), "EPA-01 is only in the object store (tools/week1/objects.py)")
    def test_the_archived_lines_are_those_of_epas_file(self):
        self.assertEqual(rt.extracted().encode(), gzip.decompress(rt.EXTRACT.read_bytes()))


if __name__ == "__main__":
    unittest.main()
