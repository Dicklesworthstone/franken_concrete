"""Vehicles a day on every street of San Antonio's map, for `client/labs/fleet-flow.ts`, and the cars that people there own, for `fleet-homes.ts`.

    python3 data/traffic.py <folder for what is fetched>

needs numpy and scipy, and writes `traffic.json` beside itself. Three records, all public:

- Annual average daily traffic, Texas Department of Transportation. Each stretch of road with its count.
  https://services.arcgis.com/KTcxiTD9dsQw4r7Z/arcgis/rest/services/TxDOT_AADT/FeatureServer/0
- The share of a weekday's traffic in each of its hours, San Antonio district, fall: Texas A&M Transportation Institute for the
  Texas Commission on Environmental Quality, October 2021, appendix G, from the department's permanent counting stations.
  https://www.tceq.texas.gov/downloads/air-quality/research/reports/on-road/5822121602023-20211014-tti-statewide-onroad-2019-2023-2026-final.pdf
- How many cars a household has that owns its home, how many workers drive, when they leave and how long they are on the way:
  US Census Bureau, American Community Survey 2024, one year, Bexar County, tables B25044, B08301, B08302 and B08013.
  https://www2.census.gov/programs-surveys/acs/summary_file/2024/table-based-SF/data/1YRData/

A ramp is driven the way that its angle with the freeway tells: it leaves where it goes on the way the freeway's cars go, and
joins where it comes from behind them.

A street takes the count of the stretch that runs along it: the nearest to three places on it, within reach, and parallel. A
freeway lies on the map once for each way, and its count is for both, so they share it. As a check, the whole map comes to
83 million vehicle kilometres a day, and the institute's report has 77 million for Bexar County, which is most of it.
"""
import base64
import json
import math
import pathlib
import sys
import urllib.parse
import urllib.request

import numpy as np
import scipy.spatial

HERE = pathlib.Path(__file__).parent
SERVICE = "https://services.arcgis.com/KTcxiTD9dsQw4r7Z/arcgis/rest/services/TxDOT_AADT/FeatureServer/0/query"
HOURS = [
    0.009524, 0.006527, 0.005710, 0.006016, 0.009615, 0.022795, 0.052713, 0.070651, 0.061619, 0.050476, 0.048805, 0.051536,
    0.054015, 0.055870, 0.059667, 0.068806, 0.078035, 0.080378, 0.062411, 0.043410, 0.034305, 0.029182, 0.022483, 0.015451,
]
LAT, LON = 29.45, -98.5
FREEWAY, MAIN, RAMP, STREET, DRIVE = range(5)
"""The state's kinds of roadway: the main lanes of a divided road, its frontage roads, ramps, and a road that isn't divided."""
LANES, SIDE, SLIP, PLAIN = range(4)
SORT = {"LG": LANES, "RG": LANES, "XG": SIDE, "AG": SIDE, "GS": SLIP, "KG": PLAIN}
MAY = {FREEWAY: {LANES, PLAIN}, MAIN: {PLAIN, LANES, SIDE}, RAMP: {SLIP}, STREET: {PLAIN, SIDE}}


def scale():
    """Metres to a degree east and north, on the ellipsoid, as the engine's own table has them."""
    a, f = 6378137.0, 1 / 298.257222101
    e2, sine = f * (2 - f), math.sin(math.radians(LAT))
    w = math.sqrt(1 - e2 * sine * sine)
    return math.radians(1) * a / w * math.cos(math.radians(LAT)), math.radians(1) * a * (1 - e2) / w**3


def numbers(text):
    """What `make.py` packs: 7 bits to a byte, the top bit says that more follow."""
    out, n, power = [], 0, 1
    for b in base64.b64decode(text):
        n += (b & 127) * power
        power *= 128
        if b < 128:
            out.append(n)
            n, power = 0, 1
    return out


back = lambda n: -(n + 1) // 2 if n & 1 else n // 2


def streets(town):
    """The links in the order of `unpack` in `fleet-net.ts`: kind, and the line from one end to the other in metres. And the numbers of the places at their ends."""
    fine, x, y, at = town["fine"], 0, 0, []
    flat = iter(numbers(town["nodes"]))
    for a in flat:
        x, y = x + back(a), y + back(next(flat))
        at.append((x, y))
    out, ends, a, flat = [], [], 0, iter(numbers(town["links"]))
    for first in flat:
        a += first
        b, what = a + back(next(flat)), next(flat)
        next(flat)
        line = [at[a]]
        for _ in range(what // 5):
            line.append((line[-1][0] + back(next(flat)), line[-1][1] + back(next(flat))))
        line.append(at[b])
        out.append((what % 5, np.array(line, float) * fine))
        ends.append((a, b))
    return out, ends


def fetched(folder, town):
    """Every stretch of the map, 2,000 at a time."""
    east, north = scale()
    w, s = LON + town["x"] / east, LAT + town["y"] / north
    box = f"{w},{s},{w + town['wide'] / east},{s + town['tall'] / north}"
    rows = []
    for page in range(100):
        path = folder / f"aadt-{page:03}.json"
        if not path.exists():
            ask = dict(where="AADT_CUR>0", geometry=box, geometryType="esriGeometryEnvelope", inSR=4326, outSR=4326, outFields="RTE_NM,RDBD_TYPE,AADT_CUR",
                       spatialRel="esriSpatialRelIntersects", geometryPrecision=6, resultOffset=page * 2000, resultRecordCount=2000, orderByFields="OBJECTID", f="json")
            with urllib.request.urlopen(f"{SERVICE}?{urllib.parse.urlencode(ask)}", timeout=60) as r:
                path.write_text(json.dumps(json.load(r)["features"]))
        got = json.loads(path.read_text())
        rows += got
        if len(got) < 2000:
            return rows
    raise SystemExit("more stretches than expected")


ACS = "https://www2.census.gov/programs-surveys/acs/summary_file/2024/table-based-SF/data/1YRData"
"""When the survey's groups of workers leave home, minutes after midnight, and how long a day at work is with its pause, which is our own guess."""
LEAVE = [0, 300, 330, 360, 390, 420, 450, 480, 510, 540, 600, 660, 720, 960, 1440]
WORK = 510


def households(folder):
    """Of the households that own their home how many have no car, one, two, three, four and five or more; of all cars the share that somebody drives to work; who leaves when; and how long such a car is away."""
    got = {}
    for name in ("b25044", "b08301", "b08302", "b08013"):
        path = folder / f"acsdt1y2024-{name}.dat"
        if not path.exists():
            with urllib.request.urlopen(f"{ACS}/{path.name}", timeout=60) as r:
                path.write_bytes(r.read())
        # Each estimate has its margin of error after it.
        row = next(line for line in path.read_text().splitlines() if line.startswith("0500000US48029|"))
        got[name] = [0, *map(int, row.split("|")[1::2])]
    own, how, when = got["b25044"], got["b08301"], got["b08302"]
    assert own[1] == own[2] + own[9] and sum(when[2:]) == when[1]
    cars = sum(n * (own[3 + n] + own[10 + n]) for n in range(5)) + 5.3 * (own[8] + own[15])
    # Alone, or in twos, threes, fours, fives and sixes, and sevens and more.
    driven = how[3] + sum(n / k for n, k in zip(how[5:10], (2, 3, 4, 5.5, 7.5)))
    way = got["b08013"][1] / when[1]
    print(f"{cars / own[1]:.2f} cars to a household, {driven / cars:.0%} of them driven to work, {way:.1f} minutes each way")
    return dict(cars=own[3:9], work=round(driven / cars, 3), leave=[[at, n] for at, n in zip(LEAVE, when[2:])], away=round(WORK + 2 * way))


def pieces(line, every):
    """Places along a line, and its direction there."""
    at, way = [], []
    for a, b in zip(line, line[1:]):
        d = math.hypot(*(b - a))
        if d < 0.5:
            continue
        n = max(1, round(d / every))
        at += [a + (b - a) * (k + 0.5) / n for k in range(n)]
        way += [(b - a) / d] * n
    return at, way


def step(line, end, far=25):
    """The unit step with which a line leaves one of its ends, over its first metres."""
    line = line if end == 0 else line[::-1]
    off = np.hypot(*(line - line[0]).T)
    k = int(np.argmax(off >= far)) or len(line) - 1
    return (line[k] - line[0]) / max(off[k], 1e-9)


def slips(links, ends, one):
    """Gives each ramp, and each joint of a freeway with what leads to it, the way it is driven: 1 as its line runs, 2 against it, 0 not known."""
    at = {}
    for i, pair in enumerate(ends):
        for end, n in zip((0, -1), pair):
            at.setdefault(n, []).append((i, end))
    away = lambda i, end: 1 if end == 0 else 2  # The way of a link that is driven from this end to its other one.
    told = {}
    for c, (k, _) in enumerate(links):
        if k != DRIVE:
            continue
        for end, n in zip((0, -1), ends[c]):
            roads = [(i, e) for i, e in at[n] if links[i][0] == FREEWAY and one[i]]
            if not roads:
                continue
            ahead = sum(step(links[i][1], e) * (1 if one[i] == away(i, e) else -1) for i, e in roads)
            ahead = ahead / max(np.hypot(*ahead), 1e-9)
            says = set()
            for i, e in at[ends[c][1 if end == 0 else 0]]:
                if links[i][0] in (DRIVE, FREEWAY):
                    continue
                same = float(step(links[i][1], e) @ ahead)
                leaves = None if abs(same) < 0.5 else same > 0
                says.add(leaves)
                # A stub of a few metres points anywhere.
                if links[i][0] == RAMP and leaves is not None and np.hypot(*(links[i][1][-1] - links[i][1][0])) > 12:
                    told.setdefault(i, set()).add(away(i, e) if leaves else 3 - away(i, e))
            if len(says) == 1 and None not in says:
                one[c] = away(c, end) if says.pop() else 3 - away(c, end)
    for i, ways in told.items():
        one[i] = ways.pop() if len(ways) == 1 else 0
    # From there on along the ramp, where it forks and where others come in.
    settled = {i for i, ways in told.items()}
    for _ in range(12):
        for n, its in at.items():
            if len(its) < 2 or any(links[i][0] != RAMP for i, _ in its):
                continue
            known = [(i, e) for i, e in its if one[i]]
            for i, e in its:
                if one[i] or i in settled or not known or np.hypot(*(links[i][1][-1] - links[i][1][0])) < 12:
                    continue
                mine, says = step(links[i][1], e), 0.0
                for j, f in known:
                    # How cars go through here by that one, and whether this one leads on from it or comes in beside it.
                    through = step(links[j][1], f) * (1 if one[j] == away(j, f) else -1)
                    says += float(mine @ through)
                if abs(says) > 0.3:
                    one[i] = away(i, e) if says > 0 else 3 - away(i, e)


def main():
    folder = pathlib.Path(sys.argv[1])
    town = json.loads((HERE / "san-antonio.json").read_text())
    links, ends = streets(town)
    kind = np.array([k for k, _ in links])
    long = np.array([np.hypot(*np.diff(line, axis=0).T).sum() for _, line in links])
    east, north = scale()
    at, way, count, sort = [], [], [], []
    for s in fetched(folder, town):
        for path in s["geometry"]["paths"]:
            p, w = pieces(np.array([((x - LON) * east, (y - LAT) * north) for x, y in path]), 12)
            at += p
            way += w
            count += [s["attributes"]["AADT_CUR"]] * len(p)
            sort += [SORT.get(s["attributes"]["RDBD_TYPE"], PLAIN)] * len(p)
    at, way, count, sort = np.array(at), np.array(way), np.array(count), np.array(sort)
    tree = scipy.spatial.cKDTree(at)
    got = np.zeros(len(links))
    for i, (k, line) in enumerate(links):
        if k == DRIVE or long[i] < 0.5:
            continue
        p, w = pieces(line, max(1.0, long[i] / 12))
        votes = []
        for q in (len(p) // 4, len(p) // 2, 3 * len(p) // 4):
            near = [j for j in tree.query_ball_point(p[q], 30 if k in (FREEWAY, MAIN) else 22) if sort[j] in MAY[k] and abs(w[q] @ way[j]) > 0.9 and (k != FREEWAY or count[j] >= 8000)]
            if near:
                votes.append(count[min(near, key=lambda j: math.hypot(*(at[j] - p[q])))])
        if votes:
            got[i] = sorted(votes)[len(votes) // 2]

    # A road's carriageways lie side by side, two of them or, where it runs on two decks, four. Seen the way it is driven, one
    # has more of them on its left than on its right. All of them share the count. One that lies alone is driven both ways.
    spots, ways, whose = [], [], []
    for i, (k, line) in enumerate(links):
        if k in (FREEWAY, MAIN):
            p, w = pieces(line, 15)
            spots += p
            ways += w
            whose += [i] * len(p)
    spots, ways, whose = np.array(spots), np.array(ways), np.array(whose)
    votes, beside = [[] for _ in links], [[] for _ in links]
    for k, reach in ((FREEWAY, 60), (MAIN, 32)):
        m = np.flatnonzero(kind[whose] == k)
        for a, near in zip(m, scipy.spatial.cKDTree(spots[m]).query_ball_point(spots[m], reach)):
            b = m[near]
            d = spots[b] - spots[a]
            left = ways[a, 0] * d[:, 1] - ways[a, 1] * d[:, 0]
            ok = (whose[b] != whose[a]) & (np.abs(left) > 6) & (np.abs(d @ ways[a]) < 12) & (np.abs(ways[b] @ ways[a]) > 0.94)
            lanes = np.sort(left[ok])
            lanes = lanes[np.diff(lanes, prepend=-np.inf) > 6]
            more = int((lanes > 0).sum() - (lanes < 0).sum())
            votes[whose[a]].append(np.sign(more) if more or not len(lanes) else np.sign(lanes[np.argmin(np.abs(lanes))]))
            beside[whose[a]].append(1 + len(lanes))
    paired = np.array([len(v) > 0 and np.mean(np.array(v) != 0) > 0.5 for v in votes])
    one = np.array([0 if not p else 1 if sum(v) >= 0 else 2 for p, v in zip(paired, votes)])
    flow = np.array([g / max(2, np.median(n)) if p else g for g, p, n in zip(got, paired, beside)])

    # Where the two sides of a freeway swing far apart each goes on the way that it came.
    meet = {}
    for i, (k, line) in enumerate(links):
        if k == FREEWAY:
            for end in (0, -1):
                meet.setdefault(tuple(line[end]), []).append((i, end))
    for _ in range(12):
        for i, (k, line) in enumerate(links):
            if k != FREEWAY or one[i]:
                continue
            # For this one to go forward, cars come in at its start and leave at its end.
            says = 0
            for end in (0, -1):
                for j, its in meet[tuple(line[end])]:
                    if j != i and one[j]:
                        leaves = (one[j] == 1) == (its == 0)
                        says += 1 if leaves == (end == -1) else -1
            if says:
                one[i] = 1 if says > 0 else 2
                flow[i] = got[i] / 2

    slips(links, ends, one)

    # A fifth of a doubling to a step, from 50 a day, and how it is driven in the upper two bits.
    level = np.where(flow > 0, np.clip(1 + np.rint(5 * np.log2(np.maximum(flow, 50) / 50)), 1, 63), 0).astype(int)
    (HERE / "traffic.json").write_text(json.dumps(dict(hours=HOURS, homes=households(folder), flow=base64.b64encode(bytes((level + 64 * one).tolist())).decode()), separators=(",", ":")))
    told = np.where(level > 0, 50 * 2 ** ((level - 1) / 5), 0)
    print(f"{len(links)} links, {(HERE / 'traffic.json').stat().st_size} bytes, shares of the day add up to {sum(HOURS):.4f}")
    for k, what in enumerate(("freeways", "main roads", "ramps", "streets")):
        m = kind == k
        print(f"{what}: {long[m].sum() / 1000:.0f} km, {long[m & (flow > 0)].sum() / long[m].sum():.0%} counted, {long[m & (one > 0)].sum() / long[m].sum():.0%} one way, {(told * long)[m].sum() / 1e9:.1f} M vehicle km a day")
    joint = [one[i] for i, (k, _) in enumerate(links) if k == DRIVE]
    print(f"{len(joint)} joints, {sum(map(bool, joint))} of them one way")


if __name__ == "__main__":
    main()
