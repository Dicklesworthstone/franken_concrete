"""Turns public records into the small files the labs draw from.

    uv run --with openpyxl --with pyshp --with numpy --with tifffile --with imagecodecs --with truststore --with laspy --with lazrs python data/make.py CACHE

CACHE is any folder outside the repository. Each source is downloaded into its own folder there, once. Everything else
comes from the repository's own archive of first prints. Writes pittsburgh.json, country.json, tape.json and
san-antonio.json next to this file. `src/records.ts` lists the sources. Nothing here is estimated: every number is
copied, converted or added up from the record it names.
"""

import base64, collections, functools, io, json, math, pathlib, re, sys, urllib.parse, urllib.request, zipfile

import laspy
import numpy as np
import openpyxl
import PIL.Image
import shapefile
import tifffile
import truststore

# PennDOT's server leaves a certificate out of its chain, which the system's own store knows how to fetch.
truststore.inject_into_ssl()

HERE = pathlib.Path(__file__).resolve().parent
REPO = HERE.parent.parent
CACHE = pathlib.Path(sys.argv[1]).resolve()
assert REPO not in CACHE.parents and CACHE != REPO, "keep the downloads out of the repository"


def fetch(name, url, **query):
    path = CACHE / name
    if not path.exists():
        path.parent.mkdir(parents=True, exist_ok=True)
        if query:
            url += "?" + urllib.parse.urlencode(query, doseq=True)
        with urllib.request.urlopen(url, timeout=120) as r:
            path.write_bytes(r.read())
    return path


def shapes(name, url):
    z = zipfile.ZipFile(fetch(name, url))
    stem = next(n for n in z.namelist() if n.endswith(".shp"))[:-4]
    part = lambda ext: io.BytesIO(z.read(stem + ext))
    return shapefile.Reader(shp=part(".shp"), shx=part(".shx"), dbf=part(".dbf"), encoding="utf-8", encodingErrors="replace")


def thin(points, tol):
    """Douglas and Peucker's line, kept within `tol`."""
    if len(points) < 3:
        return points
    (x0, y0), (x1, y1) = points[0], points[-1]
    dx, dy = x1 - x0, y1 - y0
    size = math.hypot(dx, dy)
    best, at = 0, 0
    for i, (x, y) in enumerate(points[1:-1], 1):
        d = abs(dy * (x - x0) - dx * (y - y0)) / size if size else math.hypot(x - x0, y - y0)
        if d > best:
            best, at = d, i
    return thin(points[: at + 1], tol)[:-1] + thin(points[at:], tol) if best > tol else [points[0], points[-1]]


def ring(points, tol):
    """The same for a closed outline, split at its far side so it can't collapse."""
    far = max(range(len(points)), key=lambda i: math.dist(points[0], points[i]))
    return thin(points[: far + 1], tol)[:-1] + thin(points[far:], tol)


def flat(points):
    """x0, y0, then the step to each next point."""
    out, last = [], (0, 0)
    for x, y in ((round(x), round(y)) for x, y in points):
        if out and (x, y) == last:
            continue
        out += [x - last[0], y - last[1]]
        last = (x, y)
    return out


def inside(x, y, rings):
    hit = False
    for r in rings:
        for (x0, y0), (x1, y1) in zip(r, r[1:] + r[:1]):
            if (y0 > y) != (y1 > y) and x < (x1 - x0) * (y - y0) / (y1 - y0) + x0:
                hit = not hit
    return hit


pack = lambda a: base64.b64encode(np.asarray(a, dtype=np.uint8).tobytes()).decode()


def write(name, data):
    text = json.dumps(data, separators=(",", ":"), ensure_ascii=False)
    (HERE / name).write_text(text + "\n")
    print(f"{name}: {len(text) / 1000:.0f} kB")


def relief(name, box, cols, rows):
    path = fetch(
        name,
        "https://elevation.nationalmap.gov/arcgis/rest/services/3DEPElevation/ImageServer/exportImage",
        bbox=",".join(map(str, box)), bboxSR=4326, imageSR=4326, size=f"{cols},{rows}", format="tiff", pixelType="F32",
        # Without this the service widens the box until the map it covers has the picture's own shape.
        adjustAspectRatio="false",
        interpolation="RSP_BilinearInterpolation", f="image",
    )
    a = tifffile.imread(path).astype(float)
    assert a.shape == (rows, cols), a.shape
    return np.where((a > -100) & (a < 9000), a, 0)


# ---------------------------------------------------------------- Pittsburgh
WEST, SOUTH, EAST, NORTH = -80.045, 40.415, -79.935, 40.470
PER_LON, PER_LAT = 111_320 * math.cos(math.radians((SOUTH + NORTH) / 2)), 111_132
WIDE, TALL = (EAST - WEST) * PER_LON, (NORTH - SOUTH) * PER_LAT
FLOOR = 205
# The country round the map, for its horizon.
ROUND = (-80.27, 40.28, -79.71, 40.61)
# Houses are kept by squares of this side, m, so that a place in one fits a byte.
TILE = 128


def here(lon, lat):
    """Meters east and north of the south-west corner."""
    return (lon - WEST) * PER_LON, (lat - SOUTH) * PER_LAT


def clips(points, pad=0):
    """The runs of a line that lie on the map."""
    run, out = [], []
    for x, y in points:
        if -pad <= x <= WIDE + pad and -pad <= y <= TALL + pad:
            run.append((x, y))
        elif run:
            out.append(run)
            run = []
    return [r for r in out + [run] if len(r) > 1]


WORDS = dict(ST="Street", STR="Street", AV="Avenue", AVE="Avenue", RD="Road", RDWY="Roadway", BR="Bridge", BRG="Bridge", BRDG="Bridge", BLVD="Boulevard", DUQ="Duquesne",
             SB="southbound", NB="northbound", EB="eastbound", WB="westbound", N="North", S="South", E="East", W="West", CR="Creek", RVR="River", R="River", RIV="River",
             ALLEGH="Allegheny", ALLEG="Allegheny", MONONG="Monongahela", BUSWY="Busway", TWP="Township", PKWY="Parkway", DR="Drive", EXT="Extension", ACC="access", NS="Norfolk Southern", FT="Fort",
             BL="Boulevard", PRKWY="Parkway", SIXTEENTHSTREET="Sixteenth Street")


def words(text):
    text = re.sub(r"\bSR 0*(\d+)", r"Route \1", " ".join(text.replace(".", ". ").split()))
    # The record cuts names off at a fixed length, some of them inside a bracket.
    text += ")" * (text.count("(") - text.count(")"))
    out = []
    for i, word in enumerate(text.split()):
        before, w, after = re.match(r"^(\(*)(.*?)(\)*)$", word).groups()
        bare = w.strip(".,").upper()
        if bare in WORDS and (i or bare not in ("N", "S", "E", "W", "R")):
            w = WORDS[bare]
        elif w.isupper() and not re.match(r"^(I-\d+|CSX|SR|US|PAT|LRT|N-S|N&S|RR|[A-Z]|II+)$", w):
            w = w.capitalize() if not w.startswith("MC") else "Mc" + w[2:].capitalize()
        out.append(before + w + after)
    return " ".join(out).replace("Mcardle", "McArdle").replace("Fort. ", "Fort ").replace(" Of The ", " of the ")


def steps(a):
    """A grid as signed bytes: the step from each cell to the next one east, and down the first column."""
    a = np.asarray(a).round().astype(int)
    d = np.diff(a, axis=1, prepend=0)
    d[:, 0] = np.diff(a[:, 0], prepend=a[0, 0])
    assert np.abs(d).max() < 128, np.abs(d).max()
    return dict(cols=a.shape[1], rows=a.shape[0], first=int(a[0, 0]), steps=pack(d & 255))


def ground(name, box, cols, rows, step):
    """Heights above the floor in units of `step` meters, from the north-west corner."""
    (x0, y0), (x1, y1) = here(*box[:2]), here(*box[2:])
    return dict(x=round(x0), y=round(y0), wide=round(x1 - x0), tall=round(y1 - y0), step=step, **steps((relief(name, box, cols, rows) - FLOOR) / step))


def canopy(name, box, cols, rows):
    """The percent of each cell that lies under trees, from the north-west corner."""
    w, s, e, n = box
    crs = "http://www.opengis.net/def/crs/EPSG/0/4326"
    a = tifffile.imread(fetch(
        name, "https://www.mrlc.gov/geoserver/mrlc_display/wcs", service="WCS", version="2.0.1", request="GetCoverage", coverageId="mrlc_display__nlcd_tcc_conus_2021_v2021-4",
        subsettingCrs=crs, outputCrs=crs, subset=[f"Long({w},{e})", f"Lat({s},{n})"], format="image/tiff")).astype(float)
    a[a > 100] = 0
    # The mean of the record's 30 m cells that fall in each of ours.
    at = np.arange(a.shape[0])[:, None] * rows // a.shape[0], np.arange(a.shape[1])[None, :] * cols // a.shape[1]
    total, hits = np.zeros((rows, cols)), np.zeros((rows, cols))
    np.add.at(total, at, a)
    np.add.at(hits, at, 1)
    return steps(total / np.maximum(1, hits))


def aerial(name, box, cols, rows):
    """The ground from the air, by the National Agriculture Imagery Program."""
    path = fetch(
        name, "https://imagery.nationalmap.gov/arcgis/rest/services/USGSNAIPImagery/ImageServer/exportImage",
        bbox=",".join(f"{v:.6f}" for v in box), bboxSR=4326, imageSR=4326, size=f"{cols},{rows}", format="png", adjustAspectRatio="false", f="image")
    a = PIL.Image.open(path).convert("RGB")
    assert a.size == (cols, rows), a.size
    return a


def layer(name, url, pad=0, page=2000, **query):
    """Every feature of a map layer that touches the map, a page at a time."""
    out = []
    while True:
        got = json.loads(fetch(
            f"{name}-{len(out)}.json", url + "/query", where="1=1", geometry=f"{WEST - pad},{SOUTH - pad},{EAST + pad},{NORTH + pad}", geometryType="esriGeometryEnvelope", inSR=4326,
            spatialRel="esriSpatialRelIntersects", outSR=4326, returnGeometry="true", f="json", resultOffset=len(out), resultRecordCount=page, orderByFields="OBJECTID", **query).read_text())
        out += got["features"]
        if len(got["features"]) < page:
            return out


def slab(points):
    """The least rectangle round an outline: its middle, its two sides, and how far the first is turned, 0 to pi."""
    p, best = np.array(points), None
    for a, b in zip(points, points[1:] + points[:1]):
        t = math.atan2(b[1] - a[1], b[0] - a[0]) % math.pi
        u, v = np.array([math.cos(t), math.sin(t)]), np.array([-math.sin(t), math.cos(t)])
        s, q = p @ u, p @ v
        w, d = np.ptp(s), np.ptp(q)
        if best is None or w * d < best[0]:
            best = w * d, u * (s.min() + s.max()) / 2 + v * (q.min() + q.max()) / 2, w, d, t
    return best[1:]


# Cells of the grid that roofs are read from, m.
CELL = 3


def roofs():
    """Reads the USGS's 2019 laser survey and gives a way to measure buildings: the levels of a roof over the street, and where each lies."""
    name = "https://s3-us-west-2.amazonaws.com/usgs-lidar-public/PA_WesternPA_2_2019/"
    get = lambda part: fetch("lidar/" + part, name + part)
    west, south, *_, east = (b := json.loads(get("ept.json").read_text())["bounds"])[0], b[1], b[3]
    # Its coordinates are web Mercator's, and it is stored as a tree of cubes, each level twice as fine as the last.
    earth = 6378137
    up = lambda lat: earth * math.log(math.tan(math.pi / 4 + math.radians(lat) / 2))
    x0, y0, x1, y1 = earth * math.radians(WEST), up(SOUTH), earth * math.radians(EAST), up(NORTH)
    want, todo = [], ["0-0-0-0"]
    while todo:
        page = todo.pop()
        for key, many in json.loads(get(f"ept-hierarchy/{page}.json").read_text()).items():
            level, i, j, _ = map(int, key.split("-"))
            size = (east - west) / 2**level
            if level > 8 or west + i * size > x1 or west + (i + 1) * size < x0 or south + j * size > y1 or south + (j + 1) * size < y0:
                continue
            if many == -1:
                todo.append(key)
            elif level > 6:
                want.append(key)
    cols, rows = math.ceil(WIDE / CELL), math.ceil(TALL / CELL)
    top, low = np.full(cols * rows, -1e9), np.full(cols * rows, 1e9)
    for key in want:
        a = laspy.read(get(f"ept-data/{key}.laz"))
        x, y = here(np.degrees(np.asarray(a.x) / earth), np.degrees(2 * np.arctan(np.exp(np.asarray(a.y) / earth)) - math.pi / 2))
        ok = (x >= 0) & (x < WIDE) & (y >= 0) & (y < TALL)
        cell, z, kind = (y[ok] // CELL).astype(int) * cols + (x[ok] // CELL).astype(int), np.asarray(a.z)[ok], np.asarray(a.classification)[ok]
        # Kind 1 is whatever stands on the ground, and 2 is the ground.
        np.maximum.at(top, cell[kind == 1], z[kind == 1])
        np.minimum.at(low, cell[kind == 2], z[kind == 2])
    top, low = top.reshape(rows, cols), low.reshape(rows, cols)

    def measure(outline, levels):
        """Heights from the lowest level up, each with the cells that reach it."""
        xs, ys = zip(*outline)
        i0, i1 = max(0, int(min(xs) // CELL)), min(cols, int(max(xs) // CELL) + 1)
        j0, j1 = max(0, int(min(ys) // CELL)), min(rows, int(max(ys) // CELL) + 1)
        x, y = np.meshgrid((np.arange(i0, i1) + 0.5) * CELL, (np.arange(j0, j1) + 0.5) * CELL)
        hit = np.zeros(x.shape, bool)
        for (ax, ay), (bx, by) in zip(outline, outline[1:] + outline[:1]):
            if ay != by:
                hit ^= ((ay > y) != (by > y)) & (x < (bx - ax) * (y - ay) / (by - ay) + ax)
        z, street = top[j0:j1, i0:i1], low[max(0, j0 - 6) : j1 + 6, max(0, i0 - 6) : i1 + 6]
        street = street[street < 1e8]
        if len(street) < 4:
            return []
        h = z - np.percentile(street, 25)
        hit &= h > 2.5
        x, y, h, out = x[hit], y[hit], h[hit], []
        while len(h) > 5 and len(out) < levels - 1:
            # The cut that leaves the two halves furthest apart, by Otsu's rule.
            s, n = np.sort(h), len(h)
            k, sums = np.arange(1, n), np.cumsum(s)
            i = int((k * (n - k) * ((sums[-1] - sums[:-1]) / (n - k) - sums[:-1] / k) ** 2).argmax())
            under, over = np.median(s[: i + 1]), np.median(s[i + 1 :])
            if min(i + 1, n - i - 1) < max(7, 0.06 * n) or over - under < max(4, 0.06 * over):
                break
            out.append((float(under), list(zip(x.tolist(), y.tolist()))))
            x, y, h = x[h > s[i]], y[h > s[i]], h[h > s[i]]
        return out + [(float(np.median(h)), list(zip(x.tolist(), y.tolist())))] if len(h) > 2 else out

    return measure


def hull(points):
    """The outline of a string drawn round some points, counter-clockwise."""
    points = sorted(set(points))
    half = lambda ps: functools.reduce(turn, ps, [])

    def turn(line, p):
        while len(line) > 1 and (line[-1][0] - line[-2][0]) * (p[1] - line[-2][1]) <= (line[-1][1] - line[-2][1]) * (p[0] - line[-2][0]):
            line.pop()
        return line + [p]

    return half(points)[:-1] + half(points[::-1])[:-1]


def aside(p, a, b):
    """How far a place is from a piece of a line, and the nearest place on it."""
    (x, y), (x0, y0), (x1, y1) = p, a, b
    dx, dy = x1 - x0, y1 - y0
    t = min(1, max(0, ((x - x0) * dx + (y - y0) * dy) / ((dx * dx + dy * dy) or 1)))
    at = x0 + t * dx, y0 + t * dy
    return math.dist(p, at), at


def ring_of(steps):
    """A larger building's outline from the form it is published in, against the clock."""
    v = list(zip(np.cumsum(steps[1::2]).tolist(), np.cumsum(steps[2::2]).tolist()))
    turned = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(v, v[1:] + v[:1]))
    return v if turned > 0 else v[::-1]


def one_plane(a, b, c, d, apart=0.1, least=0.3):
    """Whether two walls face the same way and overlap in one plane, where both would be seen at once."""
    l = math.dist(a, b)
    if l < 0.1:
        return False
    ux, uy = (b[0] - a[0]) / l, (b[1] - a[1]) / l
    (s0, o0), (s1, o1) = (((p[0] - a[0]) * ux + (p[1] - a[1]) * uy, (p[1] - a[1]) * ux - (p[0] - a[0]) * uy) for p in (c, d))
    if s1 - s0 < 0.1:
        return False
    lo, hi, lean = max(0, s0), min(l, s1), (o1 - o0) / (s1 - s0)
    if abs(lean) < 1e-9:
        return abs(o0) <= apart and hi - lo >= least
    u, v = sorted((s0 - (o0 + apart) / lean, s0 - (o0 - apart) / lean))
    return min(hi, v) - max(lo, u) >= least


def part_walls(houses, corners, outlines):
    """
    Row houses are published as boxes, and a few overlap with their fronts in one plane. The smaller one's walls go in by
    a quarter of a meter. Gives how many. The larger buildings among themselves are the page's to sort out.
    """

    def ring(i):
        x, y, w, d, turn, _ = (float(v) for v in houses[:, i])
        c, s = math.cos(turn / 256 * math.pi), math.sin(turn / 256 * math.pi)
        x, y = corners[i][0] + x / 2, corners[i][1] + y / 2
        return [(x + (c * u * w - s * v * d) / 8, y + (s * u * w + c * v * d) / 8) for u, v in ((-1, -1), (1, -1), (1, 1), (-1, 1))]

    n = houses.shape[1]
    rings, squares = [ring(i) for i in range(n)] + outlines, collections.defaultdict(list)
    boxes = [(min(xs) - 0.2, min(ys) - 0.2, max(xs) + 0.2, max(ys) + 0.2) for xs, ys in (zip(*r) for r in rings)]
    for i, (x0, y0, x1, y1) in enumerate(boxes):
        for c in range(int(x0 // 40), int(x1 // 40) + 1):
            for q in range(int(y0 // 40), int(y1 // 40) + 1):
                squares[c, q].append(i)
    meet = lambda p, q: p[0] < q[2] and q[0] < p[2] and p[1] < q[3] and q[1] < p[3]
    pairs = sorted({(i, k) for some in squares.values() for i in some if i < n for k in some if i < k and meet(boxes[i], boxes[k])})
    moved = set()
    while True:
        clash = [p for p in pairs if any(one_plane(a, b, c, d) for a, b in sides(rings[p[0]]) for c, d in sides(rings[p[1]]))]
        if not clash:
            return len(moved)
        for i, k in clash:
            i = i if k >= n or houses[2, i] * houses[3, i] <= houses[2, k] * houses[3, k] else k
            houses[2:4, i] -= 2
            assert houses[2:4, i].min() > 3
            rings[i] = ring(i)
            moved.add(i)


def sides(ring):
    return zip(ring, ring[1:] + ring[:1])


def pittsburgh():
    water = []
    for s in shapes("water/water.zip", "https://www2.census.gov/geo/tiger/TIGER2024/AREAWATER/tl_2024_42003_areawater.zip").iterShapeRecords():
        starts = list(s.shape.parts) + [len(s.shape.points)]
        for a, b in zip(starts, starts[1:]):
            pts = [here(*p) for p in s.shape.points[a:b]]
            if s.record["AWATER"] > 400_000 and any(0 <= x <= WIDE and 0 <= y <= TALL for x, y in pts):
                water.append(ring(pts, 4))
    streets, bores = [], []
    for s in shapes("roads/roads.zip", "https://www2.census.gov/geo/tiger/TIGER2024/ROADS/tl_2024_42003_roads.zip").iterShapeRecords():
        if s.record["MTFCC"] in ("S1100", "S1200", "S1630", "S1400"):
            line = [here(*p) for p in s.shape.points]
            if (s.record["FULLNAME"] or "").endswith("Tunl"):
                bores += zip(line, line[1:])
            else:
                streets += clips(line)

    def outside(run):
        """The parts of a line that are not in a road tunnel."""
        out, part = [], []
        for p in run:
            if any(aside(p, a, b)[0] < 25 for a, b in bores):
                out.append(part)
                part = []
            else:
                part.append(p)
        return [r for r in out + [part] if len(r) > 1]

    fields = "STRUCTURE_NUMBER_008,FACILITY_CARRIED_007,FEATURES_DESC_006A,LOCATION_009,OPEN_CLOSED_POSTED_041,OPERATING_RATING_064,INVENTORY_RATING_066,YEAR_BUILT_027,ADT_029,STRUCTURE_LEN_MT_049"
    got = json.loads(fetch(
        "nbi/bridges.json", "https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_National_Bridge_Inventory/FeatureServer/0/query",
        where="1=1", geometry=f"{WEST},{SOUTH},{EAST},{NORTH}", geometryType="esriGeometryEnvelope", inSR=4326, spatialRel="esriSpatialRelIntersects",
        outFields=fields, returnGeometry="true", outSR=4326, resultRecordCount=2000, f="json").read_text())
    assert not got.get("exceededTransferLimit")

    # The state measures its roads in feet from one end, and says between which two marks each of its bridges lies.
    state = "https://gis.penndot.pa.gov/gis/rest/services/opendata/"
    segments, marks = collections.defaultdict(list), {}
    for s in layer("state/roads", state + "roadwaysegments/MapServer/0", outFields="NLF_ID,NLF_CNTL_BGN,NLF_CNTL_END,CUR_AADT,LANE_CNT,TOTAL_WIDTH"):
        a = s["attributes"]
        if a["NLF_CNTL_END"] > a["NLF_CNTL_BGN"]:
            segments[a["NLF_ID"]].append((a["NLF_CNTL_BGN"], a["NLF_CNTL_END"], [here(*p) for path in s["geometry"]["paths"] for p in path], a))
    for road in segments.values():
        road.sort(key=lambda s: s[0])
    for f in layer("state/bridges", state + "pennsylvaniabridges/MapServer/0", pad=0.015, page=1000, outFields="BRKEY,NLF_ID,NLF_CNTL_BGN,NLF_CNTL_END"):
        if f["attributes"]["BRKEY"]:
            marks[str(int(f["attributes"]["BRKEY"]))] = f["attributes"], here(f["geometry"]["x"], f["geometry"]["y"])

    def stretch(seg, lo, hi):
        """The part of a segment between two marks."""
        m0, m1, pts, _ = seg
        at = [0]
        for p, q in zip(pts, pts[1:]):
            at.append(at[-1] + math.dist(p, q))
        a, b = (at[-1] * min(1, max(0, (m - m0) / (m1 - m0))) for m in (lo, hi))
        if b - a < 0.5:
            return []
        place = lambda d: tuple(float(np.interp(d, at, [p[k] for p in pts])) for k in (0, 1))
        return [place(a)] + [p for p, d in zip(pts, at) if a < d < b] + [place(b)]

    def walk(points, at, left):
        """The first so many meters from a place along some points."""
        out, (px, py) = [], at
        for qx, qy in points:
            step = math.hypot(qx - px, qy - py)
            if step >= left:
                return out + [(px + (qx - px) * left / step, py + (qy - py) * left / step)]
            if step:
                out.append((qx, qy))
            left -= step
            px, py = qx, qy
        return out

    def about(run, i, at, long):
        """This much of a line, half to each side of a place between its points `i` and `i + 1`."""
        return walk(run[i::-1], at, long / 2)[::-1] + [at] + walk(run[i + 1 :], at, long / 2)

    def nearest(x, y, long):
        """The stretch of the nearest street that a bridge of this length covers."""
        best = None
        for run in streets:
            for i, (a, b) in enumerate(zip(run, run[1:])):
                d, at = aside((x, y), a, b)
                if best is None or d < best[0]:
                    best = d, run, i, at
        return about(*best[1:], long)

    def middle(run, long):
        """The middle of a line, no longer than the bridge: a ramp is drawn on into the road that it joins."""
        left = sum(map(math.dist, run, run[1:])) / 2
        for i, (p, q) in enumerate(zip(run, run[1:])):
            step = math.dist(p, q)
            if step >= left:
                return about(run, i, (p[0] + (q[0] - p[0]) * left / step, p[1] + (q[1] - p[1]) * left / step), long)
            left -= step

    bridges, unplaced, shut, taken = [], [], 0, collections.defaultdict(list)
    for f in got["features"]:
        a = f["attributes"]
        key, long = a["STRUCTURE_NUMBER_008"].strip().lstrip("0"), a["STRUCTURE_LEN_MT_049"]
        if a["OPEN_CLOSED_POSTED_041"] == "K":
            shut += 1
            continue
        if not a["OPERATING_RATING_064"] or not a["INVENTORY_RATING_066"]:
            continue
        # The federal record rounds many places to a whole minute, so the state says where a bridge stands. The two are
        # matched by the structure's number, which is the same in both. All else is the federal record's.
        mark, place = marks.get(key, (None, here(f["geometry"]["x"], f["geometry"]["y"])))
        run = []
        if mark:
            m0, m1 = mark["NLF_CNTL_BGN"], mark["NLF_CNTL_END"]
            for seg in segments.get(mark["NLF_ID"], []):
                if seg[1] > m0 and seg[0] < m1:
                    run += stretch(seg, m0, m1)
        if run:
            taken[mark["NLF_ID"]].append((m0, m1))
        deck = middle(run, long) if run else nearest(*place, long)
        if not mark:
            unplaced.append(key)
        at = walk(deck[1:], deck[0], sum(map(math.dist, deck, deck[1:])) / 2)[-1]
        lb = lambda t: math.floor(t * 2204.62262185)
        bridges.append(dict(
            id=key, name=words(a["FACILITY_CARRIED_007"]), over=words(a["FEATURES_DESC_006A"]),
            built=a["YEAR_BUILT_027"], cars=a["ADT_029"], most=lb(a["OPERATING_RATING_064"]), daily=lb(a["INVENTORY_RATING_066"]),
            posted=int(a["OPEN_CLOSED_POSTED_041"] == "P"), long=round(long), at=[round(v) for v in at], deck=flat(thin(deck, 1))))
    bridges.sort(key=lambda b: b["id"])
    assert len({b["id"] for b in bridges}) == len(bridges)

    # The state's roads between its bridges: feet across, lanes, vehicles a day, then the line.
    roads = []
    for key, road in segments.items():
        for seg in road:
            at = seg[0]
            for m0, m1 in sorted(taken[key]) + [(seg[1], seg[1])]:
                if m1 <= seg[0] or m0 > seg[1]:
                    continue
                for run in [r for c in clips(stretch(seg, at, m0)) for r in outside(c)] if m0 > at else []:
                    roads.append([seg[3]["TOTAL_WIDTH"] or 0, seg[3]["LANE_CNT"] or 1, seg[3]["CUR_AADT"] or 0, *flat(thin(run, 1.5))])
                at = max(at, m1)

    towers, tiles, unmeasured, measure = [], collections.defaultdict(list), 0, roofs()
    for f in layer("buildings/all", "https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/USA_Structures_View/FeatureServer/0", outFields="HEIGHT,SQMETERS", geometryPrecision=6):
        high, area = f["attributes"]["HEIGHT"], f["attributes"]["SQMETERS"] or 0
        points = [here(*p) for p in f["geometry"]["rings"][0]]
        if area <= 40 or not all(0 <= x <= WIDE and 0 <= y <= TALL for x, y in points):
            continue
        (x, y), w, d, turn = slab(points[:-1])
        if area > 700 or (area > 250 and (high or 0) > 9) or max(w, d) > 63:
            outline = ring(points, 2.5 if area > 900 else 4)[:-1]
            levels = measure(points[:-1], 5) or ([(high, [])] if high else [])
            if len(outline) < 3 or not levels:
                unmeasured += 1
                continue
            towers.append([round(levels[0][0]), *flat(outline)])
            # A tower on a wider foot is a box of its own, from the street up through the foot.
            for (tall, cells), (_, below) in zip(levels[1:], levels):
                (x, y), w, d, turn = slab(hull(cells)) if len(hull(cells)) > 2 else (cells[0], 0, 0, 0)
                w, d = w + CELL, d + CELL
                if len(cells) * CELL**2 > 0.8 * area:
                    part = outline
                elif len(cells) * CELL**2 > 0.6 * w * d or len(cells) < 12:
                    u, v = (math.cos(turn) * w / 2, math.sin(turn) * w / 2), (-math.sin(turn) * d / 2, math.cos(turn) * d / 2)
                    part = [(x + i * u[0] + j * v[0], y + i * u[1] + j * v[1]) for i, j in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
                else:
                    part = ring(hull(cells) + hull(cells)[:1], 2)[:-1]
                towers.append([round(tall), *flat(part)])
        else:
            if not high:
                high = (measure(points[:-1], 1) or [(0, [])])[0][0]
            if not high:
                unmeasured += 1
                continue
            tiles[int(y // TILE), int(x // TILE)].append((x % TILE * 2, y % TILE * 2, w * 4, d * 4, turn / math.pi * 256, high * 8))
    towers.sort(key=lambda t: -t[0])
    order = [sorted(tiles[r, c]) for r in range(math.ceil(TALL / TILE)) for c in range(math.ceil(WIDE / TILE))]
    houses = np.array([h for tile in order for h in tile]).T.round().astype(int)
    houses = np.where(np.arange(6)[:, None] == 4, houses % 256, np.clip(houses, 0, 255))
    corners = np.array([(c % math.ceil(WIDE / TILE) * TILE, c // math.ceil(WIDE / TILE) * TILE) for c, tile in enumerate(order) for _ in tile])
    drawn_in = part_walls(houses, corners, [ring_of(t) for t in towers])

    print(len(bridges), "bridges", unplaced, "not in the state's record", shut, "closed;", len(towers), "outlines", houses.shape[1], "houses,", drawn_in, "drawn in;", unmeasured, "without a height;", len(roads), "roads", len(streets), "streets")
    for lb in (30000, 62000, 66000, 70000, 74000):
        print(lb, "over daily", sum(b["daily"] < lb for b in bridges), "over most", sum(b["most"] < lb for b in bridges))
    box = (WEST, SOUTH, EAST, NORTH)
    write("pittsburgh.json", dict(
        wide=round(WIDE), tall=round(TALL), floor=FLOOR, near=ground("dem/pittsburgh-20m.tif", box, 466, 306, 0.25), far=ground("dem/round.tif", ROUND, 228, 176, 1),
        trees=canopy("trees/pittsburgh.tif", box, 310, 204), woods=canopy("trees/round.tif", ROUND, 228, 176), shut=shut, water=[flat(w) for w in water],
        roads=roads, streets=[flat(thin(r, 3)) for r in streets], towers=towers, tile=TILE, counts=pack([len(t) for t in order]), houses=pack(houses), bridges=bridges, unplaced=unplaced))


# ---------------------------------------------------------------- The country
def albers(lon, lat, p1=math.radians(29.5), p2=math.radians(45.5), p0=math.radians(23), l0=math.radians(-96)):
    n = (math.sin(p1) + math.sin(p2)) / 2
    c = math.cos(p1) ** 2 + 2 * n * math.sin(p1)
    rho = lambda p: math.sqrt(c - 2 * n * math.sin(p)) / n
    t = n * (math.radians(lon) - l0)
    return 6371 * rho(math.radians(lat)) * math.sin(t), 6371 * (rho(p0) - rho(math.radians(lat)) * math.cos(t))


def globe(x, y, p1=math.radians(29.5), p2=math.radians(45.5), p0=math.radians(23)):
    """The way back, for whole grids at once: longitude and latitude."""
    n = (math.sin(p1) + math.sin(p2)) / 2
    c = math.cos(p1) ** 2 + 2 * n * math.sin(p1)
    top = 6371 * math.sqrt(c - 2 * n * math.sin(p0)) / n
    rho = np.hypot(x, top - y)
    return -96 + np.degrees(np.arctan2(x, top - y)) / n, np.degrees(np.arcsin((c - (rho * n / 6371) ** 2) / (2 * n)))


# The map's edges, km, with room round the country for its neighbours and its shelf.
FRAME = (-2720, -60, 2620, 3420)


def lie(cols, rows):
    """Heights of land and sea floor from NOAA's global mosaic, m, read where each cell of the flat map falls."""
    west, south, east, north = FRAME
    x, y = np.meshgrid(west + (np.arange(cols) + 0.5) / cols * (east - west), north - (np.arange(rows) + 0.5) / rows * (north - south))
    lon, lat = globe(x, y)
    box = (math.floor(lon.min()) - 1, math.floor(lat.min()) - 1, math.ceil(lon.max()) + 1, math.ceil(lat.max()) + 1)
    wide, tall = (box[2] - box[0]) * 32, (box[3] - box[1]) * 32
    a = tifffile.imread(fetch(
        "relief/globe.tif", "https://gis.ngdc.noaa.gov/arcgis/rest/services/DEM_mosaics/DEM_global_mosaic/ImageServer/exportImage",
        bbox=",".join(map(str, box)), bboxSR=4326, imageSR=4326, size=f"{wide},{tall}", format="tiff", pixelType="F32", adjustAspectRatio="false", interpolation="RSP_BilinearInterpolation", f="image")).astype(float)
    assert a.shape == (tall, wide), a.shape
    # The mean of the readings that fall in a cell, near enough: each one with its neighbours, then between them.
    a = sum(np.roll(a, (i, j), (0, 1)) for i in (-1, 0, 1) for j in (-1, 0, 1)) / 9
    u, v = (lon - box[0]) * 32 - 0.5, (box[3] - lat) * 32 - 0.5
    i, j = v.astype(int), u.astype(int)
    f, g = v - i, u - j
    return (a[i, j] * (1 - g) + a[i, j + 1] * g) * (1 - f) + (a[i + 1, j] * (1 - g) + a[i + 1, j + 1] * g) * f


def drawn(name, folder, tol, least=0, rank=None):
    """Lines and outlines of a Natural Earth layer on the flat map, those within the frame."""
    west, south, east, north = FRAME
    out = []
    for s in shapes(f"ne/{name}.zip", f"https://naciscdn.org/naturalearth/{folder}/{name}.zip").iterShapeRecords():
        if rank is not None and s.record["scalerank"] > rank:
            continue
        starts = list(s.shape.parts) + [len(s.shape.points)]
        for a, b in zip(starts, starts[1:]):
            # Far from the country the projection folds over, and nothing there is on the map.
            run = []
            for lon, lat in s.shape.points[a:b]:
                if -178 < lon < -25 and 5 < lat < 84:
                    run.append(albers(lon, lat))
            pts = [(min(east + 200, max(west - 200, x)), min(north + 200, max(south - 200, y))) for x, y in run]
            if len(pts) < 2 or not any(west < x < east and south < y < north for x, y in pts):
                continue
            xs, ys = [x for x, _ in pts], [y for _, y in pts]
            if max(max(xs) - min(xs), max(ys) - min(ys)) < least:
                continue
            out.append(flat(ring(pts, tol) if pts[0] == pts[-1] else thin(pts, tol)))
    return [r for r in out if len(r) > 4]


# USGS Minerals Yearbook 2023, table 5: the states in each district as USGS groups them. Its two halves of Texas are added.
DISTRICTS = [["ME NY PA", "Maine, New York, Pennsylvania"], ["IL", "Illinois"], ["IN OH", "Indiana, Ohio"], ["MI", "Michigan"], ["IA NE SD", "Iowa, Nebraska, South Dakota"], ["KS", "Kansas"],
             ["MO", "Missouri"], ["FL", "Florida"], ["GA MD VA WV", "Georgia, Maryland, Virginia, West Virginia"], ["SC", "South Carolina"], ["AL KY TN", "Alabama, Kentucky, Tennessee"],
             ["AR OK", "Arkansas and Oklahoma"], ["TX", "Texas"], ["AZ NM", "Arizona and New Mexico"], ["CO WY", "Colorado and Wyoming"],
             ["MT NV OR UT WA", "Montana, Nevada, Oregon, Utah, Washington"], ["CA", "California"]]
CONUS = set("AL AR AZ CA CO CT DC DE FL GA IA ID IL IN KS KY LA MA MD ME MI MN MO MS MT NC ND NE NH NJ NM NV NY OH OK OR PA RI SC SD TN TX UT VA VT WA WI WV WY".split())
SAMPLES = REPO / "planning/research/R6_samples"


def country():
    book = openpyxl.load_workbook(SAMPLES / "USGS-MYB/myb1-2023-cemen-ERT.xlsx", data_only=True)
    table = {}
    for row in book["T5"].iter_rows(values_only=True):
        label = str(row[0] or "").strip()
        nums = [v for v in row[1:] if isinstance(v, (int, float)) and not isinstance(v, bool)]
        if label in ("Texas, northern", "Texas, southern") or label in {d[1] for d in DISTRICTS}:
            # ... total plants, kilns, daily capacity, days down, annual capacity, clinker, percent used, stocks
            plants, clinker = nums[-8], nums[-3]
            old = table.get("Texas" if "Texas" in label else label, (0, 0))
            table["Texas" if "Texas" in label else label] = (old[0] + plants, old[1] + clinker)
    assert len(table) == 17 and abs(sum(v[1] for v in table.values()) - 76789) <= 2, table

    fac = json.loads(fetch("epa/facilities.json", "https://data.epa.gov/efservice/PUB_DIM_FACILITY/YEAR/=/2023/REPORTED_SUBPARTS/CONTAINING/H/JSON").read_text())
    tons = collections.Counter()
    for r in json.loads((REPO / "archive/first-print/2026-11-30/EPA-09/H_SUBPART_LEVEL_INFORMATION_RY2023.json").read_text()):
        if r["ghg_name"] == "Carbon Dioxide":
            tons[r["facility_id"]] += float(r["ghg_quantity"] or 0)
    group = {s: i for i, (states, _) in enumerate(DISTRICTS) for s in states.split()}
    twin = json.loads((REPO / "archive/twin/plants.json").read_text())
    known = {p["epa"]["E-GGRT"]["id"]: p["msha_id"] for p in twin["plants"] if "E-GGRT" in p["epa"]} | {p["ghgrp_id"]: p["msha_id"] for p in twin["kilns_closed"]}
    plants = []
    for f in fac:
        if f["facility_id"] in tons and f["state"] in group:
            x, y = albers(f["longitude"], f["latitude"])
            city = f["city"].title().replace("Lasalle", "LaSalle")
            plants.append([city, f["state"], round(x), round(y), round(tons[f["facility_id"]]), group[f["state"]], known[str(f["facility_id"])]])
    plants.sort(key=lambda p: (p[5], -p[4]))
    seen = collections.Counter(p[0] + p[1] for p in plants)
    count = collections.Counter()
    for p in plants:
        if seen[p[0] + p[1]] > 1:
            count[p[0] + p[1]] += 1
            p[0] += f" {count[p[0] + p[1]]}"

    lines = []
    for s in shapes("states5m/states.zip", "https://www2.census.gov/geo/tiger/GENZ2023/shp/cb_2023_us_state_5m.zip").iterShapeRecords():
        if s.record["STUSPS"] not in CONUS:
            continue
        starts = list(s.shape.parts) + [len(s.shape.points)]
        for a, b in zip(starts, starts[1:]):
            pts = [albers(*p) for p in s.shape.points[a:b]]
            # Leaves out islands under some 8 km.
            if max(math.dist(pts[0], p) for p in pts) > 8:
                lines.append([group.get(s.record["STUSPS"], -1), *flat(ring(pts, 1.6))])
    # Steps of a square root, which are fine on the plains and coarse in the Rockies; the sea floor is coarser still.
    cols, rows = 880, 574
    high = lie(cols, rows)
    code = np.where(high > 0, 8 * np.sqrt(np.maximum(high, 0)), -3 * np.sqrt(np.maximum(-high, 0))).round()
    # A step has to fit a signed byte. Only some walls of Canada's fjords are too steep for it.
    for c in range(1, cols):
        code[:, c] = np.clip(code[:, c], code[:, c - 1] - 127, code[:, c - 1] + 127)
    have = collections.Counter(p[5] for p in plants)
    # Table 11: what a tonne of portland or blended cement sold for at the mill, by district.
    prices = []
    for row in book["T11"].iter_rows(values_only=True):
        nums = [v for v in row[1:] if isinstance(v, (int, float))]
        if len(nums) == 6 and not re.match("Total|Importers", str(row[0])):
            prices.append([re.sub(r"\d+$", "", str(row[0]).strip()), nums[5]])
    write("prices.json", prices)
    districts = [[name, states, table[name][0], round(table[name][1])] for states, name in DISTRICTS]
    print(len(plants), "plants", round(sum(p[4] for p in plants) / 1e6, 1), "Mt", [(d[0], d[2], have[i]) for i, d in enumerate(districts) if d[2] != have[i]])
    west, south, east, north = FRAME
    write("country.json", dict(
        west=west, south=south, east=east, north=north, high=steps(code), states=lines, abroad=drawn("ne_50m_land", "50m/physical", 5, 40), lakes=drawn("ne_10m_lakes", "10m/physical", 1.6, 18),
        rivers=drawn("ne_10m_rivers_lake_centerlines", "10m/physical", 2.5, 60, 6), plants=plants, districts=districts))


# ---------------------------------------------------------------- The forecast tape
MONTHS = "January February March April May June July August September October November December".split()


def tape():
    book = openpyxl.load_workbook(next(REPO.glob("archive/first-print/2026-12-06/USGS-14/*/mis-202608-cemen.xlsx")), data_only=True)

    rows = [json.loads(l) for l in open(REPO / "archive/forecasts/rl-con-02.jsonl")]
    names = {r["registration"]["series"].split(":")[1] for r in rows}

    def sheets(prefix):
        """Destination -> tonnes for January 2025 to August 2026. A label can carry footnote marks, as in "Floridae"."""
        out = collections.defaultdict(dict)
        for sheet, year, months in ((prefix + "P1", 2026, MONTHS[:8]), (prefix + "P2", 2025, MONTHS[:7]), (prefix + "P3", 2025, MONTHS[7:])):
            for row in book[sheet].iter_rows(values_only=True):
                text = re.sub(r"\s+", " ", str(row[0] or "")).strip()
                label = next((n for n in names if re.fullmatch(re.escape(n) + r"[er]?[\d, ]*", text)), None)
                vals = [0 if isinstance(v, str) and v.strip() in ("--", "-- ") else v for v in row[1:]]
                vals = [v for v in vals if isinstance(v, (int, float))]
                if label and len(vals) >= len(months):
                    for m, v in zip(months, vals):
                        out[label][f"{year}-{MONTHS.index(m) + 1:02}"] = v
        return out

    a, b = sheets("T2A"), sheets("T2B")
    stamp = {json.loads(l)["registration_sha256"]: json.loads(l)["t_hi"] for l in open(REPO / "archive/forecasts/rl-con-02.witness.jsonl")}
    series = {}
    for r in rows:
        reg = r["registration"]
        name = reg["series"].split(":")[1]
        s = series.setdefault(name, {})
        q = [float(v["value"]) for v in reg["quantiles"]]
        s["empirical" if "empirical" in reg["learning_protocol"] else "naive"] = q
        if "empirical" in reg["learning_protocol"]:
            s["sha"], s["at"] = r["sha256"], stamp[r["sha256"]][:19] + "Z"
            s["month"], s["cutoff"] = reg["target_period"], reg["information_cutoff"][:10]
            s["values"] = [v["value"] for v in reg["quantiles"]]
    months = [f"2025-{m:02}" for m in range(1, 13)] + [f"2026-{m:02}" for m in range(1, 9)]
    keep = {}
    for name, s in series.items():
        if name in a and all(m in a[name] for m in months):
            past = [round(a[name][m] + b.get(name, {}).get(m, 0)) for m in months]
            if min(past) > 0 and "empirical" in s:
                keep[name] = dict(past=past, **s)
    print(len(keep), "of", len(series), "series; Total", keep.get("Total shipments", {}).get("past", [])[:3], "missing", sorted(set(series) - set(keep))[:12])
    write("tape.json", dict(months=months, series=keep))


# ---------------------------------------------------------------- San Antonio
# The map of `gym play --ground san-antonio`, in the metres east and north that the engine counts in.
LAND = (-36_000, -43_000, 43_000, 40_000)
# How far the picture round a plant reaches from it, m.
ROUND_PLANT = 800
# Metres to a step of the streets' coordinates. Bends smaller than BEND are left out of a street's line, not of its length.
FINE, BEND = 4, 6


def small(numbers):
    """Whole numbers from 0 up, seven bits to a byte."""
    out = bytearray()
    for n in numbers:
        while n > 127:
            out.append(n & 127 | 128)
            n >>= 7
        out.append(n)
    return out


signed = lambda n: 2 * n if n >= 0 else -2 * n - 1


# What the signs say, and what the Census file calls it.
ROADS = {"I-35": "I- 35", "I-10": "I- 10", "Loop 1604": "State Loop 1604", "I-37": "I- 37", "US 281": "US Hwy 281", "US 90": "US Hwy 90", "I-410": "I- 410", "SH 151": "State Hwy 151"}


def san_antonio():
    # The gym's own table knows how its roads were measured, so the streets here are the same net.
    sys.path.insert(0, str(REPO / "tools/twin"))
    sys.dont_write_bytecode = True
    import ground_table as gt

    metres, table = gt.flat(), json.loads(gt.TABLE.read_text())
    streets = gt.lines(gt.STREETS.read_bytes())
    net = gt.net(streets, metres)
    find = gt.nearest_on(net, metres)
    kinds = {gt.FREEWAY: 0, "S1200": 1, gt.RAMP: 2}
    kind = {}
    for code, points in streets:
        if code not in gt.LEFT_OUT:
            for a, b in zip(points, points[1:]):
                a, b = (*a, code == gt.FREEWAY), (*b, code == gt.FREEWAY)
                pair = min(a, b), max(a, b)
                kind[pair] = min(kind.get(pair, 9), kinds.get(code, 3))
    # Where a truck can start, stop or choose: ends and crossings, and where plants and homes reach the net.
    plants = [metres(float(p["latitude"]), float(p["longitude"])) for p in gt.plants()]
    assert [[round(v) for v in at] for at in plants] == [p["at"] for p in table["plants"]]
    home = {group: metres(north, east) for group, north, east, _ in gt.homes()}
    doors = [find(at) for at in plants] + [find(home[row[3]]) for row in table["homes"]]
    stops = {p for p, near in net.items() if len(near) != 2 or 0.0 in near.values()} | {p for _, p in doors}
    stops |= {p for p, near in net.items() if len({kind.get((min(p, q), max(p, q)), 9) for q in near}) > 1}
    place = lambda p: tuple(round(v / FINE) for v in metres(p[1], p[0]))
    row = lambda p: (place(p)[1] // 128, place(p)[0] * (-1) ** (place(p)[1] // 128), place(p)[1], p)
    order = sorted(stops, key=row)
    number = {p: i for i, p in enumerate(order)}
    links, seen = [], set()
    for start in order:
        for step in net[start]:
            if (start, step) in seen:
                continue
            line, long = [start, step], net[start][step]
            while line[-1] not in stops:
                a, b = line[-2:]
                step = next(p for p in net[b] if p != a)
                line.append(step)
                long += net[b][step]
            seen |= {(start, line[1]), (line[-1], line[-2])}
            a, b = line[0], line[1]
            shape = [place(p) for p in line]
            drawn = [(round(x), round(y)) for x, y in thin(shape, BEND / FINE)]
            links.append((number[start], number[line[-1]], kind.get((min(a, b), max(a, b)), 4), long, drawn))
    links.sort(key=lambda link: link[:3])
    out, last = [], (0, 0)
    for p in order:
        x, y = place(p)
        out += [signed(x - last[0]), signed(y - last[1])]
        last = x, y
    nodes, out, before = small(out), [], 0
    for a, b, code, long, drawn in links:
        flat_ = sum(math.dist(p, q) for p, q in zip(drawn, drawn[1:])) * FINE
        out += [a - before, signed(b - a), (len(drawn) - 2) * 5 + code, signed(round((long - flat_) * 10))]
        before = a
        for (x0, y0), (x1, y1) in zip(drawn, drawn[1:-1]):
            out += [signed(x1 - x0), signed(y1 - y0)]
    east, north = metres(gt.MIDDLE[0], gt.MIDDLE[1] + 1)[0], metres(gt.MIDDLE[0] + 1, gt.MIDDLE[1])[1]
    x0, y0, x1, y1 = LAND
    box = tuple(round(v, 6) for v in (gt.MIDDLE[1] + x0 / east, gt.MIDDLE[0] + y0 / north, gt.MIDDLE[1] + x1 / east, gt.MIDDLE[0] + y1 / north))
    # What the ground looks like: the whole map, and the mile round each plant, which is only sent when somebody goes there.
    air = HERE.parent / "media/air"
    air.mkdir(parents=True, exist_ok=True)
    whole = aerial("air/san-antonio.png", box, 3072, round(3072 * (y1 - y0) / (x1 - x0)))
    whole.save(air / "san-antonio.webp", quality=58, method=6)
    whole.resize((1536, whole.height // 2), PIL.Image.LANCZOS).save(air / "san-antonio-small.webp", quality=58, method=6)
    for i, (x, y) in enumerate(p["at"] for p in table["plants"]):
        near = [gt.MIDDLE[1] + (x - ROUND_PLANT) / east, gt.MIDDLE[0] + (y - ROUND_PLANT) / north, gt.MIDDLE[1] + (x + ROUND_PLANT) / east, gt.MIDDLE[0] + (y + ROUND_PLANT) / north]
        aerial(f"air/plant-{i}.png", near, 2048, 2048).save(air / f"san-antonio-{i}.webp", quality=50, method=6)
    # Each freeway gets its name once, as far as can be from the other names and the plants.
    ways = collections.defaultdict(list)
    for s in shapes("roads/48029.zip", gt.SOURCES["CEN-15"]["url"]).iterShapeRecords():
        if s.record["MTFCC"] == gt.FREEWAY:
            ways[s.record["FULLNAME"]] += [metres(lat, lon) for lon, lat in s.shape.points]
    roads, taken = [], [tuple(p["at"]) for p in table["plants"]]
    for name, given in ROADS.items():
        near = [q for q in ways[given] if 7_000 < math.hypot(*q) < 23_000]
        at = max(near, key=lambda q: min(math.dist(q, r) for r in taken))
        taken.append(at)
        roads.append([name, *(round(v) for v in at)])
    print("roads", roads)
    high = relief("land/san-antonio.tif", box, 527, 553)
    print("heights", high.min(), high.max(), len(order), "places", len(links), "links", len(nodes), len(small(out)), "bytes")
    write("san-antonio.json", dict(
        x=x0, y=y0, wide=x1 - x0, tall=y1 - y0, fine=FINE,
        high=steps(high / 2), near=ROUND_PLANT,
        nodes=base64.b64encode(nodes).decode(), links=base64.b64encode(small(out)).decode(),
        # The node that each plant and each home reaches, and how far off it they are, m.
        plants=[[number[p], round(gap, 1), *at] for (gap, p), at in zip(doors, (p["at"] for p in table["plants"]))],
        homes=[[number[p], round(gap, 1), *home_[:2]] for (gap, p), home_ in zip(doors[len(plants):], table["homes"])],
        names=[p["address"] for p in table["plants"]], roads=roads,
    ))


STEPS = {"pittsburgh": pittsburgh, "country": country, "tape": tape, "san-antonio": san_antonio}
for step in sys.argv[2:] or STEPS:
    STEPS[step]()
