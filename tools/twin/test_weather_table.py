#!/usr/bin/env python3
"""Tests of the weather table (GATE-TWIN-WX-01, FX-TWIN-WX-01; plan §44.25).

The table is rebuilt from the files in the repository, and its choices and monthly numbers are worked out a second time
by other code. Where NOAA's own files are at hand, a second reader makes the hourly files again. The planted mistakes go
into a small file in NOAA's layout or into copies of the archived ones, so that the tool's own code meets them.
"""

import collections
import csv
import datetime
import hashlib
import importlib.util
import io
import json
import math
from pathlib import Path
import shutil
import tempfile
import unittest
from unittest import mock

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("weather_table", HERE / "weather_table.py")
wt = importlib.util.module_from_spec(spec)
spec.loader.exec_module(wt)

TABLE = json.loads(wt.TABLE.read_text(encoding="utf-8"))
STATIONS = {s["station"]: s for s in TABLE["stations"]}
PLANTS = {p["msha_id"]: p["stands"] for p in json.loads(wt.pt.TABLE.read_text(encoding="utf-8"))["plants"]}
with open(wt.STATIONS, encoding="utf-8", newline="") as f:
    EXAMINED = {r["station"]: r for r in csv.DictReader(f)}
NEW_YEAR = datetime.datetime(2023, 1, 1)


def km(a, b):
    """Great-circle distance; within 0.6% of the distance on the ellipsoid."""
    p, q = (math.radians(float(x["latitude"])) for x in (a, b))
    east = math.radians(float(b["longitude"]) - float(a["longitude"]))
    h = math.sin((q - p) / 2) ** 2 + math.cos(p) * math.cos(q) * math.sin(east / 2) ** 2
    return 12742.0176 * math.asin(math.sqrt(h))


def cells(station):
    """{UTC time: (temperature, dew point, wind) as text} of an hourly file."""
    out = {}
    for line in (wt.HOURLY / f"{station}.txt").read_text(encoding="ascii").splitlines():
        day, *hours = line.split()
        for h, cell in enumerate(hours):
            out[datetime.datetime.fromisoformat(day) + datetime.timedelta(hours=h)] = cell.split(",")
    return out


class Rebuild(unittest.TestCase):
    def test_the_table_is_what_the_archived_files_give_byte_for_byte(self):
        self.assertEqual(wt.encode(wt.build()), wt.TABLE.read_bytes())

    def test_every_plant_has_a_station_or_a_reason(self):
        served = [p["msha_id"] for p in TABLE["plants"]]
        self.assertEqual(len(served), 99)
        self.assertEqual(sorted([*served, *TABLE["without"]]), sorted(PLANTS))
        # Ponce's reason holds: San Juan's airport is the nearest complete station that was examined.
        near = sorted((km(PLANTS["5400001"], r), s) for s, r in EXAMINED.items() if wt.complete(r))
        self.assertEqual(near[0][1], "RQW00011641")

    def test_no_complete_station_is_nearer_than_the_one_chosen(self):
        for p in TABLE["plants"]:
            plant, chosen = PLANTS[p["msha_id"]], EXAMINED[p["station"]]
            far = km(plant, chosen)
            self.assertAlmostEqual(far * 1000, int(p["metres"]), delta=0.006 * far * 1000 + 1)
            nearer = {s for s, r in EXAMINED.items() if km(plant, r) < far * 0.99}
            self.assertLessEqual(nearer, set(p["nearer_incomplete"]), p["msha_id"])
            for station in p["nearer_incomplete"]:
                r = EXAMINED[station]
                few = min(int(r["temperature_h"]), int(r["dew_point_h"]), int(r["wind_h"])) < 8322
                self.assertTrue(few or int(r["dew_jumps"]) > 87, station)

    def test_months_and_gaps_by_other_code(self):
        for station in ("USW00013882", "USW00003894", "USL000LPNM4", "USW00023161", "RQW00011641"):
            if station not in STATIONS:
                continue
            s, months, gap, longest = STATIONS[station], collections.defaultdict(list), 0, 0
            for at, (warm, dew, wind) in cells(station).items():
                gap = gap + 1 if "-" in (warm, dew, wind) else 0
                longest = max(longest, gap)
                local = at + datetime.timedelta(hours=int(s["utc_offset_h"]))
                if local.year == 2023:
                    months[local.month].append((warm, wind))
            self.assertEqual(int(s["longest_gap_h"]), longest)
            for n, month in enumerate(s["months"], 1):
                warm = [int(t) / 10 for t, _ in months[n] if t != "-"]
                wind = [int(w) / 10 for _, w in months[n] if w != "-"]
                self.assertEqual(int(month["hours"]), len(warm))
                self.assertEqual((float(month["low_c"]), float(month["high_c"])), (min(warm), max(warm)))
                self.assertAlmostEqual(float(month["mean_c"]), sum(warm) / len(warm), delta=0.05 + 1e-9)
                self.assertAlmostEqual(float(month["wind_m_s"]), sum(wind) / len(wind), delta=0.05 + 1e-9)
                in_f = [round(18 * t) / 10 + 32 for t in warm]
                self.assertEqual(int(month["cold_h"]), sum(f <= 40 for f in in_f))
                self.assertEqual(int(month["hot_h"]), sum(f > 90 for f in in_f))

    def test_what_the_text_says_of_the_stations(self):
        by_county = {s for s, r in STATIONS.items() if r["offset_from"].startswith("49 CFR part 71")}
        self.assertEqual(by_county | {"USI0000K41U"}, set(wt.BY_COUNTY))
        jumps = sorted((int(r["dew_jumps"]), s) for s, r in EXAMINED.items() if min(
            int(r[k]) for k in ("temperature_h", "dew_point_h", "wind_h")) >= 8322)
        self.assertEqual(jumps[-1], (150, "USI0000K41U"))  # Manti
        self.assertEqual(jumps[-2][0], 18)


@unittest.skipUnless(wt.RAW.exists(), "NOAA's files are not on this machine (weather_table.py --fetch)")
class Raw(unittest.TestCase):
    """The hourly files made again from NOAA's by a reader that shares no code with the first."""

    STRAIGHT = {"313", "314", "315", "322", "335", "343", "344", "346"}

    def second_reader(self, station):
        """{UTC time: (temperature, dew point, wind)}, before the rule on stations under repair."""
        reports = collections.defaultdict(list)
        with open(wt.RAW / f"GHCNh_{station}_2023.psv", encoding="utf-8", newline="") as f:
            for r in csv.DictReader(f, delimiter="|", quoting=csv.QUOTE_NONE):
                at = datetime.datetime.strptime(r["DATE"], "%Y-%m-%dT%H:%M:%S")
                full = (at + datetime.timedelta(minutes=30)).replace(minute=0)
                values = []
                for name in ("temperature", "dew_point_temperature", "wind_speed"):
                    code, kind = r[f"{name}_Quality_Code"], r[f"{name}_Source_Code"]
                    passed = not code or code in ("014" "59A" if kind in self.STRAIGHT else "01")
                    values.append(float(r[name]) if r[name] and passed else None)
                words = r.get("remarks", r.get("REM", "")).split(" ")
                pairs = [w.split("/") for w, after in zip(words, words[1:])
                         if after[:1] == "A" and after[1:5].isdigit() and "/" in w]
                pair = next((p for p in pairs if all(x.lstrip("M").isdigit() and len(x.lstrip("M")) == 2
                                                     for x in p if x) and p[0]), None)
                for k, text in enumerate(pair or ()):
                    if text and values[k] is not None and abs(values[k] - float(text.replace("M", "-"))) > 1.0001:
                        values[k] = None
                if values[0] is not None and not -65 <= values[0] <= 60:
                    values[0] = None
                if None not in values[:2] and values[1] > values[0] + 1.0001:
                    values[:2] = None, None
                reports[full].append((abs(at - full), values))
        return {full: [next((v[k] for _, v in sorted(found, key=lambda x: x[0]) if v[k] is not None), None)
                       for k in range(3)] for full, found in reports.items()}

    def test_a_second_reader_makes_the_same_hours(self):
        # Westminster lost digits, Gainesville was under repair, Alpena never states local time, and Chattanooga has the
        # most readings that contradict their own report.
        repaired = {("USW00012816", datetime.datetime(2023, 8, 22, 14))}
        for station in ("USW00003724", "USW00012816", "USL000LPNM4", "USW00013882"):
            again = self.second_reader(station)
            for at, cell in cells(station).items():
                ours = [None if v == "-" else int(v) / 10 for v in cell]
                theirs = again.get(at, [None] * 3)
                if (station, at) in repaired:
                    self.assertEqual((theirs[:2], ours[:2]), ([0.0, 0.0], [None, None]))
                else:
                    self.assertEqual(ours, theirs, f"{station} {at}")

    def test_the_files_have_the_digests_that_the_table_names(self):
        for station in ("USW00003724", "USL000LPNM4", "USW00023162"):
            data = (wt.RAW / f"GHCNh_{station}_2023.psv").read_bytes()
            self.assertEqual(hashlib.sha256(data).hexdigest(), STATIONS[station]["noaa_sha256"])


class PlantedMistakes(unittest.TestCase):
    """FX-TWIN-WX-01."""

    HEADS = ["STATION", "Station_name", "LATITUDE", "LONGITUDE", "ELEVATION", "Year", "Month", "Day", "Hour", "Minute",
             *(name + end for name in wt.FIELDS for end in ("", "_Quality_Code", "_Source_Code")), "REM"]

    def read(self, *reports, place=("USW1", "TOWN", "30", "-90", "5")):
        """Read a file of reports: (time, temperature, dew point, wind, and maybe a remark and a quality code)."""
        rows = [self.HEADS]
        for at, warm, dew, wind, *rest in reports:
            remark, code = [*rest, "", ""][:2]
            t = datetime.datetime.fromisoformat(at)
            rows.append([*place, *(str(x) for x in (t.year, t.month, t.day, t.hour, t.minute)),
                         *(x for v in (warm, dew, wind) for x in (v, code or "5", "343")), remark])
        with tempfile.TemporaryDirectory(prefix="fconc-weather-") as folder:
            path = Path(folder) / "GHCNh_USW1_2023.psv"
            path.write_text("".join("|".join(r) + "\n" for r in rows), encoding="utf-8")
            return wt.read_station(path)

    def test_the_nearest_good_reading_of_the_hour_is_kept(self):
        facts, hours = self.read(
            ("2023-01-01T00:29", "1.0", "0.5", "2.0"), ("2023-01-01T00:30", "2.0", "0.6", "3.0"),
            ("2023-01-01T01:30", "9.0", "0.7", "4.0"), ("2023-01-01T02:10", "4.0", "", "5.0"),
            ("2023-01-01T01:50", "5.0", "0.8", "6.0"), ("2023-01-01T01:55", "6.0", "0.9", "7.0", "", "7"))
        self.assertEqual(hours[:4], [(10, 5, 20), (20, 6, 30), (40, 8, 50), (None, None, None)])
        self.assertEqual([facts[k] for k in ("temperature_h", "dew_point_h", "wind_h", "misread")], ["3", "3", "3", "0"])

    def test_readings_that_cannot_be_are_left_out_and_counted(self):
        for report, kept in (
            (("170.0", "4.0", "5.0", "METAR KSBD 070151Z CLR 17/04 A3005"), (None, 40, 50)),
            (("70.0", "", "5.0"), (None, None, 50)),
            (("3.0", "19.0", "3.1", "METAR KDMW 301845Z CLR 3/19 A3002"), (None, None, 31)),
            (("-3.9", "-5.6", "0.0", "METAR KBTP 020156Z CLR M04/M06 A3027"), (-39, -56, 0)),
            (("3.9", "-5.6", "0.0", "METAR KBTP 020156Z CLR M04/M06 A3027"), (None, -56, 0)),
            (("9.0", "10.0", "0.0"), (90, 100, 0)),
        ):
            with self.subTest(report):
                facts, hours = self.read(("2023-06-30T19:00", *report))
                self.assertEqual(hours[24 * 180 + 19], kept)
                self.assertEqual(int(facts["misread"]), sum(k is None and x != "" for x, k in zip(report, kept)))

    def test_a_station_under_repair_and_a_real_front(self):
        def day(*warm):
            return [(f"2023-08-22T{h + 8:02}:00", t, "0.0", "1.0") for h, t in enumerate(warm)]

        _, hours = self.read(*day("22.2", "23.3", "26.1", "0.0", "30.6", "32.8", "33.3"))
        at = 24 * 233 + 11
        self.assertEqual([h[0] for h in hours[at - 1:at + 2]], [261, None, 306])
        self.assertIsNone(hours[at][1])
        _, hours = self.read(*day("22.2", "21.1", "20.0", "3.0", "2.0", "1.0", "1.0"))
        self.assertEqual(hours[at][0], 30)

    def test_a_file_in_another_layout_is_refused(self):
        clock = "MET07{} 13:45:02 METAR"
        for reports, why in (
            ([("2023-06-30T18:45", "3.05", "1.0", "1.0")], "not a whole number of tenths"),
            ([("2023-06-30T18:45", "3.0", "1.0", "1.0", "a|b")], "line 2 has 21 fields, not 20"),
            ([("2023-06-30T18:45", "3.0", "1.0", "1.0", clock.format("406/30/23")),
              ("2023-06-30T19:45", "3.0", "1.0", "1.0", clock.format("406/30/23"))],
             r"states local time as UTC \[-6, -5\]"),
            ([(f"2023-06-{d:02}T{h:02}:00", "99.0", "", "") for d in range(1, 30) for h in range(4)],
             "has 116 readings that cannot be right"),
        ):
            with self.subTest(why), self.assertRaisesRegex(wt.Refusal, why):
                self.read(*reports)

    def spoiled(self, change):
        """Build after `change(folder of hourly files, stations.csv)` has altered copies of them."""
        with tempfile.TemporaryDirectory(prefix="fconc-weather-") as folder:
            hourly, stations = Path(folder) / "weather", Path(folder) / "stations.csv"
            shutil.copytree(wt.HOURLY, hourly)
            shutil.copy(wt.STATIONS, stations)
            change(hourly, stations)
            with mock.patch.object(wt, "HOURLY", hourly), mock.patch.object(wt, "STATIONS", stations):
                return wt.build()

    def test_an_altered_archive_is_refused(self):
        name = "RQW00011641"  # the first that is read

        def edit(path, old, new):
            text = path.read_text(encoding="utf-8")
            self.assertIn(old, text)
            path.write_text(text.replace(old, new, 1), encoding="utf-8")

        first = (wt.HOURLY / f"{name}.txt").read_text(encoding="ascii").split("\n")[0]
        cell = next(c for c in first.split(" ")[1:] if "-" not in c)
        for change, why in (
            (lambda h, s: (h / f"{name}.txt").unlink(), f"differ: .*{name}"),
            (lambda h, s: shutil.copy(h / f"{name}.txt", h / "USW1.txt"), "differ: .*USW1"),
            (lambda h, s: edit(h / f"{name}.txt", cell, "-,-,-"), "hours of temperature, and stations.csv says"),
            (lambda h, s: edit(h / f"{name}.txt", first + "\n", ""), "line 1 is not 24 hours of day 1"),
            (lambda h, s: edit(h / f"{name}.txt", cell, "999,0,0"), "line 1 has a temperature that no weather in"),
            (lambda h, s: edit(h / f"{name}.txt", cell, "99,0"), "line 1 has an hour without three values"),
            (lambda h, s: edit(s, "sha256\n", "sha\n"), "is not one row for each station"),
        ):
            with self.subTest(why), self.assertRaisesRegex(wt.Refusal, why):
                self.spoiled(change)

    def test_a_failing_humidity_sensor_makes_the_next_station_serve(self):
        def wear_out(_, stations):
            text = stations.read_text(encoding="utf-8")
            self.assertEqual(text.count(",8589,8589,8407,0,0,"), 1)
            stations.write_text(text.replace(",8589,8589,8407,0,0,", ",8589,8589,8407,0,150,"), encoding="utf-8")

        self.assertEqual(next(p["station"] for p in TABLE["plants"] if p["msha_id"] == "4201665"), "USW00023162")
        # Delta's place goes to the next station, whose hourly file is not archived.
        with self.assertRaisesRegex(wt.Refusal, "differ: .*USW00000481.txt', 'USW00023162"):
            self.spoiled(wear_out)

    def test_a_file_that_noaa_has_changed_is_not_kept(self):
        with tempfile.TemporaryDirectory(prefix="fconc-weather-") as folder:
            served = mock.Mock(side_effect=lambda *a, **k: io.BytesIO(b"other bytes"))
            one = {"USW00024174": EXAMINED["USW00024174"]}
            with mock.patch.object(wt, "RAW", Path(folder)), mock.patch.object(wt, "examined", lambda: one), \
                    mock.patch.object(wt.urllib.request, "urlopen", served):
                with self.assertRaisesRegex(wt.Refusal, "NOAA has changed the files of USW00024174"):
                    wt.fetch()
            self.assertEqual(list(Path(folder).iterdir()), [])


if __name__ == "__main__":
    unittest.main()
