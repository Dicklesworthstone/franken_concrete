#!/usr/bin/env python3
"""docks_table.py on made-up ships, and its table against the extracts (plan §44.58, BD-145)."""

import csv
import datetime
import json
from pathlib import Path
import re
import statistics
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import docks_table as dt
import ship_stays as ss

TABLE = json.loads(dt.TABLE.read_text(encoding="utf-8"))
BY_ID = {d["id"]: d for d in TABLE["docks"]}
NORTH = 1 / ss.DEGREE_M  # one metre in degrees of latitude


def dock(i, lat, lon, state="TX"):
    return {"NAV_UNIT_ID": i, "LATITUDE": str(lat), "LONGITUDE": str(lon), "STATE": state}


class Folder:
    """Days as ship_stays.py leaves them."""

    def __enter__(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="fconc-docks-")
        self.path = Path(self.temporary.name)
        return self

    def __exit__(self, *_):
        self.temporary.cleanup()

    def stay(self, day, ship, first, last, lat, lon, heading="0", length="200", width="32", kind="70", came="12.0",
             went="12.0", name="NAMED", state="5"):
        path = self.path / f"2023-{day}.csv"
        new = not path.exists()
        with open(path, "a", encoding="utf-8", newline="") as f:
            sheet = csv.writer(f, lineterminator="\n")
            if new:
                sheet.writerow(ss.FIELDS)
            sheet.writerow([f"2023-{day}", ship, first, last, 100, 5, lat, lon, heading, came, went, state, kind,
                            length, width, name, "IMO9999999"])


class Reading(unittest.TestCase):
    def test_what_a_dock_takes_follows_the_words_then_the_goods(self):
        lime, coal = "Building Cement & Concrete; Lime; Glass", "Coal,Lignite & Coal Coke"
        self.assertEqual(dt.cargo("Receipt of bulk cement.", [lime, coal], "A"), "cement")
        self.assertEqual(dt.cargo("Receipt of cement and limestone.", [lime], "A"), "cement and other goods")
        self.assertEqual(dt.cargo("", [lime], "A"), "cement")
        self.assertEqual(dt.cargo("", [lime, coal], "A"), "cement and other goods")
        self.assertEqual(dt.cargo("Receipt of bulk cement.", [lime], "0XEH"), "cement and other goods")

    def test_the_middle_of_a_ship_lies_ahead_of_its_antenna(self):
        row = {"lat": "30.0", "lon": "-90.0", "length": "200", "heading": "0"}
        self.assertAlmostEqual(dt.middle(row)[0], 30.0 + 80 * NORTH, 9)
        self.assertAlmostEqual(dt.middle(row)[1], -90.0, 9)
        east = dt.middle(row | {"heading": "90"})
        self.assertAlmostEqual(ss.metres(30.0, -90.0, *east), 80, 1)
        self.assertGreater(east[1], -90.0)
        for unknown in ({"heading": ""}, {"length": "40"}, {"length": ""}):
            self.assertEqual(dt.middle(row | unknown), (30.0, -90.0))

    def test_the_days_of_a_ship_are_one_call_until_it_moves_or_is_silent_for_a_day(self):
        with Folder() as f:
            f.stay("03-01", "1", 1200, 1439, 30.0, -90.0, came="12.5")
            f.stay("03-02", "1", 0, 1439, 30.0 + 100 * NORTH, -90.0)
            f.stay("03-03", "1", 0, 300, 30.0, -90.0, went="7.1")
            f.stay("03-04", "1", 600, 900, 30.0 + 200 * NORTH, -90.0)   # moved by 200 m
            f.stay("03-06", "1", 600, 900, 30.0 + 200 * NORTH, -90.0)   # silent for more than a day
            f.stay("03-08", "1", 600, 700, 30.0, -90.0)                 # too short
            found = dt.calls(dt.stays_of(f.path))
        start = datetime.date(2023, 3, 1).toordinal() * 1440
        self.assertEqual([(c["from"] - start, c["to"] - start) for c in found],
                         [(1200, 2 * 1440 + 300), (3 * 1440 + 600, 3 * 1440 + 900), (5 * 1440 + 600, 5 * 1440 + 900)])
        self.assertEqual((found[0]["came"], found[0]["went"]), ("12.5", "7.1"))

    def test_a_ship_lies_at_the_dock_whose_point_is_nearest_to_its_outline(self):
        # Two docks 150 m apart along a quay that runs north. The antenna is near the first, the ship at the second.
        docks = {"A": dock("A", 30.0, -90.0), "B": dock("B", 30.0 + 150 * NORTH, -90.0 + 20 * NORTH)}
        antenna = 30.0 + 40 * NORTH
        with Folder() as f:
            f.stay("03-01", "1", 0, 900, antenna, -90.0)
            f.stay("03-01", "2", 0, 900, antenna, -90.1)             # no dock is near
            f.stay("03-01", "3", 0, 900, antenna, -90.0, kind="31")  # a tug
            f.stay("03-01", "4", 0, 900, antenna, -90.0, length="70")
            f.stay("03-01", "5", 0, 900, antenna, -90.0, length="300")
            found = [(c["ship"], i) for c, i in dt.docked(dt.calls(dt.stays_of(f.path)), docks)]
        self.assertEqual(found, [("1", "B")])

    def test_a_call_is_for_cement_by_its_dock_or_by_its_voyage(self):
        docks = {i: dock(i, 30.0 + n / 100, -90.0) for n, i in enumerate("CMX")}
        ours = {"C": "cement", "M": "cement and other goods"}
        at = lambda i: (float(docks[i]["LATITUDE"]), -90.0)
        with Folder() as f:
            f.stay("03-01", "1", 0, 900, *at("C"))
            f.stay("03-05", "1", 0, 900, *at("M"))       # after a dock for cement
            f.stay("05-05", "1", 0, 900, *at("M"))       # two months later
            f.stay("03-01", "2", 0, 900, *at("M"))       # never at a dock for cement
            f.stay("06-01", "3", 0, 900, *at("C"))       # a ship that mostly calls elsewhere
            for day in ("06-03", "06-05", "06-07"):
                f.stay(day, "3", 0, 900, *at("X"))
            f.stay("06-09", "3", 0, 900, *at("M"))
            f.stay("01-01", "4", 0, 900, *at("C"))
            f.stay("12-31", "5", 600, 1439, *at("C"), length="187")
            rows, more = dt.seen(f.path, ours, docks)
        self.assertEqual(more, set())
        self.assertEqual([(r[0], r[1], r[2]) for r in rows], [
            ("C", "dock", "2023-01-01T00"), ("C", "dock", "2023-03-01T00"), ("C", "dock", "2023-06-01T00"),
            ("C", "dock", "2023-12-31T10"), ("M", "no", "2023-03-01T00"), ("M", "no", "2023-05-05T00"),
            ("M", "no", "2023-06-09T00"), ("M", "voyage", "2023-03-05T00")])
        self.assertEqual([r[8] for r in rows if r[0] == "C"], ["began earlier", "", "", "ended later"])
        self.assertEqual(rows[3][3:8], [14, 0, 190, "12.0", "12.0"])
        self.assertNotIn("NAMED", str(rows))
        self.assertNotIn("9999999", str(rows))

    def test_a_ship_waited_if_it_came_to_the_dock_straight_from_an_anchorage(self):
        near = dt.by_place({"C": dock("C", 30.0, -90.0), "X": dock("X", 30.1, -90.0)})
        close, off, other = (30.0 + 500 * NORTH, -90.0), (30.0 + 5000 * NORTH, -90.0), (30.1 + 300 * NORTH, -90.0)
        start = (datetime.date(2023, 3, 10).toordinal() * 1440) + 600

        def hours(*pieces):
            with Folder() as f:
                f.stay("03-10", "1", 600, 1200, 30.0, -90.0)
                for day, first, last, at, state in pieces:
                    f.stay(day, "1", first, last, *at, state=state)
                return dt.anchored(dt.stays_of(f.path)["1"], start, near)

        self.assertEqual(hours(), 0)
        # At anchor near the dock, or far from every dock whatever the ship says; the way in counts with it.
        self.assertEqual(hours(("03-10", 0, 480, close, "1")), 10)
        self.assertEqual(hours(("03-10", 0, 480, off, "5"), ("03-09", 600, 1439, close, "1")), 24)
        # Made fast near the dock is no anchorage, and neither is another dock on the way.
        self.assertEqual(hours(("03-10", 0, 480, close, "5")), 0)
        self.assertEqual(hours(("03-10", 300, 480, close, "1"), ("03-10", 0, 200, other, "5"),
                               ("03-09", 0, 900, off, "1")), 5)
        # An anchorage of a day and more before is that of another voyage.
        self.assertEqual(hours(("03-08", 0, 900, off, "1")), 0)

    def test_a_ship_that_carries_only_cement_tells_of_docks_that_nobody_names(self):
        docks = {i: dock(i, 30.0 + n / 100, -90.0) for n, i in enumerate("CDXYZ")}
        ours = {"C": "cement", "D": "cement and other goods"}
        at = lambda i: (float(docks[i]["LATITUDE"]), -90.0)
        with Folder() as f:
            f.stay("03-01", "1", 0, 900, *at("X"), name="NACC SOMEWHERE")
            f.stay("04-01", "2", 0, 900, *at("X"), name="Island Cement II")
            f.stay("05-01", "1", 0, 900, *at("Y"), name="NACC SOMEWHERE")   # once is not enough
            f.stay("03-01", "3", 0, 900, *at("X"))                          # another ship at that dock
            for day, where in (("06-01", "C"), ("06-20", "D"), ("07-10", "C"), ("07-20", "Z"), ("08-10", "Z")):
                f.stay(day, "4", 0, 900, *at(where))                        # three of its five calls
            for day, where in (("06-02", "D"), ("06-22", "D"), ("07-12", "D"), ("07-22", "Y")):
                f.stay(day, "5", 0, 900, *at(where), name="JUICE")          # never at a dock for cement alone
            rows, more = dt.seen(f.path, ours, docks)
        self.assertEqual(more, {"X", "Z"})
        self.assertEqual([(r[0], r[1]) for r in rows], [("C", "ship")] * 2 + [("D", "no")] * 3 + [("D", "ship")] + [
            ("X", "no")] + [("X", "ship")] * 2 + [("Z", "ship")] * 2)

    def test_on_the_great_lakes_only_a_ship_that_carries_cement_counts(self):
        docks = {"L": dock("L", 42.0, -83.0, state="MI")}
        with Folder() as f:
            f.stay("01-20", "1", 0, 1439, 42.0, -83.0)   # laid up for the winter
            f.stay("05-20", "2", 0, 900, 42.0, -83.0, name="CEMENT CARRIER")
            rows, _ = dt.seen(f.path, {"L": "cement"}, docks)
        self.assertEqual([r[1] for r in rows], ["no", "ship"])

    def test_the_time_without_a_ship_counts_from_the_last_one_to_leave(self):
        call = lambda day, hours, cut="": {"from": f"2023-{day}T00", "hours": str(hours), "cut": cut}
        seen = dt.ships([call("01-01", 72, "began earlier"), call("02-01", 480), call("02-05", 24), call("03-01", 48)])
        self.assertEqual((seen["cement_ships"], seen["hours_at_the_dock"], seen["most_hours"]), ("4", "48", "480"))
        self.assertEqual(seen["most_days_without"], "28")  # 4 January to 1 February
        self.assertEqual(seen["by_month"][:4], ["1", "2", "1", "0"])
        self.assertEqual(dt.ships([])["hours_at_the_dock"], None)

    def test_the_nation_counts_the_whole_stays_at_docks_of_a_district(self):
        call = lambda hours, waited, cut=None: {"hours": str(hours), "at_anchor_before": str(waited), "cut": cut}
        said = dt.nation([
            {"district": "Boston, MA", "calls": [call(n * 10, 0) for n in range(1, 10)] + [call(100, 31)]},
            {"district": "Tampa, FL", "calls": [call(900, 90, "ended later")]},
            {"district": None, "calls": [call(5000, 5000)]}])
        self.assertEqual((said["cement_ships"], said["whole_stays"]), ("11", "10"))
        self.assertEqual(said["hours_at_the_dock"], {"one_in_ten": "10", "half": "50", "nine_in_ten": "90"})
        self.assertEqual((said["from_anchor"], said["hours_at_anchor_mean"], said["hours_at_anchor_most"]),
                         ("1", "3", "31"))

    def test_a_load_is_known_where_one_ship_and_one_country_are_all_there_is(self):
        def call(day, hours=250, length="180", sure="dock", cut=None):
            return {"from": f"2023-{day}T00", "hours": str(hours), "length_m": length, "sure_by": sure, "cut": cut}

        def came(month, country, t, district="Boston, MA"):
            return {"district": district, "month": f"2023-{month}", "country": country, "t": str(t)}

        calls = [call("01-10"), call("02-10"), call("02-20"), call("03-10"), call("04-10", sure="voyage"),
                 call("05-10"), call("06-10", cut="ended later"), call("07-10", 100), call("07-20", length="120")]
        customs = [came("01", "Spain", 30000), came("01", "Canada", 9000), came("01", "Japan", 3),
                   came("01", "", 39003), came("02", "Spain", 30000), came("03", "Spain", 30000),
                   came("03", "Turkey", 20000),
                   came("04", "Spain", 30000), came("05", "Spain", 56000), came("06", "Spain", 30000),
                   came("07", "Spain", 20050)]
        said = dt.loads([{"district": "Boston, MA", "calls": calls},
                         {"district": None, "calls": [call("01-11")]}], customs)
        # February has two ships, March two countries, April a dock with other goods, May more than one ship carries.
        self.assertEqual([c["load_t"] for c in calls],
                         ["30000", None, None, None, None, None, None, "20050", None])
        self.assertEqual(said, {"loads_known": "2", "tons_an_hour": {"least": "120", "half": "120", "most": "201"}})


class Table(unittest.TestCase):
    def test_the_table_is_what_the_extracts_give(self):
        self.assertEqual(dt.TABLE.read_bytes(), dt.encode(dt.build()))

    def test_no_file_tells_which_ship_it_was(self):
        for name, fields in (("calls.csv", dt.CALL_FIELDS), ("docks.csv", dt.DOCK_FIELDS)):
            with open(dt.EXTRACT / name, encoding="utf-8", newline="") as f:
                self.assertEqual(next(csv.reader(f)), fields)
        calls = dt.rows_of("calls.csv")
        self.assertGreater(len(calls), 500)
        for call in calls:
            self.assertRegex(call["from"], r"^2023-\d\d-\d\dT\d\d$")
            self.assertEqual(int(call["length"]) % 10, 0)

    def test_the_tons_of_the_silos_stand_in_the_words_of_the_corps(self):
        rows = dt.silo_rows()
        self.assertGreater(len(rows), 200)
        for row in rows:
            tons = {0}
            for quote in row["words"].split(" // "):
                said = [int(n.replace(",", "")) for n in re.findall(r"\d[\d,]*", quote)]
                said += [2 * n for n in said if row["note"] == "both lines"]
                said += [round(n * 1.10231, -2) for n in said if "metric tons" in row["note"]]
                parts = {sum(said[i:j]) for i in range(len(said)) for j in range(i + 1, len(said) + 1)}
                tons = {a + b for a in tons for b in parts}
            self.assertIn(int(row["short_tons"]), tons, row)
            self.assertIn(row["dock"], BY_ID)
        told = [sum(d[key] is not None for d in TABLE["docks"]) for key in ("silos_hold", "unloads_an_hour")]
        self.assertEqual(told, [136, 78])

    def test_ships_unload_slower_than_the_corps_says_whatever_it_says(self):
        stays = {False: [], True: []}
        for d in TABLE["docks"]:
            for call in d["calls"]:
                whole = call["sure_by"] == "dock" and not call["cut"] and int(call["length_m"]) >= 150
                if d["unloads_an_hour"] and whole:
                    stays[int(d["unloads_an_hour"]) > 250].append(int(call["hours"]))
                if call["load_t"]:
                    told = int(d["unloads_an_hour"]) * 0.90718474
                    self.assertLess(int(call["load_t"]) / int(call["hours"]), 0.7 * told, (d["id"], call["from"]))
        self.assertEqual({fast: (len(h), statistics.median(h)) for fast, h in stays.items()},
                         {False: (43, 252), True: (35, 256)})

    def test_no_sure_ship_came_in_a_month_without_cement_at_customs(self):
        empty = [int(d["cement_ships_by_month"][m]) for d in TABLE["districts"] for m in range(12)
                 if int(d["imported_t"]) and int(d["imported_by_month_t"][m]) < 1000]
        self.assertEqual((len(empty), sum(empty)), (59, 0))

    def test_each_day_of_the_year_was_read_and_the_months_add_up(self):
        self.assertEqual(len(dt.rows_of("days.csv")), 365)
        for district in TABLE["districts"]:
            self.assertEqual(sum(map(int, district["imported_by_month_t"])), int(district["imported_t"]))
            own = [BY_ID[i] for i in district["docks"]]
            self.assertEqual(sum(int(d["cement_ships"]) for d in own), int(district["cement_ships"]))


if __name__ == "__main__":
    unittest.main()
