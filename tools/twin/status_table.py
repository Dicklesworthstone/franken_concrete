#!/usr/bin/env python3
"""Build archive/twin/status.json: how far twelve federal rules, laws and standards have got, what moved their days, and
what binds because of it (plan §23, BD-035).

    python3 -I tools/twin/status_table.py --check | --write

registries/regulatory_instruments.toml holds the facts, each with its document and the words that say so; the documents
that registries/regulatory_status.toml has already are taken from there. This program refuses a registry whose facts
have no document, stand in the wrong order or are cited by nothing, and writes the table that `fconc reg status` is
compiled with.

It also reads the facts itself: `answer` tells for a day, by what was known on a day, the stage, the changes and what
binds. fixtures/regulatory/status_answers.json keeps those answers for the days in `DAYS`, and the tests hold the
command to them. The command asks `fconc_core::status`, so the two readings share the facts and nothing else.
"""

import argparse
import datetime
import json
from pathlib import Path
import re
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[2]
REGISTRY, OTHER = (ROOT / f"registries/regulatory_{name}.toml" for name in ("instruments", "status"))
TABLE, ANSWERS = ROOT / "archive/twin/status.json", ROOT / "fixtures/regulatory/status_answers.json"
CREDIT = ("Federal Register, Code of Federal Regulations and Public Laws, U.S. Government Publishing Office; Internal "
          "Revenue Bulletin; Unified Agenda, Office of Information and Regulatory Affairs")
STAGES = ("Planned", "Proposed", "Final", "Effective", "Vacated", "Repealed", "Withdrawn", "Superseded", "Voluntary")
KINDS = ("ComplianceDateDeferred", "JudicialStay", "EnforcementPause", "ReportingDeadlineMoved", "Phase", "Edition",
         "ApplicationShield")
PATHS = ("Primary", "IncorporatedPermitTerm", "AlternateVerification")
DATED = ("met_from", "met_until", "stayed_from", "paused_from", "voluntary", "outside")
OPEN = {"absent": "missing_facts", "edition": "edition"}
FIELDS = {
    "instrument": {"id", "case", "name", "cite", "first", "stage", "change", "duty"},
    "stage": {"known", "stage", "from", "doc", "quote"},
    "change": {"known", "kind", "about", "from", "until", "says", "doc", "quote", "unverified"},
    "duty": {"id", "asks", "who", "path"},
    "path": {"kind", "route", "needs"},
    "condition": {"id", "what", "fact"},
    "fact": {"known", "doc", "quote", *DATED, *OPEN},
    "pending": {"doc", "known", "stage", "instruments", "says", "quote", "ends", "rewrites", "closed", "closed_by"},
    "document": {"id", "printed", "citation", "url", "sha256"},
}
MISSING = ("Indeterminate", "missing_facts")
# The days asked about and the days on which it was known: the plan's three and two, and the days around the changes.
DAYS = (
    ("2025-01-01", "2025-10-01"), ("2026-06-01", "2025-10-01"), ("2026-11-28", "2025-10-01"),
    ("2025-01-01", "2026-11-28"), ("2026-06-01", "2026-11-28"), ("2026-11-28", "2026-11-28"),
    ("2010-09-08", "2026-12-28"), ("2010-11-07", "2010-11-07"), ("2011-05-20", "2011-05-20"),
    ("2018-06-22", "2016-03-25"), ("2018-06-23", "2016-03-25"), ("2023-10-22", "2023-08-23"),
    ("2023-10-23", "2023-08-22"), ("2024-06-01", "2024-06-01"), ("2025-03-16", "2025-01-14"),
    ("2025-03-17", "2025-01-13"), ("2025-05-30", "2025-05-30"), ("2025-05-31", "2025-05-31"),
    ("2026-04-08", "2024-04-18"), ("2026-04-08", "2025-04-10"), ("2026-04-08", "2025-04-11"),
    ("2026-04-08", "2026-04-06"), ("2026-05-31", "2026-05-31"), ("2026-06-01", "2026-06-01"),
    ("2026-09-30", "2026-08-30"), ("2026-10-01", "2026-08-31"), ("2026-10-14", "2026-10-14"),
    ("2026-12-28", "2026-12-28"), ("2027-03-11", "2026-12-28"), ("2031-05-01", "2026-12-28"),
)
# What would hold if a proposal became final as it was made: the document, from which day, the day asked, the day known.
SUPPOSED = (
    ("2025-17923", "2027-06-01", "2027-05-31", "2026-12-28"), ("2025-17923", "2027-06-01", "2027-06-01", "2026-12-28"),
    ("2026-05586", "2027-01-15", "2027-01-15", "2026-12-28"), ("2026-23859", "2027-06-01", "2027-07-01", "2026-12-28"),
)


class Refusal(Exception):
    """The registry cannot be used."""


def day(text, what):
    try:
        if not re.fullmatch(r"\d{4}-\d\d-\d\d", text):
            raise ValueError
        return datetime.date.fromisoformat(text)
    except (TypeError, ValueError):
        raise Refusal(f"{what}: {text!r} is no day") from None


def fields(row, kind, name):
    if set(row) - FIELDS[kind]:
        raise Refusal(f"{name}: nothing reads {sorted(set(row) - FIELDS[kind])}")


def cited(row, documents, name):
    """The document of a fact, which must be on record and must be quoted."""
    if row.get("doc") not in documents or len(row.get("quote", "")) < 20:
        raise Refusal(f"{name}: a fact without a document or without its words")


def ordered(rows, name):
    for row in rows:
        day(row["known"], f"{name}.known")
    if [row["known"] for row in rows] != sorted(row["known"] for row in rows):
        raise Refusal(f"{name}: its facts are not in the order in which they became known")


def unique(rows, name):
    ids = [row["id"] for row in rows]
    if len(set(ids)) != len(ids):
        raise Refusal(f"{name}: one id stands there twice")
    return set(ids)


def checked(registry, other):
    """The registry with all documents that it cites, if its form is right."""
    documents = {row["id"]: row for row in other["document"]}
    for row in registry["document"]:
        fields(row, "document", row["id"])
        day(row["printed"], row["id"])
        if row["id"] in documents or not re.fullmatch(r"[0-9a-f]{64}", row["sha256"]):
            raise Refusal(f"document {row['id']} is there twice or has no digest")
        documents[row["id"]] = row
    conditions = unique(registry["condition"], "conditions")
    instruments = unique(registry["instrument"], "instruments")
    used, needed = set(), set()
    for row in registry["instrument"]:
        name = row["id"]
        fields(row, "instrument", name)
        first = day(row["first"], f"{name}.first")
        ordered(row["stage"], name)
        for fact in row["stage"]:
            fields(fact, "stage", name)
            cited(fact, documents, name)
            used.add(fact["doc"])
            if fact["stage"] not in STAGES or (fact["from"] != "never" and not day(fact["from"], name)):
                raise Refusal(f"{name}: {fact['stage']!r} is no stage")
        if not any(fact["from"] != "never" and day(fact["from"], name) <= first for fact in row["stage"]):
            raise Refusal(f"{name}: no stage on its first day")
        ordered(row.get("change", []), name)
        for fact in row.get("change", []):
            fields(fact, "change", name)
            if fact.get("unverified") is not True:
                cited(fact, documents, name)
                used.add(fact["doc"])
            elif "doc" in fact or "quote" in fact:
                raise Refusal(f"{name}: a change is both unverified and quoted")
            if fact["kind"] not in KINDS or day(fact["from"], name) >= day(fact.get("until", "9999-12-31"), name):
                raise Refusal(f"{name}: no such kind of change, or it is over before it begins")
        unique(row["duty"], name)
        for duty in row["duty"]:
            fields(duty, "duty", name)
            for path in duty["path"]:
                fields(path, "path", name)
                if path["kind"] not in PATHS or not path["needs"] or set(path["needs"]) - conditions:
                    raise Refusal(f"{name}, {duty['id']}: a path of no kind, or one that rests on nothing")
                needed |= set(path["needs"])
    for row in registry["condition"]:
        name = row["id"]
        fields(row, "condition", name)
        ordered(row["fact"], name)
        begun = False
        for fact in row["fact"]:
            fields(fact, "fact", name)
            says = [key for key in (*DATED, *OPEN) if key in fact]
            if len(says) != 1:
                raise Refusal(f"{name}: a fact says one thing, not {len(says)}")
            if says[0] in OPEN:
                continue
            cited(fact, documents, name)
            used.add(fact["doc"])
            if not (says[0] == "met_until" and fact["met_until"] == "never"):
                day(fact[says[0]], f"{name}.{says[0]}")
            if says[0] == "met_until" and not begun:
                raise Refusal(f"{name}: it ends, and nothing says since when it holds")
            begun = begun or says[0] == "met_from"
    for row in registry["pending"]:
        name = row["doc"]
        fields(row, "pending", name)
        cited(row, documents, name)
        used |= {row["doc"]} | ({row["closed_by"]} if "closed" in row else set())
        touched = set(row.get("ends", [])) | set(row.get("rewrites", []))
        known = not set(row["instruments"]) - instruments and not touched - conditions
        if row["stage"] not in STAGES[:2] or not known or not touched:
            raise Refusal(f"pending {name}: not announced or proposed, or about nothing here")
        if "closed" in row and (row["closed"] <= row["known"] or row["closed_by"] not in documents):
            raise Refusal(f"pending {name}: closed before it was made, or by no document")
        for key in ("known", "closed"):
            day(row.get(key, row["known"]), f"{name}.{key}")
    if needed != conditions:
        raise Refusal(f"conditions that no path needs: {sorted(conditions - needed)}")
    if unread := {row["id"] for row in registry["document"]} - used:
        raise Refusal(f"documents that nothing cites: {sorted(unread)}")
    return registry, [documents[name] for name in sorted(used)]


def kept(rows, *keys):
    return [{key: row.get(key) for key in keys} for row in rows]


def build():
    registry, documents = checked(*(tomllib.loads(path.read_text(encoding="utf-8")) for path in (REGISTRY, OTHER)))
    since = (day(registry["checked"], "checked") - datetime.date(1970, 1, 1)).days
    return {
        "schema": "FMT-TWIN-STATUS-1",
        # The day on which the documents were looked through, by UTC.
        "last_evidence_us": str(since * 86_400_000_000),
        "credit": CREDIT,
        "first": registry["first"], "checked": registry["checked"],
        "instruments": [{
            "id": row["id"], "case": row["case"], "name": row["name"], "cite": row["cite"], "first": row["first"],
            "stages": kept(row["stage"], "known", "stage", "from", "doc", "quote"),
            "changes": kept(row.get("change", []), "known", "kind", "about", "from", "until", "says", "doc", "quote"),
            "duties": [{"id": duty["id"], "asks": duty["asks"], "who": duty["who"],
                        "paths": kept(duty["path"], "kind", "route", "needs")} for duty in row["duty"]],
        } for row in registry["instrument"]],
        "conditions": [{"id": row["id"], "what": row["what"], "facts": [
            {"known": fact["known"], "says": key, "value": fact[key]} | kept([fact], "doc", "quote")[0]
            for fact in row["fact"] for key in (*DATED, *OPEN) if key in fact]} for row in registry["condition"]],
        "pending": kept([{"ends": [], "rewrites": []} | row for row in registry["pending"]], "doc", "known", "stage",
                        "instruments", "says", "quote", "ends", "rewrites", "closed", "closed_by"),
        "documents": kept(documents, "id", "printed", "citation", "url", "sha256"),
    }


# ------------------------------------------------------------------------------------------------------------- answers


def stage(row, valid, record):
    """The stage that began last, by the last word on each stage's day."""
    begins = {fact["stage"]: fact["from"] for fact in row["stages"] if fact["known"] <= record}
    # "never" comes after every day.
    reached = [(start, STAGES.index(name), name) for name, start in begins.items() if start <= valid]
    return max(reached)[2] if reached and valid >= row["first"] else None


def modifiers(table, row, valid, record):
    """The changes that count on a day, and the actions that were pending on it."""
    if valid < row["first"]:
        return []
    begun = {}
    for fact in row["changes"]:
        if fact["known"] <= record and fact["from"] <= valid:
            begun[fact["kind"], fact["about"]] = fact
    found = [[fact["kind"], fact["says"]] for fact in begun.values() if valid < (fact["until"] or "9999-12-31")]
    for action in table["pending"]:
        over = action["closed"] if action["closed"] and action["closed"] <= record else "9999-12-31"
        if row["id"] in action["instruments"] and action["known"] <= min(valid, record) and valid < over:
            found.append(["PendingAction", action["says"]])
    return sorted(found)


def holds(condition, valid, record, ended=None):
    """Whether a condition holds, and why that is open if it is. `ended` is the day on which a supposition ends it."""
    known = [fact for fact in condition["facts"] if fact["known"] <= record]
    said = {fact["says"]: fact["value"] for fact in known}  # the last word on each thing
    if min(said.get("stayed_from", "never"), ended or "never") <= valid:
        return ("No", None)
    for key, reason in OPEN.items():
        if key in said:
            return ("Indeterminate", reason)
    for fact in reversed(known):
        if fact["says"] == "met_from":
            return ("Yes" if fact["value"] <= valid < said.get("met_until", "never") else "No", None)
        if fact["says"] in ("voluntary", "outside") and fact["value"] <= valid:
            return ("No", None)
    return MISSING


def first(values, *order):
    """The first value of the kind that comes first in `order`: "No" decides an AND, "Yes" an OR."""
    return next(value for kind in order for value in values if value[0] == kind)


def later(table, row, asked, valid, record, supposed):
    """The next day on which a duty binds otherwise, by what is known, and how it binds then."""
    needs = {name for path in asked["paths"] for name in path["needs"]}
    days = {fact["value"] for one in table["conditions"] if one["id"] in needs for fact in one["facts"]
            if fact["known"] <= record and fact["says"] in DATED and fact["says"] != "paused_from"}
    days |= {supposed[1]} if supposed else set()
    now = duty(table, row, asked, valid, record, supposed, False)
    for start in sorted(days - {"never"}):
        then = duty(table, row, asked, start, record, supposed, False)
        if start > valid and (then["binds"], then["reason"]) != (now["binds"], now["reason"]):
            return [start, then["binds"]]
    return None


def duty(table, row, asked, valid, record, supposed=None, ahead=True):
    conditions = {one["id"]: one for one in table["conditions"]}
    ended = {name: supposed[1] for action in table["pending"] if supposed and action["doc"] == supposed[0]
             for name in action["ends"]}
    needs = [name for path in asked["paths"] for name in path["needs"]]
    paths = [first([holds(conditions[name], valid, record, ended.get(name)) for name in path["needs"]],
                   "No", "Indeterminate", "Yes") for path in asked["paths"]]
    told = valid >= row["first"]
    paused = any(fact["says"] == "paused_from" and fact["known"] <= record and fact["value"] <= valid
                 for name in needs for fact in conditions[name]["facts"])
    watch = [action["doc"] for action in table["pending"]
             if action["known"] <= record and not (action["closed"] and action["closed"] <= record)
             and set(needs) & {*action["ends"], *action["rewrites"]}]
    binds, reason = first(paths, "Yes", "Indeterminate", "No") if told else MISSING
    return {"id": asked["id"], "binds": binds, "reason": reason, "paths": [value for value, _ in paths] if told else [],
            "enforcement": "Paused" if told and paused else "Active", "watch": watch,
            "next": later(table, row, asked, valid, record, supposed) if told and ahead else None}


def answer(table, valid, record, supposed=None):
    return {
        "valid": valid, "record": record, "supposed": list(supposed) if supposed else None,
        "instruments": [{
            "id": row["id"], "stage": stage(row, valid, record), "modifiers": modifiers(table, row, valid, record),
            "duties": [duty(table, row, asked, valid, record, supposed) for asked in row["duties"]],
        } for row in table["instruments"]],
    }


def answers(table):
    return [answer(table, valid, record) for valid, record in DAYS] + [
        answer(table, valid, record, (doc, start)) for doc, start, valid, record in SUPPOSED]


def lines(rows):
    """One instrument's answer to a line."""
    told = []
    for row in rows:
        head = json.dumps({key: row[key] for key in ("valid", "record", "supposed")}, ensure_ascii=False)
        body = ",\n  ".join(json.dumps(one, ensure_ascii=False) for one in row["instruments"])
        told.append(f'{head[:-1]}, "instruments": [\n  {body}]}}')
    return "[\n" + ",\n".join(told) + "\n]\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    what = parser.add_mutually_exclusive_group(required=True)
    for name in ("--check", "--write"):
        what.add_argument(name, action="store_true")
    chosen = parser.parse_args()
    try:
        table = build()
    except (OSError, ValueError, KeyError, Refusal) as error:
        print(f"refused: {type(error).__name__}: {error}", file=sys.stderr)
        return 3
    made = {TABLE: json.dumps(table, ensure_ascii=False, indent=1) + "\n", ANSWERS: lines(answers(table))}
    for path, text in made.items():
        if chosen.write:
            path.write_text(text, encoding="utf-8")
        elif not path.is_file() or path.read_text(encoding="utf-8") != text:
            print(f"refused: {path.relative_to(ROOT)} is not what this program makes", file=sys.stderr)
            return 3
    counts = {name: len(table[name]) for name in ("instruments", "conditions", "pending", "documents")}
    counts["duties"] = sum(len(row["duties"]) for row in table["instruments"])
    print(", ".join(f"{count} {name}" for name, count in counts.items()))
    return 0


if __name__ == "__main__":
    sys.exit(main())
