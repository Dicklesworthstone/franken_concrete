"""The cell texts of an old Excel workbook (.xls, BIFF8), as mis_preledger.sheets gives them for an .xlsx.

`sheets(raw)` returns {sheet name: rows}, each row a list of texts. Superscript runs are left out, because they carry
footnote markers ("Florida" + superscript "e"). Only what USGS's cement surveys of 2005 to 2012 need is read: texts,
numbers and the stored results of formulas. Anything else that could hide a value is refused.
"""

import struct

FREE = 0xFFFFFFFA  # sector numbers from here on mark an end or a free sector


def stream(raw, name="Workbook"):
    """The bytes of a stream in the OLE2 container."""
    if raw[:8] != b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1":
        raise ValueError("not an OLE2 file")
    size, small = 1 << struct.unpack_from("<H", raw, 30)[0], 1 << struct.unpack_from("<H", raw, 32)[0]
    first_dir, = struct.unpack_from("<I", raw, 48)
    cutoff, first_mini, _, difat, difats = struct.unpack_from("<5I", raw, 56)

    def sector(number):
        return raw[(number + 1) * size:(number + 2) * size]

    places = [s for s in struct.unpack_from("<109I", raw, 76) if s < FREE]
    for _ in range(difats):
        block = struct.unpack(f"<{size // 4}I", sector(difat))
        places += [s for s in block[:-1] if s < FREE]
        difat = block[-1]
    fat = [n for s in places for n in struct.unpack(f"<{size // 4}I", sector(s))]

    def chain(number, table, part):
        out, seen = [], set()
        while number < FREE:
            if number in seen:
                raise ValueError("a sector chain runs in a circle")
            seen.add(number)
            out.append(part(number))
            number = table[number]
        return b"".join(out)

    folder = chain(first_dir, fat, sector)
    entries = {}
    for at in range(0, len(folder), 128):
        entry = folder[at:at + 128]
        if entry[66] in (2, 5):
            title = entry[:max(0, struct.unpack_from("<H", entry, 64)[0] - 2)].decode("utf-16-le")
            entries[title] = struct.unpack_from("<II", entry, 116)
    if name not in entries:
        raise ValueError(f"no {name!r} in {sorted(entries)}")
    start, length = entries[name]
    if length >= cutoff:
        return chain(start, fat, sector)[:length]
    root = chain(entries["Root Entry"][0], fat, sector)
    mini = chain(first_mini, fat, sector)
    table = struct.unpack(f"<{len(mini) // 4}I", mini)
    return chain(start, table, lambda n: root[n * small:(n + 1) * small])[:length]


def saved(raw):
    """When the workbook was last saved, from its properties, in microseconds since 1601; None if it does not say."""
    data = stream(raw, "\x05SummaryInformation")
    section, = struct.unpack_from("<I", data, 44)
    for i in range(struct.unpack_from("<I", data, section + 4)[0]):
        what, at = struct.unpack_from("<II", data, section + 8 + 8 * i)
        if what == 13 and struct.unpack_from("<I", data, section + at)[0] == 64:
            return struct.unpack_from("<Q", data, section + at + 4)[0] // 10
    return None


def records(data, at=0):
    """(kind, [the record's bytes and those of each CONTINUE after it]) from `at` on."""
    while at + 4 <= len(data):
        kind, length = struct.unpack_from("<HH", data, at)
        parts, at = [data[at + 4:at + 4 + length]], at + 4 + length
        while at + 4 <= len(data) and data[at:at + 2] == b"\x3c\x00":
            length, = struct.unpack_from("<H", data, at + 2)
            parts.append(data[at + 4:at + 4 + length])
            at += 4 + length
        yield kind, parts


class Reader:
    """Reads across the borders of CONTINUE records; a text's letters start again with a width flag there."""

    def __init__(self, parts):
        self.parts, self.part, self.at = parts, 0, 0

    def take(self, count):
        out = b""
        while len(out) < count:
            here = self.parts[self.part][self.at:self.at + count - len(out)]
            out, self.at = out + here, self.at + len(here)
            if len(out) < count:
                self.part, self.at = self.part + 1, 0
        return out

    def letters(self, count, wide):
        out = ""
        while len(out) < count:
            part = self.parts[self.part]
            width = 2 if wide else 1
            here = part[self.at:self.at + (count - len(out)) * width]
            out += here.decode("utf-16-le" if wide else "latin-1")
            self.at += len(here)
            if len(out) < count:
                self.part, self.at = self.part + 1, 1
                wide = self.parts[self.part][0] & 1
        return out

    def text(self, raised):
        """One shared text without its superscript runs."""
        count, flags = struct.unpack("<HB", self.take(3))
        runs = struct.unpack("<H", self.take(2))[0] if flags & 8 else 0
        extra = struct.unpack("<I", self.take(4))[0] if flags & 4 else 0
        letters = self.letters(count, flags & 1)
        marks = [struct.unpack("<HH", self.take(4)) for _ in range(runs)]
        self.take(extra)
        return plain(letters, marks, raised)


def plain(letters, marks, raised):
    """The letters outside superscript runs; `marks` are (first letter, font) and end the run before them."""
    ends = [at for at, _ in marks[1:]] + [len(letters)]
    kept = letters[:marks[0][0]] if marks else letters
    return kept + "".join(letters[at:end] for (at, font), end in zip(marks, ends) if font not in raised)


def number(value):
    return str(int(value)) if value == int(value) else repr(value)


def compact(bits):
    """A number in Excel's four-byte form."""
    value = float(bits >> 2 if bits < 1 << 31 else (bits >> 2) - (1 << 30)) if bits & 2 else \
        struct.unpack("<d", struct.pack("<II", 0, bits & 0xFFFFFFFC))[0]
    return value / 100 if bits & 1 else value


def sheets(raw):
    data = stream(raw)
    places, shared, raised, fonts = [], [], set(), 0
    for kind, parts in records(data):
        body = parts[0]
        if kind == 0x809 and struct.unpack_from("<H", body)[0] != 0x600:
            raise ValueError("not BIFF8")
        if kind == 0x2F:
            raise ValueError("the workbook is encrypted")
        if kind == 0x31:
            if struct.unpack_from("<H", body, 8)[0] == 1:
                raised.add(fonts if fonts < 4 else fonts + 1)  # there is no font number 4
            fonts += 1
        elif kind == 0x85 and body[5] == 0:
            wide = body[7] & 1
            places.append((body[8:8 + body[6] * (1 + wide)].decode("utf-16-le" if wide else "latin-1"),
                           struct.unpack_from("<I", body)[0]))
        elif kind == 0xFC:
            reader = Reader([body[8:], *parts[1:]])
            shared = [reader.text(raised) for _ in range(struct.unpack_from("<I", body, 4)[0])]
        elif kind == 0x0A:
            break
    return {name: rows(data, at, shared, raised) for name, at in places}


def rows(data, at, shared, raised):
    cells, waiting, depth = {}, None, 0
    for kind, parts in records(data, at):
        body = parts[0]
        if kind == 0x809:
            depth += 1  # a chart inside the sheet has its own beginning and end
        elif kind == 0x0A:
            depth -= 1
            if depth == 0:
                break
        elif depth > 1:
            continue
        elif kind == 0xFD:
            row, col, _, which = struct.unpack("<HHHI", body)
            cells[row, col] = shared[which]
        elif kind == 0x203:
            cells[struct.unpack_from("<HH", body)] = number(struct.unpack_from("<d", body, 6)[0])
        elif kind == 0x27E:
            cells[struct.unpack_from("<HH", body)] = number(compact(struct.unpack_from("<I", body, 6)[0]))
        elif kind == 0xBD:
            row, col = struct.unpack_from("<HH", body)
            for i in range((len(body) - 6) // 6):
                cells[row, col + i] = number(compact(struct.unpack_from("<I", body, 6 + 6 * i)[0]))
        elif kind == 0x06:
            place = struct.unpack_from("<HH", body)
            if body[12:14] != b"\xff\xff":
                cells[place] = number(struct.unpack_from("<d", body, 6)[0])
            elif body[6] == 0:
                waiting = place  # its text follows in a STRING record
            elif body[6] == 2:
                raise ValueError(f"an error value in row {place[0] + 1}, column {place[1] + 1}")
        elif kind == 0x207:
            count, wide = struct.unpack_from("<HB", body)
            cells[waiting] = Reader([body[3:], *parts[1:]]).letters(count, wide & 1)
        elif kind in (0x204, 0xD6):
            row, col, _, count, wide = struct.unpack_from("<HHHHB", body)
            reader = Reader([body[9:], *parts[1:]])
            letters = reader.letters(count, wide & 1)
            marks = []
            if kind == 0xD6:
                marks = [struct.unpack("<HH", reader.take(4)) for _ in range(struct.unpack("<H", reader.take(2))[0])]
            cells[row, col] = plain(letters, marks, raised)
    if not cells:
        return []
    width = {}
    for row, col in cells:
        width[row] = max(width.get(row, 0), col + 1)
    return [[cells.get((row, col), "") for col in range(width.get(row, 0))] for row in range(max(width) + 1)]
