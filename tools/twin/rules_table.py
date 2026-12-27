#!/usr/bin/env python3
"""Build archive/twin/rules.json: which federal rules a cement plant or a ready-mixed concrete plant is under, on any
day, as it was known on any day (plan §23, §44.44).

    python3 -I tools/twin/rules_table.py --check | --write
    python3 -I tools/twin/rules_table.py --editions FOLDER      packs the Code's yearly sections into editions.zip

`registries/regulatory_status.toml` is the source and explains its own fields. Every fact in it names a document, the
day it could be known and words of it. This program checks the form of the registry, adds what EPA's record says of each
plant (`archive/twin/air.json`, `plants.json`) and writes both into one table for `fconc reg binding`.

`answer` here works the same questions out from the dates alone: a rule binds on a day if it has begun, has not ended,
was not dropped and is not stayed, by the last word that was known. Since when it binds, and what comes next, it finds
by asking about every day that the registry names. The command goes another way, through the conditions and paths of
`fconc-core::status`. `fixtures/twin/rules_answers.json` holds the answers that both must give.

The judge of the registry is `archive/twin/rules/editions.zip`: ten sections of the Code of Federal Regulations as they
stood in each year since 1997, and OSHA's table of 1997. `tools/twin/test_rules_table.py` holds the registry's texts and
days against them.
"""

import argparse
import datetime
import hashlib
import json
from pathlib import Path
import re
import sys
import tomllib
from types import SimpleNamespace
import zipfile

ROOT = Path(__file__).resolve().parents[2]
REGISTRY = ROOT / "registries/regulatory_status.toml"
TABLE = ROOT / "archive/twin/rules.json"
EDITIONS = ROOT / "archive/twin/rules/editions.zip"
ANSWERS = ROOT / "fixtures/twin/rules_answers.json"
SECTIONS = ("29-1910.1053", "30-56.5001", "30-60.1", "30-60.10", "40-60.62", "40-63.1343", "40-63.1351", "40-98.3",
            "40-241.4", "49-395.1")
# One edition only, for its words: OSHA's old limits.
ONCE = ("29-1910.1000-1997",)
CREDIT = ("Federal Register, 1998 to 2026, and Code of Federal Regulations; U.S. EPA, ICIS-Air, December 20, 2026; "
          "MSHA, Mines data set")
STAGES = ("met_from", "met_until", "stayed_from", "paused_from", "dropped")
FACT = {"known", "doc", "quote", "code_from", "code_until", "again", "begun_after", "begun_upto", *STAGES}
RULE = {"id", "topic", "who", "asks", "cite", "fact", "epa_rule", "plant_class", "begun_after", "begun_upto", "only_if",
        "needs_kiln", "section", "print", "dust", "work"}
COUNTS = ("part 63", "stronger", "stronger, once met")
# EPA's codes for the rules that a plant is under, and what each says here.
MAJOR, AREA, NEW = "CAAMACTLLL", "CAAGACTMLLL", "CAANSPSF"
WASTE = {"CAAMACTEEE": "hazardous", "CAANSPSDDDD": "other"}
# What can be missing, in the order in which it is told.
NEEDS = (
    "the day on which work on the kiln began (--kiln-begun)",
    "the day of the last change to the kiln that raised what it gives off, if there was one (--kiln-modified)",
    "whether the plant has a kiln: none is reported to EPA",
    "which waste the kiln burns, if any (--burns-waste)",
    None,  # what a row of [[leaves]] needs
    "whether the plant is a major source of hazardous air pollutants",
    "whether the kiln meets {}, the stronger limit: once it does, this one falls away",
    "whether {}",
)
BEGUN, WORK, KILN, BURNS, LEAVES, CLASS, MEETS, ONLY = range(8)


class Refusal(Exception):
    """The registry cannot be used."""


def day(text, what):
    try:
        if not re.fullmatch(r"\d{4}-\d\d-\d\d", text):
            raise ValueError
        return datetime.date.fromisoformat(text)
    except (TypeError, ValueError):
        raise Refusal(f"{what}: {text!r} is no day") from None


def checked(registry):
    """The registry, if its form is right."""
    documents = {}
    for row in registry["document"]:
        if row["id"] in documents or not re.fullmatch(r"[0-9a-f]{64}", row["sha256"]):
            raise Refusal(f"document {row['id']} is there twice or has no digest")
        day(row["printed"], row["id"])
        documents[row["id"]] = row
    seen, topics = set(), set()
    for rule in registry["rule"]:
        name = rule["id"]
        if name in seen or set(rule) - RULE or rule["who"] not in ("cement-plant", "ready-mix"):
            raise Refusal(f"rule {name} is there twice or has a field that nothing reads")
        seen.add(name)
        topics.add(rule["topic"])
        last = ""
        for fact in rule["fact"]:
            if set(fact) - FACT or fact["doc"] not in documents or len(fact["quote"]) < 20:
                raise Refusal(f"rule {name}: a fact without a document, without words, or with an unknown field")
            for key in ("known", "met_from", "code_from", "code_until", "stayed_from", "paused_from"):
                if key in fact:
                    day(fact[key], f"{name}.{key}")
            if fact.get("met_until", "never") != "never":
                day(fact["met_until"], f"{name}.met_until")
            if fact["known"] < last:
                raise Refusal(f"rule {name}: its facts are not in the order in which they became known")
            last = fact["known"]
        if rule.get("work") not in (None, "too", "only") or (rule.get("epa_rule") is None and "dust" in rule):
            raise Refusal(f"rule {name}: no such kind of work, or a dust limit of no part")
        for begun in classes(registry):
            if fits(rule, begun) and not any(applies(fact, begun) and "met_from" in fact for fact in rule["fact"]):
                raise Refusal(f"rule {name}: nothing says when a kiln begun on {begun} must meet it")
    for proposal in registry["proposal"]:
        if proposal["doc"] not in documents or set(proposal["topics"]) - topics:
            raise Refusal(f"proposal {proposal['doc']}: no such document or topic")
        if "closed" in proposal and (proposal["closed"] <= proposal["known"] or proposal["closed_by"] not in documents):
            raise Refusal(f"proposal {proposal['doc']}: closed before it was made, or by no document")
    for row in registry["overlap"] + registry["leaves"]:
        if (row["doc"] not in documents or row.get("by", row["from"]) < row["known"]
                or row.get("counts", COUNTS[0]) not in COUNTS):
            raise Refusal(f"{row['doc']}: which limit counts, or who leaves, is not said rightly")
        if "rules" in row and (row["waste"] not in WASTE.values() or ("needs" in row) != (row.get("by") != row["from"])
                               or not any(name.startswith(row["rules"]) for name in seen)):
            raise Refusal(f"{row['doc']}: kilns that leave no rule, for no waste, or without what it hangs on")
    for row in registry["reach"]:
        if row["doc"] not in documents or not any(name.startswith(start) for name in seen for start in row["rules"]):
            raise Refusal(f"{row['says']!r} is about no rule or rests on no document")
    used = {f["doc"] for r in registry["rule"] + registry["report"] for f in r["fact"]}
    used |= {r["doc"] for key in ("reach", "proposal", "overlap", "leaves") for r in registry[key]}
    used |= {r["closed_by"] for r in registry["proposal"] if "closed_by" in r}
    if set(documents) != used:
        raise Refusal(f"documents that nothing cites: {sorted(set(documents) - used)}")
    return registry


def limits(registry):
    """The days that divide kilns by when they were begun, oldest first."""
    rows = registry["rule"] + registry["leaves"] + [fact for rule in registry["rule"] for fact in rule["fact"]]
    return sorted({row[key] for row in rows for key in ("begun_after", "begun_upto") if key in row})


def classes(registry):
    """One day of beginning for each class of kilns: the last day of each, and a day after all limits."""
    return [*limits(registry), "9999-12-31"]


def applies(row, begun):
    return row.get("begun_after", "") < begun <= row.get("begun_upto", "9999-12-31")


fits = applies  # a rule has the same two limits as a fact


def sites(rows, air):
    """What the table keeps of each plant: whether it has a kiln, and what EPA's record lists."""
    listed = {plant["msha_id"]: set(plant["rules"]) for plant in air["plants"]}
    found = []
    for plant in rows:
        codes = listed.get(plant["msha_id"], set())
        source = "both" if {MAJOR, AREA} <= codes else "major" if MAJOR in codes else "area" if AREA in codes else None
        found.append({"id": plant["msha_id"], "name": plant["name"], "state": plant["state"],
                      "kiln": plant["kiln"] == "observed", "source": source, "new_kiln_rule": NEW in codes,
                      "waste": sorted(codes & set(WASTE))})
    return found


def build():
    registry = checked(tomllib.loads(REGISTRY.read_text(encoding="utf-8")))
    plants = json.loads((ROOT / "archive/twin/plants.json").read_text(encoding="utf-8"))
    air = json.loads((ROOT / "archive/twin/air.json").read_text(encoding="utf-8"))
    documents = {row["id"]: row for row in registry["document"]}
    rules = []
    for rule in registry["rule"]:
        kept = {key: rule.get(key) for key in ("id", "topic", "who", "asks", "cite", "begun_after", "begun_upto",
                                               "only_if", "work")}
        kept |= {"kiln": "epa_rule" in rule or rule.get("needs_kiln", False),
                 "major": rule.get("plant_class") == "major",
                 "dust": str(rule["dust"]) if "dust" in rule else None, "new_kilns": rule.get("epa_rule") == "F"}
        kept["facts"] = [{key: fact.get(key) for key in (
            "known", "doc", "quote", "begun_after", "begun_upto", "met_from", "met_until", "stayed_from",
            "paused_from")} | {"dropped": fact.get("dropped", False), "again": fact.get("again", False)}
            for fact in rule["fact"]]
        rules.append(kept)
    return {
        "schema": "FMT-TWIN-RULES-1",
        # The day on which the documents were looked through, by UTC.
        "last_evidence_us": str(
            (day(registry["checked"], "checked") - datetime.date(1970, 1, 1)).days * 86_400_000_000),
        "credit": CREDIT, "sources": {key: air["sources"][key] for key in air["sources"]} | {"FR-CFR": {
            "documents": str(len(registry["document"])), "editions": str(len(editions())),
            "editions_sha256": hashlib.sha256(EDITIONS.read_bytes()).hexdigest()}},
        "first": registry["first"], "checked": registry["checked"], "limits": limits(registry), "rules": rules,
        "reports": [{"year": row["year"], "facts": row["fact"]} for row in registry["report"]],
        "proposals": [{"closed": None, "closed_by": None, "who": None} | row for row in registry["proposal"]],
        "overlap": registry["overlap"],
        "leaves": [{key: row.get(key) for key in ("rules", "waste", "known", "from", "by", "needs", "begun_after",
                                                  "begun_upto", "modified_after")} for row in registry["leaves"]],
        "reach": [{"known": documents[row["doc"]]["printed"]} | row for row in registry["reach"]],
        "documents": [{key: row.get(key) for key in ("id", "printed", "citation", "url", "sha256")}
                      for row in registry["document"]],
        "sites": sites(plants["plants"], air),
    }


# ------------------------------------------------------------------------------------------------------------- answers


def spells(rule, begun, record):
    """What was known on `record` of when a kiln begun on `begun` must meet the rule: a list of spells."""
    found = [{}]
    for fact in rule["facts"]:
        if fact["known"] > record or not applies(present(fact), begun):
            continue
        if fact["again"]:
            found.append({})
        for key in ("met_from", "met_until", "stayed_from"):
            if fact[key]:
                found[-1][key] = fact[key]
        if fact["dropped"]:
            found[-1]["dropped"] = True
    return found


def present(row):
    return {key: value for key, value in row.items() if value is not None}


def binds(rule, begun, valid, record):
    """Whether a kiln begun on `begun` must meet the rule on `valid`, as known on `record`."""
    if not fits(present(rule), begun):
        return False
    return current(rule, begun, valid, record) is not None


def current(rule, begun, valid, record):
    """The spell that binds on the day, or nothing."""
    for spell in spells(rule, begun, record):
        end = spell.get("met_until", "never")
        if (spell.get("met_from", "9999-99-99") <= valid and not (end != "never" and end <= valid)
                and not spell.get("dropped") and not spell.get("stayed_from", "9999-99-99") <= valid):
            return spell
    return None


def one(values):
    """The value that all have, or None."""
    return values[0] if len(set(values)) == 1 else None  # also for no value at all


def basis(rule, begun_days, record):
    """The facts an answer rests on: the rule's own words, and the last word on each of its days for these kilns."""
    places = {0}
    for begun in begun_days:
        for key in ("met_from", "met_until", "stayed_from", "paused_from"):
            places |= set([n for n, fact in enumerate(rule["facts"])
                           if fact["known"] <= record and fact[key] and applies(present(fact), begun)][-1:])
    return [[rule["facts"][n]["known"], rule["facts"][n]["doc"]] for n in sorted(places)]


def later(ask, begun):
    """The classes of kilns in which a change to a kiln begun on `begun` can have fallen by the day asked about."""
    ends = classes_of(ask.table)
    return [last for first, last in zip(["", *ends], ends) if last > begun and first < ask.valid]


def leaving(ask, rule, begun, on, waste):
    """What burning a waste does to a rule for a kiln: "in", "out", or what it hangs on."""
    state = "in"
    for row in ask.table["leaves"]:
        if not (rule["id"].startswith(row["rules"]) and row["waste"] == waste and row["known"] <= ask.record
                and row["from"] <= on):
            continue
        new = row["modified_after"] and (ask.modified or "no") != "no" and row["modified_after"] < ask.modified <= on
        if new or applies(present(row), begun):
            state = "out" if row["by"] and row["by"] <= on else (LEAVES, row["needs"])
    return state


def falls(ask, rule, begun, on, waste):
    """Whether a rule means a kiln begun on `begun` on a day, whatever other rules say: None, or (what must be known for
    that, the day of work that counts, whether that work is an unknown change)."""
    needs, counts, unknown = set(), None, False
    if rule["work"] != "only" and binds(rule, begun, on, ask.record):
        counts = begun
    elif rule["work"] and not (rule["work"] == "only" and fits(present(rule), begun)):
        # A kiln was not modified before the day on which it was; "no" comes after every day.
        tried = later(ask, begun) if ask.modified is None else [ask.modified] if ask.modified <= on else []
        counts = next((day for day in tried if binds(rule, day, on, ask.record)), None)
        if ask.modified is None:
            needs, unknown = {(WORK, NEEDS[WORK])}, True
    if counts is None:
        return None
    if ask.plant:
        if rule["kiln"] and not ask.plant["kiln"] and not ask.begun:
            needs.add((KILN, NEEDS[KILN]))
        burning = leaving(ask, rule, begun, on, waste)
        if burning == "out" or (rule["major"] and ask.plant["source"] == "area"):
            return None
        if burning != "in":
            needs.add(burning)
        if rule["major"] and ask.plant["source"] != "major":
            needs.add((CLASS, NEEDS[CLASS]))
    if rule["only_if"]:
        needs.add((ONLY, NEEDS[ONLY].format(rule["only_if"])))
    return needs, counts, unknown


def stands(ask, rule, begun, on):
    """How a rule stands for a kiln: as it does for each waste that it may burn, if that is all the same."""
    wastes = [ask.burns] if ask.burns else ["no", *(WASTE[code] for code in (ask.plant or {"waste": []})["waste"])]
    cases = [stands_if(ask, rule, begun, on, waste) for waste in wastes]
    bound = [case for case in cases if case["binds"]]
    merged = dict((bound or cases)[0], to=[name for case in cases for name in case["to"]])
    if any(case["binds"] != cases[0]["binds"] or case["needs"] != cases[0]["needs"] for case in cases):
        merged["needs"] = set().union(*(case["needs"] for case in bound)) | {(BURNS, NEEDS[BURNS])}
    return merged


def stands_if(ask, rule, begun, on, waste):
    """How it stands for a kiln that burns one waste, after the other rules on dust had their say: a dict, whose `binds`
    is false where it means nobody."""
    mine = falls(ask, rule, begun, on, waste)
    if mine is None:
        return {"binds": False, "needs": set(), "counts": begun, "unknown": False, "to": []}
    needs, counts, unknown = mine
    needs, to, free = set(needs), [], False
    said = [row["counts"] for row in ask.table["overlap"] if row["known"] <= ask.record and row["from"] <= on]
    if said and rule["dust"]:
        for other in ask.table["rules"]:
            if not other["dust"] or other["new_kilns"] == rule["new_kilns"]:
                continue
            if not (rule["new_kilns"] if said[-1] == "part 63" else other["dust"] > rule["dust"]):
                continue
            theirs = falls(ask, other, begun, on, waste)
            if theirs is None:
                continue
            to.append(other["id"])
            unsure = theirs[0] - needs
            needs |= unsure
            if said[-1] == "stronger, once met":
                needs.add((MEETS, NEEDS[MEETS].format(other["id"])))
            elif not unsure:
                free = True
    return {"binds": not free, "needs": set() if free else needs, "counts": counts, "unknown": unknown, "to": to}


def named_days(table, record):
    """Every day that the registry names and that was known."""
    rows = [fact for rule in table["rules"] for fact in rule["facts"]] + table["overlap"] + table["leaves"]
    keys = ("met_from", "met_until", "stayed_from", "from", "by")
    return sorted({row[key] for row in rows if row["known"] <= record for key in keys if row.get(key)} - {"never"})


def business_day(iso):
    """The day itself, or the Monday after a weekend. No federal holiday can fall on a March 31."""
    on = datetime.date.fromisoformat(iso)
    return (on + datetime.timedelta(days=max(0, 7 - on.weekday()) if on.weekday() > 4 else 0)).isoformat()


def answer(table, site, valid, record, begun=None, burns=None, modified=None, only=None):
    """What the command must say, without its texts: rules with their state, what is ahead, watched and due."""
    plant = next((row for row in table["sites"] if row["id"] == site), None)
    who = "cement-plant" if plant else "ready-mix"
    ask = SimpleNamespace(table=table, plant=plant, valid=valid, record=record, begun=begun, burns=burns,
                          modified=modified)
    lower = ["", *table["limits"]]
    kinds = [begun] if begun else [last for first, last in zip(lower, classes_of(table)) if first < valid]
    days = sorted({*named_days(table, record), *([modified] if modified and modified != "no" else [])})
    rules, ahead = [], []
    known = [rule for rule in table["rules"] if rule["who"] == who and rule["facts"][0]["known"] <= record
             and only in (None, rule["id"])]
    for rule in known:
        now = {kind: stands(ask, rule, kind, valid) for kind in kinds}
        bound = [kind for kind in kinds if now[kind]["binds"]]
        yes = [kind for kind in bound if not now[kind]["unknown"]]
        stay = [fact["stayed_from"] for fact in rule["facts"]
                if fact["known"] <= record and fact["stayed_from"] and fact["stayed_from"] <= valid]

        def sure(kind, on):
            state = stands(ask, rule, kind, on)
            return state["binds"] and not state["unknown"]

        if bound or stay or only:
            needs = set().union(*(now[kind]["needs"] for kind in bound))
            if any(now[kind]["binds"] != now[kinds[0]]["binds"] or now[kind]["needs"] != now[kinds[0]]["needs"]
                   for kind in kinds) and bound:
                needs.add((BEGUN, NEEDS[BEGUN]))
            since, until = [], []
            for kind in yes:
                first = valid
                for on in [day for day in reversed(days) if day <= valid]:
                    if not sure(kind, on):
                        break
                    first = on
                since.append(first)
                until.append(next((on for on in days if on > valid and not sure(kind, on)), None))
            paused = any(fact["paused_from"] and fact["known"] <= record and fact["paused_from"] <= valid
                         for fact in rule["facts"])
            to = {name for kind in kinds for name in now[kind]["to"]}
            rules.append({"id": rule["id"], "binds": "No" if not bound else "Indeterminate" if needs else "Yes",
                          "needs": [text for _, text in sorted(needs)], "kilns": span(table, kinds, yes),
                          "gives_way_to": [row["id"] for row in table["rules"] if row["id"] in to],
                          "since": one(since), "until": one(until),
                          "stayed_from": stay[-1] if stay else None, "enforcement": "Paused" if paused else "Active",
                          "documents": None if only else basis(
                              rule, [now[kind]["counts"] for kind in bound or kinds], record)})
        before = yes
        for on in [day for day in days if day > valid]:
            after = [kind for kind in kinds if sure(kind, on)]
            for change, kept in (("begins", [k for k in after if k not in before]),
                                 ("ends", [k for k in before if k not in after])):
                if kept:
                    ahead.append({"day": on, "id": rule["id"], "change": change, "kilns": span(table, kinds, kept)})
            before = after
    topics = {rule["topic"] for rule in table["rules"] if rule["who"] == who and only in (None, rule["id"])}
    watch = [row["doc"] for row in table["proposals"] if row["known"] <= record and set(row["topics"]) & topics
             and row["who"] in (None, who) and not (row["closed"] and row["closed"] <= record)]
    order = [rule["id"] for rule in table["rules"]]
    ahead.sort(key=lambda row: (row["day"], order.index(row["id"]), row["change"] == "begins"))
    due = []
    if any(row["id"] == "ghgrp-cement" for row in rules):
        told = {row["year"]: [fact for fact in row["facts"] if fact["known"] <= record] for row in table["reports"]}
        for year in (int(valid[:4]) - 1, int(valid[:4])):
            if year >= 2010:
                own = told.get(str(year), [])
                last = own[-1]["due"] if own else f"{year + 1}-03-31"
                put_off = bool(told["weekend"]) and last >= "2011-12-29" and business_day(last) != last
                rests_on = (own or told["each"])[-1:] + (told["weekend"] if put_off else [])
                due.append({"for_year": str(year), "due": business_day(last) if put_off else last,
                            "moved": len(own) > (year == 2010), "documents": [fact["doc"] for fact in rests_on]})
    reach = [row["quote"] for row in table["reach"] if row["known"] <= record
             and any(row_["id"].startswith(start) for row_ in rules for start in row["rules"])]
    return {"rules": rules, "ahead": ahead, "watch": watch, "reports": due, "reach": reach}


def classes_of(table):
    return [*table["limits"], "9999-12-31"]


def span(table, kinds, some):
    """The kilns of `some`, by when they were begun: spans of days; None if they are all that can be there, or none."""
    if some == kinds or not some:
        return None
    ends, spans = classes_of(table), []
    for n, last in enumerate(ends):
        if last in some:
            if n and ends[n - 1] in some:
                spans[-1]["begun_upto"] = last
            else:
                spans.append({"begun_after": ends[n - 1] if n else None, "begun_upto": last})
    if spans[-1]["begun_upto"] == kinds[-1]:
        spans[-1]["begun_upto"] = None
    return spans


DAYS = ("1999-06-13", "1999-06-14", "2002-06-12", "2003-01-01", "2007-06-30", "2010-11-08", "2012-01-01", "2013-09-10",
        "2014-06-30", "2015-09-09", "2016-01-15", "2016-08-01", "2018-07-01", "2020-09-29", "2025-04-11", "2026-04-08",
        "2026-12-25", "2027-03-11")
# (site, valid, record, --kiln-begun, --burns-waste, --kiln-modified, --rule)
PLANT = "1300095"  # Mason City, Iowa
CASES = (
    (PLANT, "2026-12-25", "2026-12-25"), (PLANT, "2026-12-25", "2026-12-25", "1970-05-01"),
    (PLANT, "2026-12-25", "2026-12-25", "2012-03-01"), (PLANT, "2014-06-30", "2012-01-01", "1970-05-01", None, "no"),
    (PLANT, "2014-06-30", "2014-06-30", "1970-05-01", None, "no"), (PLANT, "2009-01-01", "2009-01-01"),
    (PLANT, "2009-01-01", "2009-01-01", "2006-06-01"), (PLANT, "2014-01-01", "2014-01-01", "1990-01-01"),
    (PLANT, "2016-01-01", "2016-01-01", "1990-01-01", "no", "no"), (PLANT, "2026-05-01", "2024-05-01"),
    (PLANT, "2026-05-01", "2025-05-01"), (PLANT, "1999-06-20", "1999-06-20"), (PLANT, "1998-01-01", "1998-01-01"),
    (PLANT, "2011-02-01", "2011-02-01"), (PLANT, "2005-01-01", "2005-01-01", "1980-01-01", None, "no"),
    (PLANT, "2012-01-01", "2012-01-01", "1980-01-01", None, "2009-06-01"),
    (PLANT, "2012-01-01", "2012-01-01", "2009-01-01", "other"), (PLANT, "2014-01-01", "2014-01-01", "2009-01-01"),
    (PLANT, "2017-01-01", "2017-01-01", "1980-01-01", "other", "no"),
    (PLANT, "2017-01-01", "2012-07-01", "1980-01-01", "other"),
    (PLANT, "2017-01-01", "2017-01-01", "2011-01-01", "other"),
    (PLANT, "2018-02-07", "2018-02-07", "1980-01-01", "other"),
    (PLANT, "2004-01-01", "2004-01-01", "1980-01-01", "hazardous", "no"),
    (PLANT, "2015-01-01", "2015-01-01", "1980-01-01", "other", "2014-06-01"),
    (PLANT, "2010-02-02", "2026-11-12", None, "hazardous", "2009-10-30"),
    (PLANT, "2019-01-01", "2019-01-01", "1980-01-01", "other", "no"),
    (PLANT, "2025-01-10", "2025-01-10", "1980-01-01", "other", "no"),
    (PLANT, "2019-01-01", "2026-12-25", None, "other"),
    (PLANT, "1998-06-30", "2026-12-25", "1960-01-01"),
    (PLANT, "2003-01-01", "2003-01-01", None, None, None, "nsps-pm-1971"),
    (PLANT, "2012-06-01", "2011-06-01"), (PLANT, "2028-06-01", "2026-12-25"), (PLANT, "2029-06-01", "2026-12-25"),
    ("ready-mix", "2026-12-25", "2026-12-25"), ("ready-mix", "2016-01-15", "2015-11-01"),
    ("ready-mix", "2016-01-15", "2016-01-15"), ("ready-mix", "2017-01-01", "2017-01-01"),
    ("ready-mix", "1997-07-01", "1997-07-01"),
    ("ready-mix", "2020-01-01", "2020-07-01", None, None, None, "hos-150-14"),
)


def answers(table):
    """The cases above, one plant of each other kind, and each rule on a grid of days for each class of kilns."""
    picked = {}
    for site in table["sites"]:
        kind = (site["kiln"], site["source"], tuple(site["waste"]))
        picked.setdefault(kind, site["id"])
    today = "2026-12-25"
    cases = [*CASES]
    for name in sorted(picked.values()):
        cases += [(name, today, today), (name, today, today, "1980-01-01", "no", "no"),
                  (name, "2008-01-01", today, "1980-01-01"), (name, "2015-08-01", "2015-08-01", "1980-01-01")]
    grid = {}
    for rule in table["rules"]:
        rows = []
        for begun in classes_of(table):
            rows.append("".join("y" if binds(rule, begun, valid, record) else "n" for record in DAYS for valid in DAYS))
        grid[rule["id"]] = rows
    out = {"table_sha256": hashlib.sha256(encode(table)).hexdigest(), "days": DAYS, "grid": grid, "cases": []}
    for case in cases:
        site, valid, record, begun, burns, modified, only = [*case, None, None, None, None][:7]
        out["cases"].append({"site": site, "valid": valid, "record": record, "options": {
            "--kiln-begun": begun, "--burns-waste": burns, "--kiln-modified": modified, "--rule": only},
            "answer": answer(table, site, valid, record, begun, burns, modified, only)})
    return (json.dumps(out, ensure_ascii=False, indent=None, separators=(",", ":")).replace('{"site"', '\n{"site"')
            + "\n").encode()


def editions():
    """{section-year: text} of the Code's yearly sections."""
    with zipfile.ZipFile(EDITIONS) as archive:
        return {name.removesuffix(".xml"): archive.read(name) for name in sorted(archive.namelist())}


def pack(folder):
    """The sections this table is judged by, into one archive whose bytes depend on nothing else."""
    EDITIONS.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(EDITIONS, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
        for path in sorted(Path(folder).glob("*.xml")):
            if path.stem.rsplit("-", 1)[0] in SECTIONS or path.stem in ONCE:
                archive.writestr(zipfile.ZipInfo(path.name, (1980, 1, 1, 0, 0, 0)), path.read_bytes(),
                                 zipfile.ZIP_DEFLATED, 9)
    print(f"{EDITIONS.relative_to(ROOT)}: {len(editions())} sections")


def encode(table):
    """One row a line, so that a change shows."""
    lines = ["{"]
    for n, (key, value) in enumerate(table.items()):
        end = "," if n < len(table) - 1 else ""
        if isinstance(value, list) and value and isinstance(value[0], dict):
            rows = [json.dumps(row, ensure_ascii=False, separators=(",", ":")) for row in value]
            lines.append(f'"{key}":[\n' + ",\n".join(rows) + f"\n]{end}")
        else:
            lines.append(f'"{key}":' + json.dumps(value, ensure_ascii=False, separators=(",", ":")) + end)
    return ("\n".join([*lines, "}"]) + "\n").encode()


def main():
    parser = argparse.ArgumentParser(allow_abbrev=False)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--check", action="store_true")
    action.add_argument("--write", action="store_true")
    action.add_argument("--editions", metavar="FOLDER")
    args = parser.parse_args()
    if args.editions:
        pack(args.editions)
        return 0
    table = build()
    data, asked = encode(table), answers(table)
    if args.write:
        TABLE.write_bytes(data)
        ANSWERS.write_bytes(asked)
    elif not TABLE.exists() or TABLE.read_bytes() != data or ANSWERS.read_bytes() != asked:
        print(f"{TABLE} or {ANSWERS.name} is not what the registry gives; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(table['rules'])} rules from {len(table['documents'])} documents, "
          f"sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as why:
        print(f"refused: {why}", file=sys.stderr)
        sys.exit(3)
