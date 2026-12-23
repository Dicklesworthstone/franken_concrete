#!/usr/bin/env python3
"""Tests of the real ground for the gym's day (plan §44.28, BD-115).

The street rules meet small nets whose distances are worked out by hand, and random ones with a second way to find the
shortest road. The table is built again from the archived files, and its people and new homes are added up against
Census's own totals for the county. `crates/fconc-world/tests/ground.rs` plays days on it.
"""

import csv
import importlib.util
import io
import json
import math
from pathlib import Path
import random
import unittest
from unittest import mock

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("ground_table", HERE / "ground_table.py")
gt = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gt)

TABLE = json.loads(gt.TABLE.read_text(encoding="utf-8"))
HOMES = [dict(zip(TABLE["home_columns"], row, strict=True)) for row in TABLE["homes"]]
STREET, FREEWAY, RAMP, TRAIL = "S1400", "S1100", "S1630", "S1500"


def metres(latitude, longitude):
    """The small nets are drawn in metres."""
    return longitude, latitude


def far(streets, start):
    """{(x, y, on a freeway): metres} from a street point of a small net."""
    return gt.distances(gt.net(streets, metres), (*start, False))


class Streets(unittest.TestCase):
    def test_a_truck_leaves_a_freeway_only_at_a_ramp(self):
        """A freeway crosses one street and has a ramp to another. The crossing shares a point and is no junction."""
        crossing, beyond = [(100, -50), (100, 0), (100, 50)], [(300, -50), (300, 50)]
        around = [(100, -50), (300, -50)]
        freeway, ramp = [(0, 0), (100, 0), (200, 0), (400, 0)], [(200, 0), (300, 50)]
        entry = [(0, 0), (0, -50), (100, -50)]
        found = far([(STREET, crossing), (STREET, beyond), (STREET, around), (FREEWAY, freeway), (RAMP, ramp),
                     (STREET, entry)], (0, 0))
        self.assertEqual(found[100, 0, True], 100)  # driving past above the street
        self.assertEqual(found[100, 0, False], 200)  # 50 down, 100 along, 50 up: not 100 by the freeway
        self.assertAlmostEqual(found[300, 50, False], 200 + math.hypot(100, 50))  # off at the ramp
        self.assertNotIn((400, 0, False), found)  # the freeway's end touches no street

    def test_a_freeway_that_begins_at_a_street_can_be_entered_there(self):
        found = far([(STREET, [(0, -10), (0, 0)]), (FREEWAY, [(0, 0), (90, 0)]), (STREET, [(90, 0), (90, 5)])], (0, -10))
        self.assertEqual(found[90, 5, False], 105)

    def test_trails_and_loose_pieces_are_left_out(self):
        main = [(STREET, [(0, 0), (10, 0), (20, 0)])]
        found = gt.net([*main, (TRAIL, [(0, 0), (20, 1)]), (STREET, [(50, 50), (60, 50)])], metres)
        self.assertEqual({point[:2] for point in found}, {(0, 0), (10, 0), (20, 0)})

    def test_shortest_roads_match_a_second_method(self):
        """Every pair's distance on random nets, by Floyd and Warshall's method."""
        for seed in range(40):
            rng = random.Random(seed)
            points = [(rng.randrange(1000), rng.randrange(1000)) for _ in range(12)]
            streets = [(STREET, rng.sample(points, 3)) for _ in range(9)]
            net = gt.net(streets, metres)
            between = {(a, b): 0 if a == b else net[a].get(b, math.inf) for a in net for b in net}
            for via in net:
                for a in net:
                    for b in net:
                        between[a, b] = min(between[a, b], between[a, via] + between[via, b])
            for a in net:
                found = gt.distances(net, a)
                for b in net:
                    self.assertAlmostEqual(found[b], between[a, b], places=6)

    def test_the_nearest_street_is_the_nearest(self):
        rng = random.Random(1)
        points = [(rng.uniform(-9000, 9000), rng.uniform(-9000, 9000), rng.random() < 0.2) for _ in range(300)]
        find = gt.nearest_on(points, metres)
        for _ in range(300):
            place = rng.uniform(-15000, 15000), rng.uniform(-15000, 15000)
            best = min(math.dist(place, point[:2]) for point in points if not point[2])
            gap, point = find(place)
            self.assertEqual((gap, point[2]), (best, False))

    def test_a_degree_has_the_length_of_the_ellipsoid(self):
        """Against geodesics of plant_table.py: within 0.1% over the county's 50 km."""
        flat = gt.flat()
        for place in [(29.2, -98.8), (29.7, -98.2), (29.45, -98.1), (29.75, -98.5)]:
            straight = gt.pt.geodesic_m(gt.MIDDLE, place)
            self.assertAlmostEqual(math.hypot(*flat(*place)) / straight, 1, delta=0.001)


class Table(unittest.TestCase):
    def test_it_is_what_the_archived_files_give(self):
        self.assertEqual(gt.encode(gt.build()), gt.TABLE.read_bytes())

    def test_everybody_in_the_county_is_there_once(self):
        """Census's file by county has the total. The block group left out is the one where nobody lives."""
        counties = csv.DictReader(io.StringIO(gt.ht.digest_checked(gt.ht.PEOPLE, gt.ht.PEOPLE_SHA).decode("utf-8-sig")))
        total = next(int(row["POPULATION"]) for row in counties if row["STATEFP"] + row["COUNTYFP"] == gt.COUNTY)
        groups = gt.homes()
        self.assertEqual(sum(people for _, _, _, people in groups), total)
        self.assertEqual(len({group for group, _, _, _ in groups}), len(groups))

    def test_every_new_home_of_the_county_is_there_once(self):
        """Read here by position: a line's 4th and 5th fields are the homes since 2020 and the margin."""
        lines = [line.split("|") for line in gt.EXTRACT.read_text(encoding="utf-8").splitlines()]
        self.assertEqual(lines[0][3:5], ["B25034_E002", "B25034_M002"])
        self.assertEqual((lines[1][0], lines[1][3:5]), ("0500000US48029", ["37501", "1784"]))
        self.assertEqual((TABLE["new_homes"], TABLE["new_homes_margin"]), ("37501", "1784"))
        groups = {line[0][-12:]: int(line[3]) for line in lines[2:] if int(line[3])}
        self.assertEqual({home["block_group"]: home["new_homes"] for home in HOMES}, groups)
        self.assertEqual((len(lines), sum(groups.values()), len(HOMES)), (1141, 37501, len(groups)))
        doubt = sum(int(line[3]) for line in lines[2:] if int(line[3]) < int(line[4]))
        self.assertEqual(TABLE["checks"]["in_doubt"], f"{doubt / 37501:.3f}")

    def test_homes_that_do_not_add_up_are_refused(self):
        text = gt.EXTRACT.read_text(encoding="utf-8").replace("|37501|", "|37502|", 1)
        with mock.patch.object(gt.ht, "digest_checked", return_value=text.encode()):
            with self.assertRaisesRegex(gt.Refusal, "do not add up"):
                gt.built()

    @unittest.skipUnless(gt.BUILT.exists(), "CEN-ACS-BUILT is only in the object store (tools/week1/objects.py)")
    def test_the_archived_lines_are_those_of_censuss_file(self):
        self.assertEqual(gt.extracted(), gt.EXTRACT.read_bytes())

    def test_no_road_is_shorter_than_a_straight_line(self):
        for home in HOMES:
            for plant, road in zip(TABLE["plants"], home["road_m"], strict=True):
                self.assertGreaterEqual(road + 2, math.dist(plant["at"], (home["x"], home["y"])))  # each is rounded

    def test_the_checks_follow_from_the_rows(self):
        pairs = [(road, math.dist(plant["at"], (home["x"], home["y"])), home["new_homes"])
                 for home in HOMES for plant, road in zip(TABLE["plants"], home["road_m"])]
        over = TABLE["checks"]["road_over_straight"]
        self.assertAlmostEqual(sum(p[0] for p in pairs) / sum(p[1] for p in pairs), float(over["all"]), delta=0.001)
        by = [[min(p[i] for p in pairs[at:at + 7]) * pairs[at][2] for at in range(0, len(pairs), 7)] for i in (0, 1)]
        self.assertAlmostEqual(sum(by[0]) / sum(by[1]), float(over["nearest"]), delta=0.001)
        mean = TABLE["checks"]["mean_m_to_nearest"]
        for metres_, shown in zip(by, (mean["road"], mean["straight"])):
            self.assertAlmostEqual(sum(metres_) / int(TABLE["new_homes"]), int(shown), delta=1)

    def test_the_plants_are_of_the_list_of_ready_mix_places(self):
        listed = json.loads(gt.rt.TABLE.read_text(encoding="utf-8"))
        places = {row["epa_ids"][0]: row for row in (dict(zip(listed["columns"], row)) for row in listed["places"])}
        for plant in TABLE["plants"]:
            row = places[plant["epa_id"]]
            self.assertEqual((row["county"], row["address"], row["portable"]), (gt.COUNTY, plant["address"], False))


if __name__ == "__main__":
    unittest.main()
