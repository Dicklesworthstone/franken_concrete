#!/usr/bin/env python3
"""Tests of the table of ways that cement can take, and of the program that measured them (plan §44.32, BD-119).

The table is built again from the archived extract. Its lines of cost and its cheapest ways are worked out a second
time, more simply. The measured ways are held against the rivers' own mile marks, against straight lines and against
the railroads' waybills. The network code is tried on small made-up maps whose answers are known.
`crates/fconc-cli/tests/twin_route.rs` holds the command to the same answers, in fixtures/twin/route_answers.json.
"""

import csv
import importlib.util
import json
from pathlib import Path
import random
import statistics
import struct
import sys
import tempfile
import unittest
from unittest import mock
import zipfile

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("route_table", HERE / "route_table.py")
rt = importlib.util.module_from_spec(spec)
sys.modules["route_table"] = rt
spec.loader.exec_module(rt)
rn, ht = rt.rn, rt.ht

TABLE = json.loads(rt.TABLE.read_text(encoding="utf-8"))
MILE = 1.609344
PLACES = {o["id"]: i for i, o in enumerate(TABLE["origins"])}


def rows(name):
    with open(rt.EXTRACT / name, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def price(lines, km):
    """Dollars per ton, in floating point."""
    line = next(x for x in lines if x["to_km"] is None or km <= int(x["to_km"]))
    return (int(line["fixed"]) + int(line["per_1000_km"]) * km / 1000) / 1000


def fitted(points):
    """(value at 0, rise) of the least-squares line through [(weight, x, y)], by the normal equations."""
    w, x, y, xx, xy = (sum(f(*p) for p in points) for f in (
        lambda w, x, y: w, lambda w, x, y: w * x, lambda w, x, y: w * y, lambda w, x, y: w * x * x,
        lambda w, x, y: w * x * y))
    rise = (w * xy - x * y) / (w * xx - x * x)
    return (y - rise * x) / w, rise


class Archived(unittest.TestCase):
    def test_the_plants_that_msha_misplaces_stand_beside_a_track(self):
        plants = json.loads(rn.pt.TABLE.read_text(encoding="utf-8"))["plants"]
        moved = {p["msha_id"] for p in plants if p["position"] == "disputed" and p["state"] != "PR"}
        near = {r["place"]: float(r["km"]) for r in rows("track.csv") if r["place"] in moved}
        self.assertEqual(len(moved), 10)
        self.assertEqual(set(near), moved)
        self.assertLess(max(near.values()), 0.6)

    def test_the_table_and_the_answers_are_what_the_extract_gives(self):
        table = rt.build()
        self.assertEqual(rt.encode(table), rt.TABLE.read_bytes())
        self.assertEqual(rt.answers(TABLE), rt.ANSWERS.read_bytes())

    def test_the_lines_of_cost_come_out_a_second_way(self):
        rates = TABLE["rates"]
        trucks = rt.csv_file("AMS-TRUCK", rt.TRUCK_SHA, "truck_rates.csv")
        for miles in (25, 100, 200):
            mine = [float(r["rate_mile_trukload"]) for r in trucks
                    if (r["year"], r["region"], r["distance"]) == ("2024", "National", f"{miles} miles")]
            self.assertEqual(len(mine), 4)
            self.assertAlmostEqual(price(rates["truck"]["lines"], miles * MILE), statistics.mean(mine) * miles / 25,
                                   delta=0.002)

        known = json.loads(rt.rt.TABLE.read_text(encoding="utf-8"))["checks"]["railroads"]
        known = {k: int(known[k]) for k in ("dollars", "tons", "sample_dollars", "sample_tons")}
        scale = known["dollars"] / known["tons"] / (known["sample_dollars"] / known["sample_tons"])
        points = []
        with open(rt.rt.EXTRACT / "cement-2024.csv", encoding="utf-8", newline="") as f:
            for r in csv.DictReader(f):
                tons, miles, weight = int(r["tons"]), int(r["miles"]), int(r["factor"])
                if r["rebill"] == "0" and tons and miles:
                    points.append((tons * weight, miles, scale * int(r["dollars"]) / (tons * 0.90718474)))
        fixed, rise = fitted(points)
        for miles in (100, 500, 1500):
            self.assertAlmostEqual(price(rates["rail"]["lines"], miles * MILE), fixed + rise * miles, delta=0.005)

        barges = rt.csv_file("AMS-BARGE", rt.BARGE_SHA, "barge_rates.csv")
        # The middle of a stretch: miles above New Orleans, which is 98 miles above the Head of Passes.
        marks = {"Yellowbend": 455, "Memphis - West Memphis": 633, "Owensboro": 1081, "Chicago": 1397.5,
                 "La Crosse – Minneapolis": 1632.5}
        for name, miles in marks.items():
            self.assertEqual(float(rt.gulf_miles(*rt.STRETCHES[name])), miles, name)
        points = []
        for name, stretch in rt.STRETCHES.items():
            paid = [float(r["price_per_ton"]) for r in barges
                    if r["river_system_location"] == name and r["date"].startswith("2024") and r["price_per_ton"]]
            points.append((1, float(rt.gulf_miles(*stretch)), statistics.mean(paid) / 0.90718474))
        fixed, rise = fitted(points)
        for miles in (455, 1000):
            self.assertAlmostEqual(price(rates["barge"]["lines"], miles * MILE), fixed + rise * miles, delta=0.005)
        # A short haul is taken to cost what the shortest that USDA has does: Letsworth to Greenville, 322 miles.
        shortest = min(miles for _, miles, _ in points)
        self.assertEqual(shortest, 322)
        for km in (10, 500):
            self.assertAlmostEqual(price(rates["barge"]["lines"], km), fixed + rise * shortest, delta=0.005)

    def test_no_terminal_gives_a_cheaper_way_than_the_one_named(self):
        """Tries every terminal for some places and counties, in floating point, with nothing of the table's class."""
        road = [dict(zip(row[::2], row[1::2])) for row in TABLE["road"]]
        rates, starts = TABLE["rates"], len(PLACES)
        river = {(i, t): km for i, t, km, inland in TABLE["water"] if inland}
        ways, some = rt.Ways(TABLE, 4000), random.Random(119)
        tried = 0
        for i in sorted({*some.sample(range(starts), 12), *(i for i, _ in river)}):
            best = ways.best(i)
            for j in some.sample(range(len(TABLE["counties"])), 60):
                found = []
                if j in road[i]:
                    found.append((price(rates["truck"]["lines"], road[i][j]), "truck", None))
                for t in range(len(TABLE["terminals"])):
                    if (after := road[starts + t].get(j)) is None:
                        continue
                    for way, km in (("rail", TABLE["rail"][i][t]), ("barge", river.get((i, t)))):
                        if km is not None:
                            found.append((price(rates[way]["lines"], km) + 4 + price(rates["truck"]["lines"], after),
                                          way, t))
                if not found:
                    self.assertNotIn(j, best)
                    continue
                cost, way, t = best[j]
                self.assertAlmostEqual(cost / 1000, min(found)[0], delta=0.002)
                self.assertTrue(any(w == way and s == t and abs(c - cost / 1000) < 0.002 for c, w, s in found))
                tried += 1
        self.assertGreater(tried, 700)

    def test_the_map_adds_up_to_the_nation(self):
        """The rows of `map` alone, with the counties' tons, give the nation's sums and each place's share."""
        said = json.loads(rt.ANSWERS.read_text(encoding="utf-8"))[0]["data"]
        tons = {code: int(t) for code, _, _, t in TABLE["counties"]}
        ways, first, ends = dict.fromkeys(rt.WAYS, 0), dict.fromkeys(PLACES, 0), set()
        for code, _, way, place, terminal in said["map"]:
            ways[way] += tons[code]
            first[place] += tons[code]
            self.assertEqual(terminal is None, way == "truck")
            ends.add(terminal)
        self.assertEqual([row[0] for row in said["map"]], list(tons))
        self.assertEqual({w["way"]: int(w["tons"]) for w in said["nation"]["ways"]}, ways)
        self.assertEqual({p["id"]: int(p["cheapest_for"]["tons"]) for p in said["places"]}, first)
        self.assertLessEqual(ends - {None}, {t["id"] for t in TABLE["terminals"]})
        mean = sum(float(row[1]) * tons[row[0]] for row in said["map"]) / sum(tons.values())
        self.assertAlmostEqual(mean, float(said["nation"]["dollars_per_t"]), delta=0.01)

    def test_dearer_carriers_and_terminals_never_make_a_way_cheaper(self):
        plain = rt.Ways(TABLE).cheapest()
        for terminal, percent in ((5000, {}), (0, {"truck": 120}), (0, {"rail": 110, "barge": 200})):
            for before, after in zip(plain, rt.Ways(TABLE, terminal, percent).cheapest()):
                self.assertLessEqual(before[0], after[0])
        # At $1,000 a ton for a terminal, only a county that no measured road reaches still takes another way.
        reached = {j for row in TABLE["road"][:len(PLACES)] for j in row[::2]}
        for j, (_, way, *_) in enumerate(rt.Ways(TABLE, 10 ** 6).cheapest()):
            self.assertEqual(way == "truck", j in reached, TABLE["counties"][j])


class Measured(unittest.TestCase):
    """The ways of the extract against what is known of them from elsewhere."""

    def test_ways_on_one_river_are_as_long_as_its_mile_marks_say(self):
        docks = {d["id"]: d for d in rows("docks.csv")}
        # Miles of the Mississippi above the Ohio's mouth (6079, and 6080 above St. Louis) and of the Ohio (2078).
        rivers = {"6079": 1, "6080": 1, "2078": 2}
        apart = []
        for r in rows("water.csv"):
            a, b = docks[r["from"]], docks[r["to"]]
            if a["mile"] and b["mile"] and rivers.get(a["waterway"], 0) == rivers.get(b["waterway"], -1):
                self.assertEqual(r["river"], "1")
                marks = abs(float(a["mile"]) - float(b["mile"]))
                self.assertLess(abs(float(r["miles"]) - marks), 6 + 0.02 * marks, (a["name"], b["name"]))
                apart.append(marks)
        self.assertEqual(len(apart), 70)
        self.assertGreater(max(apart), 600)

    def test_no_way_on_land_is_shorter_than_the_straight_line(self):
        at = {o[0]: o[4] for o in rn.origins()}
        at |= {t["id"]: ht.on_earth(t["latitude"], t["longitude"]) for t in rows("terminals.csv")}
        places = [p[3:] for p in json.loads(ht.TABLE.read_text(encoding="utf-8"))["places"]]
        longest = {"road": 0, "rail": 0}
        for r in rows("road.csv"):
            line = rn.km(at[r["place"]], places[int(r["county"])])
            self.assertGreaterEqual(int(r["km"]) + 1, line, r)
            longest["road"] = max(longest["road"], int(r["km"]))
        track = {r["place"]: r["km"] for r in rows("track.csv")}
        for r in rows("rail.csv"):
            line = rn.km(at[r["from"]], at[r["to"]]) - float(track[r["from"]]) - float(track[r["to"]])
            self.assertGreaterEqual(float(r["miles"]) * MILE + 1, line, r)
        self.assertLessEqual(longest["road"], rn.FAR_KM)

    def test_the_waybills_name_no_rail_cement_from_a_place_without_a_track(self):
        haul = json.loads(ht.TABLE.read_text(encoding="utf-8"))
        listed = [(r["code"], r["county"], r["state"]) for r in rt.rt.read("counties.csv")]
        regions = rt.rt.county_regions(haul["places"], listed)
        known = rt.rt.plant_regions(haul["places"], regions)
        of = {}
        for o in TABLE["origins"]:
            if o["kind"] == "plant":
                of.setdefault(known[o["id"]], []).append(o)
        sent = {m["from"] for m in json.loads(rt.rt.TABLE.read_text(encoding="utf-8"))["moves"]}
        dry = {region for region, plants in of.items() if not any(o["on_rail"] for o in plants)}
        self.assertGreater(len(dry), 4)
        self.assertEqual(dry & sent, set())
        # Without what the waybills say of Pueblo, its plant would be such a place.
        pueblo, = rn.OWN_TRACK
        self.assertIn(known[pueblo], sent)
        self.assertGreater(float(TABLE["origins"][PLACES[pueblo]]["track_km"]), rn.TRACK_KM)

    def test_every_county_has_a_way_and_every_plant_dock_is_beside_its_plant(self):
        self.assertEqual(len(TABLE["counties"]), 3108)
        self.assertTrue(all(rt.Ways(TABLE).cheapest()))
        docks = {d["id"]: d for d in rows("docks.csv")}
        at = {o[0]: o[4] for o in rn.origins()}
        for place, dock in rn.SHIPS.items():
            self.assertIn("cement", docks[dock]["says"].lower() + docks[dock]["name"].lower())
            self.assertEqual(docks[dock]["left_out"], "")
            if dock not in rn.MISPLACED and not place.startswith("port:"):
                where = ht.on_earth(docks[dock]["latitude"], docks[dock]["longitude"])
                self.assertLess(rn.km(at[place], where), rn.OWN_DOCK_KM, place)


class Maps(unittest.TestCase):
    """The network code on made-up maps."""

    def test_the_nearest_point_is_the_one_a_full_search_finds(self):
        some = random.Random(7)
        points = [(k, [some.randrange(-90_000, 90_000) for _ in range(3)]) for k in range(400)]
        nearest = rn.Nearest(points)
        for _ in range(200):
            at = [some.randrange(-99_000, 99_000) for _ in range(3)]
            far, key = min((ht.metres(at, there) / 1000, k) for k, there in points)
            found = nearest(at)
            self.assertEqual(found and found[1], far if far <= 20 else None)

    def test_shortest_ways_and_the_largest_part(self):
        links = {"a": [("b", 2), ("c", 9)], "b": [("a", 2), ("c", 3)], "c": [("a", 9), ("b", 3)],
                 "x": [("y", 1)], "y": [("x", 1)]}
        self.assertEqual(rn.largest_part(links), {"a", "b", "c"})
        self.assertEqual(rn.shortest(links, [(0, "a")]), {"a": 0, "b": 2, "c": 5})
        # Two starts, as for a dock between the two ends of a stretch of river.
        self.assertEqual(rn.shortest(links, [(1, "a"), (1, "c")]), {"a": 1, "c": 1, "b": 3})

    def shapefile(self, folder, lines):
        """A zip with the given [(attributes, points)] as a shapefile."""
        fields = {k: max(len(a[k]) for a, _ in lines) for k in lines[0][0]}
        dbf = struct.pack("<4sIHH20x", b"\3\0\0\0", len(lines), 33 + 32 * len(fields), 1 + sum(fields.values()))
        dbf += b"".join(struct.pack("<11sc4xB15x", k.encode(), b"C", n) for k, n in fields.items()) + b"\r"
        dbf += b"".join(b" " + b"".join(a[k].ljust(n).encode() for k, n in fields.items()) for a, _ in lines)
        shp = bytes(100)
        for number, (_, points) in enumerate(lines, 1):
            body = struct.pack("<I32xIII", 3, 1, len(points), 0) + b"".join(struct.pack("<dd", *p) for p in points)
            shp += struct.pack(">II", number, len(body) // 2) + body
        path = Path(folder) / "roads.zip"
        with zipfile.ZipFile(path, "w") as z:
            z.writestr("roads.dbf", dbf)
            z.writestr("roads.shp", shp)
        return path

    def test_trucks_take_the_quickest_legal_way(self):
        """A town, a fast road with a bend, a slow short one, a one-way street, and links that no truck may use."""
        west, north, east = (-100.0, 40.0), (-99.5, 40.3), (-99.0, 40.0)

        def road(a, b, miles, minutes, back=None, way="0", kind="Arterial or Major Collector", truck="", bend=()):
            return ({"LENGTH": miles, "DIR": way, "Country": "USA", "STATE": "NE", "Truck": truck, "Class_Desc": kind,
                     "AB_FreeFlo": minutes, "BA_FreeFlo": back or minutes}, [a, *bend, b])

        lines = [
            road(west, north, "35", "30", kind="Interstate Highway", bend=[(-99.8, 40.1)]),
            road(north, east, "35", "30", kind="Interstate Highway"),
            road(west, east, "55", "90"),
            road(west, east, "50", "10", truck="Prohibited"),
            road(west, east, "50", "10", kind="Centroid Connector"),
        ]
        with tempfile.TemporaryDirectory() as folder:
            for more, back in (([], 70), ([road(east, west, "52", "55", way="1")], 52)):
                with mock.patch.object(rn, "opened", return_value=self.shapefile(folder, lines + more)):
                    first, other, time, length, points, joins = rn.road_network()
                    self.assertEqual(points, [ht.on_earth(y, x) for x, y in (west, north, east)])
                    self.assertEqual(joins, [0, 2])  # nobody joins the motorway at its bend
                    with mock.patch.object(rn, "_NET", (first, other, time, length, frozenset(joins))):
                        self.assertEqual(rn.quickest((0, 10 ** 9)), {0: 0, 2: round(35 * MILE * 1000) * 2})
                        self.assertEqual(rn.quickest((2, 10 ** 9)), {2: 0, 0: round(back * MILE * 1000)
                                                                     if back == 52 else round(35 * MILE * 1000) * 2})
                        self.assertEqual(rn.quickest((0, 60_000)), {0: 0})  # too long a way is not taken


if __name__ == "__main__":
    unittest.main()
