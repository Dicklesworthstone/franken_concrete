#!/usr/bin/env python3
"""ship_stays.py on made-up days: what it keeps of a ship, what it drops, and what it says of a broken file."""

import datetime
import hashlib
import io
from pathlib import Path
import shutil
import sys
import tempfile
import unittest
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ship_stays as ss

DAY = datetime.date(2023, 1, 2)
DOCK = (30.0, -90.0)


def report(ship, clock, lat, lon, speed="0.0", heading="90.0", kind="70", draft="10.5", length="190"):
    return ",".join([ship, f"2023-01-02T{clock}:00", str(lat), str(lon), speed, "0.0", heading, "SHIP", "IMO1", "CALL",
                     kind, "5", length, "32", draft, "70", "A"])


def archive(rows, how=zipfile.ZIP_DEFLATED):
    held = io.BytesIO()
    with zipfile.ZipFile(held, "w", how) as z:
        z.writestr("AIS.csv", "\n".join([ss.HEAD.decode(), *rows]) + "\n")
    return held.getvalue()


def hours(ship, first, last, lat, lon, **more):
    """A report every half hour."""
    return [report(ship, f"{m // 60:02}:{m % 60:02}", lat, lon, **more) for m in range(first * 60, last * 60 + 1, 30)]


class Lines(unittest.TestCase):
    def test_the_heading_is_the_most_frequent_one_also_around_north(self):
        self.assertEqual(ss.facing([359.0, 1.0, 2.0, 181.0]), 1)
        self.assertEqual(ss.facing([355.0, 356.0, 357.0]), 356)
        self.assertEqual(ss.facing([90.0, 92.0, 270.0]), 91)
        self.assertIsNone(ss.facing([]))

    def test_an_archive_is_read_as_it_comes_and_its_digest_is_that_of_all_its_bytes(self):
        whole = archive(hours("1", 0, 23, *DOCK) * 50)
        digest = hashlib.sha256()
        parts = list(ss.unpacked(io.BytesIO(whole), digest))
        self.assertEqual(parts[-1], (len(whole), b""))
        self.assertEqual(digest.hexdigest(), hashlib.sha256(whole).hexdigest())
        with zipfile.ZipFile(io.BytesIO(whole)) as z:
            self.assertEqual(b"".join(text for _, text in parts), z.read("AIS.csv"))

    def test_a_broken_archive_or_another_kind_of_file_is_refused(self):
        whole = archive(hours("1", 0, 23, *DOCK) * 50)
        for data in (whole[:len(whole) // 2], b"<html>not found</html>", archive(["x"], zipfile.ZIP_STORED), b""):
            with self.assertRaises(ValueError):
                list(ss.unpacked(io.BytesIO(data), hashlib.sha256()))


@unittest.skipIf(shutil.which("rg") is None, "ripgrep is not here")
class Days(unittest.TestCase):
    def day(self, rows):
        with tempfile.TemporaryDirectory() as folder:
            out = Path(folder) / "day.csv"
            told = ss.read(DAY, io.BytesIO(archive(rows)), out, ss.cells([DOCK]))
            kept = [dict(zip(ss.FIELDS, line.split(","))) for line in out.read_text(encoding="utf-8").splitlines()[1:]]
        self.assertEqual(told[2:], (len(rows) + 1, len(kept)))
        return kept

    def test_a_ship_that_moves_on_has_a_line_for_each_place(self):
        # 0.002 degrees of latitude are 222 m, and 0.0005 are 56 m, which is still the same place.
        kept = self.day(hours("1", 2, 6, 30.0, -90.0) + hours("1", 7, 9, 30.0005, -90.0)
                        + hours("1", 10, 20, 30.0025, -90.0, draft="6.1"))
        self.assertEqual([(k["first"], k["last"], k["went"]) for k in kept],
                         [("120", "540", "10.5"), ("600", "1200", "6.1")])
        self.assertEqual([k["heading"] for k in kept], ["90", "90"])

    def test_a_short_stop_counts_only_where_the_day_begins_or_ends(self):
        # The day before or after may have the rest of it.
        kept = self.day(hours("1", 0, 0, *DOCK) + hours("2", 12, 12, *DOCK) + [report("3", "23:40", *DOCK)])
        self.assertEqual([k["ship"] for k in kept], ["1", "3"])

    def test_only_cargo_ships_that_lie_still_are_kept_and_tugs_near_a_dock_for_cement(self):
        far = (31.0, -90.0)
        kept = self.day(hours("1", 2, 6, *far) + hours("2", 2, 6, *DOCK, speed="0.6")
                        + hours("3", 2, 6, *DOCK, kind="80") + hours("4", 2, 6, *DOCK, kind="31")
                        + hours("5", 2, 6, *far, kind="31")
                        + hours("6", 2, 6, *DOCK, heading="511.0", draft="", speed="0.5"))
        self.assertEqual([k["ship"] for k in kept], ["1", "4", "6"])
        self.assertEqual([(k["heading"], k["came"]) for k in kept], [("90", "10.5"), ("90", "10.5"), ("", "")])

    def test_one_report_in_five_minutes_is_enough_and_a_draught_of_nothing_is_none(self):
        rows = [report("1", f"02:{m:02}", *DOCK, draft="0.0") for m in range(60)] + hours("1", 3, 4, *DOCK, draft="9.9")
        line, = self.day(rows)
        self.assertEqual((line["reports"], line["gap"], line["came"], line["went"]), ("15", "30", "9.9", "9.9"))

    def test_a_file_with_other_columns_is_refused(self):
        held = io.BytesIO()
        with zipfile.ZipFile(held, "w", zipfile.ZIP_DEFLATED) as z:
            z.writestr("AIS.csv", "mmsi,base_date_time,longitude,latitude\n" + "1,2,3,4\n" * 40)
        with tempfile.TemporaryDirectory() as folder, self.assertRaises(ValueError):
            ss.read(DAY, io.BytesIO(held.getvalue()), Path(folder) / "day.csv", {})


if __name__ == "__main__":
    unittest.main()
