#!/usr/bin/env python3
"""Tests of the terminal table (GATE-TWIN-TERM-01, FX-TWIN-TERM-01; plan §44.17).

Cells are traced to raw source lines read here without the tool's own reader, and the planted mistakes are put into a
copy of the extracts, so that the whole build runs on them.
"""

import csv
import importlib.util
import itertools
import json
from pathlib import Path
import re
import shutil
import tempfile
import unittest
import zipfile

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("terminal_table", HERE / "terminal_table.py")
tt = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tt)

TABLE = json.loads(tt.TABLE.read_text(encoding="utf-8"))
ROWS = {s["entry"]: r for r in TABLE["terminals"] for s in r["sources"]}
OUT = {r["source"]["entry"]: r for r in TABLE["left_out"]}


def raw(name):
    """{line number in EPA's file: fields} of an extract."""
    lines = (tt.EXTRACT / name).read_text(encoding="utf-8").split("\n")[1:-1]
    return {n: next(csv.reader([line])) for n, line in (x.split("\t", 1) for x in lines)}


class Copy:
    """A copy of the extracts that a test may spoil."""

    def __enter__(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="fconc-terminals-")
        self.folder = Path(self.temporary.name)
        for name in TABLE["extracts"]:
            shutil.copy(tt.EXTRACT / name, self.folder / name)
        return self

    def __exit__(self, *_):
        self.temporary.cleanup()

    def add(self, name, number, cells):
        with open(self.folder / name, "r+", encoding="utf-8", newline="") as f:
            heads = next(csv.reader([f.readline()]))
            f.seek(0, 2)
            f.write(f"{number}\t" + ",".join(f'"{cells.get(h, "")}"' for h in heads) + "\n")

    def site(self, registry, name, address, town="PIERRE", state="SD", at=("", ""), program=()):
        """Plant one EPA site: a facility line, and for each (status, date) a program and an interest line."""
        number = 990_000 + 10 * int(registry)
        self.add("frs_terminal_facility.csv", number, {
            "REGISTRY_ID": registry, "PRIMARY_NAME": name, "LOCATION_ADDRESS": address, "CITY_NAME": town,
            "STATE_CODE": state, "LATITUDE83": at[0], "LONGITUDE83": at[1]})
        for i, (status, date) in enumerate(program):
            cells = {"PGM_SYS_ACRNM": "TEST", "PGM_SYS_ID": f"{registry}-{i}", "REGISTRY_ID": registry,
                     "PRIMARY_NAME": name, "ACTIVE_STATUS": status, "LAST_REPORTED_DATE": date}
            self.add("frs_terminal_program.csv", number + i, cells)
            self.add("frs_terminal_interest.csv", number + i, cells)


class Rebuild(unittest.TestCase):
    def test_the_table_is_what_the_archived_files_give_byte_for_byte(self):
        self.assertEqual(tt.encode(tt.build()), tt.TABLE.read_bytes())

    def test_every_candidate_is_in_the_table_or_left_out_with_a_reason_and_never_both(self):
        epa = {fields[1] for fields in raw("frs_terminal_facility.csv").values()}
        listed = json.loads((tt.EXTRACT / "tdot_cement_sources.json").read_text(encoding="utf-8"))["features"]
        tdot = {f["attributes"]["PRODUCER_SUPPLIER_CODE"] for f in listed
                if f["attributes"]["PLANT_TYPE_CODE"] == "CMNT" and f["attributes"]["STATUS"] == "Active"}
        self.assertEqual(set(ROWS) | set(OUT), epa | tdot)
        self.assertEqual(set(ROWS) & set(OUT), set())
        self.assertEqual(sum(len(r["sources"]) for r in TABLE["terminals"]), len(ROWS))
        self.assertTrue(all(r["reason"] for r in OUT.values()))

    def test_every_state_is_incomplete_and_one_without_rows_has_no_count(self):
        states = {s["state"]: s for s in TABLE["states"]}
        self.assertEqual(len(states), 51)
        self.assertEqual({s["coverage"] for s in states.values()}, {"Incomplete"})
        self.assertTrue(all(s["own_list"]["why_not"] for s in states.values() if s["state"] != "TN"))
        empty = {s for s, x in states.items() if x["found"] is None}
        self.assertEqual(empty, set(states) - {r["state"] for r in TABLE["terminals"]})
        self.assertIn("AK", empty)
        counts = [int(n) for x in states.values() for n in (x["found"] or {}).values()]
        self.assertEqual(sum(counts), len(TABLE["terminals"]))

    def test_the_facility_extract_is_the_original_file_line_for_line(self):
        if not tt.plants.SITES_ZIP.exists():
            self.skipTest("the object store does not hold EPA's file")
        text = (tt.EXTRACT / "frs_terminal_facility.csv").read_text(encoding="utf-8")
        want = dict(x.split("\t", 1) for x in text.split("\n")[1:-1])
        self.assertGreater(len(want), 200)
        read = 0
        with zipfile.ZipFile(tt.plants.SITES_ZIP) as z, z.open(tt.FACILITY) as f:
            for number, copied in sorted((int(n), line) for n, line in want.items()):
                line = next(itertools.islice(f, number - read - 1, None))
                read = number
                self.assertEqual(line.decode("latin-1").rstrip("\r\n"), copied.rstrip("\r"))


class Trace(unittest.TestCase):
    """Every cell is in the source row that it names."""

    def test_place_and_position_come_from_a_cited_row(self):
        lines = raw("frs_terminal_facility.csv")
        for r in TABLE["terminals"]:
            cited = [(s["entry"], lines[s["row"]]) for s in r["sources"] if s["list"] == "EPA-01"]
            if not cited:
                continue
            with self.subTest(r["id"]):
                self.assertTrue(all(entry == line[1] for entry, line in cited))
                self.assertIn([r["address"], r["town"], r["state"]], [[c[3], c[5], c[8]] for _, c in cited])
                if r["latitude"]:
                    self.assertIn([r["latitude"], r["longitude"]], [c[26:28] for _, c in cited])

    def test_names_dates_and_closures_come_from_epas_program_lines(self):
        programs, interests = raw("frs_terminal_program.csv"), raw("frs_terminal_interest.csv")
        named = {(f[2], f"{f[0]}:{f[1]}", f[3].replace("\u00ef\u00bf\u00bd", "-")) for f in programs.values()}
        for r in TABLE["terminals"]:
            ids = [s["entry"] for s in r["sources"]]
            with self.subTest(r["id"]):
                for n in r["names"]:
                    if n["record"] not in ("registry", "DOT-TN"):
                        self.assertTrue(any((i, n["record"], n["name"]) in named for i in ids), n)
                if r["status"] == "closed" and " row " in r["status_from"]:
                    line = interests[re.search(r"row (\d+)", r["status_from"])[1]]
                    self.assertIn(line[0], ids)
                    self.assertTrue(line[13].startswith("PERMANENTLY"))

    def test_no_line_with_a_persons_name_was_copied(self):
        self.assertFalse([f[3] for f in raw("frs_terminal_program.csv").values() if "C/O" in f[3]])


class Judgement(unittest.TestCase):
    def test_lookalikes_are_left_out(self):
        """A drinks distributor, a petroleum terminal in a township, bitumen, a power station and a plant."""
        for entry, why in (("110006289890", "dealer"), ("110071448858", "Township"), ("110070507960", "bitumen"),
                           ("110000601377", "power station"), ("110064023667", "at the plant 0801287")):
            self.assertIn(why, OUT[entry]["reason"])

    def test_three_rivals_within_two_hundred_metres_stay_three_terminals(self):
        ids = "110005070001", "110061550076", "110072349030"  # 9600, 9550 and 9500 Clinton Drive, Houston
        self.assertEqual(len({ROWS[i]["id"] for i in ids}), 3)

    def test_two_names_on_one_street_address_are_one_terminal(self):
        self.assertEqual(ROWS["110071134296"]["id"], ROWS["110071687504"]["id"])  # Lehigh, then Nevada Cement
        self.assertNotEqual(ROWS["59900353"]["id"], ROWS["110001857642"]["id"])  # two terminals in Memphis

    def test_a_point_on_the_wrong_island_is_withheld(self):
        hilo = ROWS["110046210480"]
        self.assertIsNone(hilo["latitude"])
        self.assertIn("no town to check it against", hilo["position"])

    def test_every_plant_on_tennessees_list_is_a_plant_of_the_twin_in_that_state(self):
        mills = {m["msha_id"]: m for m in json.loads(tt.plants.TABLE.read_text(encoding="utf-8"))["plants"]}
        made = [r for r in OUT.values() if r["source"]["list"] == "DOT-TN"]
        self.assertGreater(len(made), 20)
        for r in made:
            self.assertEqual(mills[r["reason"].removeprefix("the plant ")]["state"], r["state"], r)


class Planted(unittest.TestCase):
    """FX-TWIN-TERM-01: ten sites planted in a copy of the extracts, which is then built whole."""

    @classmethod
    def setUpClass(cls):
        name, shut, runs = "EXAMPLE CEMENT TERMINAL", "PERMANENTLY CLOSED", "OPERATING"
        with Copy() as c:
            with open(c.folder / "frs_terminal_towns.csv", "a", encoding="utf-8") as f:
                f.write('"SD","PIERRE",900,44.36800,-100.35100\n')
            c.site("101", "AMRIZE CEMENT TERMINAL", "2942 US HWY 61", "BLOOMSDALE", "MO", ("38.0989", "-90.2706"))
            c.site("102", "LAFARGE EXAMPLE TERMINAL", "77 RIVER ROAD")
            c.site("103", "QUIKRETE CEMENT TERMINAL", "77 RIVER RD.")
            c.site("104", "QUIKRETE CEMENT TERMINAL", "78 RIVER RD.")
            c.site("105", name, "1 QUAY ST", program=[(runs, "01-MAY-14"), (shut, "02-JUN-20")])
            c.site("106", name, "2 QUAY ST", program=[(shut, "01-MAY-14"), (runs, "02-JUN-20")])
            c.site("107", name, "3 QUAY ST", program=[("TERMINATED", "02-JUN-20")])
            c.site("108", name, "4 QUAY ST", at=("44.37", "-100.35"))
            c.site("109", name, "5 QUAY ST", at=("45.37", "-100.35"))
            c.site("110", "EXAMPLE FLY ASH AND CEMENT TERMINAL", "6 QUAY ST")
            table = tt.build(c.folder)
        cls.rows = {s["entry"]: r for r in table["terminals"] for s in r["sources"]}
        cls.out = {r["source"]["entry"]: r["reason"] for r in table["left_out"]}
        cls.states = {s["state"]: s for s in table["states"]}

    def test_a_plant_listed_as_a_supplier_is_no_terminal(self):
        self.assertNotIn("101", self.rows)
        self.assertEqual(self.out["101"], "at the plant 2300284, Amrize Ste Genevieve Plant")

    def test_one_place_under_two_company_names_is_one_row_with_two_sources(self):
        self.assertEqual(self.rows["102"]["id"], self.rows["103"]["id"])
        self.assertEqual([s["joined"] for s in self.rows["102"]["sources"]], [None, "the same street address"])
        self.assertNotEqual(self.rows["103"]["id"], self.rows["104"]["id"])

    def test_a_shut_site_is_closed_until_a_newer_record_says_it_runs(self):
        """The entry that was withdrawn. An ended permit is not a shut site."""
        self.assertEqual([self.rows[i]["status"] for i in ("105", "106", "107")], ["closed", "reported", "reported"])
        self.assertIn("2020-06-02", self.rows["105"]["status_from"])

    def test_a_far_point_is_withheld_and_a_near_point_is_kept(self):
        self.assertEqual([self.rows[i]["latitude"] for i in ("108", "109")], ["44.37", None])
        self.assertIn("km from its other sites in this town", self.rows["109"]["position"])

    def test_another_product_is_left_out_and_the_state_counts_what_was_found(self):
        self.assertEqual(self.out["110"], "fly ash")
        self.assertEqual(self.states["SD"]["found"], {"reported": "6", "closed": "1"})


class Refused(unittest.TestCase):
    def test_a_source_whose_terms_do_not_allow_it_stops_the_build(self):
        registry = tt.REGISTRY.read_text(encoding="utf-8")
        tt.publishable(registry)
        head, row = registry.split('source_id = "DOT-TN"')
        for spoiled in (head + 'source_id = "DOT-TN"' + row.replace("GrantedWithObligation", "Unknown"),
                        head + 'source_id = "DOT-XX"' + row):
            with self.assertRaisesRegex(tt.Refusal, "DOT-TN has no publish_produced_work"):
                tt.publishable(spoiled)

    def test_swapped_coordinates_are_refused(self):
        with Copy() as c:
            c.site("101", "EXAMPLE CEMENT TERMINAL", "1 QUAY ST", at=("-100.35", "44.37"))
            with self.assertRaisesRegex(tt.Refusal, "are the two swapped"):
                tt.build(c.folder)

    def test_a_changed_tennessee_list_is_refused(self):
        with Copy() as c:
            path = c.folder / "tdot_cement_sources.json"
            path.write_text(path.read_text(encoding="utf-8").replace("Hollingshead", "Hollinghead"), encoding="utf-8")
            with self.assertRaisesRegex(tt.Refusal, "is not the file that was read"):
                tt.build(c.folder)


if __name__ == "__main__":
    unittest.main()
