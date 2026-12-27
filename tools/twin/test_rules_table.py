#!/usr/bin/env python3
"""Tests of the registry of federal rules (plan §44.44).

The registry was written from the Federal Register. Its judge is the Code of Federal Regulations as it stood in each
year: every wording of the registry must stand in the yearly editions in which it should, in no other, and so must every
day on which something had to be met. The quotes are held against the documents where those are on this machine.
"""

import copy
import datetime
import hashlib
import html
import importlib.util
import json
from pathlib import Path
import re
import tomllib
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("rules_table", HERE / "rules_table.py")
rt = importlib.util.module_from_spec(spec)
spec.loader.exec_module(rt)

REGISTRY = tomllib.loads(rt.REGISTRY.read_text(encoding="utf-8"))
TABLE = json.loads(rt.TABLE.read_text(encoding="utf-8"))
# The documents themselves name people to ask, so they are not in the repository.
PAPERS = Path.home() / ".local/share/franken_concrete/papers/federal-register"
# The sections in which a rule's days stand.
DAYS_IN = {"40-63.1343": ("40-63.1351", "40-63.1343"), "29-1910.1053": ("29-1910.1053",), "30-60.10": ("30-60.1",)}
# Days that had passed when an edition no longer named them: these limits ended in 2010 for kilns begun after May 6,
# 2009, and the Code of 2016 to 2018 says only since when the new ones hold.
PASSED = {(name, "2010-11-09") for name in ("lll-pm-1999", "lll-thc-2006", "lll-hg-2006")}


def plain(data):
    """The words of a page, without its tags and with single spaces."""
    text = data.decode("utf-8", "replace").replace("\0", "")
    return re.sub(r"\s+", " ", html.unescape(re.sub(r"</?[A-Za-z!?][^>]*>", " ", text)))


EDITIONS = {name: plain(data) for name, data in rt.editions().items()}


def years(section):
    """{year: (the day of that edition, its words)}"""
    turned = "10-01" if section.startswith("49") else "07-01"
    found = {name.rsplit("-", 1)[1]: words for name, words in EDITIONS.items() if name.rsplit("-", 1)[0] == section}
    return {year: (f"{year}-{turned}", words) for year, words in found.items()}


def stands(facts, on):
    """Whether a wording is in the Code on a day: the last thing that happened to it by then."""
    events = [(f["code_from"], True) for f in facts if "code_from" in f]
    events += [(f["code_until"], False) for f in facts if "code_until" in f]
    past = sorted(event for event in events if event[0] <= on)
    return bool(past) and past[-1][1]


def texts(registry):
    """(cells, the cells in which the registry and an edition disagree about a wording)"""
    rows = [(rule["id"], rule["section"], rule["print"], rule["fact"])
            for rule in registry["rule"] if "section" in rule]
    rows += [(f"report on {row['year']}", "40-98.3", fact["print"], [fact])
             for row in registry["report"] for fact in row["fact"] if "print" in fact]
    cells, wrong = 0, []
    for name, section, pattern, facts in rows:
        for year, (on, words) in years(section).items():
            cells += 1
            if stands(facts, on) != bool(re.search(pattern, words)):
                wrong.append((name, year))
    return cells, wrong


def spoken(iso):
    return datetime.date.fromisoformat(iso).strftime("%B %d, %Y").replace(" 0", " ")


def dates(registry):
    """(days looked up, those that an edition does not name although the wording stands in it)"""
    cells, wrong = 0, []
    for rule in registry["rule"]:
        sections = DAYS_IN.get(rule.get("section"), ())
        for year, (on, _) in years(rule["section"]).items() if sections else ():
            if not stands(rule["fact"], on):
                continue
            for key in ("met_from", "met_until"):
                last = {(f.get("begun_after"), f.get("begun_upto")): f[key]
                        for f in rule["fact"] if f["known"] <= on and key in f}
                for told in last.values():
                    if told != "never":
                        cells += 1
                        if not any(spoken(told) in EDITIONS[f"{section}-{year}"] for section in sections):
                            wrong.append((rule["id"], told, year))
    return cells, wrong


def changed(name, place, **fields):
    """The registry with one fact of one rule changed; None takes a field away."""
    registry = copy.deepcopy(REGISTRY)
    fact = next(rule for rule in registry["rule"] if rule["id"] == name)["fact"][place]
    for key, value in fields.items():
        if value is None:
            del fact[key]
        else:
            fact[key] = value
    return registry


def where(name, key, value):
    """The place of the fact of a rule that says so."""
    facts = next(rule for rule in REGISTRY["rule"] if rule["id"] == name)["fact"]
    return next(n for n, fact in enumerate(facts) if fact.get(key) == value)


class AgainstTheCode(unittest.TestCase):
    def test_every_wording_stands_where_the_registry_says(self):
        cells, wrong = texts(REGISTRY)
        self.assertEqual((cells, wrong), (701, []))

    def test_every_day_is_named_by_the_editions(self):
        cells, wrong = dates(REGISTRY)
        self.assertEqual([row for row in wrong if row[:2] not in PASSED], [])
        self.assertEqual((cells, len(wrong)), (350, 9))
        self.assertEqual({row[2] for row in wrong}, {"2016", "2017", "2018"})

    def test_the_editions_that_the_printing_office_has(self):
        for section in rt.SECTIONS:
            have = {int(year) for year in years(section)}
            gaps = {"40-60.62": {2002, 2003, 2009}, "29-1910.1053": {2025}}.get(section, set())
            self.assertEqual(set(range(min(have), 2026)) - have, gaps, section)
        # A rule's first edition is the one after its text came into the Code.
        self.assertEqual([min(years(s)) for s in ("30-56.5001", "40-60.62", "49-395.1")], ["1997", "1997", "1996"])

    def test_the_judge_finds_a_wrong_registry(self):
        """Five texts that came or went on another day than they did, and four days that are off by one."""
        for name, key, value, planted in (
                ("lll-pm-2013-existing", "code_from", "2013-02-12", "2014-08-01"),
                ("lll-pm-1999", "code_until", "2018-07-25", "2019-08-01"),
                ("lll-hg-2010-existing", "code_from", "2010-11-08", "2010-06-01"),
                ("osha-silica-2016", "code_from", "2016-06-23", "2017-07-02"),
                ("hos-150-14", "code_from", "2020-09-29", "2020-11-01")):
            with self.subTest(name):
                self.assertNotEqual(texts(changed(name, where(name, key, value), **{key: planted}))[1], [])
        for name, value in (("lll-pm-2013-existing", "2015-09-09"), ("lll-pm-1999", "2002-06-14"),
                            ("osha-silica-2016", "2018-06-23"), ("msha-silica-2024", "2026-04-08")):
            with self.subTest(name, day=value):
                later = (datetime.date.fromisoformat(value) + datetime.timedelta(days=1)).isoformat()
                self.assertGreater(len(dates(changed(name, where(name, "met_from", value), met_from=later))[1]), 9)


class AgainstTheDocuments(unittest.TestCase):
    def quoted(self):
        rows = REGISTRY["rule"] + REGISTRY["report"]
        return [fact for row in rows for fact in row["fact"]] + [
            row for key in ("reach", "overlap", "leaves") for row in REGISTRY[key]]

    def test_the_words_of_the_oldest_editions_stand_in_them(self):
        rows = [fact for fact in self.quoted() if fact["doc"].startswith("CFR-")]
        self.assertEqual(len(rows), 4)
        packed = rt.editions()
        named = {row["id"]: row["sha256"] for row in REGISTRY["document"]}
        for fact in rows:
            _, year, section = fact["doc"].split("-", 2)
            self.assertIn(fact["quote"], EDITIONS[f"{section}-{year}"])
            self.assertEqual(hashlib.sha256(packed[f"{section}-{year}"]).hexdigest(), named[fact["doc"]])

    def test_every_quote_stands_in_its_document(self):
        named = {row["id"]: row for row in REGISTRY["document"] if not row["id"].startswith("CFR-")}
        if not all((PAPERS / f"{name}.txt").is_file() for name in named):
            self.skipTest(f"the documents are not in {PAPERS}")
        words = {}
        for name, row in named.items():
            data = (PAPERS / f"{name}.txt").read_bytes()
            self.assertEqual(hashlib.sha256(data).hexdigest(), row["sha256"], name)
            text = data.decode("utf-8", "replace").replace("\0", "")
            text = html.unescape(re.sub(r"</?[A-Za-z!][^>]*>", "", text))
            words[name] = re.sub(r"\s+", " ", re.sub(r"\[\[Page \d+\]\]", " ", text))
        for fact in self.quoted():
            if fact["doc"] in named:
                self.assertIn(re.sub(r"\s+", " ", fact["quote"]), words[fact["doc"]], fact["doc"])

    def test_a_document_is_known_from_the_day_it_was_printed(self):
        """Three things could be known on another day than their document's: a court's order, a law of Congress, and the
        rule for drivers of the edition of 1996, which is older than the registry."""
        printed = {row["id"]: row["printed"] for row in REGISTRY["document"]}
        named = [(row.get("id", "report"), fact)
                 for row in REGISTRY["rule"] + REGISTRY["report"] for fact in row["fact"]]
        other = {(name, fact["known"], fact["doc"]) for name, fact in named if fact["known"] != printed[fact["doc"]]}
        self.assertEqual(other, {
            ("msha-silica-2024", "2025-04-11", "2026-06584"), ("hos-100-12", "1997-07-01", "CFR-1996-49-395.1"),
            ("msha-silica-1973", "2025-04-11", "2026-06584"), ("hos-100-12", "2015-12-04", "2016-17114"),
            ("hos-100-14", "2015-12-04", "2016-17114")})
        for row in REGISTRY["overlap"] + REGISTRY["leaves"]:
            self.assertEqual(row["known"], printed[row["doc"]])
        for row in REGISTRY["proposal"]:
            self.assertEqual(row["known"], printed[row["doc"]])
            self.assertLessEqual(row.get("closed", REGISTRY["checked"]), REGISTRY["checked"])

    def test_nobody_is_named(self):
        for path in (rt.REGISTRY, rt.TABLE):
            found = re.findall(r"[\w.-]+@[\w.-]+\.\w+|\(\d{3}\) ?\d{3}-\d{4}|\b\d{3}-\d{3}-\d{4}\b", path.read_text())
            self.assertEqual(found, [])


class Form(unittest.TestCase):
    def test_the_table_is_what_the_registry_gives(self):
        built = rt.build()
        self.assertEqual(rt.encode(built), rt.TABLE.read_bytes())
        self.assertEqual(rt.answers(built), rt.ANSWERS.read_bytes())

    def test_every_plant_of_the_twin_is_there_once(self):
        ids = [site["id"] for site in TABLE["sites"]]
        plants = json.loads((rt.ROOT / "archive/twin/plants.json").read_text())["plants"]
        self.assertEqual(ids, [plant["msha_id"] for plant in plants])
        self.assertEqual(len(set(ids)), 100)

    def test_a_registry_with_a_fault_is_refused(self):
        last = len(REGISTRY["rule"][0]["fact"]) - 1
        first = REGISTRY["rule"][0]["id"]
        faults = {
            "no document": changed(first, 0, doc="2099-1"), "no words": changed(first, 0, quote="short"),
            "a day that is none": changed(first, 1, met_from="2002-06-31"),
            "a day in words": changed(first, 1, met_from="June 10, 2002"),
            "an unknown field": changed(first, 1, met_form="2002-06-10"),
            "out of order": changed(first, last, known="1999-01-01"),
        }
        for what, change in {
            "a rule twice": lambda r: r["rule"].append(r["rule"][0]),
            "a rule for nobody": lambda r: r["rule"][0].update(who="quarry"),
            "no start": lambda r: [r["rule"][0]["fact"].__delitem__(n) for n in (4, 2)],
            "a document nobody cites": lambda r: r["document"].append(r["document"][0] | {"id": "2099-1"}),
            "a document without a digest": lambda r: r["document"][0].update(sha256=""),
            "a proposal on nothing": lambda r: r["proposal"][0].update(topics=["noise"]),
            "a proposal closed before it was made": lambda r: r["proposal"][0].update(closed="1990-01-01"),
            "a reach for no rule": lambda r: r["reach"][0].update(rules=["none-"]),
            "an overlap that counts nothing": lambda r: r["overlap"][0].update(counts="the newer"),
            "an overlap before it was known": lambda r: r["overlap"][1].update({"from": "2010-01-01"}),
            "waste of no kind": lambda r: r["leaves"][0].update(waste="yes"),
            "nothing to hang on": lambda r: r["leaves"][1].pop("needs"),
            "who leaves no rule": lambda r: r["leaves"][0].update(rules="none-"),
            "work of no kind": lambda r: r["rule"][0].update(work="some"),
        }.items():
            faults[what] = copy.deepcopy(REGISTRY)
            change(faults[what])
        for what, registry in faults.items():
            with self.subTest(what), self.assertRaises(rt.Refusal):
                rt.checked(registry)
        rt.checked(copy.deepcopy(REGISTRY))


def rule(*facts, **fields):
    """A made-up rule of the table's shape."""
    empty = dict.fromkeys(("begun_after", "begun_upto", "met_from", "met_until", "stayed_from", "paused_from"))
    rows = [empty | {"dropped": False, "again": False, "doc": "d"} | fact for fact in facts]
    return {"id": "x", "begun_after": None, "begun_upto": None, "facts": rows} | fields


class ByHand(unittest.TestCase):
    """Small rules whose answers can be read off."""

    def test_a_rule_that_is_moved_twice(self):
        moved = rule(
            {"known": "2010-01-01", "met_from": "2012-01-01"}, {"known": "2011-01-01", "met_from": "2014-01-01"},
            {"known": "2013-01-01", "met_until": "2016-01-01"}, {"known": "2015-01-01", "met_until": "never"})
        for valid, record, expected in (
                ("2012-06-01", "2010-06-01", True), ("2012-06-01", "2011-01-01", False),
                ("2014-01-01", "2011-01-01", True), ("2013-12-31", "2011-01-01", False),
                ("2016-01-01", "2014-01-01", False), ("2015-12-31", "2014-01-01", True),
                ("2016-01-01", "2015-01-01", True), ("2012-01-01", "2009-12-31", False)):
            self.assertEqual(rt.binds(moved, "2000-01-01", valid, record), expected, (valid, record))

    def test_a_stay_a_return_and_a_rule_that_was_dropped(self):
        stayed = rule({"known": "2010-01-01", "met_from": "2011-01-01"},
                      {"known": "2010-06-01", "stayed_from": "2010-06-01"})
        self.assertTrue(rt.binds(stayed, "2000-01-01", "2011-06-01", "2010-05-31"))
        self.assertFalse(rt.binds(stayed, "2000-01-01", "2011-06-01", "2010-06-01"))
        back = rule({"known": "2010-01-01", "met_from": "2010-01-01"},
                    {"known": "2012-01-01", "met_until": "2012-01-01"},
                    {"known": "2014-01-01", "met_from": "2014-01-01", "again": True})
        self.assertEqual([rt.binds(back, "2000-01-01", f"{year}-06-01", "2015-01-01") for year in range(2009, 2016)],
                         [False, True, True, False, False, True, True])
        dropped = rule({"known": "2010-01-01", "met_from": "2013-01-01"}, {"known": "2012-01-01", "dropped": True})
        self.assertTrue(rt.binds(dropped, "2000-01-01", "2013-01-01", "2011-12-31"))
        self.assertFalse(rt.binds(dropped, "2000-01-01", "2013-01-01", "2012-01-01"))

    def test_kilns_that_lie_in_two_spans_of_days(self):
        table = {"limits": ["1971-01-01", "1998-01-01", "2008-01-01"]}
        a, b, c, d = kinds = rt.classes_of(table)
        for some, expected in (([a, b, c, d], None), ([], None), ([a], [(None, a)]), ([b, c], [(a, c)]),
                               ([c, d], [(b, None)]), ([a, d], [(None, a), (c, None)]), ([a, c], [(None, a), (b, c)])):
            told = rt.span(table, kinds, some)
            self.assertEqual(told and [(row["begun_after"], row["begun_upto"]) for row in told], expected)
        self.assertEqual(rt.span(table, [a, b], [b]), [{"begun_after": a, "begun_upto": None}])

    def test_the_day_that_divides_old_from_new(self):
        new = rule({"known": "2010-01-01", "met_from": "2010-01-01"}, begun_after="2008-06-16")
        self.assertEqual([rt.binds(new, begun, "2020-01-01", "2020-01-01") for begun in ("2008-06-16", "2008-06-17")],
                         [False, True])


class Known(unittest.TestCase):
    """What the documents say in so many words."""

    def rows(self, valid, record=None, begun=None, site="1300095", **options):
        return {row["id"]: row for row in rt.answer(TABLE, site, valid, record or valid, begun, **options)["rules"]}

    def yes(self, *args, **options):
        return {name for name, row in self.rows(*args, **options).items() if row["binds"] == "Yes"}

    def dust(self, valid, begun, **options):
        rows = self.rows(valid, None, begun, **{"modified": "no"} | options)
        return {name: row["binds"] for name, row in rows.items() if "-pm-" in name}

    def test_which_of_two_limits_on_dust_counts(self):
        """99-12893, 63.1356: under part 63 a kiln is exempt from part 60. 2010-21102, 60.62(d): the stronger counts.
        2015-16811, 60.62(d): the weaker goes on until the stronger is met."""
        for valid, begun, expected in (
                ("1999-01-01", "1980-01-01", {"nsps-pm-1971": "Yes"}),
                ("2002-06-13", "1980-01-01", {"nsps-pm-1971": "Yes"}),
                ("2002-06-14", "1980-01-01", {"lll-pm-1999": "Yes"}),
                ("2010-11-07", "1980-01-01", {"lll-pm-1999": "Yes"}),
                ("2010-11-08", "1980-01-01", {"lll-pm-1999": "Yes", "nsps-pm-1971": "Yes"}),
                ("2016-01-01", "1980-01-01", {"lll-pm-2013-existing": "Yes", "nsps-pm-1971": "Indeterminate"}),
                ("2016-01-01", "1970-01-01", {"lll-pm-2013-existing": "Yes"}),
                # Begun between the two days that divide old from new, June 16, 2008, and May 6, 2009.
                ("2010-01-01", "2009-01-01", {"lll-pm-1999": "Yes"}),
                ("2012-01-01", "2009-01-01", {"nsps-pm-2010": "Yes"}),
                ("2014-01-01", "2009-01-01", {"nsps-pm-2013": "Yes"}),
                ("2015-08-01", "2009-01-01", {"lll-pm-1999": "Indeterminate", "nsps-pm-2013": "Yes"}),
                ("2016-01-01", "2009-01-01", {"lll-pm-2013-existing": "Indeterminate", "nsps-pm-2013": "Yes"}),
                ("2016-01-01", "2012-01-01", {"lll-pm-2013-new": "Yes", "nsps-pm-2013": "Yes"})):
            with self.subTest(valid, begun=begun):
                self.assertEqual(self.dust(valid, begun), expected)
        # By what was known the day before 2010-21102 was printed, part 63 alone would have counted for good.
        limits = {name for name in self.yes("2011-01-01", "2010-09-08", "1980-01-01", modified="no") if "-pm-" in name}
        self.assertEqual(limits, {"lll-pm-1999"})
        weaker = self.rows("2016-01-01", None, "1980-01-01")["nsps-pm-1971"]
        self.assertEqual(weaker["gives_way_to"], ["lll-pm-2013-existing"])

    def test_at_a_smaller_source_the_older_standard_stayed(self):
        """99-12893, 63.1356(a)(1): kilns at area sources are subject to the limits of part 60."""
        small = next(site["id"] for site in TABLE["sites"] if site["source"] == "area")
        self.assertEqual(self.dust("2005-01-01", "1980-01-01", site=small, burns="no"), {"nsps-pm-1971": "Yes"})
        unsure = next(site["id"] for site in TABLE["sites"] if site["source"] == "both" and not site["waste"])
        for row in self.rows("2005-01-01", None, "1980-01-01", site=unsure, modified="no").values():
            if "-pm-" in row["id"]:
                self.assertEqual((row["binds"], row["needs"]), ("Indeterminate", [rt.NEEDS[rt.CLASS]]))

    def test_a_kiln_that_was_modified(self):
        """2012-31633, 60.62(a)(1)(iii): 0.07 pounds for a kiln that was modified; it is not a new one for part 63."""
        self.assertEqual(self.dust("2016-01-01", "1980-01-01", modified="2012-01-01"), {
            "lll-pm-2013-existing": "Yes", "nsps-pm-1971": "Indeterminate", "nsps-pm-modified": "Yes"})
        self.assertEqual(self.dust("2014-01-01", "1980-01-01", modified="2012-01-01"), {"nsps-pm-modified": "Yes"})
        self.assertEqual(self.dust("2012-01-01", "1980-01-01", modified="2009-01-01"),
                         {"nsps-pm-2010": "Yes", "nsps-pm-1971": "Yes"})
        self.assertIn("nsps-nox-2010", self.yes("2016-01-01", None, "1980-01-01", modified="2012-01-01"))
        rows = self.rows("2016-01-01", None, "1980-01-01", modified="2012-01-01")
        self.assertEqual([rows[name]["since"] for name in ("nsps-nox-2010", "nsps-pm-modified")],
                         ["2012-01-01", "2013-02-12"])
        self.assertNotIn("nsps-nox-2010", self.rows("2016-01-01", None, "1980-01-01", modified="2008-06-16"))
        self.assertEqual(self.rows("2016-01-01", None, "1980-01-01")["nsps-nox-2010"]["needs"], [rt.NEEDS[rt.WORK]])
        # A kiln of 1965 is under the standard of 1971 only if it was modified after that.
        self.assertEqual(self.dust("2000-01-01", "1965-01-01"), {})
        self.assertEqual(self.dust("2000-01-01", "1965-01-01", modified="1985-01-01"), {"nsps-pm-1971": "Yes"})

    def test_a_kiln_that_burns_waste(self):
        """2012-31632: old kilns meet the rule for burning waste by a plan of their state, new ones from August 7, 2013.
        2024-26650: EPA's plan for those that no state's plan covers is in effect since January 10, 2025."""
        def lll(valid, begun, burns, modified="no"):
            rows = self.rows(valid, None, begun, burns=burns, modified=modified)
            return {row["binds"] for name, row in rows.items() if name.startswith("lll-")}
        for valid, begun, burns, expected in (
                ("2005-01-01", "1980-01-01", "hazardous", set()), ("2005-01-01", "1980-01-01", "other", {"Yes"}),
                ("2013-02-06", "1980-01-01", "other", {"Yes"}),
                ("2013-02-07", "1980-01-01", "other", {"Indeterminate"}),
                ("2019-01-01", "1980-01-01", "other", {"Indeterminate"}),
                ("2025-01-09", "1980-01-01", "other", {"Indeterminate"}), ("2025-01-10", "1980-01-01", "other", set()),
                ("2013-08-06", "2011-01-01", "other", {"Yes"}), ("2013-08-07", "2011-01-01", "other", set()),
                ("2013-08-07", "2010-06-04", "other", {"Indeterminate"}), ("2013-08-07", "2010-06-05", "other", set())):
            with self.subTest(valid, begun=begun, burns=burns):
                self.assertEqual(lll(valid, begun, burns), expected)
        # Before the rule was printed nobody could know that such a kiln would leave.
        rows = self.rows("2014-01-01", "2013-02-06", "1980-01-01", burns="other", modified="no")
        self.assertEqual({row["binds"] for name, row in rows.items() if name.startswith("lll-")}, {"Yes"})
        # A kiln modified after August 7, 2013, is a new one for this.
        self.assertEqual(lll("2014-01-01", "1980-01-01", "other", "2013-08-07"), {"Indeterminate"})
        self.assertEqual(lll("2014-01-01", "1980-01-01", "other", "2013-08-08"), set())
        # Without a limit of part 63 the one of part 60 is left, unless the kiln meets the one for its waste.
        self.assertEqual(self.dust("2005-01-01", "1980-01-01", burns="hazardous"), {"nsps-pm-1971": "Indeterminate"})
        self.assertEqual(self.dust("2025-02-01", "1980-01-01", burns="other"), {"nsps-pm-1971": "Indeterminate"})
        # 0.02 pounds is stronger than the 0.026 for old kilns that burn waste, and weaker than the 0.013 for new ones.
        self.assertEqual(self.dust("2025-02-01", "2009-01-01", burns="other"), {"nsps-pm-2013": "Yes"})
        self.assertEqual(self.dust("2025-02-01", "2012-01-01", burns="other"), {"nsps-pm-2013": "Indeterminate"})

    def test_a_kiln_whose_waste_nobody_told(self):
        """One of two dust limits holds, by the waste: neither may vanish."""
        plant = next(site["id"] for site in TABLE["sites"] if site["waste"] == ["CAAMACTEEE"])
        options = {"site": plant, "modified": "no"}
        told = [self.dust("2005-01-01", "1980-01-01", burns=burns, **options) for burns in ("no", "hazardous", None)]
        self.assertEqual(told, [{"lll-pm-1999": "Yes"}, {"nsps-pm-1971": "Indeterminate"},
                                {"lll-pm-1999": "Indeterminate", "nsps-pm-1971": "Indeterminate"}])
        for row in self.rows("2005-01-01", None, "1980-01-01", **options).values():
            self.assertEqual(rt.NEEDS[rt.BURNS] in row["needs"], "lll" in row["id"] or "nsps" in row["id"], row)
        # EPA lists the rule for other waste at some plants; before 2013 that changed nothing.
        plant = next(site["id"] for site in TABLE["sites"] if site["waste"] == ["CAANSPSDDDD"])
        self.assertEqual(self.dust("2012-01-01", "1980-01-01", site=plant),
                         {"lll-pm-1999": "Yes", "nsps-pm-1971": "Yes"})

    def test_a_report_due_on_a_weekend(self):
        """2011-29742: the next business day. March 31 was a Saturday in 2012 and a Sunday in 2013, 2019 and 2024."""
        def due(year, record):
            return rt.answer(TABLE, "1300095", f"{year}-01-15", record)["reports"][0]["due"]
        self.assertEqual(due(2012, "2011-11-28"), "2012-03-31")
        self.assertEqual({year: due(year, rt.build()["checked"]) for year in range(2012, 2021)}, {
            2012: "2012-04-02", 2013: "2013-04-01", 2014: "2014-03-31", 2015: "2015-03-31", 2016: "2016-03-31",
            2017: "2017-03-31", 2018: "2018-04-02", 2019: "2019-04-01", 2020: "2020-03-31"})

    def test_nothing_is_told_from_a_document_of_a_later_day(self):
        printed = {row["id"]: row["printed"] for row in TABLE["documents"]}
        words = {row["quote"]: row["doc"] for row in TABLE["reach"]}
        for valid, record in (("2000-01-01", "2000-01-01"), ("2011-01-01", "2011-01-01"), ("2017-01-01", "2014-01-01")):
            told = rt.answer(TABLE, "1300095", valid, record)
            named = [doc for row in told["rules"] for _, doc in row["documents"]] + told["watch"]
            named += [doc for row in told["reports"] for doc in row["documents"]]
            named += [words[quote] for quote in told["reach"]]
            self.assertTrue(named)
            self.assertEqual([doc for doc in named if printed[doc] > record], [], record)

    def test_an_old_kiln_in_june_2014(self):
        early, late = (self.yes("2014-06-30", record, "1970-05-01", modified="no")
                       for record in ("2012-01-01", "2014-06-30"))
        self.assertLessEqual({"lll-pm-2010-existing", "lll-hg-2010-existing", "lll-thc-2010", "lll-hcl-2010"}, early)
        self.assertIn("lll-pm-1999", late)
        self.assertFalse({"lll-pm-2010-existing", "lll-hg-2010-existing", "lll-hcl-2010"} & late)

    def test_silica(self):
        self.assertIn("msha-silica-2024", self.yes("2026-05-01", "2025-04-10"))
        self.assertNotIn("msha-silica-2024", self.yes("2026-05-01", "2025-04-11"))
        self.assertIn("msha-silica-1973", self.yes("2026-05-01", "2025-04-11"))
        self.assertNotIn("msha-silica-2024", self.yes("2026-04-07", "2025-04-10"))
        self.assertIn("msha-silica-2024", self.yes("2026-04-08", "2025-04-10"))
        self.assertEqual(self.rows("2026-05-01")["msha-silica-2024"]["stayed_from"], "2025-04-11")
        self.assertIn("osha-silica-2016", self.yes("2018-06-23", "2018-06-23", site="ready-mix"))
        self.assertNotIn("osha-silica-2016", self.yes("2018-06-22", "2018-06-22", site="ready-mix"))

    def test_a_law_that_reached_back(self):
        """Congress gave ready-mix drivers 14 hours on December 4, 2015, from October 1 on."""
        self.assertIn("hos-100-12", self.yes("2015-11-01", "2015-11-01", site="ready-mix"))
        self.assertIn("hos-100-14", self.yes("2015-11-01", "2015-12-04", site="ready-mix"))


if __name__ == "__main__":
    unittest.main()
