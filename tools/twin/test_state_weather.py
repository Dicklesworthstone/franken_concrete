#!/usr/bin/env python3
"""Tests of the table of rain and cold by state and month. Run with python3 -I; none uses the network or the store."""

import datetime as dt
import functools
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import state_weather as w

D = dt.date
NAMES = [f"State {i:02}" for i in range(48)]


def file(element, month, value, held=31, names=NAMES):
    """A NOAA file: `value(state number, day)` on each day that the month has and the file holds, else -999.99."""
    year, number = month.split("-")
    length = ((D(int(year), int(number), 1) + dt.timedelta(31)).replace(day=1) - D(int(year), int(number), 1)).days
    return "".join(",".join(["ste", f"{i + 1:02}", name, year, number, element.upper()] + [
        f"{value(i, d) if d <= min(held, length) else -999.99:.2f}" for d in range(1, 32)]) + "\n"
        for i, name in enumerate(names)).encode()


def files(month, rain, low, high, held=31):
    return [file(e, month, v, held) for e, v in zip(w.ELEMENTS, (rain, low, high))]


class Calendar(unittest.TestCase):
    def test_holidays_and_working_days(self):
        self.assertEqual(sorted(w.holidays(2026)), [
            D(2026, 1, 1), D(2026, 5, 25), D(2026, 7, 3), D(2026, 9, 7), D(2026, 11, 26), D(2026, 11, 27),
            D(2026, 12, 25)])
        # New Year 2028 is a Saturday, so 31 December 2027 is off; 4 July 2027 is a Sunday, Christmas a Saturday.
        self.assertEqual(sorted(w.holidays(2027)), [
            D(2027, 1, 1), D(2027, 5, 31), D(2027, 7, 5), D(2027, 9, 6), D(2027, 11, 25), D(2027, 11, 26),
            D(2027, 12, 24), D(2027, 12, 31)])
        counts = {m: tuple(map(len, w.days(m))) for m in ("2026-11", "2025-11", "2026-07", "2027-12", "2024-02")}
        self.assertEqual(counts, {"2026-11": (19, 4), "2025-11": (18, 5), "2026-07": (22, 4), "2027-12": (21, 4),
                                  "2024-02": (21, 4)})
        self.assertEqual(w.days("2026-11")[0][:6], [1, 2, 3, 4, 5, 8])  # the 1st is a Sunday


class Month(unittest.TestCase):
    def test_only_working_days_count_and_each_day_is_bounded(self):
        # 2026-11 has 19 working days. The 1st (a Sunday) and Thanksgiving are drenched and must not count.
        def rain(_, d):
            return {1: 90.0, 26: 90.0, 2: 40.0, 3: 24.99, 4: 0.01}.get(d, 0.0)

        # 2 November: mean 0, so 5 below. 3 November: mean 6, so none. All other days: mean 5, just none.
        low = lambda _, d: {2: -4.0, 3: 2.0}.get(d, 3.0)
        high = lambda _, d: {2: 4.0, 3: 10.0}.get(d, 7.0)
        wet, cold, lacks = w.sums(files("2026-11", rain, low, high), "2026-11")
        self.assertEqual((set(wet.values()), set(cold.values()), lacks), ({2500 + 2499 + 1}, {1000}, 0))

    def test_a_preliminary_month_that_ends_early_grows_in_proportion(self):
        full = files("2026-07", lambda *_: 2.0, lambda *_: 1.0, lambda *_: 3.0)
        part = files("2026-07", lambda *_: 2.0, lambda *_: 1.0, lambda *_: 3.0, held=26)
        (rain, cold, none), (some, colder, lacks) = w.sums(full, "2026-07"), w.sums(part, "2026-07")
        self.assertEqual((none, lacks, rain, cold), (0, 5, some, colder))
        self.assertEqual((rain["State 00"], cold["State 00"]), (22 * 200, 22 * 600))
        named = [{"name": "prcp-202607-ste-scaled.csv"}] * 3
        with self.assertRaisesRegex(ValueError, "final file lacks 5 days"):
            w.row("2026-07", named, part)
        self.assertEqual(w.row("2026-07", [{"name": "prcp-202607-ste-prelim.csv"}] * 3, part)["lacks_days"], 5)
        with self.assertRaisesRegex(ValueError, "lack 8 days"):
            w.sums(files("2026-07", lambda *_: 2.0, lambda *_: 1.0, lambda *_: 3.0, held=23), "2026-07")

    def test_a_file_that_is_not_what_it_should_be_is_refused(self):
        good = file("prcp", "2026-02", lambda *_: 1.25)
        self.assertEqual(w.cells(good, "prcp", "2026-02")[1], 0)
        lines = good.decode().splitlines(keepends=True)
        for wrong, why in (
            ("".join(lines[1:]), "47 states"),
            ("".join(lines + lines[:1]), "there twice"),
            (good.decode().replace("PRCP", "TMIN", 1), "unexpected row"),
            (good.decode().replace("1.25", "-999.99", 1), "lacks a day in between"),
            (good.decode().replace("1.25", "1.255", 1), "more than two decimals"),
            (good.decode().replace("-999.99", "1.25", 1), "there twice or lacks"),  # a 29 February in 2026
        ):
            with self.subTest(why), self.assertRaisesRegex(ValueError, why):
                w.cells(wrong.encode(), "prcp", "2026-02")
        with self.assertRaisesRegex(ValueError, "unexpected row"):
            w.cells(good, "prcp", "2026-03")
        other = file("tmin", "2026-02", lambda *_: 1.0, names=NAMES[:-1] + ["Elsewhere"])
        with self.assertRaisesRegex(ValueError, "differ in their states"):
            w.sums([good, other, file("tmax", "2026-02", lambda *_: 1.0)], "2026-02")


class Table(unittest.TestCase):
    def test_the_table_is_whole_and_names_each_file(self):
        rows = w.read()
        self.assertGreaterEqual(len(rows), 275)
        self.assertEqual(w.encode(list(rows.values())), w.TABLE.read_text())
        for month, r in rows.items():
            self.assertEqual((len(r["rain"]), len(r["cold"]), len(r["files"])), (48, 48, 3), month)
            work = len(w.days(month)[0])
            self.assertTrue(all(0 <= v <= work * w.MOST_RAIN for v in r["rain"].values()), month)
            for element, f in zip(w.ELEMENTS, r["files"]):
                self.assertEqual(f["name"], f"{element}-{month.replace('-', '')}-ste-{r['status']}.csv")
                self.assertRegex(f["sha256"], r"^[0-9a-f]{64}$")
        # What everyone knows: Texas froze in February 2021, and May 2015 was its wettest month on record.
        cold = {m: r["cold"]["Texas"] for m, r in rows.items() if m.endswith("-02")}
        rain = {m: r["rain"]["Texas"] for m, r in rows.items()}
        self.assertEqual((max(cold, key=cold.get), max(rain, key=rain.get)), ("2021-02", "2015-05"))

    def test_a_gap_or_a_repeated_month_is_refused(self):
        lines = w.TABLE.read_text().splitlines(keepends=True)
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "t.jsonl"
            for wrong in (lines[:5] + lines[6:], lines[:5] + lines[4:], lines[1:]):
                path.write_text("".join(wrong))
                with self.assertRaises(ValueError):
                    w.read(path)


class Fetch(unittest.TestCase):
    def test_only_what_noaa_changed_is_loaded_and_scaled_replaces_preliminary(self):
        """Two months against a made-up bucket: first a preliminary one, then its final files."""
        store, asked = {}, []

        def put(month, kind, wet, when, held=31):
            for e, raw in zip(w.ELEMENTS, files(month, lambda *_: wet, lambda *_: 1.0, lambda *_: 3.0, held)):
                store[f"{w.FOLDER}/{month[:4]}/{e}-{month.replace('-', '')}-ste-{kind}.csv"] = (raw, when)

        def get(url):
            asked.append(url)
            if "?list-type" in url:
                year = url.split("/averages/")[1][:4]
                return ("<IsTruncated>false</IsTruncated>" + "".join(
                    f"<Key>{k}</Key><LastModified>{when}</LastModified>" for k, (_, when) in store.items()
                    if f"/{year}/" in k)).encode()
            return store[url.removeprefix(w.URL)][0]

        with tempfile.TemporaryDirectory() as tmp:
            table = Path(tmp) / "table.jsonl"
            here = {"get": get, "read": functools.partial(w.read, table), "STORE": Path(tmp) / "objects"}
            with mock.patch.multiple(w, TABLE=table, FIRST=2026, **here):
                put("2026-01", "scaled", 1.0, "t1")
                put("2026-02", "prelim", 2.0, "t2", held=26)
                put("2026-03", "prelim", 3.0, "t3", held=9)  # still running
                rows, loaded = w.fetch(D(2026, 3, 12))
                table.write_text(w.encode(rows))
                self.assertEqual((loaded, [(r["month"], r["status"], r["lacks_days"]) for r in rows]),
                                 (6, [("2026-01", "scaled", 0), ("2026-02", "prelim", 2)]))
                asked.clear()
                self.assertEqual(w.fetch(D(2026, 3, 13))[1], 0)
                self.assertEqual(len(asked), 1)  # the listing alone
                put("2026-02", "scaled", 2.5, "t4")
                rows, loaded = w.fetch(D(2026, 3, 30))
                self.assertEqual((loaded, rows[1]["status"], rows[1]["rain"]["State 07"]), (3, "scaled", 20 * 250))
                self.assertEqual(rows[0], json.loads(table.read_text().splitlines()[1]))
                table.write_text(w.encode(rows))
                w.main(["check"])
                victim = next((Path(tmp) / "objects").rglob("tmin-202602-ste-scaled.csv"))
                victim.write_bytes(victim.read_bytes().replace(b"1.00", b"1.01", 1))
                with self.assertRaisesRegex(ValueError, "other bytes"):
                    w.main(["check"])


if __name__ == "__main__":
    unittest.main()
