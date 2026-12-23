#!/usr/bin/env python3
"""Build archive/twin/bids.json: what California's highway agency agreed to pay for concrete (plan §44.17, BD-106).

    python3 -I tools/twin/bids_table.py --check | --write
    python3 -I tools/twin/bids_table.py --fetch FOLDER      ask Caltrans again, about 120 requests in 6 minutes
    python3 -I tools/twin/bids_table.py --extract FOLDER    keep the rows of the pages in FOLDER

Caltrans publishes the bids on its contracts since 1993, item by item: the quantity it asked for, the price per unit,
the day the bids were opened, the district and the contract. This table holds the awarded bids for concrete cast on
the job. An item is in it when its code is in one of the chapters in `CHAPTERS`, its name says CONCRETE, and the name
does not begin with REMOVE or ASPHALTIC. Piles, barriers and precast pieces are bought by length or by the piece and
are in other chapters. Items that Caltrans's list no longer names are missing, except 401000, the concrete pavement of
1993 to 2012.

A price here is for concrete in place. It pays for forms, placing, finishing and the contractor's margin too, so it is
several times what a ready-mix plant charges. Quantities are the agency's estimates before the work.

`archive/twin/extract-bids/rows.csv` holds every row of the pages as the text of its cells, and `pages.json` the
address, time and SHA-256 of each page. The pages are not in the repository, because each holds a person's e-mail
address. The site shows 500 rows at most and says when there are more; such a page is refused, and `--fetch` asks for
fewer years. Rows in square feet, metres or pieces are counted in `left_out`. A cubic yard is 0.764554857984 m³,
exactly. `low`, `median` and `high` are the prices of the bids at a quarter, half and three quarters of the
way up the sorted list, so each is a price that somebody bid. Caltrans's entries stay as they are, also where a unit
must be wrong: contract 11-431644 has 34,674 cubic yards of textured paving at $14, which pulls down the average of
its group in 2025 but not the median.
"""

import argparse
import collections
import csv
from decimal import Decimal
from fractions import Fraction
import hashlib
import html
import importlib.util
import io
import json
from pathlib import Path
import re
import sys
import time
import urllib.parse
import urllib.request

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("market_table", HERE / "market_table.py")
mt = importlib.util.module_from_spec(spec)
sys.modules["market_table"] = mt
spec.loader.exec_module(mt)
pt, ROOT, Refusal = mt.pt, mt.ROOT, mt.Refusal

TABLE = ROOT / "archive/twin/bids.json"
EXTRACT = ROOT / "archive/twin/extract-bids"
PAGES = Path.home() / ".local/share/franken_concrete/caltrans-bids-2026-12-23"
SITE = "https://sv08data.dot.ca.gov/"
FIRST, LAST = 1993, 2026
MOST = "MORE THAN 500 RESULTS RETURNED"
CREDIT = "California Department of Transportation, Contract Cost Data"
CHAPTERS = {  # the beginning of an item's code
    "28": "bases", "40": "pavement", "5100": "structures", "5105": "minor structures and backfill",
    "721": "slopes and ditches", "73": "curbs, sidewalks and driveways",
}
OLD = {"401000": "CONCRETE PAVEMENT"}
HEADINGS = ["Select", "Item No. / Description", "Unit", "Dist", "Qty", "Unit Price", "Adj Price", "Total",
            "Bid Open Date", "Contract No.", "Bid", "M", "TRO"]
COLUMNS = ["page", "number", "item", "unit", "district", "quantity", "unit_price", "total", "opened", "contract",
           "bid", "mobilization", "overhead"]
YARDS = {"CY": Fraction(1), "M3": 1 / Fraction("0.764554857984")}  # cubic yards in one unit
RECENT = 2022
BANDS = ((0, "under 10"), (10, "10 to 100"), (100, "100 to 1,000"), (1_000, "1,000 and more"))


def chapter(code, name):
    """The group of an item, or None when it is not concrete cast on the job."""
    if "CONCRETE" not in name or name.startswith(("REMOVE", "ASPHALTIC")):
        return None
    return next((group for start, group in CHAPTERS.items() if code.startswith(start)), None)


def plain(cell):
    return re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", cell))).strip()


def read_page(name, page):
    """The rows of one page of results, as the texts of COLUMNS."""
    if MOST in page:
        raise Refusal(f"page {name} is cut off at 500 rows")
    heads = [plain(cell) for cell in re.findall(r"(?s)<th[ >].*?</th>", page)][:len(HEADINGS)]
    said = re.search(r"(?s)PARAMETERS:(.*?)TIMESTAMP", page)
    code, first, last = re.fullmatch(r"(\d{6})_(\d{4})-(\d{4})", name).groups()
    years = ",".join(map(str, range(int(first), int(last) + 1)))
    if (int(first), int(last)) == (FIRST, LAST):
        years = "All"
    wanted = f"Item = {code}; District=All; Year={years}; Convert=No; Bidders=Awarded Only"
    if heads != HEADINGS or not said or plain(said.group(1)) != wanted:
        raise Refusal(f"page {name} has other headings, or answers another question: {said and plain(said.group(1))}")
    rows = []
    for row in re.findall(r'(?s)<tr class="[^"]*" onmouseover.*?</tr>', page):
        cells = [plain(cell) for cell in re.findall(r"(?s)<td.*?</td>", row)]
        number = re.search(r"details\.php\?Num=(\d+)", row)
        if len(cells) != len(HEADINGS) or not number:
            raise Refusal(f"page {name}: a row of {len(cells)} cells")
        _, item, unit, district, quantity, price, _, total, opened, contract, bid, mobilization, overhead = cells
        rows.append([name, number.group(1), item, unit, district, quantity, price, total, opened, contract, bid,
                     mobilization, overhead])
    if len(rows) != page.count("details.php?Num="):
        raise Refusal(f"page {name}: {len(rows)} rows read of {page.count('details.php?Num=')}")
    return rows


def ask(url):
    """One answer of Caltrans's site, and when it was asked for."""
    at = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
    request = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0"})
    with urllib.request.urlopen(request, timeout=300) as reply:
        body = reply.read()
    time.sleep(2)
    return at, body


def fetch(folder, since=FIRST, until=LAST):
    """Asks for every item, and again by halves of the years where the answer was cut off."""
    folder.mkdir()
    listed = ask(f"{SITE}codes.php?Item=concrete")[1].decode()
    codes = dict(OLD)
    for row in re.findall(r"(?s)<tr.*?</tr>", listed):
        cells = [plain(cell) for cell in re.findall(r"(?s)<td.*?</td>", row)]
        if len(cells) == 2 and chapter(*cells):
            codes[cells[0]] = cells[1]
    pages = []

    def item(code, first, last):
        years = [] if (first, last) == (FIRST, LAST) else [("Year[]", f"y{y}") for y in range(first, last + 1)]
        url = f"{SITE}results.php?" + urllib.parse.urlencode([("item", code), ("ob", "1"), *years, ("unit", "none")])
        at, body = ask(url)
        if MOST.encode() in body:
            if first == last:
                raise Refusal(f"{code} has more than 500 bids in {first}")
            middle = (first + last) // 2
            item(code, first, middle)
            item(code, middle + 1, last)
            return
        name = f"{code}_{first}-{last}"
        (folder / f"{name}.html").write_bytes(body)
        pages.append({"page": name, "url": url, "captured_at": at, "sha256": hashlib.sha256(body).hexdigest()})
        print(name, codes[code], len(read_page(name, body.decode())), flush=True)

    for code in sorted(codes):
        item(code, since, until)
    (folder / "pages.json").write_text(json.dumps(pages, indent=1) + "\n")


def extract(folder):
    """{file name: bytes} of the extract that the pages in `folder` give."""
    pages, rows = json.loads((folder / "pages.json").read_text()), []
    for page in pages:
        body = (folder / f"{page['page']}.html").read_bytes()
        if hashlib.sha256(body).hexdigest() != page["sha256"]:
            raise Refusal(f"{page['page']} is not the page that was fetched")
        found = read_page(page["page"], body.decode())
        page["rows"] = str(len(found))
        rows += found
    text = io.StringIO()
    csv.writer(text, lineterminator="\n").writerows([COLUMNS, *rows])
    listed = "[\n" + ",\n".join(json.dumps(p, separators=(",", ":")) for p in pages) + "\n]\n"
    return {"pages.json": listed.encode(), "rows.csv": text.getvalue().encode()}


def money(text):
    if not re.fullmatch(r"\$\d+\.\d\d", text):
        raise Refusal(f"{text!r} is no amount of dollars")
    return Fraction(text[1:])


def rounded(value, digits=0):
    """An exact fraction in digits, half to even."""
    return str(Decimal(round(value * 10**digits)).scaleb(-digits))


def summary(bids):
    """Count, volume, dollars and prices of some bids."""
    yards, dollars = sum(b["yards"] for b in bids), sum(b["dollars"] for b in bids)
    prices = sorted(b["price"] for b in bids)
    at = {name: prices[(len(prices) * quarter + 3) // 4 - 1]
          for name, quarter in (("low", 1), ("median", 2), ("high", 3))}
    return {"bids": str(len(bids)), "yd3": rounded(yards), "dollars": rounded(dollars),
            "dollars_per_yd3": rounded(dollars / yards, 2), **{name: rounded(price, 2) for name, price in at.items()}}


def table_rows(text):
    """The rows of an extract's rows.csv."""
    rows = csv.DictReader(io.StringIO(text, newline=""))
    if rows.fieldnames != COLUMNS:
        raise Refusal(f"rows.csv has the columns {rows.fieldnames}")
    return list(rows)


def read_rows(folder):
    """The awarded bids in cubic yards, the pages, and what was left out."""
    with open(folder / "rows.csv", newline="") as f:
        return checked(json.loads((folder / "pages.json").read_text()), table_rows(f.read()))


def checked(pages, rows):
    """The same for pages and rows already read, once each row is in its place."""
    counted, numbers, bids = collections.Counter(), set(), []
    left_out = collections.Counter()
    for r in rows:
        counted[r["page"]] += 1
        code, _, name = r["item"].partition(" - ")
        opened = re.fullmatch(r"(\d\d)-(\d\d)-(\d{4})", r["opened"])
        first, _, last = r["page"].partition("_")[2].partition("-")
        if (r["number"] in numbers or r["bid"] != "1" or code != r["page"][:6] or not opened
                or not int(first) <= int(opened[3]) <= int(last) or not chapter(code, name)
                or not re.fullmatch(r"0[1-9]|1[0-2]", r["district"])):
            raise Refusal(f"bid {r['number']} on page {r['page']} is out of place: {list(r.values())}")
        numbers.add(r["number"])
        quantity, price, total = Fraction(r["quantity"]), money(r["unit_price"]), money(r["total"])
        if abs(quantity * price - total) > 2:
            raise Refusal(f"bid {r['number']}: {r['quantity']} at {r['unit_price']} is not {r['total']}")
        if r["unit"] not in YARDS:
            left_out[f"in {r['unit']}"] += 1
        elif price == 0:
            left_out["at no price"] += 1
        else:
            bids.append({
                "code": code, "name": name, "group": chapter(code, name), "year": int(opened[3]),
                "date": f"{opened[3]}-{opened[1]}-{opened[2]}", "district": r["district"],
                "contract": r["contract"], "yards": quantity * YARDS[r["unit"]], "dollars": total,
                "price": price / YARDS[r["unit"]]})
    if counted != {p["page"]: int(p["rows"]) for p in pages if p["rows"] != "0"}:
        raise Refusal("rows.csv does not hold the rows of every page")
    return bids, pages, left_out


def whole_years(pages):
    """Every item was asked about for every year, once."""
    asked = collections.defaultdict(list)
    for page in pages:
        code, _, years = page["page"].partition("_")
        first, last = map(int, years.split("-"))
        asked[code] += range(first, last + 1)
    wrong = [code for code, years in asked.items() if sorted(years) != list(range(FIRST, LAST + 1))]
    if wrong or not set(OLD) <= set(asked):
        raise Refusal(f"some years were not asked for, or twice: {wrong}")


def build(folder=EXTRACT):
    bids, pages, left_out = read_rows(folder)
    whole_years(pages)
    grouped = collections.defaultdict(list)
    for bid in bids:
        grouped[bid["code"]].append(bid)
    items = []
    for code, mine in sorted(grouped.items()):
        years = collections.defaultdict(list)
        for bid in mine:
            years[bid["year"]].append(bid)
        recent = sorted((b for b in mine if b["year"] >= RECENT),
                        key=lambda b: (b["date"], b["contract"], b["price"], b["yards"]))
        items.append({
            "code": code, "name": collections.Counter(b["name"] for b in mine).most_common(1)[0][0],
            "group": mine[0]["group"], "bids": str(len(mine)),
            "years": [{"year": str(year), **summary(those)} for year, those in sorted(years.items())],
            "recent": [[b["date"], b["district"], b["contract"], rounded(b["yards"], 2), rounded(b["price"], 2)]
                       for b in recent]})
    groups, sizes = [], []
    for group in CHAPTERS.values():
        mine = [b for b in bids if b["group"] == group]
        for year in range(FIRST, LAST + 1):
            groups.append({"group": group, "year": str(year), **summary([b for b in mine if b["year"] == year])})
        for (least, band), most in zip(BANDS, [b[0] for b in BANDS[1:]] + [float("inf")]):
            those = [b for b in mine if b["year"] >= RECENT and least <= b["yards"] < most]
            if those:
                sizes.append({"group": group, "yd3_asked": band, **summary(those)})
    captured = [p["captured_at"] for p in pages]
    return {
        "schema": "fconc.twin.bids.v1", "last_evidence_us": pt.micros(max(captured).replace("Z", "+00:00")),
        "credit": CREDIT,
        "source": {"id": "DOT-CA-BIDS", "url": SITE + "contractcost/", "captured_from": min(captured),
                   "captured_to": max(captured), "pages": str(len(pages)),
                   "pages_sha256": hashlib.sha256((folder / "pages.json").read_bytes()).hexdigest(),
                   "rows_sha256": hashlib.sha256((folder / "rows.csv").read_bytes()).hexdigest()},
        "first_bid": min(b["date"] for b in bids), "last_bid": max(b["date"] for b in bids),
        "bids": str(len(bids)), "left_out": {k: str(n) for k, n in sorted(left_out.items())},
        "recent_from": str(RECENT), "groups": groups, "sizes": sizes, "items": items,
    }


def encode(table):
    return mt.encode(table, ("groups", "sizes", "items"), ())


def main():
    parser = argparse.ArgumentParser(description=__doc__.partition("\n")[0])
    action = parser.add_mutually_exclusive_group(required=True)
    for name in ("check", "write"):
        action.add_argument(f"--{name}", action="store_true")
    for name in ("fetch", "extract"):
        action.add_argument(f"--{name}", type=Path, metavar="FOLDER")
    args = parser.parse_args()
    if args.fetch:
        fetch(args.fetch)
        return 0
    if args.extract:
        EXTRACT.mkdir(exist_ok=True)
        for name, data in extract(args.extract).items():
            (EXTRACT / name).write_bytes(data)
        return 0
    table = build()
    data = encode(table)
    if args.write:
        TABLE.write_bytes(data)
    elif not TABLE.exists() or TABLE.read_bytes() != data:
        print(f"{TABLE} is not what the extract gives; see --write", file=sys.stderr)
        return 3
    pages = "the pages are not on this machine"
    if PAGES.exists():
        for name, kept in extract(PAGES).items():
            if (EXTRACT / name).read_bytes() != kept:
                raise Refusal(f"{name} is not what the pages in {PAGES} give")
        pages = "the extract equals the pages"
    print(f"{TABLE.relative_to(ROOT)}: {table['bids']} bids for {len(table['items'])} items, {pages}, "
          f"sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as why:
        print(f"refused: {why}", file=sys.stderr)
        sys.exit(3)
