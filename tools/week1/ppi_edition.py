"""Identify the dated BLS PPI news release and read its NSA commodity indices from Table 9."""

import calendar
import datetime as dt
from decimal import Decimal
from html.parser import HTMLParser
import re
from zoneinfo import ZoneInfo


NY = ZoneInfo("America/New_York")
TABLE = "Table 9. Producer price indexes for commodity and service groupings and individual items, not seasonally adjusted"


def urls(target, release):
    date = dt.date.fromisoformat(target + "-01")
    issue = f"ppi-detailed-report-{calendar.month_name[date.month].lower()}-{date.year}.xlsx"
    notice = "ppi_" + release.astimezone(NY).strftime("%m%d%Y") + ".htm"
    return ("https://www.bls.gov/ppi/detailed-report/" + issue,
            "https://www.bls.gov/news.release/archives/" + notice)


class _ReleaseText(HTMLParser):
    def __init__(self):
        super().__init__()
        self.in_pre = False
        self.text = []

    def handle_starttag(self, tag, attrs):
        if tag == "pre":
            self.in_pre = True

    def handle_endtag(self, tag):
        if tag == "pre":
            self.in_pre = False

    def handle_data(self, data):
        if self.in_pre:
            self.text.append(data)


def check_notice(raw, target, release):
    parser = _ReleaseText()
    parser.feed(raw.decode("utf-8"))
    parser.close()
    text = " ".join(" ".join(parser.text).split())
    date = dt.date.fromisoformat(target + "-01")
    title = date.strftime("PRODUCER PRICE INDEXES - %B %Y").upper()
    match = re.search(r"Transmission of material in this release is embargoed until\s+USDL [0-9-]+ "
                      r"([0-9]{1,2}:[0-9]{2}) ([ap])\.m\. \(ET\) "
                      r"([A-Za-z]+, [A-Za-z]+ [0-9]{1,2}, [0-9]{4})", text)
    if not re.search(r"\b" + re.escape(title) + r"\b", text) or not match:
        raise ValueError("unexpected PPI news release title or missing dated release notice")
    posted = dt.datetime.strptime(f"{match[3]} {match[1]} {match[2]}m", "%A, %B %d, %Y %I:%M %p").replace(tzinfo=NY)
    if posted != release or posted.strftime("%A") != match[3].split(",")[0]:
        raise ValueError("PPI release notice disagrees with registered publication clock")


def _index(value):
    if value in ("-", "–", "—", ""):
        return None
    if not re.fullmatch(r"[0-9]{1,12}(?:\.[0-9]{1,20})?", value):
        raise ValueError("unexpected BLS index cell")
    raw = Decimal(value)
    # BLS displays three decimals. Excel stores e.g. 356.434 as 356.43400000000003.
    index = raw.quantize(Decimal("0.001"))
    if index <= 0 or abs(raw - index) > Decimal("1e-10"):
        raise ValueError("nonpositive index or unexpected BLS index precision")
    return str(index)


def _month(header):
    match = re.fullmatch(r"([A-Za-z]+)\.?\s+([0-9]{4})", header.strip())
    if not match:
        raise ValueError("unrecognized month in BLS Table 9")
    for month in range(1, 13):
        if match[1] in (calendar.month_name[month], calendar.month_abbr[month], "Sept" if month == 9 else ""):
            return dt.date(int(match[2]), month, 1)
    raise ValueError("unknown month in BLS Table 9")


def indices(book, target, release, series):
    """Read both operands from the edition whose cover, news reference and column dates agree."""
    date = dt.date.fromisoformat(target + "-01")
    label = date.strftime("%B %Y")
    cover = book["Table of Contents"]
    if cover[:3] != [[label + " PPI Detailed Report"], ["Producer Price Indexes, " + label], [urls(target, release)[1]]]:
        raise ValueError("PPI edition or archived release reference mismatch")
    rows = book["Table 9"]
    if (len(rows) < 5 or rows[0] != ["", TABLE] or not rows[1][1].startswith("[" + label + ",")
            or rows[3][:6] != ["Indent Level", "Title", "Commodity code", "", "Other index base", "Unadjusted index"]
            or rows[4][:5] != ["", "", "Group code", "Item code", ""]):
        raise ValueError("unexpected BLS commodity index table")
    dates = [_month(header) for header in rows[4][5:]]
    previous = (date - dt.timedelta(days=1)).replace(day=1)
    if dates[-2:] != [previous, date] or len(set(dates)) != len(dates):
        raise ValueError("ambiguous or missing adjacent index month columns")
    current_col = 4 + len(dates)
    result = {}
    for row in rows[5:]:
        if len(row) < 4 or row[2] != "13":
            continue
        key = "WPU" + row[2] + row[3]
        if key not in series:
            continue
        if key in result:
            raise ValueError(f"duplicate Table 9 commodity {key}")
        cells = row + [""] * max(0, current_col + 1 - len(row))
        result[key] = {"index": _index(cells[current_col]), "previous_index": _index(cells[current_col - 1])}
    if not result:
        raise ValueError("no registered commodities in Table 9")
    return result
