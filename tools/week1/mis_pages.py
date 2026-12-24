"""The printed cells of a USGS cement survey workbook (USGS-14), for every page layout since February 2024.

The forecaster's reader (mis_preledger.table) takes one year for a whole page. In a January report a page holds two
years: in 2026 the new January stands before the old one, and in 2025 it follows December, once even without its year.
No forecast is made from such a report, but January's outcome is settled from it.
"""

import re

import mis_poll

mis = mis_poll.mis


def texts(book, prefix):
    """{row label: {month index: printed cell}} over a table's pages."""
    out = {}
    for name in sorted(n for n in book if re.fullmatch(prefix + r"P[0-9]+", n)):
        years = [(i, int(text)) for i, text in enumerate(book[name][2]) if re.fullmatch(r"20[0-9]{2}", text)]
        columns = []
        for i, text in enumerate(book[name][3]):
            if text not in mis.MONTHS:
                continue
            at = max(year for year in years if year[0] <= i)[1] * 12 + mis.MONTHS.index(text)
            if columns and columns[-1][1] // 12 == at // 12 and at <= columns[-1][1]:
                at += 12  # the months start again, and the page prints no year for it
            columns.append((i, at))
        for row in book[name][4:]:
            label = row[0] if row else ""
            cells = {at: row[i] if i < len(row) else "" for i, at in columns}
            if label and any(cells.values()) and not mis.SKIP.match(label):
                if out.setdefault(label, {}).keys() & cells.keys():
                    raise ValueError(f"{name}: {label} repeats a month")
                out[label].update(cells)
    return out


def newest(raw, lane):
    """The month index a report is about: the newest one for which it prints a number of the lane."""
    book, latest = mis.sheets(raw), set()
    for _, prefixes in mis.LANES[lane]:
        for prefix in prefixes:
            latest.add(max(at for cells in texts(book, prefix).values() for at, text in cells.items() if number(text)))
    if len(latest) != 1:
        raise ValueError("the tables end at different months")
    return latest.pop()


def amount(text):
    """A decimal as printed, zero included, or None. USGS types some numbers as texts ("568,832" in October 2025), and
    writes zero as "0" since 2024 and as "--" before."""
    if not isinstance(text, str):
        return None
    grouped = re.fullmatch(r"[0-9]{1,3}(?:,[0-9]{3})+", text)
    return mis._value("0" if text == "--" else text.replace(",", "") if grouped else text)


def number(text):
    """A positive amount, or None."""
    return amount(text) or None
