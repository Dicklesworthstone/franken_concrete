#!/usr/bin/env python3
"""Read the strength tests of seven years out of Tennessee's weekly cylinder lists (plan §44.51, BD-138).

    python3 -I tools/twin/strength_extract.py --check | --write | --fetch

The state's transport department printed every concrete cylinder that its laboratories broke, week by week: contract,
mix design, cylinder, strength, required strength, and the days on which it was made and broken. The lists of 2018 to
2024 have left its website; the Internet Archive keeps them. `archive/twin/strength/lists.csv` names each list with its
old address, the Archive's time stamp and its SHA-256.

`archive/twin/strength/tests.csv` has one line for each sample and age: the day it was made, its age in days, the
strength that the state requires, the mix design and contract as printed, the label of its cylinders without the last
letter, and the strength of each cylinder in psi. The lists name no person. The age comes from the two dates, since a
test on the Monday after is often printed as one of 28 days. Left out are cylinders tested by the hour, those whose
dates and printed age are more than five days apart, those whose load divided by the area is not the printed strength,
those that an earlier list had already, and those that were divided by the area of a smaller cylinder than was broken:
a few are printed 2.25 times as strong as the others of their sample, which are 6 inches wide and not 4.

`--check` and `--write` need the lists in `~/.local/share/franken_concrete/papers/tdot-cylinders` (`--fetch` downloads
them, slowly) and the program `pdftotext`. Without the lists `--check` only holds the two files to each other.
"""

import argparse
import collections
from concurrent.futures import ThreadPoolExecutor
import csv
import datetime
import hashlib
import io
import math
from pathlib import Path
import re
import subprocess
import sys
import time
import urllib.request

ROOT = Path(__file__).resolve().parents[2]
FOLDER = ROOT / "archive/twin/strength"
LISTS, TESTS = FOLDER / "lists.csv", FOLDER / "tests.csv"
RAW = Path.home() / ".local/share/franken_concrete/papers/tdot-cylinders"
AGENT = "Mozilla/5.0 (compatible; first-print-capture/0.1)"
PAUSE_S = 4
LIST_COLUMNS = ["list", "url", "archived", "sha256", "cylinders", "unread", "left_out"]
TEST_COLUMNS = ["made", "age", "required", "mix", "contract", "cylinder", "psi"]
# The load divided by the area may differ from the printed strength by its rounding and a little more.
SAME = 0.012
APART_DAYS = 5

DATE = r"(\d{1,2}/\d{1,2}/\d{2,4})"
AGE = r"(\d{1,3}(?:\.\d+)?) ?(HRS?|HOURS?|H|D|DAYS?)?\.?"
PSI = r"(<? ?\d{3,5})"
# Four layouts: until the spring of 2019, in May 2019, later in that year, and since 2020.
OLDEST = re.compile(rf"^\s*(\d\.?\d*) +(\S+) +(.+?) +{PSI} +(\d{{3,5}}) +{AGE} +{DATE} +{DATE}(?: +(.+?))?\s*$", re.I)
OLD = re.compile(
    rf"^\s*(\S+(?: \S+)?) +{AGE} +(.+?) +([\d,]+) +{PSI} +(\d+\.\d+) +(.*?) *(Pass|Fail|N/?A|-+)\s+(?:(\S.*?) +)?"
    rf"(\d{{3,5}}) +{DATE} +{DATE}\s*$", re.I)
NUMBERED = re.compile(
    rf"^\s*\d{{1,3}} +(\S+) +{AGE} +(.+?) +([\d,]+) +(<? ?\d{{3,5}}(?:\.\d+)?) +(\d+\.\d+) +(.*?) *(Pass|Fail|N/?A|-+)\s+"
    rf"(?:(\S.*?) +)?(\d+(?:\.\d+)?) +{DATE} +{DATE}\s*$", re.I)
NEW = re.compile(
    rf"^\s*(\S+(?: \S+)?) +{AGE} +(.+?) +([\d,]+) +{PSI} +(\d+\.\d+) +(Pass|Fail|N/?A|-+)\s+(?:(\S.*?) +)?"
    rf"(\d{{3,5}}) +{DATE} +{DATE} *(.*)$", re.I)


class Refusal(ValueError):
    """The lists or the two files are not what this program expects."""


def day(text):
    """The date in a list's own form, or None where it is no date."""
    month, date, year = map(int, text.split("/"))
    try:
        return datetime.date(year + 2000 if year < 100 else year, month, date)
    except ValueError:
        return None


def whole(text):
    return int(re.sub(r"\D", "", text))


def cylinder(line):
    """One printed line as a cylinder: contract, age, hours, label, load, psi, area, mix, required, made, broken."""
    if m := NEW.match(line):
        contract, age, unit, label, load, psi, area, _, mix, required, made, broken, _ = m.groups()
    elif m := OLD.match(line):
        contract, age, unit, label, load, psi, area, _, _, mix, required, made, broken = m.groups()
    elif m := NUMBERED.match(line):
        contract, age, unit, label, load, psi, area, _, _, mix, required, made, broken = m.groups()
        psi = str(round(float(psi.strip("< "))))
        # One of these lists has the required strength in ksi.
        required = str(round(1000 * float(required))) if float(required) < 20 else required
    elif m := OLDEST.match(line):
        _, contract, label, psi, required, age, unit, made, broken, mix = m.groups()
        load = area = None
    else:
        return None
    return {
        "contract": contract.strip().upper(),
        "age": float(age),
        "hours": bool(unit) and unit.upper().startswith("H"),
        "label": label.replace(" ", "").upper(),
        "load": whole(load) if load else None,
        "psi": whole(psi),
        "area": float(area) if area else None,
        "mix": re.sub(r"\s+", " ", (mix or "").strip().upper()),
        "required": int(float(required)),
        "made": day(made),
        "broken": day(broken),
    }


def usable(c):
    """Whether a cylinder counts: tested by the day, for a required strength, with facts that agree with each other."""
    if c["hours"] or c["made"] is None or c["broken"] is None or c["required"] == 0:
        return False
    days = (c["broken"] - c["made"]).days
    if days < 1 or abs(days - c["age"]) > APART_DAYS:
        return False
    return c["load"] is None or abs(c["load"] / c["area"] / c["psi"] - 1) <= SAME


def sample(label):
    """The label of a sample: a cylinder's own, without the letter that numbers its cylinders."""
    return re.sub(r"(?<=\d)-?[A-D]$", "", label)


def another_size(cylinders):
    """The cylinders whose strength fits those of a larger size in their sample better by the larger area.

    Each is held to the larger ones that were broken on the same day or next after it."""
    groups = collections.defaultdict(list)
    for c in cylinders:
        if c["area"]:
            groups[c["made"], c["contract"], c["mix"], number(c["label"])].append(c)
    wrong = []
    for group in groups.values():
        for c in group:
            larger = [o for o in group if o["area"] > 1.5 * c["area"] and o["broken"] >= c["broken"]]
            beside = [o for o in larger if o["broken"] == min(o["broken"] for o in larger)]
            if beside:
                usual = sum(o["psi"] for o in beside) / len(beside)
                if c["psi"] / usual > math.sqrt(beside[0]["area"] / c["area"]):
                    wrong.append(c)
    return wrong


def number(label):
    """The label of a sample without the letter of any of its cylinders, also of those that were broken early: 121 for
    121E, and 9D for 9D-B, which is one of several sets with the number 9."""
    return re.sub(r"-[A-Z]$|(?<=\d)[A-Z]$", "", label)


def joined(text):
    """A list whose last columns were printed on pages of their own, with each line made whole again."""
    pages = [page.split("\n") for page in text.split("\f") if page.strip()]
    left, right = pages[:len(pages) // 2], pages[len(pages) // 2:]
    if any(cylinder(line) for page in right for line in page):
        return text
    filled = [[[line for line in page if line.strip()] for page in half] for half in (left, right)]
    # An empty cell leaves an empty line, so either all lines or those with something on them must match.
    for front, back in ((left, right), filled):
        if list(map(len, front)) == list(map(len, back)):
            return "\n".join(f"{a}   {b}" for x, y in zip(front, back) for a, b in zip(x, y))
    return text


def read(text):
    """The usable cylinders of a list, how many lines with a date were not understood, and how many were left out."""
    found, unread, left = [], 0, 0
    for line in joined(text).splitlines():
        if not re.search(DATE, line):
            continue
        c = cylinder(line)
        if c is None:
            unread += 1
        elif usable(c):
            found.append(c)
        else:
            left += 1
    return found, unread, left


def samples(cylinders):
    """The lines of tests.csv, by the day on which they were made."""
    groups = collections.OrderedDict()
    for c in cylinders:
        key = (c["made"], (c["broken"] - c["made"]).days, c["required"], c["mix"], c["contract"], sample(c["label"]))
        groups.setdefault(key, []).append(c["psi"])
    order = sorted(groups.items(), key=lambda g: (g[0][0], g[0][4], g[0][3], place(g[0][5]), g[0][1], g[0][2]))
    return [[k[0].isoformat(), *map(str, k[1:]), " ".join(map(str, psi))] for k, psi in order]


def place(label):
    """Labels in the order in which the cylinders were made: by number where they have one."""
    number = re.search(r"\d+", label)
    return (int(number[0]) if number else 0, label)


def table(columns, rows):
    out = io.StringIO()
    writer = csv.writer(out, lineterminator="\n")
    writer.writerow(columns)
    writer.writerows(rows)
    return out.getvalue()


def named():
    """The rows of lists.csv."""
    with LISTS.open(encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def build():
    """Both files from the lists on this machine."""
    def one(row):
        body = (RAW / row["list"]).read_bytes()
        if hashlib.sha256(body).hexdigest() != row["sha256"]:
            raise Refusal(f"{row['list']} is not the list that lists.csv names")
        run = subprocess.run(["pdftotext", "-layout", "-", "-"], input=body, capture_output=True, check=True)
        return read(run.stdout.decode("utf-8"))

    rows = named()
    with ThreadPoolExecutor(4) as pool:
        got = list(pool.map(one, rows))
    fresh, had = [], set()
    for found, _, _ in got:
        # Two cylinders of one list may agree in everything; one that an earlier list had is the same cylinder.
        fresh.append([c for c in found if same(c) not in had])
        had.update(map(same, fresh[-1]))
    wrong = set(map(id, another_size([c for new in fresh for c in new])))
    lists, cylinders = [], []
    for r, (found, unread, left), new in zip(rows, got, fresh):
        kept = [c for c in new if id(c) not in wrong]
        cylinders += kept
        left += len(found) - len(kept)
        lists.append([r["list"], r["url"], r["archived"], r["sha256"], len(kept), unread, left])
    return table(LIST_COLUMNS, lists), table(TEST_COLUMNS, samples(cylinders))


def same(c):
    """What makes two printed cylinders one, though a later list may correct its mix."""
    return c["contract"], c["label"], c["load"], c["psi"], c["made"], c["broken"]


def agree():
    """Hold the two files to each other: as many cylinders in the one as the other says, in order, and no doubles."""
    with TESTS.open(encoding="utf-8", newline="") as f:
        rows = list(csv.DictReader(f))
    if list(rows[0]) != TEST_COLUMNS:
        raise Refusal("tests.csv has other columns")
    told = sum(int(r["cylinders"]) for r in named())
    held = sum(len(r["psi"].split()) for r in rows)
    if told != held:
        raise Refusal(f"lists.csv counts {told} cylinders, tests.csv has {held}")
    if any(a["made"] > b["made"] for a, b in zip(rows, rows[1:])):
        raise Refusal("tests.csv is not in the order of the days")
    keys = [tuple(r[c] for c in TEST_COLUMNS[:-1]) for r in rows]
    if len(set(keys)) != len(keys):
        raise Refusal("tests.csv names a sample twice")
    return len(rows), held


def fetch():
    for row in named():
        path = RAW / row["list"]
        if path.exists():
            continue
        address = f"https://web.archive.org/web/{row['archived']}id_/{row['url']}"
        with urllib.request.urlopen(urllib.request.Request(address, headers={"User-Agent": AGENT}), timeout=90) as r:
            body = r.read()
        if hashlib.sha256(body).hexdigest() != row["sha256"]:
            raise Refusal(f"{address} is no longer the list that lists.csv names")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(body)
        time.sleep(PAUSE_S)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    group = parser.add_mutually_exclusive_group(required=True)
    for name in ("check", "write", "fetch"):
        group.add_argument(f"--{name}", action="store_true")
    args = parser.parse_args()
    if args.fetch:
        fetch()
        return
    whole_set = all((RAW / r["list"]).exists() for r in named())
    if args.write or whole_set:
        lists, tests = build()
        if args.write:
            LISTS.write_text(lists, encoding="utf-8")
            TESTS.write_text(tests, encoding="utf-8")
        elif (lists, tests) != (LISTS.read_text(encoding="utf-8"), TESTS.read_text(encoding="utf-8")):
            raise Refusal("the files in archive/twin/strength are not what the lists give; run --write")
    count, held = agree()
    print(f"{count} samples, {held} cylinders" + ("" if whole_set else "; the lists themselves are not on this machine"))


if __name__ == "__main__":
    try:
        main()
    except Refusal as e:
        sys.exit(f"strength_extract: {e}")
