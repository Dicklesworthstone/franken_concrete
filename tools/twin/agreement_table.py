#!/usr/bin/env python3
"""Build archive/twin/agreement.json: which of two agencies looks after safety at a quarry, a cement plant, a concrete
plant or a cement terminal (plan §23.3 ADR-REG-05, BD-035).

    python3 -I tools/twin/agreement_table.py --check | --write | --answers

The Mine Safety and Health Administration (MSHA) and the Occupational Safety and Health Administration (OSHA) drew their
line in an agreement of March 29, 1979. OSHA's page of it is stored whole in archive/twin/extract-agreement. This program
finds each clause by its place in the page's numbered lists (B.6.a is part B, paragraph 6, letter a), or in Appendix A
by the heading before it, and copies the words into the table that `fconc reg jurisdiction` is compiled with.

`READING` is what those words say about each kind of work, as rows. The command reads them with a match in
crates/fconc-core/src/jurisdiction.rs. `--answers` writes what the rows say for every combination of facts, and the
tests hold the command to it.
"""

import argparse
import csv
import hashlib
from html.parser import HTMLParser
import itertools
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
TABLE, ANSWERS = ROOT / "archive/twin/agreement.json", ROOT / "fixtures/regulatory/jurisdiction_answers.json"
EXTRACT = ROOT / "archive/twin/extract-agreement"
CREDIT = "U.S. Department of Labor, MSHA and OSHA, Interagency Agreement of March 29, 1979"
# Each clause: its name in the table, what the agreement calls it, the agency that it is about, and where it stands: a
# place in the lists of the main part, or in Appendix A the paragraph that follows a heading, or a paragraph's beginning.
CLAUSES = (
    ("cement-plant", "B.6.a", "MSHA", ("list", ("B", "6", "a")), "alumina and cement plants."),
    ("concrete-plant", "B.6.b", "OSHA", ("list", ("B", "6", "b")), "whether or not located on mine property: "),
    ("doubt", "B.8", None, ("list", ("B", "8")), "MSHA District Manager and OSHA Regional Administrator"),
    ("mining", "App. A", "MSHA", ("begins", "Following is a list indicating mining operations"), "MSHA has authority"),
    ("milling", "App. A", "MSHA", ("begins", "Following is a list with general definitions of milling"), "crushing, grinding"),
    ("stockpile", "App. A", "OSHA", ("after", "Concrete Ready-Mix or Batch Plants"), "at the plant stockpile."),
)
ACTIVITIES = ("quarry", "stone_mill", "cement_plant", "concrete_plant", "cement_terminal", "other")
SIDES = ("before_stockpile", "after_stockpile")
# What the words say: activity, on mine property, side of the stockpile -> agency, clause. "*" is anything, None is not
# told. The first row that fits counts. An agency of None is open: "missing" if a fact is not told that would decide,
# "undecided" if the agreement does not say.
READING = (
    (None, "*", "*", "missing", None),
    ("quarry", "*", "*", "MSHA", "mining"),
    ("stone_mill", "*", "*", "MSHA", "milling"),
    ("cement_plant", "*", "*", "MSHA", "cement-plant"),
    ("concrete_plant", "*", None, "OSHA", "concrete-plant"),
    ("concrete_plant", "*", "after_stockpile", "OSHA", "stockpile"),
    ("concrete_plant", True, "before_stockpile", "MSHA", "stockpile"),
    ("concrete_plant", False, "before_stockpile", "undecided", "doubt"),
    ("concrete_plant", None, "before_stockpile", "missing", None),
    ("cement_terminal", False, "*", "OSHA", "concrete-plant"),
    ("cement_terminal", True, "*", "undecided", "doubt"),
    ("cement_terminal", None, "*", "missing", None),
    ("other", "*", "*", "undecided", "doubt"),
)


class Refusal(Exception):
    """The page is not what this program was written for."""


class Page(HTMLParser):
    """The paragraphs of the page's article, each with its place in the numbered lists, as ("B", "6", "a")."""

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.inside = False
        self.lists = []
        self.words = None
        self.paragraphs = []

    def handle_starttag(self, tag, attributes):
        if tag == "article":
            self.inside = True
        elif self.inside and tag in ("ol", "ul"):
            self.lists.append(0)
        elif self.inside and tag == "li" and self.lists:
            self.lists[-1] += 1
        elif self.inside and tag == "p":
            self.words = []

    def handle_endtag(self, tag):
        if tag == "article":
            self.inside = False
        elif self.inside and tag in ("ol", "ul") and self.lists:
            self.lists.pop()
        elif self.inside and tag == "p" and self.words is not None:
            text = " ".join("".join(self.words).split())
            if text:
                self.paragraphs.append((self.place(), text))
            self.words = None

    def handle_data(self, data):
        if self.words is not None:
            self.words.append(data)

    def place(self):
        """The agreement counts its parts with capitals, the paragraphs with numbers, and what is below with letters."""
        styles = (lambda n: chr(64 + n), str, lambda n: chr(96 + n))
        return tuple(style(n) for style, n in zip(styles, self.lists))


def source():
    with open(EXTRACT / "files.csv", newline="", encoding="utf-8") as raw:
        (row,) = csv.DictReader(raw)
    return row


def paragraphs(page=None):
    row = source()
    raw = (EXTRACT / row["file"]).read_bytes() if page is None else page
    if page is None and hashlib.sha256(raw).hexdigest() != row["sha256"]:
        raise Refusal(f"{row['file']} is not the page that was fetched")
    reader = Page()
    reader.feed(raw.decode("utf-8"))
    return reader.paragraphs


def clause(found, where):
    """The words of a clause, which must stand there once."""
    way, what = where
    if way == "list":
        hits = [text for place, text in found if place == what]
        # What is below a letter or a number starts with its own paragraph, and more can follow it.
        hits = hits[:1]
    elif way == "after":
        hits = [after for (_, text), (_, after) in itertools.pairwise(found) if text == what]
    else:
        hits = [text for _, text in found if text.startswith(what)]
    if len(hits) != 1:
        raise Refusal(f"{what}: {len(hits)} paragraphs, not one")
    return hits[0]


def table(page=None):
    found = paragraphs(page)
    clauses = []
    for name, label, agency, where, must in CLAUSES:
        words = clause(found, where)
        if must not in words:
            raise Refusal(f"{label} ({name}) does not say {must!r}")
        clauses.append({"id": name, "clause": label, "agency": agency, "words": words})
    if ("Dated: March 29, 1979" not in " ".join(text for _, text in found)):
        raise Refusal("the page has another date")
    row = source()
    return {
        "schema": "fconc.twin.agreement.v1",
        "credit": CREDIT,
        "source": {"id": row["source_id"], "url": row["url"], "sha256": row["sha256"], "captured_at": row["captured_at"]},
        "dated": "1979-03-29",
        "clauses": clauses,
    }


def read(activity, on_mine_property, side):
    """(agency or "missing" or "undecided", name of the clause or None)."""
    for row in READING:
        if all(want == "*" or want == told for want, told in zip(row, (activity, on_mine_property, side))):
            return row[3], row[4]
    raise AssertionError((activity, on_mine_property, side))


def answers():
    rows = []
    for activity in (None, *ACTIVITIES):
        for place in (None, False, True):
            for side in (None, *SIDES):
                agency, name = read(activity, place, side)
                rows.append({"activity": activity, "on_mine_property": place, "work": side, "agency": agency,
                             "clause": name})
    return rows


def lines(rows):
    """One row to a line."""
    return "[\n" + ",\n".join(json.dumps(row) for row in rows) + "\n]\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    what = parser.add_mutually_exclusive_group(required=True)
    for name in ("--check", "--write", "--answers"):
        what.add_argument(name, action="store_true")
    chosen = parser.parse_args()
    try:
        made = json.dumps(table(), ensure_ascii=False, indent=1) + "\n"
    except (OSError, ValueError, Refusal) as error:
        print(f"refused: {error}", file=sys.stderr)
        return 3
    if chosen.write:
        TABLE.write_text(made, encoding="utf-8")
    if chosen.answers:
        ANSWERS.write_text(lines(answers()), encoding="utf-8")
    if chosen.check:
        for path, wanted in ((TABLE, made), (ANSWERS, lines(answers()))):
            if not path.is_file() or path.read_text(encoding="utf-8") != wanted:
                print(f"refused: {path.relative_to(ROOT)} is not what this program makes", file=sys.stderr)
                return 3
    print(f"{len(CLAUSES)} clauses of the agreement; {len(answers())} combinations of facts")
    return 0


if __name__ == "__main__":
    sys.exit(main())
