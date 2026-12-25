#!/usr/bin/env python3
"""Tests of tools/twin/stops_table.py: how real kilns stop and start again."""

import collections
import contextlib
import csv
import datetime as dt
import importlib.util
import io
import itertools
import json
from pathlib import Path
import random
import re
import statistics
import sys
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("stops_table", HERE / "stops_table.py")
s = importlib.util.module_from_spec(spec)
sys.modules["stops_table"] = s
spec.loader.exec_module(s)


def kiln(*parts, first=0):
    """{hour: (hundredths with fuel, flow)} of a made-up kiln, from (hours, flow) with None for a stop."""
    out = {}
    for hours, flow in parts:
        for _ in range(hours):
            out[first + len(out)] = (0, None) if flow is None else (100, flow or None)
    return out


def flows(hours):
    return {h: flow for h, (_, flow) in hours.items()}


class Files(unittest.TestCase):
    def test_an_old_filing_is_read_by_its_columns(self):
        flow = "220{:6}FC1FS1{:6}{:2}{:5}{:>10}{:>10}{:5}{:2}{:2}"
        text = "\n".join([
            "300{:6}{:6}{:2}{:4}".format("1", "030430", "23", "0.25"),
            "300{:6}{:6}{:2}{:4}".format("1", "030501", " 0", "0.00"),
            flow.format("1", "030430", "22", "100.0", "4714000", "4827000", "", " 4", " 1"),
            flow.format("1", "030430", "23", "100.0", "4714400", "", "", "04", "02"),
            flow.format("1", "030501", " 0", "100.0", "9999000", "9999000", "", " 4", "12"),  # a substitute
            "307{:6}{:8}{:40}{:>4}{:>5}".format("1", "20030730", "", "1589", "1230"),
            "999Somebody      Else"])
        runs, found, totals = s.filing(text)
        self.assertEqual(runs, {("1", "2003-04-30", 23): 25, ("1", "2003-05-01", 0): 0})
        self.assertEqual(found, {("1", "2003-04-30", 22): 4827, ("1", "2003-04-30", 23): 4714})
        self.assertEqual(totals, [("1", "hours", "1589")])

    def test_a_filing_in_xml_is_read_the_same(self):
        def hour(h, run, code, flow):
            return ("<HourlyOperatingData><StackPipeID>S</StackPipeID><Date>2013-05-10</Date>"
                    f"<Hour>{h}</Hour><OperatingTime>{run}</OperatingTime>"
                    "<MonitorHourlyValueData><ParameterCode>FLOW</ParameterCode>"
                    f"<AdjustedHourlyValue>{flow}</AdjustedHourlyValue><MODCCode>{code}</MODCCode>"
                    "</MonitorHourlyValueData></HourlyOperatingData>")
        data = ("<Emissions><SummaryValueData><UnitID>1</UnitID><ParameterCode>OPHOURS</ParameterCode>"
                "<CurrentReportingPeriodTotal>2</CurrentReportingPeriodTotal></SummaryValueData>"
                + hour(3, ".5", "01", "4600000.0") + hour(4, "1", "06", "4700000.0") + "</Emissions>").encode()
        runs, found, totals = s.new_filing(data)
        self.assertEqual(runs, {("S", "2013-05-10", 3): 50, ("S", "2013-05-10", 4): 100})
        self.assertEqual(found, {("S", "2013-05-10", 3): 4600})
        self.assertEqual(totals, [("1", "hours", "2")])

    def test_the_extract_holds_numbers_and_nobody(self):
        value = r"\d*(?:,\d*){23}|\d*"
        row = re.compile(rf"\d{{6}}\|(?:1|41000|01070|MS1N|MS1S)\|\d{{4}}-\d\d-\d\d\|(?:{value})\|(?:{value})")
        lines = s.HOURS.read_text(encoding="utf-8").splitlines()[1:]
        self.assertEqual([line for line in lines if not row.fullmatch(line)], [])
        self.assertGreater(len(lines), 15_000)
        listed = s.listed()
        self.assertEqual(len({r["sha256"] for r in listed}), 137)
        self.assertEqual([r for r in listed if not re.fullmatch(r"[0-9a-f]{64}", r["sha256"])], [])


class Stops(unittest.TestCase):
    def test_a_stop_at_an_end_of_the_record_has_no_length(self):
        parts = s.stretches(kiln((5, None), (30, 100), (3, None), (20, 100), (7, None)))
        self.assertEqual([(on, n, start, end) for on, _, n, start, end in parts],
                         [(False, 5, False, True), (True, 30, True, True), (False, 3, True, True),
                          (True, 20, True, True), (False, 7, True, False)])
        # A hole in the record hides whether the kiln stopped there.
        holed = {h: v for h, v in kiln((10, 100)).items() if h != 4}
        self.assertEqual([(n, start, end) for _, _, n, start, end in s.stretches(holed)],
                         [(4, False, False), (5, False, False)])

    def test_the_chance_of_another_stop(self):
        # Two of four stop in hour 1 and one of the two left in hour 3; the last is only watched for 2 hours.
        runs = [(1, True), (1, True), (3, True), (2, False)]
        self.assertAlmostEqual(s.chance_again(runs, 2), 0.5)
        self.assertAlmostEqual(s.chance_again(runs, 3), 1.0)
        rng, hazard = random.Random(5), 0.01
        drawn = []
        for _ in range(4000):
            n = next(k for k in itertools.count(1) if rng.random() < hazard or k == 60)
            seen = rng.randrange(1, 61)
            drawn.append((min(n, seen), n <= seen and n < 60))
        self.assertAlmostEqual(s.chance_again(drawn, 24), 1 - (1 - hazard) ** 24, delta=0.02)

    def test_a_planted_return_is_found(self):
        hours = kiln((100, 1000), (20, None), (4, 200), (3, 600), (40, 1000))
        [start] = s.starts(hours, flows(hours))
        self.assertEqual([start[k] for k in ("stood", "half", "back", "gap", "again")], [20, 4, 7, False, False])
        self.assertAlmostEqual(start["lost"], 4 * 0.8 + 3 * 0.4)
        # A meter that missed two hours: the kiln was back at hour 7 at the latest.
        hours = kiln((100, 1000), (20, None), (4, 200), (3, 0), (40, 1000))
        [start] = s.starts(hours, flows(hours))
        self.assertEqual([start[k] for k in ("half", "back", "gap")], [7, 7, True])
        self.assertAlmostEqual(start["lost"], 4 * 0.8 + 3 * 0.4)

    def test_a_kiln_that_stops_again_was_not_back(self):
        hours = kiln((100, 1000), (20, None), (4, 200), (2, None), (90, 1000))
        first, second = s.starts(hours, flows(hours))
        self.assertEqual([first["back"], first["again"], first["lost"]], [None, True, None])
        self.assertEqual([second["stood"], second["back"], second["again"]], [2, 0, False])
        # Too few hours to say what its level was.
        hours = kiln((20, 1000), (20, None), (90, 1000))
        self.assertEqual(s.starts(hours, flows(hours)), [])


class Years(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.table = json.loads(s.TABLE.read_text(encoding="utf-8"))

    def test_a_year_is_what_was_filed(self):
        hours = s.read_hours()
        for r in self.table["records"]:
            [(plant, (_, unit, _, months))] = [(p, k) for p, k in s.KILNS.items() if k[0] == r["kiln"]]
            first = s.hour_of(dt.date.fromisoformat(r["from"]))
            burned = [hours[plant, unit][first + h][0] > 0 for h in range(int(r["hours"]))]
            for h, n in r["stops"]:
                h, n = int(h), int(n)
                self.assertFalse(any(burned[h:h + n]))
                self.assertTrue(h == 0 or burned[h - 1])
                self.assertTrue(h + n == len(burned) or burned[h + n])
            self.assertEqual(sum(burned), int(r["ran"]))
            self.assertEqual(sum(int(n) for _, n in r["stops"]) + sum(burned), len(burned))
            self.assertLessEqual({s.day_of(first + h).month for h in range(len(burned))}, set(months))

    def test_the_parts_are_the_whole_record(self):
        for kiln in self.table["kilns"]:
            mine = [r for r in self.table["records"] if r["kiln"] == kiln["name"]]
            for key in ("hours", "ran"):
                self.assertEqual(sum(int(r[key]) for r in mine), int(kiln[key]))
        parts = collections.Counter((r["kiln"], r["year"]) for r in self.table["records"])
        self.assertEqual({k for k, n in parts.items() if n > 1}, {("Catskill", "2005")})
        with self.assertRaises(s.Refusal):
            s.year_of(self.table, "2001")

    def test_a_hole_begins_a_new_part(self):
        hours = kiln((10, 100), (5, None), (9, 100), first=s.hour_of(dt.date(2004, 12, 31)) + 10)
        hours |= kiln((3, None), (4, 100), first=s.hour_of(dt.date(2005, 2, 1)))
        got = [(r["year"], r["from"], r["hours"], r["ran"], r["stops"]) for r in s.records_of("X", hours)]
        self.assertEqual(got, [("2004", "2004-12-31", "14", "10", [["10", "4"]]),
                               ("2005", "2005-01-01", "10", "9", [["0", "1"]]),
                               ("2005", "2005-02-01", "7", "4", [["0", "3"]])])

    def test_april_of_glens_falls_is_no_record(self):
        """Why April of 2016 to 2018 is left out, though the plant filed it."""
        hours = s.read_hours()["880052", "01070"]
        april = {y: [run for h, (run, _) in hours.items() if s.day_of(h).timetuple()[:2] == (y, 4)]
                 for y in range(2002, 2019)}
        self.assertEqual({y: len(a) for y, a in april.items() if a}, {2016: 720, 2017: 720, 2018: 720})
        self.assertEqual(sum(map(sum, april.values())), 0)
        for y in (2016, 2017, 2018):
            self.assertGreater(hours[s.hour_of(dt.date(y, 5, 1))][0], 0)
        # By its yearly report the kiln stood for 990 hours of 2016, and the filings have 626 of them in the summer.
        [report] = [r for r in s.read_stacks() if (r["facility_id"], r["year"]) == (s.REPORTED, "2016")]
        [summer] = s.year_of(self.table, "2016")
        idle = 8784 - int(report["hours"])
        self.assertEqual((idle, int(summer["hours"]) - int(summer["ran"])), (990, 626))
        self.assertLess(idle - 626, 720)


class Table(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.table = json.loads(s.TABLE.read_text(encoding="utf-8"))

    def test_the_table_and_the_answers_are_what_the_extract_gives(self):
        self.assertEqual(s.encode(s.build()), s.TABLE.read_bytes())
        self.assertEqual(s.answers(self.table), s.ANSWERS.read_bytes())

    def test_a_stop_is_as_rare_as_the_record_says(self):
        lasted = [int(n) for n, _ in self.table["lasted"]]
        self.assertEqual(s.stop_of(self.table, 1)["as_long"], str(len(lasted)))
        # Every stop of known length that lasted a month or more is from the slump.
        self.assertEqual([s.stop_of(self.table, 720)[k] for k in ("as_long", "slump")], ["6", "6"])
        two_days = s.stop_of(self.table, 48)
        self.assertEqual(int(two_days["as_long"]), sum(int(c["stops"]) for c in self.table["lengths"][5:]))
        hours = sum(int(k["hours"]) for k in self.table["kilns"])
        self.assertAlmostEqual(float(two_days["a_year"]), int(two_days["as_long"]) * 8760 / hours, delta=0.051)
        self.assertEqual([b["stood"] for b in s.stop_of(self.table, 47)["back"]], [["12", "47"]] * 2)
        self.assertEqual([b["stood"] for b in two_days["back"]], [["48", None]] * 2)
        for hours in (0, lasted[-1] + 1):
            with self.assertRaises(s.Refusal):
                s.stop_of(self.table, hours)

    def test_the_filings_and_the_reports_confirm_the_hours(self):
        checks = self.table["checks"]
        self.assertEqual(checks["totals"]["compared"], "189")
        # Four quarters of Ravena, whose stops are not used.
        self.assertEqual([[r[0], r[2], r[3], r[4]] for r in checks["totals"]["differ"]],
                         [["880044", "2006Q1", "2157", "2156"], ["880044", "2007Q3", "2194", "2193"],
                          ["880044", "2008Q1", "2100", "2099"], ["880044", "2008Q2", "2153", "2182"]])
        apart = {year: abs(int(a) - int(b)) / int(a) for year, a, b in checks["ravena"]}
        self.assertEqual(sorted(apart), ["2011", "2012", "2013", "2014", "2015", "2016"])
        self.assertGreater(apart.pop("2012"), 0.3)  # the report has 5,706 hours, and the filings 8,516
        self.assertLess(max(apart.values()), 0.013)

    def test_glens_falls_among_the_country_s_kilns(self):
        years, shared = self.table["checks"]["country"], self.table["checks"]["shared"]
        self.assertEqual([y["year"] for y in years], [str(y) for y in range(2010, 2024)])
        self.assertEqual(shared["years"], ["2010", "2018"])
        both = [y for y in years if y["year"] <= "2018"]
        for key in ("mean", "glens_falls"):
            self.assertAlmostEqual(statistics.fmean(float(y[key]) for y in both), float(shared[key]), delta=0.11)
        # Over those nine years it ran as much as the others in the middle, and in no year was it an outlier.
        self.assertLess(abs(float(shared["glens_falls"]) - float(shared["mean"])), 3)
        self.assertEqual([y["year"] for y in both
                          if not float(y["percentiles"][0]) < float(y["glens_falls"]) < float(y["percentiles"][4])], [])
        # Its record is of the months in which it ran most.
        self.assertGreater(float(shared["warm"]), float(shared["cold"]) + 20)
        year = (float(shared["warm"]) * s.SUMMER + float(shared["cold"]) * (8760 - s.SUMMER)) / 8760
        self.assertAlmostEqual(year, float(shared["glens_falls"]), delta=0.2)

    def test_the_longer_a_kiln_stood_the_longer_it_takes(self):
        for name in ("Catskill", "Glens Falls"):
            rows = [b for b in self.table["back"] if b["kiln"] == name]
            medians = [int(b["nine_tenths"][1]) for b in rows]
            self.assertEqual(medians, sorted(medians))
            self.assertGreater(medians[-1], 1.9 * medians[0])

    def test_lengths_add_up(self):
        t = self.table
        self.assertEqual(sum(int(c["stops"]) for c in t["lengths"]), sum(int(k["stops"]) for k in t["kilns"]))
        for a, b in itertools.pairwise(t["lengths"]):
            self.assertEqual(int(a["hours"][1]) + 1, int(b["hours"][0]))
        for c in t["lengths"][:-1]:
            low, high = map(int, c["hours"])
            self.assertTrue(low * int(c["stops"]) <= int(c["stood"]) <= high * int(c["stops"]))

    def test_the_stacks_are_epas(self):
        rows = {(r["facility_id"], r["stack"], r["year"]): r["hours"] for r in s.read_stacks()}
        shown = {(x["report"], x["stack"], y): h for x in self.table["stacks"] for y, h, _ in x["hours"]}
        self.assertEqual(shown, rows)
        table = json.loads((s.ROOT / "archive/twin/plants.json").read_text(encoding="utf-8"))
        for p in table["plants"] + table["kilns_closed"]:
            for stack in p["stacks_2023"] or []:
                mine = [x for x in self.table["stacks"] if x["plant"] == p["msha_id"] and x["stack"] == stack["stack"]]
                self.assertEqual([{y: h for y, h, _ in x["hours"]}["2023"] for x in mine], [stack["hours"]], p["name"])
        # Stacks of plants that closed before the map's year.
        nameless = [x["hours"][-1][0] for x in self.table["stacks"] if x["plant"] is None]
        self.assertLess(max(nameless), "2023")

    def test_which_stacks_have_one_kiln(self):
        self.assertEqual([s.one_kiln({"units": u}) for u in ("Kiln 1", "GHGK1,GHGK2", "KS-1A & 9A", "K1 and K2")],
                         [True, False, False, False])
        # Names with a comma or an "and" are read one by one: no other of them is a single kiln.
        several = {r["units"] for r in s.read_stacks() if re.search(r"[,&+;]| and ", r["units"])}
        self.assertLess(s.ONE, several)
        self.assertEqual({u for u in several - s.ONE if len(re.findall(r"\d|KILN|New Kiln", u)) < 2}, set())

    def test_the_command_shows_a_year(self):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            argv, sys.argv = sys.argv, ["stops_table.py", "--year", "2005"]
            try:
                self.assertEqual(s.main(), 0)
            finally:
                sys.argv = argv
        self.assertEqual(json.loads(out.getvalue()), {"year": s.year_of(self.table, "2005")})

    def test_files_are_listed_once(self):
        with s.FILES.open(encoding="utf-8", newline="") as f:
            paths = [r["path"] for r in csv.DictReader(f)]
        self.assertEqual(len(paths), len(set(paths)))


if __name__ == "__main__":
    unittest.main()
