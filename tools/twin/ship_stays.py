#!/usr/bin/env python3
"""Read a year of ship tracks and keep where cargo ships lay still (plan §44.58, BD-145).

    python3 -I tools/twin/ship_stays.py FOLDER FROM TO

NOAA and BOEM publish what the Coast Guard's receivers hear from ships, one file a day of about 300 MB. This reads the
files of the days FROM to TO one after the other and never stores them. Of each cargo ship (types 70 to 79) it keeps
one line for each place where the ship lay still that day, in FOLDER/YYYY-MM-DD.csv; of a tug or a towboat (types 21,
22, 31, 32, 52 and 57) only near a dock for cement. FOLDER/files.csv lists what was read, with the SHA-256 and size of
each file. A day that is there already is skipped, so a run that broke off goes on where it stopped. A file FOLDER/STOP
ends it.

The lines name ships. The Coast Guard asks that its reports are not passed on, and NOAA allows what is derived from
them. So this folder stays on the machine, and `docks_table.py --extract` keeps from it only what a dock saw, without a
ship's name or number.

A line: day, ship, first and last minute of the day, reports (one in five minutes at most), the longest gap between two
in minutes, latitude and longitude (medians), heading (the most frequent, empty if none was sent), first and last
draught, state, type, length, width, name, number.
"""

import collections
import csv
import datetime
import hashlib
import math
from pathlib import Path
import statistics
import struct
import subprocess
import sys
import threading
import time
import zlib

ROOT = Path(__file__).resolve().parents[2]
DOCKS = ROOT / "archive/twin/extract-route/docks.csv"
URL = "https://coast.noaa.gov/htdata/CMSP/AISDataHandler/{0:%Y}/AIS_{0:%Y_%m_%d}.zip"
AGENT = "Mozilla/5.0 (compatible; first-print-capture/0.1)"
HEAD = (b"MMSI,BaseDateTime,LAT,LON,SOG,COG,Heading,VesselName,IMO,CallSign,VesselType,Status,Length,Width,Draft,Cargo,"
        b"TransceiverClass")
# At most half a knot, and the type of a cargo ship, a tug or a towboat.
WANTED = r"^[0-9]+,[^,]*,[^,]*,[^,]*,0(\.[0-5]0*)?,([^,]*,){5}(7[0-9]|2[12]|3[12]|52|57),"
FIELDS = ["day", "ship", "first", "last", "reports", "gap", "lat", "lon", "heading", "came", "went", "state", "type",
          "length", "width", "name", "imo"]
NEAR_M = 1200     # how near a dock a tug has to lie to be kept
SAME_M = 120      # a ship that moved further lies in another place
EVERY = 5         # minutes: one report in so many is enough
LEAST = 60        # minutes that a ship has to lie still, unless it did so when the day began or ended
BLOCK = 1 << 20
FAILURES = 4      # in a row, and the run gives up
DEGREE_M = 111_195


def metres(a, b, c, d):
    """Between two places by their latitudes and longitudes, over the short ways within a port."""
    return math.hypot(c - a, (d - b) * math.cos(math.radians((a + c) / 2))) * DEGREE_M


def cells(places):
    """The places by hundredths of a degree, each with its neighbours."""
    found = collections.defaultdict(list)
    for at in places:
        for i in (-2, -1, 0, 1, 2):
            for j in (-2, -1, 0, 1, 2):
                found[math.floor(at[0] * 100) + i, math.floor(at[1] * 100) + j].append(at)
    return found


def cement_docks():
    with open(DOCKS, encoding="utf-8", newline="") as f:
        return cells((float(r["latitude"]), float(r["longitude"])) for r in csv.DictReader(f) if not r["left_out"])


def unpacked(source, digest):
    """(0, text) for each part of the one file in a zip archive that is read from its beginning; at the end (size, b"").

    The digest and the size are those of the whole archive.
    """
    head, size = b"", 0
    while len(head) < 30 or len(head) < 30 + sum(struct.unpack("<HH", head[26:30])):
        part = source.read(BLOCK)
        if not part:
            raise ValueError(f"no zip archive: {head[:80]!r}")
        digest.update(part)
        size += len(part)
        head += part
    if head[:4] != b"PK\x03\x04" or struct.unpack("<H", head[8:10])[0] != 8:
        raise ValueError(f"no zip archive: {head[:80]!r}")
    engine = zlib.decompressobj(-15)
    yield 0, engine.decompress(head[30 + sum(struct.unpack("<HH", head[26:30])):])
    while part := source.read(BLOCK):
        digest.update(part)
        size += len(part)
        if not engine.eof:
            yield 0, engine.decompress(part)
    if not engine.eof:
        raise ValueError("the archive ends too early")
    yield size, b""


def facing(headings):
    """The most frequent heading by tens of degrees, to the degree; None without one."""
    tens = collections.Counter(round(h / 10) % 36 for h in headings)
    if not tens:
        return None
    best = tens.most_common(1)[0][0]
    # Around north the mean of 359 and 1 would be south, so the angles are turned towards the best ten first.
    turned = [(h - best * 10 + 180) % 360 - 180 for h in headings if round(h / 10) % 36 == best]
    return round(best * 10 + statistics.median(turned)) % 360


def lines(day, ships):
    """One line for each ship and place, from {ship: [(minute, latitude, longitude, heading or None, row)]}."""
    out = []
    for ship, reports in ships.items():
        reports.sort(key=lambda r: r[:3])
        run = []
        for report in [*reports, None]:
            if run and (report is None or metres(run[0][1], run[0][2], report[1], report[2]) > SAME_M):
                first, last = run[0][0], run[-1][0]
                if last - first >= LEAST or first < LEAST or last >= 1440 - LEAST:
                    drafts = [r[4][14] for r in run if r[4][14] and float(r[4][14]) > 0]
                    final, heading = run[-1][4], facing([r[3] for r in run if r[3] is not None])
                    out.append([day, ship, first, last, len(run),
                                max((b[0] - a[0] for a, b in zip(run, run[1:])), default=0),
                                round(statistics.median(r[1] for r in run), 5),
                                round(statistics.median(r[2] for r in run), 5), "" if heading is None else heading,
                                drafts[0] if drafts else "", drafts[-1] if drafts else "",
                                collections.Counter(r[4][11] for r in run).most_common(1)[0][0], final[10], final[12],
                                final[13], final[7], final[8]])
                run = []
            if report is not None:
                run.append(report)
    return sorted(out, key=lambda r: (r[1], r[2]))


def read(day, source, out, docks):
    """Writes the lines of a day to `out`; (SHA-256, bytes, rows read, lines kept)."""
    digest = hashlib.sha256()
    sieve = subprocess.Popen(["rg", "--no-config", "-a", WANTED], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    told = {"rows": 0, "size": 0, "head": b"", "error": None}

    def feed():
        try:
            for size, text in unpacked(source, digest):
                if len(told["head"]) < len(HEAD):
                    told["head"] += text[:len(HEAD)]
                told["rows"] += text.count(b"\n")
                told["size"] = size or told["size"]
                sieve.stdin.write(text)
        except Exception as error:  # raised below, where it is caught
            told["error"] = error
        finally:
            sieve.stdin.close()

    feeder = threading.Thread(target=feed)
    feeder.start()
    ships, seen = collections.defaultdict(list), set()
    for line in sieve.stdout:
        r = line.decode("utf-8", "replace").rstrip("\r\n").split(",")
        if len(r) != 17:
            continue
        minute = int(r[1][11:13]) * 60 + int(r[1][14:16])
        slot = (r[0], minute // EVERY)
        if slot in seen:
            continue
        lat, lon = float(r[2]), float(r[3])
        if r[10][0] != "7" and all(metres(lat, lon, *at) > NEAR_M
                                   for at in docks.get((math.floor(lat * 100), math.floor(lon * 100)), ())):
            continue
        seen.add(slot)
        heading = float(r[6]) if r[6] else 511.0  # 511 is how a ship says that it does not know
        ships[r[0]].append((minute, lat, lon, heading if 0 <= heading < 360 else None, r))
    feeder.join()
    sieve.stdout.close()
    sieve.wait()
    if told["error"]:
        raise told["error"]
    if told["head"][:len(HEAD)] != HEAD:
        raise ValueError(f"other columns: {told['head']!r}")
    kept = lines(day.isoformat(), ships)
    with open(out, "w", encoding="utf-8", newline="") as f:
        sheet = csv.writer(f, lineterminator="\n")
        sheet.writerow(FIELDS)
        sheet.writerows(kept)
    return digest.hexdigest(), told["size"], told["rows"], len(kept)


def fetch(folder, day, last):
    """Reads each day of the span that the folder does not have. True if none is missing in the end."""
    folder.mkdir(exist_ok=True)
    listed, docks, failed, first = folder / "files.csv", cement_docks(), 0, day
    if not listed.exists():
        listed.write_text("day,url,bytes,sha256,rows,kept,last_modified\n", encoding="utf-8")
    while day <= last and failed < FAILURES and not (folder / "STOP").exists():
        name = folder / f"{day}.csv"
        if not name.exists():
            url, start, part, heads = URL.format(day), time.time(), folder / "part.csv", folder / "heads.txt"
            job = subprocess.Popen(["curl", "-s", "-f", "-m", "900", "-A", AGENT, "-D", str(heads), url],
                                   stdout=subprocess.PIPE)
            try:
                digest, size, rows, kept = read(day, job.stdout, part, docks)
                if job.wait():
                    raise ValueError(f"curl ended with {job.returncode}")
                made = [h.split(": ", 1)[1] for h in heads.read_text(encoding="utf-8").splitlines()
                        if h.lower().startswith("last-modified: ")]
                with open(listed, "a", encoding="utf-8") as f:
                    f.write(f'{day},{url},{size},{digest},{rows},{kept},"{made[0] if made else ""}"\n')
                part.rename(name)
                failed = 0
                print(day, size, rows, kept, round(time.time() - start), "s", flush=True)
            except (ValueError, OSError, zlib.error) as error:
                failed += 1
                print(day, "FAILED", repr(error)[:200], flush=True)
                time.sleep(30)
            if job.poll() is None:
                job.terminate()
            time.sleep(1)
        day += datetime.timedelta(1)
    span = [first + datetime.timedelta(n) for n in range((last - first).days + 1)]
    missing = sum(not (folder / f"{day}.csv").exists() for day in span)
    print(f"{missing} days are missing", flush=True)
    return not missing


def main():
    folder, first, last = Path(sys.argv[1]), *map(datetime.date.fromisoformat, sys.argv[2:4])
    return 0 if fetch(folder, first, last) else 3


if __name__ == "__main__":
    sys.exit(main())
