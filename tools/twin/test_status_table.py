#!/usr/bin/env python3
"""Tests of the twelve instruments behind `fconc reg status` (plan §23, GATE-REG-01 and -02).

The registry was written from the documents, so each quote is held to its document where that is on this machine. The
plan's twelve cases were typed by hand from the documents and not taken from the program. Six of the conditions are in
the older registry of rules too, which was judged by the yearly editions of the Code; both must give the same days.
"""

import copy
import datetime
import hashlib
import html
import importlib.util
import json
from pathlib import Path
import random
import re
import shutil
import subprocess
import tomllib
import unittest

HERE = Path(__file__).resolve().parent


def tool(name):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


st, rt = tool("status_table"), tool("rules_table")
REGISTRY, OTHER = (tomllib.loads(path.read_text(encoding="utf-8")) for path in (st.REGISTRY, st.OTHER))
TABLE = st.build()
CASES = json.loads((st.ROOT / "fixtures/regulatory/status_cases.json").read_text(encoding="utf-8"))
# The documents name people to ask, so they are not in the repository; the bulletin and two old editions are.
PAPERS = Path.home() / ".local/share/franken_concrete/papers"
BULLETIN = "archive/regulatory/2026-12-02/IRS-IRB-2026-36/*/2026-36_IRB.html"
# A condition here and the rule in the older registry that has the same days.
SAME = {"msha-2024": "msha-silica-2024", "msha-1973": "msha-silica-1973", "osha-2016": "osha-silica-2016",
        "osha-1971": "osha-silica-1971", "ghgrp-h": "ghgrp-cement", "collected-tires": "nhsm-tires-2011"}
LAST = TABLE["checked"]


def stored(name):
    """The bytes of a document, or None if they are not on this machine."""
    if name == "IRB-2026-36":
        [path] = st.ROOT.glob(BULLETIN)
        return path.read_bytes()
    if name.startswith("CFR-1997-"):
        _, year, section = name.split("-", 2)
        return rt.editions()[f"{section}-{year}"]
    paths = [path for folder in ("instruments", "federal-register") for path in (PAPERS / folder).glob(f"{name}.*")]
    return paths[0].read_bytes() if paths else None


def words(data):
    """The words of a document, without tags and page marks, with single spaces; None if a PDF cannot be read here."""
    if data.startswith(b"%PDF"):
        if not shutil.which("pdftotext"):
            return None
        data = subprocess.run(["pdftotext", "-", "-"], input=data, capture_output=True, check=True).stdout
    text = data.decode("utf-8", "replace").replace("\0", "")
    text = html.unescape(re.sub(r"</?[A-Za-z!?][^>]*>", "", text))
    return re.sub(r"\s+", " ", re.sub(r"\[\[Page \d+\]\]", " ", text))


def quotes(table):
    """(document, quote) of every fact of a table."""
    rows = [fact for one in table["instruments"] for key in ("stages", "changes") for fact in one[key]]
    rows += [fact for one in table["conditions"] for fact in one["facts"]] + table["pending"]
    return [(row["doc"], row["quote"]) for row in rows if row.get("doc")]


def days(count, seed):
    """Days between the table's first and ten years later, half of them days that the table names."""
    draw = random.Random(seed)
    named = sorted(set(re.findall(r'"(20\d\d-\d\d-\d\d)"', json.dumps(TABLE))))
    first = datetime.date.fromisoformat(TABLE["first"])
    for _ in range(count):
        other = (first + datetime.timedelta(draw.randrange(10_500))).isoformat()
        yield max(draw.choice([draw.choice(named), other]), TABLE["first"])


class AgainstTheDocuments(unittest.TestCase):
    def test_every_quote_stands_in_its_document(self):
        documents = {row["id"]: row for row in TABLE["documents"]}
        texts, absent = {}, []
        for name, row in documents.items():
            data = stored(name)
            if data is None:
                absent.append(name)
                continue
            self.assertEqual(hashlib.sha256(data).hexdigest(), row["sha256"], name)
            texts[name] = words(data)
        self.assertLessEqual({"IRB-2026-36", "CFR-1997-29-1910.1000", "CFR-1997-30-56.5001"}, set(texts))
        found = 0
        for name, quote in quotes(TABLE):
            if texts.get(name):
                self.assertIn(re.sub(r"\s+", " ", quote), texts[name], name)
                found += 1
        self.assertGreaterEqual(found, 3)
        if absent:
            self.skipTest(f"{found} quotes stand; {len(absent)} documents are not in {PAPERS}")
        self.assertGreaterEqual(found, 60)

    def test_what_is_known_on_another_day_than_a_document_was_printed(self):
        """A court's order is told by MSHA's later notice, and two rules are quoted from a later edition of the Code."""
        printed = {row["id"]: row["printed"] for row in TABLE["documents"]}
        rows = [(one["id"], fact) for one in TABLE["instruments"] for key in ("stages", "changes") for fact in one[key]]
        rows += [(one["id"], fact) for one in TABLE["conditions"] for fact in one["facts"]]
        early = {(name, fact["doc"]) for name, fact in rows if fact.get("doc") and fact["known"] < printed[fact["doc"]]}
        order = {(name, "2026-06584") for name in ("mine-silica-2024", "msha-2024", "msha-1973")}
        self.assertEqual(early - order, {("highway-products", "CFR-2025-23-635.410"),
                                         ("subpart-rr", "CFR-2024-40-98.440")})
        self.assertLessEqual(order, early)
        # The agenda has no day of its own: `printed` is the day it was read, and the plan knew it a month before.
        early = {row["doc"] for row in TABLE["pending"] if row["known"] < printed[row["doc"]]}
        self.assertEqual(early, {"RIN-2060-AV00"})

    def test_nobody_is_named(self):
        for path in (st.REGISTRY, st.TABLE, st.ANSWERS):
            found = re.findall(r"[\w.-]+@[\w.-]+\.\w+|\(\d{3}\) ?\d{3}-\d{4}|\b\d{3}-\d{3}-\d{4}\b", path.read_text())
            self.assertEqual(found, [])


class Answers(unittest.TestCase):
    def test_the_twelve_cases_are_as_the_documents_have_them(self):
        self.assertEqual([case["case"] for case in CASES["cases"]], [f"S{n}" for n in range(1, 13)])
        compared = 0
        for r, record in enumerate(CASES["record"]):
            for v, valid in enumerate(CASES["valid"]):
                rows = st.answer(TABLE, valid, record)["instruments"]
                for case, row in zip(CASES["cases"], rows, strict=True):
                    found = (row["id"], row["stage"], [kind for kind, _ in row["modifiers"]],
                             {duty["id"]: duty["reason"] or duty["binds"] for duty in row["duties"]})
                    wanted = (case["id"], case["stage"][r][v], case["modifiers"][r][v],
                              {name: cells[r][v] for name, cells in case["binds"].items()})
                    self.assertEqual(found, wanted, f"{valid}, known on {record}")
                    compared += 1
        self.assertEqual(compared, 72)

    def test_nothing_that_is_pending_binds(self):
        without = TABLE | {"pending": []}
        watched = 0
        for valid, record in zip(days(300, 1), days(300, 2)):
            record = min(record, LAST)
            for one, other in zip(*(st.answer(table, valid, record)["instruments"] for table in (TABLE, without))):
                self.assertEqual(one["stage"], other["stage"])
                for duty, alone in zip(one["duties"], other["duties"], strict=True):
                    watched += len(duty["watch"])
                    self.assertEqual(duty | {"watch": []}, alone, (valid, record))
        self.assertGreater(watched, 100)

    def test_an_answer_rests_on_nothing_that_came_out_later(self):
        for valid, record in zip(days(200, 3), days(200, 4)):
            record = min(record, LAST)
            then = copy.deepcopy(TABLE)
            for one in then["instruments"]:
                for key in ("stages", "changes"):
                    one[key] = [fact for fact in one[key] if fact["known"] <= record]
            for one in then["conditions"]:
                one["facts"] = [fact for fact in one["facts"] if fact["known"] <= record]
            then["pending"] = [row | {"closed": None if (row["closed"] or "") > record else row["closed"]}
                               for row in then["pending"] if row["known"] <= record]
            self.assertEqual(st.answer(then, valid, record), st.answer(TABLE, valid, record), (valid, record))

    def test_the_older_registry_has_the_same_days(self):
        rules = {row["id"]: row for row in json.loads(rt.TABLE.read_text(encoding="utf-8"))["rules"]}
        conditions = {row["id"]: row for row in TABLE["conditions"]}
        values = set()
        for valid, record in zip(days(400, 5), days(400, 6)):
            record = min(record, LAST)
            for name, rule in SAME.items():
                known = [fact for fact in conditions[name]["facts"] if fact["known"] <= record]
                if known:
                    value = st.holds(conditions[name], valid, record)[0]
                    self.assertEqual(value == "Yes", rt.binds(rules[rule], valid, valid, record), (name, valid, record))
                    values.add((name, value))
        self.assertEqual(values, {(name, value) for name in SAME for value in ("Yes", "No")})


class Form(unittest.TestCase):
    def test_the_files_are_what_the_registry_gives(self):
        self.assertEqual(json.loads(st.TABLE.read_text(encoding="utf-8")), TABLE)
        self.assertEqual(json.loads(st.ANSWERS.read_text(encoding="utf-8")), json.loads(json.dumps(st.answers(TABLE))))

    def test_a_registry_that_says_too_little_is_refused(self):
        def row(kind, name):
            return lambda registry: next(row for row in registry[kind] if row.get("id", row.get("doc")) == name)

        silica, limit = row("instrument", "mine-silica-2024"), row("condition", "msha-2024")
        reports, storage = row("pending", "2025-17923"), row("condition", "subpart-rr")
        for change, said in [
            (lambda r: silica(r)["stage"][0].pop("quote"), "mine-silica-2024"),
            (lambda r: silica(r)["stage"][0].update(doc="2024-99999"), "mine-silica-2024"),
            (lambda r: silica(r)["stage"][0].update(stage="Alive"), "is no stage"),
            (lambda r: silica(r)["stage"][0].update({"from": "2026-04-31"}), "mine-silica-2024"),
            (lambda r: silica(r)["stage"].reverse(), "mine-silica-2024"),
            (lambda r: silica(r)["change"][0].update(kind="Delay"), "no such kind of change"),
            (lambda r: silica(r)["change"][0].update(until="2025-04-11"), "over before it begins"),
            (lambda r: silica(r)["change"][0].update(unverified=True), "both unverified and quoted"),
            (lambda r: silica(r)["duty"][0]["path"][0].update(needs=[]), "rests on nothing"),
            (lambda r: silica(r)["duty"][0]["path"][0].update(needs=["msha-2025"]), "rests on nothing"),
            (lambda r: silica(r).update(note="see above"), "mine-silica-2024"),
            (lambda r: limit(r)["fact"][0].update(met_until="2030-01-01"), "says one thing, not 2"),
            (lambda r: limit(r)["fact"].reverse(), "msha-2024"),
            (lambda r: storage(r)["fact"][0].update(met_until=storage(r)["fact"][0].pop("met_from")),
             "nothing says since when"),
            (lambda r: reports(r).update(stage="Final"), "not announced or proposed"),
            (lambda r: reports(r).update(ends=[], rewrites=[]), "about nothing here"),
            (lambda r: reports(r).update(closed="2025-01-01", closed_by="2024-31350"), "closed before it was made"),
            (lambda r: r["condition"].append({"id": "spare", "what": "-", "fact": [{"known": LAST, "absent": "-"}]}),
             "conditions that no path needs"),
            (lambda r: r["document"].append(r["document"][0] | {"id": "2020-00001"}), "documents that nothing cites"),
            (lambda r: r["document"].append(r["document"][0]), "is there twice"),
        ]:
            spoiled = copy.deepcopy(REGISTRY)
            change(spoiled)
            with self.assertRaises(st.Refusal, msg=said) as refusal:
                st.checked(spoiled, copy.deepcopy(OTHER))
            self.assertIn(said, str(refusal.exception))


if __name__ == "__main__":
    unittest.main()
