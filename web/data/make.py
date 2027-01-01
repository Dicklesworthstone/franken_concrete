"""Turns public records into the small files the labs draw from.

    uv run --with openpyxl --with pyshp --with numpy --with tifffile --with imagecodecs --with truststore --with laspy --with lazrs --with pillow --with scipy --with contourpy --with shapely python data/make.py CACHE

CACHE is any folder outside the repository. Each source is downloaded into its own folder there, once. Everything else
comes from the repository's own archive of first prints. Writes pittsburgh.json, country.json, yards.json, rails.json, ways.json, regions.json, ash.json, tape.json, san-antonio.json
round-0.json to round-6.json, interchange.json, round-austin.json and column.json next to this file, and the photographs and squares of San Antonio, those of Austin and the country's colors in ../media. `src/records.ts`
lists the sources. Every number is copied, converted, measured or added up from the record it names. Trees along the streets of San
Antonio are found in the photographs, and the width of a crown there is judged from the green round its middle.

Names of steps after CACHE run only those: pittsburgh, country, yards, rails, ways, regions, tape, san-antonio, rounds, drives, grounds, rises, austin, column, colors, around.
"""

import base64, collections, concurrent.futures, csv, functools, importlib.util, io, json, math, os, pathlib, re, sys, time, urllib.error, urllib.parse, urllib.request, zipfile

import bushes
import parked
import paved
import tops
import contourpy
import laspy
import numpy as np
import openpyxl
import PIL.Image
import PIL.ImageDraw
import scipy.interpolate
import scipy.ndimage as nd
import scipy.sparse
import scipy.sparse.csgraph
import scipy.spatial
import shapefile
import shapely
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
        # The map servers are sometimes too busy to answer, or have had too many questions. That passes.
        for wait in (5, 20, 60, 300, 600, 0):
            try:
                with urllib.request.urlopen(url, timeout=120) as r:
                    path.write_bytes(r.read())
                break
            except (urllib.error.URLError, TimeoutError, ConnectionError) as e:
                if not wait or (getattr(e, "code", 500) < 500 and getattr(e, "code", 500) != 429):
                    raise
                time.sleep(wait)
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


def slabs(outlines):
    """`slab` for a great many outlines at once: a row of x, y, w, d and turn for each."""
    out, sizes = np.zeros((len(outlines), 5)), collections.defaultdict(list)
    for i, points in enumerate(outlines):
        sizes[len(points)].append(i)
    for rows in sizes.values():
        p = np.array([outlines[i] for i in rows])
        along = np.roll(p, -1, 1) - p
        t = np.arctan2(along[..., 1], along[..., 0]) % np.pi
        c, s = np.cos(t), np.sin(t)
        # Every corner as seen along every side.
        u = c[..., None] * p[:, None, :, 0] + s[..., None] * p[:, None, :, 1]
        v = c[..., None] * p[:, None, :, 1] - s[..., None] * p[:, None, :, 0]
        w, d = np.ptp(u, 2), np.ptp(v, 2)
        k = np.argmin(w * d, 1)[:, None]
        pick = lambda a: np.take_along_axis(a, k, 1)[:, 0]
        mu, mv, c, s = pick(u.min(2) + u.max(2)) / 2, pick(v.min(2) + v.max(2)) / 2, pick(c), pick(s)
        out[rows] = np.stack([mu * c - mv * s, mu * s + mv * c, pick(w), pick(d), pick(t)], 1)
    return out


# Cells of the grid that roofs are read from, m.
CELL = 3


def cloud(folder, survey, box, levels, touches=lambda *square: True):
    """
    The points of a USGS laser survey in a box of longitudes and latitudes, a file at a time: where they are, how high, and
    of which kind. `touches` can leave out squares of it, given by their west, south and size in web Mercator's metres.
    """
    get = lambda part: fetch(f"{folder}/{part}", f"https://s3-us-west-2.amazonaws.com/usgs-lidar-public/{survey}/{part}")
    west, south, *_, east = (b := json.loads(get("ept.json").read_text())["bounds"])[0], b[1], b[3]
    # Its coordinates are web Mercator's, and it is stored as a tree of cubes, each level twice as fine as the last.
    earth = 6378137
    up = lambda lat: earth * math.log(math.tan(math.pi / 4 + math.radians(lat) / 2))
    x0, y0, x1, y1 = earth * math.radians(box[0]), up(box[1]), earth * math.radians(box[2]), up(box[3])
    want, todo = [], ["0-0-0-0"]
    while todo:
        page = todo.pop()
        for key, many in json.loads(get(f"ept-hierarchy/{page}.json").read_text()).items():
            level, i, j, _ = map(int, key.split("-"))
            size = (east - west) / 2**level
            if level > levels[1] or west + i * size > x1 or west + (i + 1) * size < x0 or south + j * size > y1 or south + (j + 1) * size < y0 or not touches(west + i * size, south + j * size, size):
                continue
            if many == -1:
                todo.append(key)
            elif level >= levels[0] and many:
                want.append(key)
    with concurrent.futures.ThreadPoolExecutor(8) as pool:
        for a in map(laspy.read, pool.map(lambda key: get(f"ept-data/{key}.laz"), want)):
            lat = 2 * np.arctan(np.exp(np.asarray(a.y) / earth)) - math.pi / 2
            yield np.degrees(np.asarray(a.x) / earth), np.degrees(lat), np.asarray(a.z), np.asarray(a.classification)


def roofs():
    """Reads the USGS's 2019 laser survey and gives a way to measure buildings: the levels of a roof over the street, and where each lies."""
    cols, rows = math.ceil(WIDE / CELL), math.ceil(TALL / CELL)
    top, low = np.full(cols * rows, -1e9), np.full(cols * rows, 1e9)
    for lon, lat, z, kind in cloud("lidar", "PA_WesternPA_2_2019", (WEST, SOUTH, EAST, NORTH), (7, 8)):
        x, y = here(lon, lat)
        ok = (x >= 0) & (x < WIDE) & (y >= 0) & (y < TALL)
        cell, z, kind = (y[ok] // CELL).astype(int) * cols + (x[ok] // CELL).astype(int), z[ok], kind[ok]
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


def colors():
    """What color the land has from space, laid on the flat map: NASA's Blue Marble of July 2004, 2 km to a point, without
    the shading of slopes, which the scene works out for itself."""
    west, south, east, north = FRAME
    cols, rows = 2670, 1740
    x, y = np.meshgrid(west + (np.arange(cols) + 0.5) / cols * (east - west), north - (np.arange(rows) + 0.5) / rows * (north - south))
    lon, lat = globe(x, y)
    PIL.Image.MAX_IMAGE_PIXELS = 21600 * 10800
    whole = PIL.Image.open(fetch("relief/blue-marble-2004-07.jpg", "https://assets.science.nasa.gov/content/dam/science/esd/eo/images/bmng/bmng-base/july/world.200407.3x21600x10800.jpg"))
    assert whole.size == (21600, 10800), whole.size
    u, v = (lon + 180) * 60 - 0.5, (90 - lat) * 60 - 0.5
    left, top = int(u.min()) - 1, int(v.min()) - 1
    a = np.asarray(whole.crop((left, top, int(u.max()) + 3, int(v.max()) + 3)).convert("RGB"), float)
    i, j = (v - top).astype(int), (u - left).astype(int)
    f, g = (v - top - i)[..., None], (u - left - j)[..., None]
    seen = (a[i, j] * (1 - g) + a[i, j + 1] * g) * (1 - f) + (a[i + 1, j] * (1 - g) + a[i + 1, j + 1] * g) * f
    # Water is nearly black in it. The map has water of its own, whose shores lie a little elsewhere: land goes on under it.
    wet = nd.binary_dilation((lie(cols, rows) <= 0) | (seen[..., 2] >= seen[..., 1]) & (seen[..., 0] < 30), iterations=3)
    near = nd.distance_transform_edt(wet, return_distances=False, return_indices=True)
    full = seen[tuple(near)]
    # The nearest land comes in wedges, which show through a lake, so under water it is blurred.
    full = np.where(wet[..., None], nd.gaussian_filter(full, (14, 14, 0)), full)
    flat_ = PIL.Image.fromarray(full.round().astype("uint8"))
    for name, wide in (("country", 2048), ("country-small", 1280)):
        flat_.resize((wide, round(wide * rows / cols)), PIL.Image.LANCZOS).save(HERE.parent / f"media/air/{name}.webp", quality=78, method=6)


# The fine ground round one plant: how wide a tile is, km, and its points. `country-near.ts` lays them out by the same numbers.
WIDE_TILE, TILE_POINTS = 240, 512
# How far the page draws it from the plant: east and west, south, and north, where the reader looks.
REACH = (480, 270, 690)


def near():
    """
    The ground as someone who flies to a plant sees it, 470 m to a point, in tiles for the land round the plants. The colors
    are the Blue Marble's of July 2004 at its full 500 m. The slopes too fine for the scene's own relief are lit here, by the
    same sun, ten times as steep as they are. Rivers are Natural Earth's lines, and lakes and wide rivers the satellite's.
    """
    west, south, east, north = FRAME
    plants = [p[2:4] for p in json.loads((HERE / "country.json").read_text())["plants"]]
    step = WIDE_TILE / TILE_POINTS
    box = (-128, 22, -64, 54)
    PIL.Image.MAX_IMAGE_PIXELS = 21600 ** 2
    halves = []
    for name, side in (("a1", -180), ("b1", -90)):
        whole = PIL.Image.open(fetch(f"relief/blue-marble-2004-07-{name}.jpg", f"https://assets.science.nasa.gov/content/dam/science/esd/eo/images/bmng/bmng-base/july/world.200407.3x21600x21600.{name.upper()}.jpg"))
        assert whole.size == (21600, 21600), whole.size
        halves.append(np.asarray(whole.crop(((max(box[0], side) - side) * 240, (90 - box[3]) * 240, (min(box[2], side + 90) - side) * 240, (90 - box[1]) * 240)).convert("RGB")))
    seen = np.concatenate(halves, axis=1)
    # Water is nearly black in it. The seas and the great lakes are the scene's own, and land goes on under them.
    wet = (seen[..., 2] >= seen[..., 1]) & (seen[..., 0] < 30)
    pools, _ = nd.label(wet)
    size = np.bincount(pools.ravel())
    size[0] = 0
    # As bytes, which can be read at any place without a copy. A few dark points in a wood are no lake.
    sea = (size > 5000)[pools].astype("uint8") * 255
    ponds = ((size > 5) & (size <= 5000))[pools].astype("uint8") * 255
    del pools
    wide, tall = (box[2] - box[0]) * 120, (box[3] - box[1]) * 120
    high = tifffile.imread(fetch(
        "relief/states-900m.tif", "https://gis.ngdc.noaa.gov/arcgis/rest/services/DEM_mosaics/DEM_global_mosaic/ImageServer/exportImage",
        bbox=",".join(map(str, box)), bboxSR=4326, imageSR=4326, size=f"{wide},{tall}", format="tiff", pixelType="S16", adjustAspectRatio="false", interpolation="RSP_BilinearInterpolation", f="image")).astype("float32")
    assert high.shape == (tall, wide), high.shape
    high = np.maximum(high, 0)
    # Width of a river, km, by Natural Earth's rank of it. The finest are a trace in the valley they made.
    runs = []
    for name in ("ne_10m_rivers_lake_centerlines", "ne_10m_rivers_north_america"):
        for r in shapes(f"ne/{name}.zip", f"https://naciscdn.org/naturalearth/10m/physical/{name}.zip").iterShapeRecords():
            rank = r.record["scalerank"]
            broad, strong = (1.5, 1) if rank <= 2 else (1.1, 0.95) if rank <= 4 else (0.8, 0.85) if rank <= 7 else (0.6, 0.7) if rank <= 10 else (0.5, 0.5)
            starts = list(r.shape.parts) + [len(r.shape.points)]
            for a, b in zip(starts, starts[1:]):
                run = np.array([albers(*q) for q in r.shape.points[a:b] if box[0] < q[0] < box[2] and box[1] < q[1] < box[3]])
                if len(run) > 1:
                    runs.append((broad, strong, run, run.min(0), run.max(0)))
    lakes = []
    for name in ("ne_10m_lakes", "ne_10m_lakes_north_america"):
        for r in shapes(f"ne/{name}.zip", f"https://naciscdn.org/naturalearth/10m/physical/{name}.zip").iterShapes():
            starts = list(r.parts) + [len(r.points)]
            for a, b in zip(starts, starts[1:]):
                if all(box[0] < x < box[2] and box[1] < y < box[3] for x, y in r.points[a:b]):
                    edge = np.array([albers(*q) for q in r.points[a:b]])
                    # An island goes the other way round.
                    turned = np.sum(edge[:-1, 0] * edge[1:, 1] - edge[1:, 0] * edge[:-1, 1])
                    lakes.append((turned > 0, edge, edge.min(0), edge.max(0)))
    lakes.sort(key=lambda r: r[0])
    sun = np.array([-0.84, 0.42, -0.34]) / math.hypot(0.84, 0.42, 0.34)
    day = lambda s: 0.1 + 1.26 * s ** 1.2 / (1 + 0.4 * s ** 1.2)
    folder = HERE.parent / "media/near"
    folder.mkdir(exist_ok=True)
    pad, over = 40, 3
    # The scene's water, as a color that comes out as that under its light.
    water = np.array([70, 128, 162], float)
    made, weight = 0, 0
    for j in range(math.ceil((north - south) / WIDE_TILE)):
        for i in range(math.ceil((east - west) / WIDE_TILE)):
            x0, y0 = west + i * WIDE_TILE, north - j * WIDE_TILE
            if not any(x0 < x + REACH[0] and x0 + WIDE_TILE > x - REACH[0] and y0 - WIDE_TILE < y + REACH[2] and y0 > y - REACH[1] for x, y in plants):
                continue
            t = (np.arange(-pad, TILE_POINTS + pad) + 0.5) * step
            lon, lat = globe(*np.meshgrid(x0 + t, y0 - t))
            u, v = lon - box[0], box[3] - lat
            if u.min() < 0.05 or v.min() < 0.05 or u.max() > box[2] - box[0] - 0.05 or v.max() > box[3] - box[1] - 0.05:
                # Out at sea or far up in Canada.
                continue
            at = [v * 240 - 0.5, u * 240 - 0.5]
            away = nd.map_coordinates(sea, at, order=1, output="float32") > 5
            own = slice(pad, pad + TILE_POINTS)
            if away[own, own].mean() > 0.995:
                continue
            color = np.stack([nd.map_coordinates(seen[..., k], at, order=1, output="float32") for k in range(3)], -1)
            pond = nd.map_coordinates(ponds, at, order=1, output="float32") / 255
            away = nd.binary_dilation(away, iterations=3)
            if away.any():
                full = color[tuple(nd.distance_transform_edt(away | (pond > 0.3), return_distances=False, return_indices=True))]
                color = np.where(away[..., None], nd.gaussian_filter(full, (10, 10, 0)), color)
            h = nd.map_coordinates(high, [v * 120 - 0.5, u * 120 - 0.5], order=1)
            h = nd.gaussian_filter(h, 0.7)
            fine = h - nd.gaussian_filter(h, 11)
            dy, dx = np.gradient(fine, step * 1000)
            n = np.stack([-10 * dx, np.ones_like(dx), -10 * dy], -1)
            lit = day(np.maximum(n @ sun / np.linalg.norm(n, axis=-1), 0) / sun[1]) / day(1.0)
            lit = np.where(away, 1, np.clip(lit, 0.45, 1.5))
            # The scene lifts the dark colors by a power of 0.78, which this makes up for.
            linear = (color / 255) ** 2.2 * lit[..., None] ** 1.28
            color = 255 * np.clip(linear, 0, 1) ** (1 / 2.2)
            ink = pond
            hit = lambda low, top: low[0] < x0 + WIDE_TILE + 9 and top[0] > x0 - 9 and low[1] < y0 + 9 and top[1] > y0 - WIDE_TILE - 9
            put = lambda line: [((x - x0) / step * over + pad * over, (y0 - y) / step * over + pad * over) for x, y in line]
            for strong in (0, *sorted({r[1] for r in runs})):
                sheet = PIL.Image.new("L", (ink.shape[0] * over,) * 2)
                pen = PIL.ImageDraw.Draw(sheet)
                for island, edge, low, top in lakes if not strong else ():
                    if hit(low, top):
                        pen.polygon(put(edge), fill=0 if island else 255)
                for broad, s_, run, low, top in runs:
                    if s_ == strong and hit(low, top):
                        pen.line(put(run), fill=255, width=max(1, round(broad / step * over)), joint="curve")
                ink = np.maximum(ink, (strong or 1) * np.asarray(sheet.resize(ink.shape, PIL.Image.BOX), "float32") / 255)
            ink = np.clip(ink, 0, 1)[..., None] * 0.9
            color = color * (1 - ink) + water * ink
            path = folder / f"{i}-{j}.webp"
            PIL.Image.fromarray(color[own, own].round().astype("uint8")).save(path, quality=74, method=6)
            made, weight = made + 1, weight + path.stat().st_size
    print(made, "tiles", round(weight / 1e6, 2), "MB")


# The land and the sea round that map, km, so that it has no edge in sight. The pole lies just north of it.
AROUND = (-6400, -1900, 5200, 5400)


def around():
    """The country's surroundings, 7 km to a point, already lit as `country-land.ts` lights what is abroad. Far off and dark
    as they are, they need no relief of their own on the page."""
    west, south, east, north = AROUND
    cols, rows = 1600, round(1600 * (north - south) / (east - west))
    fine = 2
    x, y = np.meshgrid(west + (np.arange(cols * fine) + 0.5) / (cols * fine) * (east - west), north - (np.arange(rows * fine) + 0.5) / (rows * fine) * (north - south))
    lon, lat = globe(x, y)

    def read(a):
        """A picture of the whole earth where each cell falls, round the date line too."""
        tall, wide = a.shape[:2]
        u, v = (lon + 180) / 360 * wide - 0.5, np.clip((90 - lat) / 180 * tall - 0.5, 0, tall - 1.001)
        i, j = v.astype(int), np.floor(u).astype(int)
        f, g = v - i, u - j
        if a.ndim == 3:
            f, g = f[..., None], g[..., None]
        k = lambda n: a[n, j % wide] * (1 - g) + a[n, (j + 1) % wide] * g
        return k(i) * (1 - f) + k(i + 1) * f

    PIL.Image.MAX_IMAGE_PIXELS = 21600 * 10800
    high = read(tifffile.imread(fetch(
        "relief/earth.tif", "https://gis.ngdc.noaa.gov/arcgis/rest/services/DEM_mosaics/DEM_global_mosaic/ImageServer/exportImage",
        bbox="-180,-90,180,90", bboxSR=4326, imageSR=4326, size="3600,1800", format="tiff", pixelType="F32", adjustAspectRatio="false", interpolation="RSP_BilinearInterpolation", f="image")).astype(float))
    seen = read(np.asarray(PIL.Image.open(CACHE / "relief/blue-marble-2004-07.jpg").reduce(3).convert("RGB"), float))
    # As in `colors`: water has a color of its own, and land goes on under it.
    water = (seen[..., 2] >= seen[..., 1]) & (seen[..., 0] < 30)
    wet = nd.binary_dilation((high <= 0) | water, iterations=2)
    seen = seen[tuple(nd.distance_transform_edt(wet, return_distances=False, return_indices=True))]
    linear = lambda c: np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    shown = lambda c: np.where(c <= 0.0031308, c * 12.92, 1.055 * np.maximum(c, 0) ** (1 / 2.4) - 0.055)
    blend = lambda a, b, k: a + (b - a) * k[..., None]
    # From here on it is the shader of `country-land.ts`, in the same units: 10 km to a unit, land 25 times as high as it is.
    up = np.where(high > 0, 0.0025, 0.0025 * 0.35)
    cell = (east - west) / (cols * fine) * 0.1
    smooth = nd.gaussian_filter(high, 1.6)
    n = np.dstack((-np.gradient(smooth, axis=1) / cell * up * 1.2, np.ones_like(high), -np.gradient(smooth, axis=0) / cell * up * 1.2))
    n /= np.linalg.norm(n, axis=2, keepdims=True)
    light = np.array((-0.84, 0.42, -0.34)) / np.linalg.norm((-0.84, 0.42, -0.34))
    sun = np.maximum(n @ light, 0) / light[1]
    day = sun ** 1.2
    day = 0.1 + 1.26 * day / (1 + 0.4 * day)
    tint = linear(seen / 255) ** 0.78
    tint /= 1 + 1.1 * (tint @ (0.3, 0.6, 0.1))[..., None]
    lit = tint * (np.array((1.95, 1.10, 0.58)) * day[..., None] * 0.72 + np.array((0.30, 0.42, 0.74)) * (0.55 + 0.45 * n[..., 1:2])) * (0.36, 0.42, 0.52)
    lit = blend(lit, np.array((0.12, 0.23, 0.34)) * 0.75, nd.gaussian_filter((water & (high > 0)).astype(float), 1) * 0.85 * 0.35)
    deep = np.clip(-high / 4200, 0, 1)
    sea = blend(np.array((0.016, 0.062, 0.086)), np.array((0.004, 0.011, 0.024)), deep ** 0.42) * (0.55 + 0.62 * sun[..., None])
    land = nd.gaussian_filter((high > 0).astype(float), 0.8)
    sea = sea + np.array((0.03, 0.11, 0.14)) * nd.gaussian_filter(land, 2.4)[..., None]
    picture = PIL.Image.fromarray((shown(np.clip(blend(sea, lit, land), 0, 1)) * 255).round().astype("uint8"))
    for name, wide in (("country-around", cols), ("country-around-small", 900)):
        picture.resize((wide, round(wide * rows / cols)), PIL.Image.LANCZOS).save(HERE.parent / f"media/air/{name}.webp", quality=76, method=6)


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
    # The greenhouse gas program puts nine plants 2 to 25 km from where the aerial pictures show them. A plant that has
    # closed is in no other list here, and stays where the program has it.
    stands = {p["msha_id"]: p["stands"] for p in twin["plants"]}
    plants = []
    for f in fac:
        if f["facility_id"] in tons and f["state"] in group:
            at = stands.get(known[str(f["facility_id"])], f)
            x, y = albers(float(at["longitude"]), float(at["latitude"]))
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


# ---------------------------------------------------------------- The rails
RAILS = "https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_North_American_Rail_Network_Lines/FeatureServer/0/query"
# The Board names a part of Canada whole, so its largest city stands for it.
PROVINCES = {"Quebec": "Montréal", "Ontario": "Toronto", "Alberta": "Calgary", "British Columbia": "Vancouver"}


def yards():
    """Where concrete is mixed on the mainland, in hundredths of a degree: a place, then the step to each next one."""
    table = json.loads((REPO / "archive/twin/readymix.json").read_text())
    lat, lon, state = (table["columns"].index(k) for k in ("latitude", "longitude", "state"))
    at = [(round(float(p[lon]) * 100), round(float(p[lat]) * 100)) for p in table["places"] if p[lat] and p[state] not in ("AK", "HI", "PR")]
    # Up one strip and down the next, so that the steps stay short.
    at.sort(key=lambda p: (p[0] // 50, p[1] if p[0] // 50 % 2 else -p[1], p[0]))
    write("yards.json", dict(places=len(at), at=[v for a, b in zip([(0, 0), *at], at) for v in (b[0] - a[0], b[1] - a[1])]))


def rails():
    """
    The country's main lines, and the shortest way over them between the cities of every two regions that
    `archive/twin/rail.json` names together. No record says which way a train took. The Board's miles are the check.
    """
    table = json.loads((REPO / "archive/twin/rail.json").read_text())
    pieces, start = [], 0
    while True:
        page = json.loads(fetch(
            f"rails/main-{start:06d}.json", RAILS, where="NET='M'", outFields="FRAARCID,FRFRANODE,TOFRANODE,COUNTRY,STATEAB,RROWNER1,MILES", outSR=4326,
            geometryPrecision=4, maxAllowableOffset=0.004, orderByFields="FRAARCID", resultOffset=start, resultRecordCount=2000, f="json").read_text())["features"]
        pieces += page
        start += 2000
        if len(page) < 2000:
            break
    # Of several lines between the same two nodes the shortest is enough. A line that ends where it starts leads nowhere.
    best, spot = {}, {}
    for p in pieces:
        a, paths = p["attributes"], p.get("geometry", {}).get("paths")
        if not paths or a["FRFRANODE"] == a["TOFRANODE"]:
            continue
        line = [q for path in paths for q in path]
        u, v = a["FRFRANODE"], a["TOFRANODE"]
        spot.setdefault(u, line[0])
        spot.setdefault(v, line[-1])
        key = (min(u, v), max(u, v))
        if key not in best or a["MILES"] < best[key][0]:
            best[key] = (a["MILES"], line if u < v else line[::-1], a["COUNTRY"])
    names = sorted(spot)
    place = {name: i for i, name in enumerate(names)}
    ends = np.array([(place[u], place[v]) for u, v in best])
    miles = np.array([m for m, _, _ in best.values()])
    graph = scipy.sparse.coo_matrix((np.maximum(miles, 1e-6), ends.T), (len(names),) * 2).tocsr()
    _, part = scipy.sparse.csgraph.connected_components(graph, directed=False)
    whole = np.flatnonzero(part == np.bincount(part).argmax())
    flat_ = np.array([albers(*spot[n]) for n in names])
    tree = scipy.spatial.cKDTree(flat_[whole])

    # A region is called by its city, whose state comes first after the comma.
    towns = collections.defaultdict(list)
    for s in shapes("ne/ne_10m_populated_places.zip", "https://naciscdn.org/naturalearth/10m/cultural/ne_10m_populated_places.zip").iterShapeRecords():
        r = s.record
        if r["ADM0_A3"] in ("USA", "CAN"):
            towns[" ".join(r["NAME"].split())].append((r["POP_MAX"], r["ADM1NAME"], r["LONGITUDE"], r["LATITUDE"]))
    states = {s.record["STUSPS"]: s.record["NAME"] for s in shapes("states5m/states.zip", "https://www2.census.gov/geo/tiger/GENZ2023/shp/cb_2023_us_state_5m.zip").iterShapeRecords()}
    cities, hub = {}, {}
    for region in table["regions"]:
        name = region["name"]
        city, state = (PROVINCES[name], None) if name in PROVINCES else (re.split(r"[-,]", name)[0], states[re.search(r", ([A-Z]{2})", name)[1]])
        city = {"Washington": "Washington, D.C."}.get(city, city)
        found = [t for t in towns[city] if state in (None, t[1])]
        assert found, (name, city, state, towns[city])
        x, y = albers(*max(found)[2:])
        off, i = tree.query((x, y))
        assert off < 12, (name, off)
        hub[region["code"]] = whole[i]
        cities[region["code"]] = [round(x), round(y)]

    # The shortest ways, and which pieces they use.
    pairs = sorted({(m["from"], m["to"]) for m in table["moves"] if m["from"] != m["to"]})
    number = {tuple(sorted(e)): k for k, e in enumerate(ends.tolist())}
    starts = sorted({hub[a] for a, _ in pairs})
    far, before = scipy.sparse.csgraph.dijkstra(graph, directed=False, indices=starts, return_predecessors=True)
    row = {h: k for k, h in enumerate(starts)}
    ways, long = {}, {}
    for a, b in pairs:
        i, trail = hub[b], []
        while i != hub[a]:
            j = before[row[hub[a]], i]
            assert j >= 0, (a, b)
            trail.append((j, i))
            i = j
        ways[a, b] = trail[::-1]
        long[a, b] = far[row[hub[a]], hub[b]]
    used = {number[tuple(sorted(map(int, e)))] for trail in ways.values() for e in trail}

    # Pieces in a row become one line. A line ends where others meet, and where it starts or stops being used.
    touching = collections.defaultdict(list)
    ours = [k in used or (c == "US") for k, (_, _, c) in enumerate(best.values())]
    for k, (u, v) in enumerate(ends.tolist()):
        if ours[k]:
            touching[u].append(k)
            touching[v].append(k)
    lines_ = [line for _, line, _ in best.values()]
    first = [int(place[u]) for u, _ in best]
    hubs = set(hub.values())
    stops = lambda i: len(touching[i]) != 2 or i in hubs or (touching[i][0] in used) != (touching[i][1] in used)
    done, chains, where = set(), [], {}
    for begin in sorted(touching, key=lambda i: not stops(i)):
        for k in touching[begin]:
            if k in done:
                continue
            i, chain = begin, []
            while True:
                done.add(k)
                along = first[k] == i
                chain.append((k, along))
                i = int(ends[k][1] if ends[k][0] == i else ends[k][0])
                if stops(i) or i == begin:
                    break
                k = next(q for q in touching[i] if q != k)
                if k in done:
                    break
            for k_, along in chain:
                where[k_] = (len(chains), along)
            points = [q for k_, along in chain for q in (lines_[k_] if along else lines_[k_][::-1])]
            blind = min(len(touching[begin]), len(touching[i])) == 1
            chains.append(([albers(*q) for q in points], chain[0][0] in used, blind and sum(miles[k_] for k_, _ in chain) < 25))

    # The lines in use come first, so that a way can name them by number: from 1 up, and below 0 against the line's sense.
    # One that is a single point at this scale is left out: its neighbours meet there anyway.
    drawn = [(c, line) for c, chain in enumerate(chains) if chain[1] and len(line := flat(thin(chain[0], 0.8))) > 2]
    rank = {c: r for r, (c, _) in enumerate(drawn)}
    routes = {}
    for pair, trail in ways.items():
        out = []
        for j, i in trail:
            k = number[tuple(sorted((int(j), int(i))))]
            c, along = where[k]
            if c not in rank:
                continue
            sense = 1 if (first[k] == j) == along else -1
            if not out or out[-1] != sense * (rank[c] + 1):
                out.append(sense * (rank[c] + 1))
        routes[">".join(pair)] = out
    billed = {(m["from"], m["to"]): float(m["miles"]) for m in table["moves"] if m["miles"]}
    ratio = np.array([long[p] / billed[p] for p in pairs if billed.get(p, 0) > 100])
    print(f"{len(pieces)} pieces, {len(pairs)} ways; shortest way over billed miles: {np.percentile(ratio, [10, 50, 90]).round(2)}, worst {sorted((round(long[p] / billed[p], 2), p) for p in pairs if billed.get(p, 0) > 100)[::len(ratio) - 1]}")
    west, south, east, north = FRAME
    # Spurs would be a blur at this scale, and so would the second track beside a first.
    rest, seen = [], set()
    for points, busy, spur in chains:
        line = flat(thin(points, 2.5))
        ends_ = tuple(sorted((tuple(round(v / 3) for v in points[0]), tuple(round(v / 3) for v in points[-1]))))
        if busy or spur or len(line) < 4 or (ends_, len(line)) in seen or not all(west < x < east and south < y < north for x, y in points):
            continue
        seen.add((ends_, len(line)))
        rest.append(line)
    write("rails.json", dict(cities=cities, used=[line for _, line in drawn], rest=rest, routes=routes))


# ---------------------------------------------------------------- Rivers and tracks between plants and terminals
WATERWAYS = "https://services7.arcgis.com/n1YM8pTrFmm7L4hs/ArcGIS/rest/services/Waterway_Networks/FeatureServer/1/query"


def tool(name):
    """One of the project's own programs, which measured what is drawn here."""
    spec = importlib.util.spec_from_file_location(name, REPO / f"tools/twin/{name}.py")
    sys.modules[name] = module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def web_of(links, starts, ends, table):
    """
    The part of a network that the shortest ways from `starts` to `ends` run over: `links` is {(node, node): (miles, line)},
    and `starts` and `ends` list the nodes where each place stands. `table` has the kilometres that `twin route` counts
    with, by start and end, and every way must be as long as it says.
    """
    names = sorted({n for pair in links for n in pair})
    place = {n: i for i, n in enumerate(names)}
    ends_of = np.array([(place[a], place[b]) for a, b in links])
    miles = np.array([m for m, _ in links.values()])
    graph = scipy.sparse.coo_matrix((np.maximum(miles, 1e-9), ends_of.T), (len(names),) * 2).tocsr()
    number = {(place[a], place[b]): k for k, (a, b) in enumerate(links)}
    used, apart = set(), []
    for i, own in enumerate(starts):
        if not own:
            continue
        far, before = scipy.sparse.csgraph.dijkstra(graph, directed=False, indices=place[own[0]], return_predecessors=True)
        seen = {place[own[0]]}
        for j, stops in enumerate(ends):
            # A port's own dock can be a terminal too, and nothing runs from it to itself.
            if not stops or own[0] in stops or table[i].get(j) is None:
                continue
            at = min((place[n] for n in stops), key=lambda n: far[n])
            apart.append(abs(far[at] * 1.609344 - table[i][j]))
            while at not in seen:
                seen.add(at)
                was = before[at]
                used.add(number.get((was, at), number.get((at, was))))
                at = was
    assert max(apart) <= 1.1, sorted(apart)[-9:]
    print(f"{len(apart)} ways as long as the table says, at most {max(apart):.2f} km apart; {len(used)} of {len(links)} links")

    # Links in a row become one line, up to a place or to where lines meet.
    touching = collections.defaultdict(list)
    for k in sorted(used):
        for n in ends_of[k].tolist():
            touching[n].append(k)
    held = {place[n] for own in [*starts, *ends] for n in own if n in place}
    stops = lambda n: len(touching[n]) != 2 or n in held
    lines, keys, done = [line for _, line in links.values()], {}, set()
    key = lambda n: keys.setdefault(n, len(keys))
    chains = []
    for begin in sorted(touching, key=lambda n: not stops(n)):
        for k in touching[begin]:
            if k in done:
                continue
            n, points, long = begin, [], 0
            while True:
                done.add(k)
                a, b = ends_of[k].tolist()
                points += lines[k] if a == n else lines[k][::-1]
                long += miles[k]
                n = b if a == n else a
                if stops(n) or n == begin:
                    break
                k = next(q for q in touching[n] if q != k)
            chains.append([key(begin), key(n), round(long * 1.609344, 2), *flat(thin(points, 1.2))])
    return dict(lines=chains, stand=[[key(place[n]) for n in own if place.get(n) in touching] for own in [*starts, *ends]])


def cut(line, share):
    """A line in two, after a share of its length."""
    gone = np.cumsum([0, *(math.dist(a, b) for a, b in zip(line, line[1:]))])
    i = min(len(line) - 2, int(np.searchsorted(gone, share * gone[-1], "right")) - 1)
    f = (share * gone[-1] - gone[i]) / (gone[i + 1] - gone[i] or 1)
    middle = tuple(a + (b - a) * f for a, b in zip(line[i], line[i + 1]))
    return [*line[: i + 1], middle], [middle, *line[i + 1 :]]


def ways():
    """
    The rivers and tracks that cement can take from a plant or port to a terminal, as `twin route` measured them: the same
    archived networks, joined to the places in the same way by the tool that measured them (tools/twin/route_net.py).
    """
    net = tool("route_net")
    table = json.loads((REPO / "archive/twin/route.json").read_text())
    docks = {d[0]: d for d in net.cement_docks()}
    ours, (stops, _) = net.origins(), net.terminals([d for d in docks.values() if not d[-1]])
    assert [o[0] for o in ours] == [o["id"] for o in table["origins"]] and [t[0] for t in stops] == [t["id"] for t in table["terminals"]]
    places = [(o[0], o[4]) for o in ours] + [(t[0], net.ht.on_earth(t[3], t[4])) for t in stops]
    spots = {p["msha_id"]: (float(p["longitude"]), float(p["latitude"])) for p in json.loads((REPO / "archive/twin/plants.json").read_text())["plants"]}

    def over(at):
        """Longitude and latitude of a point given in metres from the earth's centre."""
        x, y, z = at
        return math.degrees(math.atan2(y, x)), math.degrees(math.atan2(z, math.hypot(x, y) * (1 - 0.00669437999014)))

    # Rivers: a dock stands on its link at its own river mile, or at the nearest node, and the link is cut there.
    shapes_ = {}
    for start in range(0, 10000, 2000):
        page = json.loads(fetch(f"water/ways-{start:05d}.json", WATERWAYS, where="GEO_CLASS='I'", outFields="LINKNUM", outSR=4326, geometryPrecision=5,
                                orderByFields="OBJECTID", resultOffset=start, resultRecordCount=2000, f="json").read_text())["features"]
        shapes_ |= {str(p["attributes"]["LINKNUM"]): [tuple(q) for path in p["geometry"]["paths"] for q in path] for p in page if p.get("geometry", {}).get("paths")}
        if len(page) < 2000:
            break
    inland = [r for r in net.rows("water_lines") if r["LENGTH"] and r["GEO_CLASS"] == "I" and r["FUNC_CLASS"] in ("S", "B")]
    joints = collections.defaultdict(list)
    for r in inland:
        joints[r["ANODE"]].append((r["BNODE"], 0))
        joints[r["BNODE"]].append((r["ANODE"], 0))
    joined = net.largest_part(joints)
    where = {r["NODENUM"]: (float(r["x"]), float(r["y"])) for r in net.rows("water_nodes") if r["y"]}
    earth = {n: net.ht.on_earth(lat, lon) for n, (lon, lat) in where.items()}
    near = net.Nearest([(n, earth[n]) for n in joined if n in earth])
    cuts, stand = collections.defaultdict(list), {}
    for name, d in docks.items():
        here, best = net.ht.on_earth(d[4], d[5]), None
        for r in inland if d[7] else ():
            if r["WATERWAY"].strip() != d[6].strip() or not r["AMILE"] or not r["BMILE"] or float(r["AMILE"]) == float(r["BMILE"]) or r["ANODE"] not in joined:
                continue
            a, b, mile = float(r["AMILE"]), float(r["BMILE"]), float(d[7])
            if not min(a, b) <= mile <= max(a, b):
                continue
            off = min(net.km(here, earth[n]) for n in (r["ANODE"], r["BNODE"]))
            if off <= float(r["LENGTH"]) * net.MILE + 10 and (best is None or (off, r["LINKNUM"]) < best[:2]):
                best = off, r["LINKNUM"], (mile - a) / (b - a)
        if best:
            cuts[best[1]].append((best[2], name))
            stand[name] = f"dock {name}"
        elif (found := near(here)) and found[1] <= 12:
            # The table counts the way to the node too, so the dock gets a link of that length.
            stand[name] = f"dock {name}"
            cuts[None].append((name, found))
    # A few nodes are missing from the list of nodes. Such a one is at the far end of a line that starts at a known one.
    while lost := [r for r in inland if (r["ANODE"] in where) != (r["BNODE"] in where) and r["LINKNUM"] in shapes_]:
        for r in lost:
            known, other = (r["ANODE"], r["BNODE"]) if r["ANODE"] in where else (r["BNODE"], r["ANODE"])
            line = shapes_[r["LINKNUM"]]
            where.setdefault(other, max(line[0], line[-1], key=lambda q: math.dist(q, where[known])))
    inland = [r for r in inland if r["ANODE"] in where and r["BNODE"] in where]
    links = {}

    def add(a, b, miles, line):
        pair = (a, b) if a < b else (b, a)
        if a != b and (pair not in links or miles < links[pair][0]):
            links[pair] = (miles, line if a < b else line[::-1])

    for r in inland:
        a, b, miles, line = r["ANODE"], r["BNODE"], float(r["LENGTH"]), shapes_.get(r["LINKNUM"])
        line = line or [where[a], where[b]]
        if math.dist(line[0], where[a]) > math.dist(line[-1], where[a]):
            line = line[::-1]
        line, gone, start = [albers(*q) for q in line], 0, a
        for share, name in sorted(cuts[r["LINKNUM"]]):
            first, line = cut(line, min(1, max(0, (share - gone) / (1 - gone or 1))))
            add(start, stand[name], (share - gone) * miles, first)
            start, gone = stand[name], share
        add(start, b, (1 - gone) * miles, line)
    for name, (node, far) in cuts[None]:
        add(stand[name], node, far / net.MILE, [albers(float(docks[name][5]), float(docks[name][4])), albers(*where[node])])
    by_river = [{t: km for i, t, km, river in table["water"] if river and i == k} for k in range(len(ours))]
    rivers = web_of(links, [[stand[o["dock"]]] if o["dock"] in stand else [] for o in table["origins"]],
                    [[stand[d] for d in t["docks"] if d in stand] for t in table["terminals"]], by_river)

    # Tracks: every line in service, and each place at the nearest node of them.
    links, joints = {}, collections.defaultdict(list)
    spot = {r["FRANODEID"]: (float(r["x"]), float(r["y"])) for r in net.rows("rail_nodes")}
    for r in net.rows("rail_lines"):
        if r["NET"] in net.IN_SERVICE and r["COUNTRY"] in ("US", "CA") and r["MILES"]:
            a, b, miles = r["FRFRANODE"], r["TOFRANODE"], float(r["MILES"])
            joints[a].append((b, miles))
            joints[b].append((a, miles))
            pair = (a, b) if a < b else (b, a)
            if a != b and (pair not in links or miles < links[pair][0]):
                links[pair] = (miles, [albers(*spot[pair[0]]), albers(*spot[pair[1]])])
    joined = net.largest_part(joints)
    links = {pair: link for pair, link in links.items() if pair[0] in joined}
    track = net.Nearest([(n, net.ht.on_earth(lat, lon)) for n, (lon, lat) in spot.items() if n in joined])
    node = []
    for name, at in places:
        found = track(at)
        node.append([found[0]] if found and (found[1] <= net.TRACK_KM or name in net.OWN_TRACK or name.startswith("port:")) else [])
    tracks = web_of(links, node[: len(ours)], node[len(ours) :], [{t: km for t, km in enumerate(row) if km is not None} for row in table["rail"]])
    spots_ = [spots.get(name) or over(at) for name, at in places]
    write("ways.json", dict(ids=[name for name, _ in places], at=[round(v) for p in spots_ for v in albers(*p)], rivers=rivers, tracks=tracks))


# ---------------------------------------------------------------- The forecast tape
MONTHS ="January February March April May June July August September October November December".split()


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
    # What the ground looks like. The mile round each plant is in `rounds`, and only sent when somebody goes there.
    air = HERE.parent / "media/air"
    air.mkdir(parents=True, exist_ok=True)
    whole = aerial("air/san-antonio.png", box, 3072, round(3072 * (y1 - y0) / (x1 - x0)))
    whole.save(air / "san-antonio.webp", quality=58, method=6)
    whole.resize((1536, whole.height // 2), PIL.Image.LANCZOS).save(air / "san-antonio-small.webp", quality=58, method=6)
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


# ---------------------------------------------------------------- Round the plants of San Antonio
# What the points of the laser survey of 2017 are.
GROUND, LEAVES, ROOF, DECK = 2, (3, 4, 5), 6, 13
STRUCTURES = "https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/USA_Structures_View/FeatureServer/0/query"


def utm14(e, n):
    """Longitude and latitude of a place in zone 14 of the UTM grid (Snyder, Map Projections, USGS Professional Paper 1395, page 63)."""
    a, f, k = 6378137, 1 / 298.257222101, 0.9996
    e2 = f * (2 - f)
    ep, r = e2 / (1 - e2), math.sqrt(1 - e2)
    e1 = (1 - r) / (1 + r)
    m = n / k / (a * (1 - e2 / 4 - 3 * e2**2 / 64 - 5 * e2**3 / 256))
    p = m + (3 * e1 / 2 - 27 * e1**3 / 32) * np.sin(2 * m) + (21 * e1**2 / 16 - 55 * e1**4 / 32) * np.sin(4 * m) + 151 * e1**3 / 96 * np.sin(6 * m)
    c, t, w = ep * np.cos(p) ** 2, np.tan(p) ** 2, 1 - e2 * np.sin(p) ** 2
    d = (e - 500_000) / (a / np.sqrt(w) * k)
    lat = p - np.tan(p) * w / (1 - e2) * (d**2 / 2 - (5 + 3 * t + 10 * c - 4 * c**2 - 9 * ep) * d**4 / 24 + (61 + 90 * t + 298 * c + 45 * t**2 - 252 * ep - 3 * c**2) * d**6 / 720)
    lon = (d - (1 + 2 * t + c) * d**3 / 6 + (5 - 2 * c + 28 * t - 3 * c**2 + 8 * ep + 24 * t**2) * d**5 / 120) / np.cos(p)
    return np.degrees(lon) - 99, np.degrees(lat)


def harvey():
    """
    The survey flown after Hurricane Harvey, for the one plant that lies outside the other. It tells ground, water and
    bridges apart and not leaves from roofs, so what stands on the ground counts as both: outlines and the colour of the
    ground from the air say which it is.
    """
    name = "TX_Hurricane_2018_D18_SUPPLEMENTAL_DRRA"
    for tile in ("280490", "280505", "295490", "295505"):
        file = f"USGS_LPC_{name}_14RNT{tile}.laz"
        a = laspy.read(fetch(f"lidar-sa/{name}/{file}", f"https://rockyweb.usgs.gov/vdelivery/Datasets/Staged/Elevation/LPC/Projects/{name}/TX_Hurricane_B2_2018/LAZ/{file}"))
        z, kind = np.asarray(a.z), np.asarray(a.classification)
        for part, to in ((kind == GROUND, GROUND), (kind == 1, LEAVES[2]), (kind == 1, ROOF), (kind == 17, DECK)):
            yield *utm14(np.asarray(a.x)[part], np.asarray(a.y)[part]), z[part], np.full(part.sum(), to)


def surveyed(place, points):
    """Each square metre round a plant, from the south-west: its ground, and its highest leaves, roof and bridge over that."""
    n = 2 * ROUND_PLANT
    low, tops = np.full(n * n, np.inf), {k: np.full(n * n, -np.inf) for k in ("leaves", "roof", "deck")}
    for lon, lat, z, kind in points:
        x, y = place(lon, lat)
        ok = (x >= 0) & (x < n) & (y >= 0) & (y < n)
        cell, z, kind = y[ok].astype(int) * n + x[ok].astype(int), z[ok], kind[ok]
        np.minimum.at(low, cell[kind == GROUND], z[kind == GROUND])
        for name, own in (("leaves", np.isin(kind, LEAVES)), ("roof", kind == ROOF), ("deck", kind == DECK)):
            np.maximum.at(tops[name], cell[own], z[own])
    low = low.reshape(n, n)
    # Under roofs there is no ground to see: it goes on from the nearest that there is.
    near = nd.distance_transform_edt(np.isinf(low), return_distances=False, return_indices=True)
    low = nd.gaussian_filter(nd.median_filter(low[tuple(near)], 5), 2)
    return low, {k: np.where(np.isinf(v.reshape(n, n)), 0, v.reshape(n, n) - low) for k, v in tops.items()}


def within_ring(outline, n):
    """The square metres whose middles lie in an outline: their rows and columns."""
    xs, ys = zip(*outline)
    i0, i1, j0, j1 = max(0, int(min(xs))), min(n, int(max(xs)) + 1), max(0, int(min(ys))), min(n, int(max(ys)) + 1)
    x, y = np.meshgrid(np.arange(i0, i1) + 0.5, np.arange(j0, j1) + 0.5)
    hit = np.zeros(x.shape, bool)
    for (ax, ay), (bx, by) in zip(outline, outline[1:] + outline[:1]):
        if ay != by:
            hit ^= ((ay > y) != (by > y)) & (x < (bx - ax) * (y - ay) / (by - ay) + ax)
    return np.nonzero(hit)[0] + j0, np.nonzero(hit)[1] + i0


def roof_form(x, y, h, box):
    """
    Which roof fits the measured heights best on a rectangle: its kind, and the height of its eaves and its ridge. The kinds are
    0 flat, 1 a gable with its ridge along the first side, 2 along the second, 3 a hip, and 4 to 7 one slope that rises along
    the first side, against it, along the second, against it.
    """
    (cx, cy), w, d, turn = box
    c, s = math.cos(turn), math.sin(turn)
    u, v = ((x - cx) * c + (y - cy) * s) / (w / 2), ((y - cy) * c - (x - cx) * s) / (d / 2)
    a, b = (w, d) if w >= d else (d, w)
    along, across = (u, v) if w >= d else (v, u)
    share = {1: 1 - abs(v), 2: 1 - abs(u), 3: np.minimum(1 - abs(across), (1 - abs(along)) * a / b), 4: (u + 1) / 2, 6: (v + 1) / 2}
    best, all_ = None, float(((h - h.mean()) ** 2).sum()) or 1
    for kind, k in share.items():
        k = np.clip(k, 0, 1)
        if k.std() < 0.05:
            continue
        rise, foot = np.polyfit(k, h, 1)
        left = float(((h - foot - rise * k) ** 2).sum()) / all_
        if rise < 0 and kind >= 4:
            kind, foot, rise = kind + 1, foot + rise, -rise
        if best is None or left < best[0]:
            best = left, kind, float(foot), float(foot + rise)
    # Steeper than this it is a tree over the house, and flatter than this a flat roof with a fall.
    run = {1: d / 2, 2: w / 2, 3: b / 2}.get(best[1], w if best[1] in (4, 5) else d) if best else 1
    if best and best[0] < 0.55 and best[2] > 1.8 and 0.09 < (best[3] - best[2]) / run < 1.1 and best[3] - best[2] > 0.5:
        return best[1:]
    flat_ = float(np.median(h))
    return 0, flat_, flat_


def crowns(leaves, green, taken):
    """
    Every tree that stood there in 2017 and is green on the photograph: where its middle is, its height, and how wide its
    crown is. Each square metre of leaves goes to the top that it leads up to.
    """
    high = np.where(taken, 0, leaves)
    soft = nd.gaussian_filter(high, 1.0)
    wood = (high > 2.2) & (soft > 1.6)
    wood &= nd.uniform_filter(green.astype(float), 5) > 0.3
    wood = nd.binary_opening(wood, iterations=1)
    tops = np.zeros(wood.shape, bool)
    # The wider a crown the higher it is, so a high top must be the highest of a wider round.
    for least, most, size in ((0, 6, 5), (6, 10, 7), (10, 99, 9)):
        tops |= (soft == nd.maximum_filter(soft, size=size)) & (soft >= least) & (soft < most)
    marks, n = nd.label(tops & wood, np.ones((3, 3)))
    near = nd.distance_transform_edt(marks == 0, return_distances=False, return_indices=True)
    own = np.where(wood, marks[tuple(near)], 0)
    numbers = np.arange(1, n + 1)
    area, tall = np.bincount(own.ravel(), minlength=n + 1)[1:], nd.maximum(high, own, numbers)
    ys, xs = np.array(nd.center_of_mass(own > 0, own, numbers)).T
    wide = np.sqrt(area / math.pi)
    ok = (area >= 4) & (tall > 2.4)
    return [(float(x) + 0.5, float(y) + 0.5, float(h), float(w)) for x, y, h, w in zip(xs[ok], ys[ok], tall[ok], wide[ok])]


def decks(deck, low, floor):
    """Bridges and raised freeways: the outlines of their decks and holes, m, each corner with its height over the floor of the map."""
    there = nd.binary_opening(nd.binary_closing(nd.binary_dilation(deck > 1), iterations=3), iterations=2)
    marks, n = nd.label(there)
    for i, area in enumerate(np.bincount(marks.ravel())[1:], 1):
        if area < 250:
            there[marks == i] = False
    if not there.any():
        return []
    nearest = lambda known: tuple(nd.distance_transform_edt(~known, return_distances=False, return_indices=True))
    road = (deck + low)[nearest(deck > 1)]
    # Columns, signs and what drives under it are counted to the bridge as well. The road is what most of it lies level with.
    sound = (deck > 1) & (np.abs(road - nd.percentile_filter(road, 60, 31)) < 1.8)
    high = nd.gaussian_filter(nd.percentile_filter(road[nearest(sound)], 50, 9), 4) - floor
    soft = nd.gaussian_filter(np.pad(there, 1).astype(float), 1.5)
    out = []
    for points, starts in zip(*contourpy.contour_generator(z=soft, fill_type="OuterOffset").filled(0.5, 9)):
        rings = []
        for a, b in zip(starts, starts[1:]):
            line = ring([(float(x) - 0.5, float(y) - 0.5) for x, y in points[a:b]], 0.7)
            corners = []
            # Long sides get corners between, so that they rise and fall with the road.
            for (x0, y0), (x1, y1) in zip(line, line[1:]):
                k = math.ceil(math.dist((x0, y0), (x1, y1)) / 25)
                corners += [(x0 + (x1 - x0) * j / k, y0 + (y1 - y0) * j / k) for j in range(k)]
            if len(corners) > 3:
                at = lambda v: min(len(high) - 1, max(0, int(v)))
                rings.append([(x, y, float(high[at(y), at(x)])) for x, y in corners])
        out.append(rings)
    return out


# What a building is used for, by FEMA's record: what its front looks like goes by it. Sixteen times this is added to its kind.
USES = {"Residential": 1, "Education": 2, "Assembly": 2, "Government": 2, "Commercial": 3}


def measured(name, box, place, points, only_seen=False, apart=lambda x, y: False):
    """
    The half mile round a place as it was measured from the air, into `round-NAME.json`: ground, buildings, raised roads and
    trees. `apart` tells which places another record has.
    """
    n = 2 * ROUND_PLANT
    # Quarters of a metre in the plan, tenths in height.
    fine = lambda v: round(v * 4)
    low, over = surveyed(place, points)
    floor = float(low.min())

    # Buildings: the outlines from FEMA and Oak Ridge, the heights and the form of the roofs from the survey.
    found = json.loads(fetch(
        f"structures/round-{name}.json", STRUCTURES, where="1=1", geometry=",".join(f"{v:.6f}" for v in box), geometryType="esriGeometryEnvelope", inSR=4326, outSR=4326,
        spatialRel="esriSpatialRelIntersects", outFields="HEIGHT,SQMETERS,OCC_CLS", returnGeometry="true", geometryPrecision=7, f="json", resultRecordCount=2000).read_text())
    assert not found.get("exceededTransferLimit") and "error" not in found
    built, bare, taken = [], [], np.zeros((n, n), bool)
    for f in found["features"]:
        outline = [place(*p) for p in max(f["geometry"]["rings"], key=len)][:-1]
        area = abs(sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(outline, outline[1:] + outline[:1]))) / 2
        if area < 12 or not all(0 < x < n and 0 < y < n for x, y in outline) or apart(*outline[0]):
            continue
        rows, cols = within_ring(outline, n)
        taken[rows, cols] = True
        h = over["roof"][rows, cols]
        seen = h > 1.8
        said, use = f["attributes"]["HEIGHT"] or 0, USES.get(f["attributes"]["OCC_CLS"], 0)
        # Without points of a roof it was built after the survey. Then FEMA's own height counts, if it has one.
        if seen.sum() < max(4, 0.3 * len(h)):
            if not only_seen:
                bare.append((outline, area, said, use))
            continue
        rect = slab(outline)
        tall = float(np.median(h[seen]))
        form = roof_form(cols[seen] + 0.5, rows[seen] + 0.5, h[seen], rect) if area > 0.74 * rect[1] * rect[2] and max(rect[1:3]) < 70 else (0, tall, tall)
        built.append((outline, rect, area, form, use))
    # The rest are as high as the measured ones of their size nearest to them.
    guessed = 0
    for outline, area, said, use in bare:
        if not said:
            alike = sorted((b for b in built if 0.5 < b[2] / area < 2), key=lambda b: math.dist(b[0][0], outline[0]))[:5]
            said, guessed = float(np.median([b[3][1] for b in alike])) if alike else 4, guessed + 1
        built.append((outline, slab(outline), area, (0, said, said), use))
    built.sort(key=lambda b: (b[1][0][1] // 100, b[1][0][0] * (-1) ** (b[1][0][1] // 100)))
    blocks, last, kinds = [], (0, 0), collections.Counter()
    for outline, ((cx, cy), w, d, turn), area, (kind, eave, ridge), use in built:
        kinds[kind] += 1
        if kind:
            x, y = fine(cx), fine(cy)
            blocks += [kind + 16 * use, signed(x - last[0]), signed(y - last[1]), fine(w), fine(d), round(turn / math.pi * 256) % 256, round(eave * 10), round((ridge - eave) * 10)]
            last = x, y
            continue
        corners = [(fine(x), fine(y)) for x, y in ring(outline + outline[:1], 0.5)[:-1]]
        blocks += [16 * use, len(corners), round(eave * 10)]
        for x, y in corners:
            blocks += [signed(x - last[0]), signed(y - last[1])]
            last = x, y

    # Leaves on the photograph: more light in the near infrared than in the red.
    air = tifffile.imread(fetch(
        f"air/bands-{name}.tif", "https://imagery.nationalmap.gov/arcgis/rest/services/USGSNAIPImagery/ImageServer/exportImage",
        bbox=",".join(f"{v:.6f}" for v in box), bboxSR=4326, imageSR=4326, size="2048,2048", format="tiff", bandIds="0,1,2,3", adjustAspectRatio="false", f="image")).astype(float)
    green = (air[..., 3] - air[..., 0]) / np.maximum(1, air[..., 3] + air[..., 0])
    green = nd.zoom(green[::-1], n / 2048, order=1) > 0.06
    trees = crowns(over["leaves"], green, nd.binary_dilation(taken) | (over["deck"] > 1))
    trees = sorted((t for t in trees if not apart(*t[:2])), key=lambda t: (t[1] // 40, t[0] * (-1) ** (t[1] // 40)))
    woods, last = [], (0, 0)
    for x, y, h, w in trees:
        x, y = round(x * 2), round(y * 2)
        woods += [signed(x - last[0]), signed(y - last[1]), round(h * 4), round(w * 8)]
        last = x, y

    roads, last = [], (0, 0, 0)
    deck = over["deck"].copy()
    for y, x in zip(*np.nonzero(deck > 1)):
        if apart(x + 0.5, y + 0.5):
            deck[y, x] = 0
    spans = decks(deck, low, floor)
    for rings in spans:
        roads.append(len(rings))
        for r in rings:
            roads.append(len(r))
            for corner in r:
                at = fine(corner[0]), fine(corner[1]), round(corner[2] * 10)
                roads += [signed(a - b) for a, b in zip(at, last)]
                last = at
    text = lambda numbers: base64.b64encode(small(numbers)).decode()
    # Ten metres to a cell of the ground, from the north-west corner.
    ground_ = low.reshape(n // 10, 10, n // 10, 10).mean(axis=(1, 3))[::-1] - floor
    print(name, len(built), "buildings", dict(kinds), "of them", len(bare), "not in the survey and", guessed, "without a height;", len(trees), "trees;", len(spans), "bridges; ground", round(float(ground_.max()), 1), "m")
    write(f"round-{name}.json", dict(high=steps(ground_ * 10), buildings=text(blocks), trees=text(woods), decks=text(roads)))
    return air, built, trees, spans


def dense(place, points, reach):
    """Every point of a survey over the ground that lies within `reach` of a plant: x, y, height over the sea, whether it is taken for a building's; and the ground to the metre."""
    n = 2 * ROUND_PLANT
    low, kept = np.full(n * n, np.inf), []
    for lon, lat, z, kind in points:
        x, y = place(lon, lat)
        ok = (abs(x - ROUND_PLANT) < reach) & (abs(y - ROUND_PLANT) < reach)
        ground = ok & (kind == GROUND)
        np.minimum.at(low, y[ground].astype(int) * n + x[ground].astype(int), z[ground])
        # Some of what stands on a roof is of no kind, and some has been taken for leaves.
        over = ok & np.isin(kind, (1, *LEAVES, ROOF))
        kept.append(np.stack([x[over], y[over], z[over], kind[over] == ROOF]))
    low = low.reshape(n, n)
    low = nd.gaussian_filter(nd.median_filter(low[tuple(nd.distance_transform_edt(np.isinf(low), return_distances=False, return_indices=True))], 5), 1.5)
    x, y, z, hard = np.concatenate(kept, 1)
    over = z > low[y.astype(int), x.astype(int)] + 1.5
    return x[over], y[over], z[over], hard[over] > 0, low


def rounds():
    """The half mile round each plant of San Antonio as it was measured from the air: ground, buildings, raised roads and trees."""
    table = json.loads((REPO / "archive/twin/ground.json").read_text())
    sys.path.insert(0, str(REPO / "tools/twin"))
    sys.dont_write_bytecode = True
    import ground_table as gt

    metres = gt.flat()
    east, north = metres(gt.MIDDLE[0], gt.MIDDLE[1] + 1)[0], metres(gt.MIDDLE[0] + 1, gt.MIDDLE[1])[1]
    n = 2 * ROUND_PLANT
    _, links = streets_of(json.loads((HERE / "san-antonio.json").read_text()))
    for i, (px, py) in enumerate(p["at"] for p in table["plants"]):
        # PLANTS=5,6 does no more than those.
        if str(i) not in os.environ.get("PLANTS", "0,1,2,3,4,5,6").split(","):
            continue
        box = [gt.MIDDLE[1] + (px - ROUND_PLANT) / east, gt.MIDDLE[0] + (py - ROUND_PLANT) / north, gt.MIDDLE[1] + (px + ROUND_PLANT) / east, gt.MIDDLE[0] + (py + ROUND_PLANT) / north]
        place = lambda lon, lat: ((lon - box[0]) * east, (lat - box[1]) * north)
        survey = "USGS_LPC_TX_Central_B2_2017_LAS_2019"
        air, built, trees, spans = measured(i, box, place, harvey() if i == 5 else cloud(f"lidar-sa/{survey}", survey, box, (0, 9)))
        # For looking at: python data/make.py CACHE rounds LOOK
        if LOOK:
            shown = PIL.Image.fromarray(air[..., :3].clip(0, 255).astype(np.uint8))
            draw, k = PIL.ImageDraw.Draw(shown), 2048 / n
            at = lambda x, y: (x * k, (n - y) * k)
            for outline, ((cx, cy), w, d, turn), _, (kind, *_h), _u in built:
                draw.polygon([at(*q) for q in outline], outline=["#ffffff", "#ff3b30", "#ff9f0a", "#ffd60a", "#64d2ff", "#64d2ff", "#0a84ff", "#0a84ff"][kind])
            for x, y, h, w in trees:
                (a, b), r = at(x, y), w * k
                draw.ellipse([a - r, b - r, a + r, b + r], outline="#30ff70")
            for rings in spans:
                for r in rings:
                    draw.polygon([at(*q[:2]) for q in r], outline="#ff2fd0")
            shown.save(pathlib.Path(LOOK) / f"round-{i}.png")
        # Steps of the large roofs and what stands on them, from all of the survey's points. The one after Harvey has too few.
        if i != 5:
            tops.add(i, dense(place, cloud(f"lidar-sa/{survey}", survey, [gt.MIDDLE[1] + (px - 560) / east, gt.MIDDLE[0] + (py - 560) / north, gt.MIDDLE[1] + (px + 560) / east, gt.MIDDLE[0] + (py + 560) / north], (0, 12)), 560))
        # The photograph as sharp as it was taken, 60 cm to a point, and the cars that it shows.
        parked.add(i, aerial(f"air/fine-{i}.png", box, 2667, 2667), [(kind, line + [ROUND_PLANT - px, ROUND_PLANT - py]) for _, _, kind, line, _ in links], LOOK)
        # What is lower than the survey's least tree shows in the photograph only.
        bushes.add(i, LOOK)


# A tile of San Antonio's middle ground, m, its points, and how many of them a picture from the server holds each way.
GROUND_TILE, GROUND_POINTS, AT_ONCE = 3072, 512, 7


def grounds():
    """
    San Antonio from the air at 6 m to a point, more than four times as fine as the picture of the whole map, in tiles for
    every square kilometre that `drives` has made a file for. They go to `media/grounds`.
    """
    table = json.loads((REPO / "archive/twin/ground.json").read_text())
    assert len(table["plants"]) == 7
    sys.path.insert(0, str(REPO / "tools/twin"))
    sys.dont_write_bytecode = True
    import ground_table as gt

    metres = gt.flat()
    east, north = metres(gt.MIDDLE[0], gt.MIDDLE[1] + 1)[0], metres(gt.MIDDLE[0] + 1, gt.MIDDLE[1])[1]
    x0, y0, x1, y1 = LAND
    # The squares count from the south-west, the tiles from the north-west.
    wanted = set()
    for f in (HERE.parent / "media/streets").glob("*-*.bin"):
        i, j = map(int, f.stem.split("-"))
        for a in (i * 1000, i * 1000 + 999):
            for b in (y1 - y0 - j * 1000 - 1, y1 - y0 - j * 1000 - 1000):
                wanted.add((a // GROUND_TILE, b // GROUND_TILE))
    folder = HERE.parent / "media/grounds"
    folder.mkdir(exist_ok=True)
    side = GROUND_TILE * AT_ONCE
    weight = 0
    for q in sorted({(i // AT_ONCE, j // AT_ONCE) for i, j in wanted}):
        west, top = x0 + q[0] * side, y1 - q[1] * side
        box = [gt.MIDDLE[1] + west / east, gt.MIDDLE[0] + (top - side) / north, gt.MIDDLE[1] + (west + side) / east, gt.MIDDLE[0] + top / north]
        size = GROUND_POINTS * AT_ONCE
        path = fetch(
            f"air/grounds-{q[0]}-{q[1]}.jpg", "https://imagery.nationalmap.gov/arcgis/rest/services/USGSNAIPImagery/ImageServer/exportImage",
            bbox=",".join(f"{v:.6f}" for v in box), bboxSR=4326, imageSR=4326, size=f"{size},{size}", format="jpg", compressionQuality=90, adjustAspectRatio="false", f="image")
        whole = PIL.Image.open(path).convert("RGB")
        assert whole.size == (size, size), whole.size
        for i, j in sorted(wanted):
            if (i // AT_ONCE, j // AT_ONCE) != q:
                continue
            u, v = i % AT_ONCE * GROUND_POINTS, j % AT_ONCE * GROUND_POINTS
            to = folder / f"{i}-{j}.webp"
            whole.crop((u, v, u + GROUND_POINTS, v + GROUND_POINTS)).save(to, quality=40, method=6)
            weight += to.stat().st_size
    print(len(wanted), "tiles of San Antonio,", round(weight / 1e6, 2), "MB")


# ---------------------------------------------------------------- Along the streets of San Antonio

# A square of the ride is a kilometre wide. Its photograph has this many dots to a side, and its ground this many steps.
RIDE, DOTS, GRADE = 1000, 160, 20
# How far from the road buildings and trees are kept, m.
SEEN, WOODED = 210, 120


def unsmall(text):
    """The numbers that `small` packed."""
    out, n, shift = [], 0, 0
    for b in base64.b64decode(text):
        n |= (b & 127) << shift
        shift += 7
        if b < 128:
            out.append(n)
            n, shift = 0, 0
    return out


unsigned = lambda n: -(n + 1) // 2 if n & 1 else n // 2


def streets_of(town):
    """The street table unpacked: where its places lie, m, and from which to which each street runs, its kind, its corners and its length, m."""
    flat_, fine = unsmall(town["nodes"]), town["fine"]
    xy = np.cumsum([[unsigned(a), unsigned(b)] for a, b in zip(flat_[::2], flat_[1::2])], axis=0)
    it, links, a = iter(unsmall(town["links"])), [], 0
    for first in it:
        a += first
        b, what, more = a + unsigned(next(it)), next(it), unsigned(next(it)) / 10
        line = [xy[a]]
        for _ in range(what // 5):
            line.append(line[-1] + [unsigned(next(it)), unsigned(next(it))])
        line = np.array([*line, xy[b]], float) * fine
        links.append((a, b, what % 5, line, max(0.01, float(np.hypot(*np.diff(line, axis=0).T).sum()) + more)))
    return xy * fine, links


def driven(town):
    """
    Places ten metres apart along every street that a truck takes from a plant to a home or back, and along all streets.
    Trucks keep to the way that each road is driven, as `shortest` in `fleet-net.ts` has them do: see `traffic.py`.
    """
    xy, links = streets_of(town)
    n = len(xy)
    only = np.frombuffer(base64.b64decode(json.loads((HERE / "traffic.json").read_text())["flow"]), "uint8") >> 6
    assert len(only) == len(links)
    best = {}
    for i, (a, b, kind, _, long) in enumerate(links):
        for way, pair in ((1, (a, b)), (2, (b, a))):
            wrong = only[i] not in (0, way)
            cost = long * (25 if wrong else 1) + (4000 if wrong and kind == 4 else 0)
            if pair not in best or best[pair][0] > cost:
                best[pair] = cost, i
    rows, cols = np.array(list(best)).T
    net = scipy.sparse.csr_matrix(([cost for cost, _ in best.values()], (rows, cols)), shape=(n, n))
    roots = [p[0] for p in town["plants"]]
    used = set()
    for home_, lines in ((False, net), (True, net.T.tocsr())):
        _, before = scipy.sparse.csgraph.dijkstra(lines, indices=roots, return_predecessors=True)
        for root, to in zip(roots, before):
            for home in {h[0] for h in town["homes"]}:
                while home != root:
                    came = int(to[home])
                    used.add(best[(home, came) if home_ else (came, home)][1])
                    home = came

    def dots(line):
        gone = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(line, axis=0).T))])
        at = np.linspace(0, gone[-1], max(2, math.ceil(gone[-1] / 10) + 1))
        return np.stack([np.interp(at, gone, line[:, 0]), np.interp(at, gone, line[:, 1])], 1)

    print(len(used), "of", len(links), "streets,", round(sum(links[i][4] for i in used) / 1000), "km")
    # Some homes stand far from any street of the record, and a track of their own goes there.
    tracks = [dots(np.array([xy[node], [x, y]], float)) for node, _, x, y, *_ in town["homes"]]
    return np.concatenate([*(dots(links[i][3]) for i in sorted(used)), *tracks]), np.concatenate([dots(link[3]) for link in links])


def drives():
    """
    What a truck passes on its way: a file to each square kilometre with a photograph of it, its ground, its buildings, its
    trees and where it is paved. They go to `media/streets`, or to the folder that STREETS names.
    """
    town = json.loads((HERE / "san-antonio.json").read_text())
    sys.path.insert(0, str(REPO / "tools/twin"))
    sys.dont_write_bytecode = True
    import ground_table as gt

    metres = gt.flat()
    east, north = metres(gt.MIDDLE[0], gt.MIDDLE[1] + 1)[0], metres(gt.MIDDLE[0] + 1, gt.MIDDLE[1])[1]
    x0, y0, wide, tall = (town[k] for k in ("x", "y", "wide", "tall"))
    degrees = lambda x, y: (gt.MIDDLE[1] + x / east, gt.MIDDLE[0] + y / north)
    route, streets = driven(town)
    on_route, on_street = scipy.spatial.cKDTree(route), scipy.spatial.cKDTree(streets)
    squares = sorted({(int(i), int(j)) for dx in (-SEEN, 0, SEEN) for dy in (-SEEN, 0, SEEN)
                      for i, j in np.unique(((route + [dx, dy] - [x0, y0]) // RIDE).astype(int), axis=0) if 0 <= i < wide // RIDE and 0 <= j < tall // RIDE})
    print(len(squares), "squares")

    # Everything comes in blocks of ten squares by ten.
    blocks = sorted({(i // 10, j // 10) for i, j in squares})
    side = 10 * RIDE
    pad = RIDE / DOTS
    corner = lambda a, b: (x0 + a * side, y0 + b * side)

    def block(a, b):
        x, y = corner(a, b)
        box = [*degrees(x - pad, y - pad), *degrees(x + side + pad, y + side + pad)]
        k = 2 * (10 * DOTS + 2)
        ask = dict(bbox=",".join(f"{v:.6f}" for v in box), bboxSR=4326, imageSR=4326, size=f"{k},{k}", adjustAspectRatio="false", f="image")
        url = "https://imagery.nationalmap.gov/arcgis/rest/services/USGSNAIPImagery/ImageServer/exportImage"
        return [fetch(f"streets/{name}-{a}-{b}.{kind}", url, **ask, bandIds=bands, format=kind, compressionQuality=88) for name, bands, kind in (("seen", "0,1,2", "jpg"), ("leaf", "3,0,1", "jpg"))]

    def houses(a, b):
        """The buildings of a quarter block, a page at a time."""
        x, y = corner(a / 2, b / 2)
        box = [*degrees(x, y), *degrees(x + side / 2, y + side / 2)]
        out = []
        while True:
            got = json.loads(fetch(
                f"streets/built-{a}-{b}-{len(out)}.json", STRUCTURES, where="1=1", geometry=",".join(f"{v:.6f}" for v in box), geometryType="esriGeometryEnvelope", inSR=4326, outSR=4326,
                spatialRel="esriSpatialRelIntersects", outFields="HEIGHT,OCC_CLS", returnGeometry="true", geometryPrecision=6, f="json", resultOffset=len(out), resultRecordCount=2000, orderByFields="OBJECTID").read_text())
            assert "error" not in got, got
            out += got["features"]
            if len(got["features"]) < 2000 and not got.get("exceededTransferLimit"):
                return out

    halves = sorted({(i // 5, j // 5) for i, j in squares})
    with concurrent.futures.ThreadPoolExecutor(5) as pool:
        found = [pool.submit(houses, *b) for b in halves]
        photos = [pool.submit(block, *b) for b in blocks]
        for k, f in enumerate([*found, *photos]):
            f.result()
            if k % 20 == 0:
                print(k, "of", len(found) + len(photos), flush=True)

    # The ground at the corners of a grid of fifty metres, tenths of a metre over the lowest.
    cols, rows = wide // RIDE * GRADE + 1, tall // RIDE * GRADE + 1
    half = RIDE / GRADE / 2
    high = relief("streets/ground.tif", (*degrees(x0 - half, y0 - half), *degrees(x0 + wide + half, y0 + tall + half)), cols, rows)[::-1]

    built = collections.defaultdict(list)
    for f in found:
        some = [(g, [((lon - gt.MIDDLE[1]) * east, (lat - gt.MIDDLE[0]) * north) for lon, lat in max(g["geometry"]["rings"], key=len)][:-1]) for g in f.result()]
        some = [(g, outline) for g, outline in some if len(outline) > 2]
        if not some:
            continue
        rects = slabs([outline for _, outline in some])
        seen = on_route.query(rects[:, :2])[0] < SEEN + rects[:, 2:4].max(1) / 2
        for (g, _), (cx, cy, w, d, turn), ok in zip(some, rects, seen & (rects[:, 2:4].min(1) >= 3.5)):
            if ok:
                i, j = int((cx - x0) // RIDE), int((cy - y0) // RIDE)
                built[i, j].append((cx - x0 - i * RIDE, cy - y0 - j * RIDE, w, d, turn, g["attributes"]["HEIGHT"] or 0, USES.get(g["attributes"]["OCC_CLS"], 0)))
    print(sum(map(len, built.values())), "buildings", flush=True)
    to = pathlib.Path(os.environ.get("STREETS") or HERE.parent / "media/streets")
    to.mkdir(parents=True, exist_ok=True)
    sizes = collections.Counter()

    def woods_of(a, b, files):
        """The photograph of a block, and its trees: metres east and north of its corner, and the size of the crown."""
        seen, leaf = (PIL.Image.open(f).convert("RGB") for f in files)
        k = seen.width
        nir, red, green = np.moveaxis(np.asarray(leaf, float), 2, 0)
        # Leaves send back the near infrared, and a tree stands in its own shade where a lawn doesn't.
        alive = (nir - red) / np.maximum(1, nir + red)
        wood = (alive > 0.10) & (nd.gaussian_filter(0.5 * red + 0.5 * green, 0.6) < 132)
        # One tree to each place that is greener than all round it, as wide as the green there.
        top = nd.gaussian_filter(nir - 0.6 * red, 0.75)
        share = nd.uniform_filter(wood.astype(float), 3)
        deep = nd.distance_transform_edt(wood)
        peak = wood & (share > 0.3) & (top == nd.maximum_filter(top, size=3))
        step = side / (k - 4)
        r, c = np.nonzero(peak)
        px, py = (c + 0.5) * step - 2 * step, side - ((r + 0.5) * step - 2 * step)
        wx, wy = corner(a, b)
        near = on_route.query(np.stack([px + wx, py + wy], 1), distance_upper_bound=WOODED)[0] < WOODED
        clear = on_street.query(np.stack([px + wx, py + wy], 1))[0] > 7
        size = np.clip(1.4 + 2.4 * share[r, c] + 0.8 * np.clip(deep[r, c] - 1, 0, 2), 1.8, 6.5)
        return seen, step, [(x, y, s) for x, y, s, ok in zip(px, py, size, near & clear) if ok]

    pool = concurrent.futures.ThreadPoolExecutor(7)
    looked = [pool.submit(woods_of, *b, f.result()) for b, f in zip(blocks, photos)]
    _, links = streets_of(town)
    red = {b: f.result()[1] for b, f in zip(blocks, photos)}
    for (a, b), it in zip(blocks, looked):
        seen, step, trees = it.result()
        k = seen.width
        x1, y1 = corner(a, b)
        hard = paved.paved(
            seen, PIL.Image.open(red[a, b]).convert("RGB"),
            [(x + 1000 * i, y + 1000 * j, *more) for i in range(10) for j in range(10) for x, y, *more in built[10 * a + i, 10 * b + j]],
            [(link[2], link[3] - [x1, y1]) for link in links if (link[3].max(0) > [x1 - 20, y1 - 20]).all() and (link[3].min(0) < [x1 + side + 20, y1 + side + 20]).all()])
        woods = collections.defaultdict(list)
        for x, y, s in trees:
            woods[10 * a + int(x // RIDE), 10 * b + int(y // RIDE)].append((x % RIDE, y % RIDE, s))
        small_ = seen.resize((k // 2, k // 2), PIL.Image.LANCZOS)
        for i, j in squares:
            if (i // 10, j // 10) != (a, b):
                continue
            q, s = i % 10, 9 - j % 10
            # One dot over on every side, so that neighbours meet without a seam.
            cut = small_.crop((q * DOTS, s * DOTS, (q + 1) * DOTS + 2, (s + 1) * DOTS + 2))
            places = paved.COARSE
            bare = paved.runs(hard[s * places:(s + 1) * places, q * places:(q + 1) * places])
            held = io.BytesIO()
            cut.save(held, "webp", quality=30, method=6)
            picture = held.getvalue()
            land = np.round((high[j * GRADE:(j + 1) * GRADE + 1, i * GRADE:(i + 1) * GRADE + 1]) * 10).astype(int).ravel()
            blocks_, last = [], (0, 0)
            for x, y, w, d, turn, h, use in sorted(built[i, j], key=lambda v: (v[1] // 50, v[0] * (-1) ** (v[1] // 50))):
                x, y = round(x * 2), round(y * 2)
                blocks_ += [signed(x - last[0]), signed(y - last[1]), round(w * 2), round(d * 2), round(turn / math.pi * 64) % 64 * 4 + use, round(min(h, 120) * 2)]
                last = x, y
            leaves, last = [], (0, 0)
            for x, y, s in sorted(woods[i, j], key=lambda v: (v[1] // 40, v[0] * (-1) ** (v[1] // 40))):
                x, y = round(x), round(y)
                leaves += [signed(x - last[0]) * 8 + min(7, round((s - 1.8) / 0.65)), signed(y - last[1])]
                last = x, y
            parts = [picture, bytes(small([int(land[0]), *(signed(int(v)) for v in np.diff(land))])), bytes(small(blocks_)), bytes(small(leaves)), bytes(small(bare))]
            for name, part in zip(("photographs", "ground", "buildings", "trees", "paved"), parts):
                sizes[name] += len(part)
            sizes["squares"] += 1
            sizes["houses"] += len(blocks_) // 6
            sizes["crowns"] += len(leaves) // 2
            (to / f"{i}-{j}.bin").write_bytes(bytes(small([len(v) for v in parts])) + b"".join(parts))
        if LOOK and (a, b) == blocks[len(blocks) // 2]:
            shown = seen.copy()
            draw = PIL.ImageDraw.Draw(shown)
            for x, y, s in trees:
                u, v, s = x / step + 2, (side - y) / step + 2, s / step
                draw.ellipse([u - s, v - s, u + s, v + s], outline="#30ff70")
            shown.crop((1200, 1200, 2400, 2400)).save(pathlib.Path(LOOK) / "streets.png")
        print(a, b, dict(sizes), flush=True)


# How far apart the heights along a road are, m, and how far to each side its surface is looked for.
ALONG, ASIDE = 10, 5
# A road climbs no steeper than this, and passes under decks for no more places than that.
STEEP, UNDER = 0.075, 13
# What is left at the end may climb this steeply: larger roads, and streets.
STEEPEST = 0.085, 0.16


def one_road(tops):
    """
    Which of the surfaces seen at each place of a road is the road: the one that it can drive on to from place to place.
    Under another road's deck its own surface can't be seen from the air, so some places may be passed over.
    `tops` holds for each place the heights of what was seen, m, and whether that is a deck.
    """
    best = []
    for k, seen in enumerate(tops):
        row = []
        for z, _ in seen:
            cost, came = 0.25 * k, None
            for back in range(1, min(k, UNDER) + 1):
                for q, (z0, _) in enumerate(tops[k - back]):
                    c = best[k - back][q][0] + 0.25 * (back - 1) + 4 * max(0, abs(z - z0) - STEEP * ALONG * back) + 0.1 * abs(z - z0)
                    if c < cost or came is None and c <= cost + 1e-9:
                        cost, came = c, (k - back, q)
            row.append((cost, came))
        best.append(row)
    ends = [(best[k][q][0] + 0.25 * (len(tops) - 1 - k), k, q) for k in range(len(tops)) for q in range(len(tops[k]))]
    if not ends:
        return None
    _, k, q = min(ends)
    way = []
    while True:
        way.append((k, *tops[k][q]))
        if best[k][q][1] is None:
            return way[::-1]
        k, q = best[k][q][1]


def rises():
    """
    How high San Antonio's freeways, main roads and ramps run, from the laser survey of 2017: every ten metres how far the
    road lies over the ground that a square is drawn with, and whether it is a bridge there. Goes to ../media/rises.bin.
    """
    town = json.loads((HERE / "san-antonio.json").read_text())
    sys.path.insert(0, str(REPO / "tools/twin"))
    sys.dont_write_bytecode = True
    import ground_table as gt

    metres = gt.flat()
    east, north = metres(gt.MIDDLE[0], gt.MIDDLE[1] + 1)[0], metres(gt.MIDDLE[0] + 1, gt.MIDDLE[1])[1]
    x0, y0, wide, tall = (town[k] for k in ("x", "y", "wide", "tall"))
    degrees = lambda x, y: (gt.MIDDLE[1] + x / east, gt.MIDDLE[0] + y / north)
    there = {tuple(map(int, f.stem.split("-"))) for f in (HERE.parent / "media/streets").glob("*-*.bin")}
    xy, links = streets_of(town)

    # Places along the roads, each with the road that it belongs to.
    at, owner, starts = [], [], []
    for i, (_, _, kind, line, long) in enumerate(links):
        gone = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(line, axis=0).T))])
        k = max(1, math.ceil(gone[-1] / ALONG))
        starts.append(sum(map(len, at[-1:])) + (starts[-1] if starts else 0))
        f = np.linspace(0, gone[-1], k + 1)
        at.append(np.stack([np.interp(f, gone, line[:, 0]), np.interp(f, gone, line[:, 1])], 1))
        owner.append(np.full(k + 1, i))
    at, owner = np.concatenate(at), np.concatenate(owner)
    starts = np.concatenate([starts, [len(at)]]).astype(int)
    kinds = np.array([link[2] for link in links])
    drawn = np.array([(int(i), int(j)) in there for i, j in np.floor((at - [x0, y0]) / RIDE)])
    big = drawn & (kinds[owner] < 3)
    # Streets are looked at where they come near a larger road: some of them cross it on a bridge.
    near = drawn & (scipy.spatial.cKDTree(at[big]).query(at, distance_upper_bound=70)[0] < 70)
    print(len(links), "roads,", int(big.sum()), "places on the larger ones,", int(near.sum()), "in all")

    # The ground that a square is drawn with, on its triangles.
    cols, rows = wide // RIDE * GRADE + 1, tall // RIDE * GRADE + 1
    step = RIDE / GRADE
    high = np.round(relief("streets/ground.tif", (*degrees(x0 - step / 2, y0 - step / 2), *degrees(x0 + wide + step / 2, y0 + tall + step / 2)), cols, rows)[::-1] * 10) / 10

    def raw(p):
        a, b = np.clip((p[:, 0] - x0) / step, 0, cols - 1.001), np.clip((p[:, 1] - y0) / step, 0, rows - 1.001)
        q, r = a.astype(int), b.astype(int)
        f, g = a - q, b - r
        lower = high[r, q] * (1 - f - g) + high[r, q + 1] * f + high[r + 1, q] * g
        return np.where(f + g < 1, lower, high[r + 1, q + 1] * (f + g - 1) + high[r, q + 1] * (1 - g) + high[r + 1, q] * (1 - f))

    floor = raw(at)
    who, z, deck = seen_on_roads(at, np.flatnonzero(near), at[big], degrees, (east, north), gt.MIDDLE, (*degrees(x0, y0), *degrees(x0 + wide, y0 + tall)))

    # The surfaces at each place: what lies level with each other, the ground and decks apart.
    tops = [[] for _ in at]
    cut = np.flatnonzero((np.diff(who) != 0) | (np.diff(deck.astype(int)) != 0) | (np.diff(z) > 1.5)) + 1
    for a, b in zip([0, *cut], [*cut, len(who)]):
        if b - a > 1:
            tops[who[a]].append((float(np.median(z[a:b])), bool(deck[a])))

    # Roads that go on in one another are followed in one go. A joint without length ties a ramp to its freeway.
    same = {}
    find = lambda n: n if same.get(n, n) == n else find(same[n])
    for a, b, kind, *_ in links:
        if kind == 4:
            same[find(a)] = find(b)
    ends = collections.defaultdict(list)
    for i, (a, b, kind, line, _) in enumerate(links):
        if kind != 4:
            for end, (p, q) in enumerate(((line[0], line[1]), (line[-1], line[-2]))):
                ends[find((a, b)[end])].append((i, end, (q - p) / (np.hypot(*(q - p)) or 1)))
    goes_on = {}
    for meet in ends.values():
        pairs = sorted((float(p[2] @ q[2]) + 0.3 * (kinds[p[0]] != kinds[q[0]]), k, m) for k, p in enumerate(meet) for m, q in enumerate(meet[:k]) if p[0] != q[0])
        taken = set()
        for turn, k, m in pairs:
            if turn < -0.85 and k not in taken and m not in taken:
                taken |= {k, m}
                goes_on[meet[k][:2]], goes_on[meet[m][:2]] = meet[m][:2], meet[k][:2]

    level, bridge = floor.copy(), np.zeros(len(at), bool)
    known, done = np.zeros(len(at), bool), set()
    looked = [any(tops[k] for k in range(starts[i], starts[i + 1])) for i in range(len(links))]
    for i in range(len(links)):
        if i in done or kinds[i] == 4 or not looked[i]:
            continue
        # Back to where it begins, and then to its end.
        road, end, seen = i, 0, {i}
        while (road, end) in goes_on and goes_on[road, end][0] not in seen and looked[goes_on[road, end][0]]:
            road, end = goes_on[road, end][0], 1 - goes_on[road, end][1]
            seen.add(road)
        way, inside = [], set()
        while road not in inside and road not in done:
            inside.add(road)
            own = list(range(starts[road], starts[road + 1]))
            way += own if end == 0 else own[::-1]
            if (road, 1 - end) not in goes_on or not looked[goes_on[road, 1 - end][0]]:
                break
            road, end = goes_on[road, 1 - end]
        done |= inside
        way = np.array(way)
        some = np.flatnonzero([bool(tops[k]) for k in way])
        # The survey ends at the rim of the county. Where nothing was seen for longer than a road can pass under a deck, it lies as drawn.
        for part in np.split(some, np.flatnonzero(np.diff(some) > UNDER) + 1):
            if len(part) < 3:
                continue
            here = way[part[0]:part[-1] + 1]
            k, zs, on = map(np.array, zip(*one_road([tops[k] for k in here])))
            here = here[k[0]:k[-1] + 1]
            every = np.arange(k[0], k[-1] + 1)
            z_ = np.interp(every, k, zs)
            # A place that was passed over lies on a bridge if those before and after it do.
            on_ = on[np.searchsorted(k, every, "right") - 1] & on[np.searchsorted(k, every)]
            level[here] = nd.gaussian_filter1d(nd.median_filter(z_, 5, mode="nearest"), 1.2, mode="nearest")
            bridge[here], known[here] = on_, True
        # Beyond a section's end the road comes down to the drawn ground over a hundred metres.
        far, near_ = nd.distance_transform_edt(~known[way], return_indices=True) if known[way].any() else (None, None)
        if far is not None:
            over = level[way] - floor[way]
            level[way] = floor[way] + np.where(known[way], over, over[near_[0]] * np.clip(1 - far / 10, 0, 1))

    # Where roads meet they lie level, and one that wasn't surveyed comes up to those that were.
    def bend(i, end, z):
        a, b = starts[i], starts[i + 1]
        k = min(6, b - a - 1)
        fade = 1 - np.arange(k + 1) / (k + 1)
        own = np.arange(a, a + k + 1) if end == 0 else np.arange(b - 1, b - k - 2, -1)
        level[own] += (z - level[own[0]]) * fade

    one = np.arange(len(at))
    for meet in ends.values():
        at_end = lambda i, end: starts[i] if end == 0 else starts[i + 1] - 1
        there_ = sorted((level[at_end(i, end)], i, end) for i, end, _ in meet if known[at_end(i, end)])
        groups = []
        for z, i, end in there_:
            if groups and z - groups[-1][-1][0] < 2:
                groups[-1].append((z, i, end))
            else:
                groups.append([(z, i, end)])
        # Two that cross on a bridge go on beyond it, each at its own height. One that ends here belongs to the others.
        through = [g for g in groups if len(g) > 1] or ([[g[0] for g in groups]] if groups else [])
        for group in groups:
            if len(group) == 1 and group[0] not in through[0]:
                min(through, key=lambda g: abs(g[0][0] - group[0][0])).append(group[0])
        means = [float(np.median([g[0] for g in group])) for group in through]
        held = [[(i, end) for _, i, end in group] for group in through]
        for i, end, _ in meet:
            if not known[at_end(i, end)] and means:
                own = level[at_end(i, end)]
                held[min(range(len(means)), key=lambda k: abs(means[k] - own))].append((i, end))
        for group, mean in zip(held, means):
            for i, end in group:
                bend(i, end, mean)
                one[at_end(i, end)] = at_end(*group[0])

    # No road climbs more steeply than it is built. Where the survey leaves a step it is spread to both sides, junctions as one.
    a = np.flatnonzero((owner[1:] == owner[:-1]) & (known[1:] | known[:-1]))
    apart = np.hypot(*(at[a + 1] - at[a]).T)
    most = np.where(kinds[owner[a]] < 3, STEEPEST[0], STEEPEST[1]) * apart
    p, q = one[a], one[a + 1]
    for turn in range(4000):
        rise = level[q] - level[p]
        over = np.sign(rise) * np.maximum(0, np.abs(rise) - most)
        bad = np.abs(over) > 0.02
        if not bad.any():
            break
        shift = np.bincount(p[bad], over[bad], len(at)) - np.bincount(q[bad], over[bad], len(at))
        many = np.bincount(p[bad], minlength=len(at)) + np.bincount(q[bad], minlength=len(at))
        level += 0.5 * shift / np.maximum(1, many)
    level = level[one]
    print("steps spread in", turn, "turns,", int(bad.sum()), "left")

    # Where a raised road reaches over a lower one, as wide as they are drawn, no bank has room: it stands on a structure there too.
    half = np.array([8.6, 7.4, 3.9, 4.6, 0])[kinds[owner]]
    before, after = np.maximum(np.arange(len(at)) - 1, starts[owner]), np.minimum(np.arange(len(at)) + 1, starts[owner + 1] - 1)
    way = at[after] - at[before]
    way /= np.maximum(1e-9, np.hypot(*way.T))[:, None]
    high_, low_ = np.flatnonzero(big & known & (level - floor > 1.5)), np.flatnonzero(drawn & (kinds[owner] != 4))
    pairs = scipy.spatial.cKDTree(at[high_]).sparse_distance_matrix(scipy.spatial.cKDTree(at[low_]), 20, output_type="coo_matrix")
    a, b = high_[pairs.row], low_[pairs.col]
    apart = at[a] - at[b]
    aside, along = np.abs(way[b, 0] * apart[:, 1] - way[b, 1] * apart[:, 0]), np.abs((way[b] * apart).sum(1))
    over = (owner[a] != owner[b]) & (along < 6) & (aside < half[a] + half[b] - 1) & (level[a] - level[b] > 2.5)
    print("places over a lower road that weren't seen as decks:", int((~bridge[np.unique(a[over])]).sum()))
    bridge[a[over]] = True

    off = level - floor
    ok = known & (kinds[owner] < 3)
    print(int(known.sum()), "places surveyed; over the drawn ground by", np.percentile(off[ok], [1, 5, 25, 50, 75, 95, 99]).round(2), "m;", int(bridge.sum()), "places on bridges")
    np.savez(CACHE / "rises-worked.npz", at=at, owner=owner, starts=starts, kinds=kinds, level=level, bridge=bridge, floor=floor, known=known)

    # Only roads that leave the drawn ground are kept: how many streets further on, how many places, and each one's height and bridge.
    out, last, kept, bridges = [], 0, 0, 0
    for i in range(len(links)):
        own = slice(starts[i], starts[i + 1])
        if kinds[i] == 4 or not drawn[own].any() or not (bridge[own].any() or np.abs(off[own]).max() > 0.3):
            continue
        tenths = np.round(level[own] * 10).astype(int)
        out += [i - last, len(tenths), *(2 * signed(int(v)) + int(b) for v, b in zip(np.diff(tenths, prepend=0), bridge[own]))]
        last, kept = i, kept + 1
        bridges += int((np.diff(bridge[own].astype(int), prepend=0) > 0).sum())
    data = bytes(small(out))
    (HERE.parent / "media/rises.bin").write_bytes(data)
    print(kept, "roads kept,", bridges, "bridges,", len(data), "bytes")


def seen_on_roads(at, spots, larger, degrees, scale, middle, box):
    """What the survey of 2017 saw within five metres of each place: the place, the height, m, and whether it is a bridge's deck."""
    kept = CACHE / "rises.npz"
    if kept.exists():
        got = np.load(kept)
        return got["who"], got["z"], got["deck"]
    tree = scipy.spatial.cKDTree(at[spots])
    earth = 6378137
    lon, lat = degrees(*larger.T)
    mx, my = earth * np.radians(lon), earth * np.log(np.tan(np.pi / 4 + np.radians(lat) / 2))
    held = {}

    def touches(west, south, size):
        if size not in held:
            held[size] = {(int(a), int(b)) for dx in (-45, 45) for dy in (-45, 45) for a, b in np.unique(np.stack([(mx + dx) // size, (my + dy) // size], 1), axis=0)}
        return any((a, b) in held[size] for a in (int(west // size), int(west // size) + 1) for b in (int(south // size), int(south // size) + 1))

    survey = "USGS_LPC_TX_Central_B2_2017_LAS_2019"
    found = [[] for _ in range(3)]
    for count, (lon, lat, z, kind) in enumerate(cloud(f"lidar-sa/{survey}", survey, box, (0, 8), touches)):
        ok = (kind == GROUND) | (kind == DECK)
        p = np.stack([(lon[ok] - middle[1]) * scale[0], (lat[ok] - middle[0]) * scale[1]], 1)
        d, who = tree.query(p, k=6, distance_upper_bound=ASIDE)
        point, which = np.nonzero(np.isfinite(d))
        found[0].append(spots[who[point, which]])
        found[1].append(z[ok][point])
        found[2].append(kind[ok][point] == DECK)
        if count % 500 == 0:
            print(count, "files,", sum(map(len, found[0])), "points", flush=True)
    who, z, deck = map(np.concatenate, found)
    order = np.lexsort((z, deck, who))
    who, z, deck = who[order], z[order], deck[order]
    np.savez(kept, who=who, z=z, deck=deck)
    print(len(who), "points on roads,", int(deck.sum()), "of them on decks")
    return who, z, deck


# ---------------------------------------------------------------- A flat map of who ships cement to whom
CITIES = {
    "Albuquerque": "35001", "Atlanta": "13121", "Austin": "48453", "Baltimore": "24510", "Billings": "30111", "Birmingham": "01073",
    "Bismarck": "38015", "Boise": "16001", "Boston": "25025", "Buffalo": "36029", "Charleston, SC": "45019", "Charlotte": "37119",
    "Chicago": "17031", "Cincinnati": "39061", "Cleveland": "39035", "Columbus": "39049", "Dallas": "48113", "Denver": "08031",
    "Des Moines": "19153", "Detroit": "26163", "Houston": "48201", "Indianapolis": "18097", "Kansas City": "29095",
    "Las Vegas": "32003", "Little Rock": "05119", "Los Angeles": "06037", "Louisville": "21111", "Memphis": "47157",
    "Miami": "12086", "Milwaukee": "55079", "Minneapolis": "27053", "Nashville": "47037", "New Orleans": "22071",
    "New York": "36061", "Oklahoma City": "40109", "Omaha": "31055", "Orlando": "12095", "Philadelphia": "42101",
    "Phoenix": "04013", "Pittsburgh": "42003", "Portland": "41051", "Raleigh": "37183", "Richmond": "51760",
    "Salt Lake City": "49035", "San Antonio": "48029", "San Francisco": "06075", "Seattle": "53033", "Sioux Falls": "46099",
    "St. Louis": "29510", "Tampa": "12057", "Tulsa": "40143", "Washington": "11001",
}


def regions():
    """
    The states as small outlines that share their borders, with Texas cut in two along the counties that USGS names; the
    mills that `twin haul` ships from; the middle of each district's mills, and where the people of each state live.
    """
    ht = tool("haul_table")
    people = ht.counties()
    parts = ht.areas(people)["Texas"]
    texas = {code: parts[name] for name, _, _, code in people["Texas"]}
    names = {str(r["STATEFP"]): r["STUSPS"] for r in (s.record for s in shapes("states5m/states.zip", "https://www2.census.gov/geo/tiger/GENZ2023/shp/cb_2023_us_state_5m.zip").iterShapeRecords())}
    pieces = collections.defaultdict(list)
    for s in shapes("counties5m/counties.zip", "https://www2.census.gov/geo/tiger/GENZ2023/shp/cb_2023_us_county_5m.zip").iterShapeRecords():
        state = names.get(s.record["STATEFP"])
        if state in CONUS:
            flat_ = shapely.geometry.shape(s.shape.__geo_interface__)
            pieces[state, texas.get(s.record["GEOID"], "")].append(shapely.transform(flat_, lambda q: np.array([albers(*c) for c in q])))
    keys = sorted(pieces)
    whole = [shapely.make_valid(shapely.unary_union(shapely.set_precision(pieces[k], 0.05))) for k in keys]
    # A border is thinned once for both its sides, so no gap opens along it.
    whole = shapely.coverage_simplify(whole, 9)
    west, south, east, north = shapely.total_bounds(whole)
    KM, PAD = 4, 6
    at = lambda x, y: (round((x - west) / KM + PAD), round((north - y) / KM + PAD))
    districts = [o for o in json.loads((REPO / "archive/twin/haul.json").read_text())["origins"] if o["kind"] == "plants"]
    stands = {q["msha_id"]: q["stands"] for q in json.loads((REPO / "archive/twin/plants.json").read_text())["plants"]}
    mills = [[albers(float(stands[i["id"]]["longitude"]), float(stands[i["id"]]["latitude"])) for i in o["sites"]] for o in districts]
    code = {name: short for name, short in tool("market_table").STATES.items()}
    owner = {}
    for n, o in enumerate(districts):
        for word in [o["name"]] if o["name"].startswith("Texas,") else re.split(", | and ", o["name"]):
            owner[("TX", word) if word.startswith("Texas,") else (code[word], "")] = n
    out = []
    for (state, part), g in zip(keys, whole):
        path = ""
        for poly in sorted(getattr(g, "geoms", [g]), key=lambda q: -q.area):
            # Islands under some 900 square kilometres are left out, and the holes that lakes would leave.
            if path and poly.area < 900:
                continue
            ring_ = [at(*c) for c in poly.exterior.coords]
            ring_ = [c for i, c in enumerate(ring_) if not i or c != ring_[i - 1]]
            if len(ring_) > 3 or not path:
                path += f"M{ring_[0][0]} {ring_[0][1]}l" + " ".join(f"{b[0] - a[0]} {b[1] - a[1]}" for a, b in zip(ring_, ring_[1:-1])) + "z"
        out.append([state, owner.get((state, part), -1), path.replace(" -", "-")])
    lives = {}
    for r in csv.DictReader(io.StringIO(ht.digest_checked(ht.PEOPLE, ht.PEOPLE_SHA).decode("utf-8-sig"))):
        if (state := names.get(r["STATEFP"])) in CONUS:
            x, y = albers(float(r["LONGITUDE"]), float(r["LATITUDE"]))
            n, a, b = lives.get(state, (0, 0, 0))
            lives[state] = n + int(r["POPULATION"]), a + int(r["POPULATION"]) * x, b + int(r["POPULATION"]) * y
    middle = lambda points: at(sum(x for x, _ in points) / len(points), sum(y for _, y in points) / len(points))
    print(len(out), "shapes,", sum(map(len, mills)), "mills,", len(owner), "of the shapes belong to", len(districts), "districts")
    write("regions.json", dict(
        wide=round((east - west) / KM + 2 * PAD), tall=round((north - south) / KM + 2 * PAD), states=out,
        districts=[[o["name"], *middle(m)] for o, m in zip(districts, mills)], mills=[at(*q) for m in mills for q in m],
        people={state: at(a / n, b / n) for state, (n, a, b) in sorted(lives.items())}))

    # On the same map: the plants that sold fly ash, by the number that `twin closings` calls them, and the middles of the
    # counties that it measures from, each by the name of its city.
    def ground(x, y, z):
        """The place on the ground, from metres off the middle of the earth."""
        flat_ = 1 / 298.257223563
        return at(*albers(math.degrees(math.atan2(y, x)), math.degrees(math.atan2(z, math.hypot(x, y) * (1 - flat_) ** 2))))

    sellers = [q for q in json.loads((REPO / "archive/twin/closings.json").read_text())["plants"] if float(q["sold"] or 0)]
    middles = {code: point for county in people.values() for _, _, point, code in county}
    write("ash.json", dict(
        km=KM, plants={q["eia_id"]: ground(*q["at"]) for q in sellers},
        cities=[[code, city, *ground(*middles[code])] for city, code in sorted(CITIES.items())]))


# ---------------------------------------------------------------- Round a bridge column in Austin

# In the gap between the two roadways of IH 35 over SH 71.
AUSTIN = (-97.75128, 30.21640)
AUSTIN_SURVEY = "USGS_LPC_TX_Central_B1_2017_LAS_2019"
# The way that the photographs of 2010 are kept by the state.
NAIP_2010 = "https://imagery.geographic.texas.gov/server/rest/services/NAIP/NAIP10_NCCIR_1m/ImageServer/exportImage"
# From there to the middle of column 9, metres east and north, and the way its south face looks, in degrees from north. The
# survey hit the column's western face between the decks, and that face runs along the ramp.
COLUMN_9, SOUTH_FACE = (-1.243, 1.673), 241.2
# The top of its footing over sea level, m: 632.9 ft on the bridge's own elevation drawing, whose deck of IH 35, ground and
# ramp all lie within 0.1 m of the survey's.
FOOTING_TOP = 192.9
# Half the side of the square that is drawn finely, m, the metres to a step of its ground, and the dots to a side of its photograph.
AROUND_9, GROUND_9, DOTS_9 = 200, 2.5, 1024
# The roadways of IH 35 run straight here, 27.5 degrees from north: the edges of each across that line, m west of AUSTIN, and
# the stretch along it, southwards, where it is a bridge. The gap is 4.3 m wide in the survey, which the column alone fills.
# Its forms went in between too, so each edge beside the gap is drawn 0.3 m back.
IH35 = {"ih35-south": ((4.3, 31.5), (-105, 159)), "ih35-north": ((-25.5, -0.55), (-114, 149))}
# SH 71 passes under all of them in a cut. Its median is where the survey has the step from the higher westbound roadway down to
# the eastbound one, in the column's own frame, m. The column stands in it, 2.3 m to the north. Then the edges of the two
# roadways, to the right of that line as one drives east. The outer ones are the feet of the planted ledges.
SH71 = [(-206, 165.5), (-186.1, 155.8), (-165, 144.3), (-144.8, 131.3), (-125.1, 117.7), (-105.6, 103.7), (-86.7, 88.8), (-68.6, 73.2), (-50.9, 56.9), (-33.7, 40.2), (-16.7, 23.3), (-1.1, 5.1), (13.1, -14.2), (26.6, -34.1), (39.7, -54.2), (52.2, -74.7), (64.3, -95.4), (76.4, -116.1), (88.6, -136.8), (100.8, -157.4), (113, -178.1), (125.2, -198.8)]
ROADS_71 = {"71-west": (-25.4, -0.3), "71-east": (1.3, 23.6)}
# Roughly where each other bridge runs, metres east and north of AUSTIN, and whether it stood in December 2010. The survey says the rest.
BRIDGES_9 = {
    "street-west-1": (True, [(-75, 54), (-99, 2)]),
    "street-west-2": (True, [(-57, 49), (-80, 4)]),
    "street-east-1": (True, [(69, 19), (40, -37)]),
    "street-east-2": (True, [(93, 20), (60, -40)]),
    "71-east-to-35-north": (True, [(-300, 96), (-270, 60), (-235, 30), (-200, 12), (-150, 0), (-90, -1), (-30, 12), (20, 32), (65, 65), (100, 102), (125, 145), (150, 205), (170, 255), (190, 300)]),
    "35-south-to-71-west": (True, [(-300, 197), (-250, 162), (-200, 125), (-150, 111), (-100, 110), (-50, 117), (0, 145), (45, 182), (70, 220), (90, 260), (110, 300)]),
    "35-south-to-71-east": (True, [(67, 210), (61, 165), (67, 115), (85, 65), (110, 25), (140, -10), (175, -35), (220, -52), (300, -54)]),
    "71-west-to-35-south": (False, [(300, 28), (225, 29), (150, 30), (100, 28), (60, 23), (20, 10), (-20, -9), (-60, -40), (-90, -75), (-120, -125), (-150, -180), (-180, -240), (-207, -300)]),
    "71-west-to-35-south-2": (False, [(-200, 125), (-160, 95), (-120, 50), (-90, 5), (-70, -45), (-57, -95), (-56, -140), (-65, -190), (-85, -235), (-120, -300)]),
    "35-north-to-71-east": (False, [(220, -54), (150, -57), (100, -67), (50, -87), (10, -115), (-25, -150), (-55, -192), (-85, -240)]),
    "71-east-to-35-south": (False, [(-235, 30), (-200, -5), (-175, -50), (-160, -100), (-155, -150), (-156, -187)]),
}
# The columns under the ramps, in the column's own frame, m. The survey's laser reached the sides of about twenty of them under
# the decks, among them column 9 itself, whose narrow face it has at x = -1.8. They stand 61 and 67 m apart where a ramp crosses
# the interstate and about 30 m elsewhere. Those that it did not reach are put at the same distances, in SH 71's median or beside it.
COLUMNS_9 = {
    "71-east-to-35-north": [(-118.4, 176.2), (-85.3, 144.7), (-46.4, 92.8), (-21.3, 26.8), (-17.6, -26.2), (-23.5, -87.1), (-32.7, -116.9), (-46, -147.1), (-60.3, -171), (-77.3, -194.5)],
    "35-south-to-71-east": [(-136.5, -148.3), (-75.9, -115.5), (-9.5, -101.7), (31.3, -104.4), (77.8, -118), (130.3, -149.7), (160.8, -177.4)],
    "35-south-to-71-west": [(-183.2, 95.9), (-158.3, 63.4), (-135.1, 19.3), (-124.3, -24.2), (-123.5, -74.2), (-136.5, -125.5), (-159.5, -172.2)],
    "71-west-to-35-south": [(79.1, -199.6), (61.8, -169), (44.1, -137.8), (29.2, -111.1), (9.2, -59.6), (0, 0), (6.8, 66.6), (19.5, 107.2), (31.4, 132.3), (47, 157.6), (63.8, 181.6)],
    "71-west-to-35-south-2": [(-179.8, 102.8), (-133.7, 90.5), (-81.7, 80.8), (-32.6, 79.9), (14.8, 87.1), (71.5, 106.2), (126, 135.6), (160.7, 177.7)],
    "35-north-to-71-east": [(145.5, -145.7), (133.7, -119.2), (120, -93.6), (107.7, -67.5), (99.2, -40.3), (94.4, -10.8), (93.9, 19.7), (97.6, 48.1), (104.9, 75), (116.1, 101.3), (129.2, 126.9), (142.7, 152.6), (159.7, 176)],
    "71-east-to-35-south": [(-137.9, 190), (-98.7, 184.3), (-50, 179.3), (-5.5, 184.5), (30.7, 196.1)],
}
# Joints of the decks, read off the state's photographs of 2020 and 2021, which have a point for every 15 cm
# (imagery.geographic.texas.gov, StratMap20_NCCIR_CapArea_McLennan and StratMap21_NCCIR_CapArea_Brazos_Kerr): thin dark lines
# across the whole deck in both years, each looked at by eye. Metres from the deck's first station, at its middle, and how many
# metres further along it lies for each metre to the right. The interstate's slanted ones at 177.7 and 434.7 m are the ends
# of its bridge, and the straight ones 16.5 m from them the ends of the slabs that lead up to it.
JOINTS_9 = {
    "ih35-south": [(161.3, 0.04), (177.7, 0.32), (359.3, 0.32), (434.7, 0.32), (451.6, -0.04)],
    "ih35-north": [(329.5, 0.32), (405.0, 0.32), (421.5, 0.0)],
    "71-east-to-35-north": [(159.6, 0.0), (453.3, 0.0)],
    "35-south-to-71-west": [(106.9, 0.0), (189.4, 0.0)],
    "35-south-to-71-east": [(323.6, 0.24)],
    "71-west-to-35-south": [(47.6, -0.08), (340.1, 0.0), (398.1, 0.04)],
    "71-west-to-35-south-2": [(228.1, 0.0)],
    "71-east-to-35-south": [(147.3, 0.0)],
    "35-north-to-71-east": [(199.3, 0.0), (200.6, 0.0)],
}
# How far a bridge's shadow lies from it on the photograph of 2010, in the column's frame, metres for each metre of height.
SHADOW_9 = (0.5, -1.1)


def woven(a, smooth, hidden, floor, side=24, over=8, seed=5):
    """
    `smooth` where `hidden`, with the grain of the ground that is seen: pieces of the photograph, each picked to go on from
    those round it and to have the color that is wanted there. `floor` marks what lies in the cut, which only takes from the cut.
    """
    rng, step, block = np.random.default_rng(seed), side - over, 4
    n = side // block
    coarse = lambda v: v.reshape(*v.shape[:-3], n, block, n, block, 3).mean(axis=(-4, -2))
    size = a.shape[0]
    # Every place that a piece can come from: all of it seen, and nothing in it that stands out, as a car or a line does.
    clear = nd.uniform_filter((~hidden).astype(float), side, origin=-(side // 2)) > 0.9999
    grey = a.mean(-1)
    spread = np.sqrt(np.maximum(0, nd.uniform_filter(grey**2, side, origin=-(side // 2)) - nd.uniform_filter(grey, side, origin=-(side // 2)) ** 2))
    ys, xs = np.nonzero(clear[: size - side : 3, : size - side : 3])
    ys, xs = ys * 3, xs * 3
    calm = spread[ys, xs] < np.percentile(spread[ys, xs], 62)
    few = rng.permutation(np.flatnonzero(calm))[:7000]
    ys, xs = ys[few], xs[few]
    looks = np.stack([coarse(a[y : y + side, x : x + side]).reshape(-1) for y, x in zip(ys, xs)]).astype("f4")
    low = floor[ys + side // 2, xs + side // 2]
    sorts = {bool(v): (looks[low == v], np.flatnonzero(low == v)) for v in (False, True)}

    out, sure = np.where(hidden[..., None], smooth, a), (~hidden).astype(float)
    ramp = np.minimum(1, (np.minimum(np.arange(side), np.arange(side)[::-1]) + 1) / (over + 1))
    edge = np.minimum.outer(ramp, ramp)[..., None]
    places = [*range(0, size - side, step), size - side]
    for y in places:
        for x in places:
            here = np.s_[y : y + side, x : x + side]
            if not hidden[here].any():
                continue
            want, know = out[here], sure[here]
            seen, which = sorts[bool(floor[y + side // 2, x + side // 2])]
            # What is there already counts in full, and the smooth filling only as the color to come out at.
            w = np.repeat((0.12 + know.reshape(n, block, n, block).mean(axis=(1, 3))).reshape(-1), 3).astype("f4")
            off = (seen - coarse(want).reshape(-1).astype("f4")) ** 2 @ w
            best = np.argpartition(off, 6)[:6]
            i = which[rng.choice(best)]
            piece = a[ys[i] : ys[i] + side, xs[i] : xs[i] + side]
            piece = piece + 0.75 * (smooth[here].mean((0, 1)) - piece.mean((0, 1)))
            k = np.where((sure[here] > 0)[..., None], edge, 1.0) * hidden[here][..., None]
            out[here] = want * (1 - k) + piece * k
            sure[here] = np.maximum(sure[here], 0.6)
    return out


def austin():
    """
    Where a bridge column of 2010 stands, IH 35 over SH 71 in Austin: `interchange.json` has the nearest 200 m with every
    bridge, `round-austin.json` the half mile round it. The survey was flown in 2017, the photographs in 2010.
    """
    turn = math.radians(SOUTH_FACE)
    sin, cos = math.sin(turn), math.cos(turn)
    east, north = 6378137 * math.cos(math.radians(AUSTIN[1])) * math.pi / 180, 6378137 * math.pi / 180

    def place(e, n):
        """The column's own frame: z the way its south face looks, x to the left as one looks out of it, y up from its footing."""
        e, n = e - COLUMN_9[0], n - COLUMN_9[1]
        return -e * cos + n * sin, e * sin + n * cos

    middle_9 = AUSTIN[0] + COLUMN_9[0] / east, AUSTIN[1] + COLUMN_9[1] / north
    box_of = lambda r: [middle_9[0] - r / east, middle_9[1] - r / north, middle_9[0] + r / east, middle_9[1] + r / north]
    points = lambda r, levels: cloud(f"lidar-austin/{AUSTIN_SURVEY}", AUSTIN_SURVEY, box_of(r), levels)
    p = np.concatenate([
        np.stack([*place((lon - AUSTIN[0]) * east, (lat - AUSTIN[1]) * north), z - FOOTING_TOP, kind], 1) for lon, lat, z, kind in points(AROUND_9 * math.sqrt(2) + 6, (0, 20))])
    tree = scipy.spatial.cKDTree(p[:, :2])

    # ---- The bridges as bands: every few metres the middle of the deck, half its width, its height, and how it falls to its sides.
    bands, STEP = [], 5.0
    for name, (stood, way) in BRIDGES_9.items():
        way = np.array([place(*q) for q in way])
        long = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(way, axis=0).T))])
        middle = scipy.interpolate.PchipInterpolator(long, way)(np.linspace(0, long[-1], max(3, round(long[-1] / STEP) + 1)))
        index, wide = np.arange(len(middle)), 9
        for _ in range(3):
            along = np.gradient(middle, axis=0)
            along /= np.hypot(*along.T)[:, None]
            across = np.stack([-along[:, 1], along[:, 0]], 1)
            found = np.full((len(middle), 4), np.nan)
            for k, (m, a, c) in enumerate(zip(middle, along, across)):
                q = p[tree.query_ball_point(m, math.hypot(wide, 3))]
                u, v = (q[:, :2] - m) @ a, (q[:, :2] - m) @ c
                ok = (abs(u) < 2.6) & (abs(v) < wide) & (q[:, 3] == DECK)
                v, y = v[ok], q[ok, 2]
                if (abs(v) < 2.5).sum() < 6:
                    continue
                level = np.median(y[abs(v) < 2.5])
                v, y = v[abs(y - level) < 1.6], y[abs(y - level) < 1.6]
                road = abs(y - level) < 0.7
                slope, rise = np.polyfit(v[road], y[road], 1) if road.sum() > 8 else (0, level)
                found[k] = np.percentile(v, 1), np.percentile(v, 99), rise, slope

            def steady(a, over):
                """Without what lies over or under it, and without a jump."""
                good = ~np.isnan(a)
                return nd.gaussian_filter1d(nd.median_filter(np.interp(index, index[good], a[good]), over, mode="nearest"), 1.5, mode="nearest")

            left, right, slope = (steady(found[:, k], 9) for k in (0, 1, 3))
            middle = middle + across * ((left + right) / 2)[:, None]
            half = (right - left) / 2
        high = steady(found[:, 2], 13)
        if name.startswith("street"):
            # Straight, and as wide as most of it is.
            (x0, z0), (x1, z1) = middle[1], middle[-2]
            middle = np.linspace((x0, z0), (x1, z1), len(middle)) + np.linspace(-1, 1, len(middle))[:, None] * np.array([x1 - x0, z1 - z0]) / (len(middle) - 3)
            half[:] = np.median(half)
        else:
            half = nd.gaussian_filter1d(nd.median_filter(half, 9, mode="nearest"), 1.5, mode="nearest")
        # The stretch that is drawn, with a station beyond the rim on either side.
        keep = np.flatnonzero((abs(middle) < AROUND_9 + 12).all(1))
        keep = slice(keep[0], keep[-1] + 1)
        bands.append(dict(name=name, stood=stood, middle=middle[keep], half=half[keep], high=high[keep], slope=slope[keep]))
    origin = np.array(place(0, 0))
    along = np.array(place(-math.sin(math.radians(27.5)), -math.cos(math.radians(27.5)))) - origin
    across = np.array([-along[1], along[0]])
    s, t = (p[:, :2] - origin) @ along, (p[:, :2] - origin) @ across
    for name, ((a, b), bridge) in IH35.items():
        at = np.arange(-290, 291, STEP * 2)
        rise, slope = np.full(len(at), np.nan), np.full(len(at), np.nan)
        own = np.isin(p[:, 3], (GROUND, DECK)) & (t > a + 1) & (t < b - 1)
        for k, v in enumerate(at):
            m = own & (abs(s - v) < STEP)
            if m.sum() < 30:
                continue
            level = np.percentile(p[m, 2], 40)
            for _ in range(4):
                level = np.median(p[m & (abs(p[:, 2] - level) < 0.9), 2])
            m &= abs(p[:, 2] - level) < 0.9
            slope[k], rise[k] = np.polyfit(t[m] - (a + b) / 2, p[m, 2], 1)
        index, good = np.arange(len(at)), ~np.isnan(rise)
        soft = lambda v: nd.gaussian_filter1d(nd.median_filter(np.interp(index, index[good], v[good]), 7, mode="nearest"), 1.2, mode="nearest")
        middle = origin + at[:, None] * along + (a + b) / 2 * across
        keep = (abs(middle) < AROUND_9 + 30).all(1)
        bands.append(dict(name=name, stood=True, middle=middle[keep], half=np.full(keep.sum(), (b - a) / 2), high=soft(rise)[keep], slope=soft(slope)[keep], bridge=bridge, at=at[keep]))
    # What lies on the ground under them all.
    long = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(SH71, axis=0).T))])
    median = nd.gaussian_filter1d(scipy.interpolate.PchipInterpolator(long, SH71, extrapolate=True)(np.arange(-8, long[-1] + 9)), 8, axis=0, mode="nearest")
    along = np.gradient(median, axis=0)
    along /= np.hypot(*along.T)[:, None]
    across = np.stack([-along[:, 1], along[:, 0]], 1)
    soil = p[p[:, 3] == GROUND]
    apart_, at = scipy.spatial.cKDTree(median).query(soil[:, :2], distance_upper_bound=30)
    soil, at = soil[np.isfinite(apart_)], at[np.isfinite(apart_)]
    beside = ((soil[:, :2] - median[at]) * across[at]).sum(1)
    for name, (a, b) in ROADS_71.items():
        marks = np.arange(0, len(median), 10)
        rise, slope = np.full(len(marks), np.nan), np.full(len(marks), np.nan)
        for k, m in enumerate(marks):
            own = (abs(at - m) < 8) & (beside > a + 1) & (beside < b - 1)
            v, y = beside[own] - (a + b) / 2, soil[own, 2]
            # Seen from edge to edge, or it says nothing about the slope.
            if len(v) < 60 or np.ptp(v) < 15:
                continue
            for _ in range(3):
                slope[k], rise[k] = np.polyfit(v, y, 1)
                near = abs(y - rise[k] - slope[k] * v) < 0.3
                v, y = v[near], y[near]
        index, good = np.arange(len(marks)), ~np.isnan(rise)
        soft = lambda v: nd.gaussian_filter1d(nd.median_filter(np.interp(index, index[good], v[good]), 3, mode="nearest"), 1.0, mode="nearest")
        print(f"{name}: the survey saw {good.sum()} of {len(marks)} stations")
        bands.append(dict(name=name, stood=True, middle=(median + across * (a + b) / 2)[marks], half=np.full(len(marks), (b - a) / 2), high=soft(rise), slope=soft(slope), road=True))
    for b in bands:
        print(f"{b['name']}: {len(b['middle'])} stations, {2 * b['half'].min():.1f} to {2 * b['half'].max():.1f} m wide, {b['high'].min():.1f} to {b['high'].max():.1f} m up, falls {100 * abs(b['slope']).max():.1f} %")

    # ---- The ground, from the north-west corner of the square as it is drawn. What bridges hide goes on from what is seen beside them.
    n = round(2 * AROUND_9 / GROUND_9)
    i, j = ((p[:, k] + AROUND_9) / GROUND_9 for k in (0, 1))
    ok = (p[:, 3] == GROUND) & (i >= 0) & (i < n) & (j >= 0) & (j < n)
    cell, y = j[ok].astype(int) * n + i[ok].astype(int), p[ok, 2]
    many = np.bincount(cell, minlength=n * n)
    start = np.concatenate([[0], np.cumsum(many)[:-1]])
    low, has = np.full(n * n, np.nan), many > 0
    # Near the lowest of a cell's points, so that the foot of a wall is its foot.
    low[has] = y[np.lexsort((y, cell))][(start + (many * 0.3).astype(int))[has]]
    low = low.reshape(n, n)
    known = ~np.isnan(low)
    gx, gz = np.meshgrid(np.arange(n), np.arange(n))
    low = scipy.interpolate.griddata(np.stack([gx[known], gz[known]], 1), low[known], (gx, gz), method="linear")
    near = nd.distance_transform_edt(np.isnan(low), return_distances=False, return_indices=True)
    low = nd.median_filter(low[tuple(near)], 3)
    # The two roadways on the ground are drawn by themselves, a little higher.
    spots = np.stack([(gx.ravel() + 0.5) * GROUND_9 - AROUND_9, (gz.ravel() + 0.5) * GROUND_9 - AROUND_9], 1)
    for b in (b for b in bands if b.get("road")):
        way = np.gradient(b["middle"], axis=0)
        way /= np.hypot(*way.T)[:, None]
        _, k = scipy.spatial.cKDTree(b["middle"]).query(spots)
        u, v = ((spots - b["middle"][k]) * way[k]).sum(1), ((spots - b["middle"][k]) * np.stack([-way[:, 1], way[:, 0]], 1)[k]).sum(1)
        under = (abs(v) < b["half"][k] + 0.6) & (abs(u) < 12)
        step = np.where((u > 0) & (k + 1 < len(way)), k + 1, np.maximum(k - 1, 0))
        level = b["high"][k] + (b["high"][step] - b["high"][k]) * np.minimum(1, abs(u) / 10) + b["slope"][k] * v
        low = np.where(under, level - 0.25, low.ravel()).reshape(n, n)
    print(f"ground {low.min():.1f} to {low.max():.1f} m over the footing, {100 * (1 - known.mean()):.0f} % of it hidden")

    # ---- What stands on it, a metre to a cell.
    fine = 2 * AROUND_9
    floor = nd.zoom(low, fine / n, order=1, mode="nearest", grid_mode=True)
    i, j = p[:, 0] + AROUND_9, p[:, 1] + AROUND_9
    ok = (i >= 0) & (i < fine) & (j >= 0) & (j < fine)
    cell, over = j[ok].astype(int) * fine + i[ok].astype(int), {}
    for name, own in (("leaves", np.isin(p[ok, 3], LEAVES)), ("roof", p[ok, 3] == ROOF)):
        top = np.full(fine * fine, -np.inf)
        np.maximum.at(top, cell[own], p[ok, 2][own])
        over[name] = np.where(np.isinf(top), 0, top - floor.ravel()).reshape(fine, fine)

    def shape(b, size, more=0.0, shift=(0, 0)):
        """The dots of a picture of the square that a band covers, or its shadow."""
        way = np.gradient(b["middle"], axis=0)
        way /= np.hypot(*way.T)[:, None]
        out = np.stack([-way[:, 1], way[:, 0]], 1) * (b["half"] + more)[:, None]
        i, j = (np.clip(((b["middle"][:, k] + AROUND_9) / GROUND_9).astype(int), 0, n - 1) for k in (0, 1))
        middle = b["middle"] + (b["high"] - np.minimum(low[j, i], 9.5))[:, None] * shift
        drawn = PIL.Image.new("1", (size, size))
        PIL.ImageDraw.Draw(drawn).polygon([tuple((q + AROUND_9) * size / fine) for q in np.concatenate([middle + out, (middle - out)[::-1]])], fill=1)
        return np.asarray(drawn)

    covered = np.any([shape(b, fine, 0.8) for b in bands], 0)
    # Buildings: whatever the survey calls a roof and is bigger than a car port.
    roofs_ = nd.binary_opening(nd.binary_closing((over["roof"] > 2.2) & ~covered, iterations=2), iterations=2)
    marks, count = nd.label(roofs_)
    built = []
    for own in (marks == k for k in range(1, count + 1)):
        if own.sum() < 60:
            continue
        rings = contourpy.contour_generator(z=nd.gaussian_filter(np.pad(own, 1).astype(float), 0.8)).lines(0.5)
        line = ring([(float(x) - 0.5 - AROUND_9, float(y) - 0.5 - AROUND_9) for x, y in max(rings, key=len)], 1.2)[:-1]
        built.append((line, float(np.median(over["roof"][own & (over["roof"] > 2)]))))

    # ---- The photograph of 2010, laid into the column's frame.
    def photo(name, half, size, turned=True):
        r = half * math.sqrt(2) + 4 if turned else half
        a = tifffile.imread(fetch(name, NAIP_2010, bbox=",".join(f"{v:.6f}" for v in box_of(r)), bboxSR=4326, imageSR=4326, size="2048,2048", format="tiff", bandIds="0,1,2,3", adjustAspectRatio="false", f="image")).astype(float)
        if not turned:
            return a
        u = (np.arange(size) + 0.5) / size * 2 * half - half
        x, z = np.meshgrid(u, u)
        e, n_ = -x * cos + z * sin, x * sin + z * cos
        at = [(r - n_) / (2 * r) * a.shape[0] - 0.5, (e + r) / (2 * r) * a.shape[1] - 0.5]
        return np.stack([nd.map_coordinates(a[..., k], at, order=1, mode="nearest") for k in range(4)], -1)

    air = photo("air/austin-near-2010.tif", AROUND_9, DOTS_9)
    green = (air[..., 3] - air[..., 0]) / np.maximum(1, air[..., 3] + air[..., 0])
    leafy = nd.zoom(green, fine / DOTS_9, order=1, mode="nearest", grid_mode=True)
    trees = [(x - AROUND_9, z - AROUND_9, h, w) for x, z, h, w in crowns(over["leaves"], leafy > np.percentile(leafy, 55), nd.binary_dilation(roofs_, iterations=2) | covered)]

    # ---- Lighting masts: high up, on their own, over nothing.
    q = p[(p[:, 3] == 1) & (p[:, 2] > 42) & (abs(p[:, :2]) < AROUND_9 - 1).all(1)]
    cells_ = nd.label(np.histogram2d(q[:, 0], q[:, 1], [np.arange(-AROUND_9, AROUND_9 + 1, 2)] * 2)[0] > 0, np.ones((3, 3)))[0]
    own = cells_[tuple(((q[:, k] + AROUND_9) / 2).astype(int) for k in (0, 1))]
    masts = [(*c[:, :2].mean(0), float(c[:, 2].max())) for c in (q[own == k] for k in range(1, own.max() + 1)) if len(c) > 5 and np.ptp(c[:, :2], axis=0).max() < 6]
    print(len(built), "buildings,", len(trees), "trees and", len(masts), "lighting masts within", AROUND_9, "m")

    # ---- What bridges and their shadows hide on the photograph goes on from round about, coarse first and then finer.
    def patched(a, w):
        a, w, levels = np.where(w[..., None], a, 0), w.astype(float), []
        while min(w.shape) > 4:
            levels.append((a, w))
            h_, w_ = (v // 2 * 2 for v in w.shape)
            half_ = lambda v: v[:h_, :w_].reshape(h_ // 2, 2, w_ // 2, 2, *v.shape[2:]).sum(axis=(1, 3))
            a, w = half_(a), half_(w)
        out = a / np.maximum(w, 1e-9)[..., None]
        for a, w in reversed(levels):
            up = nd.zoom(out, (a.shape[0] / out.shape[0], a.shape[1] / out.shape[1], 1), order=1, mode="nearest", grid_mode=True)
            k = np.minimum(1, w)[..., None]
            out = a / np.maximum(w, 1e-9)[..., None] * k + up * (1 - k)
        return out

    stood = [b for b in bands if b["stood"] and not b.get("road")]
    hidden = np.any([shape(b, DOTS_9, 1.6) for b in stood] + [shape(b, DOTS_9, 1.0, np.array(SHADOW_9) * k) for b in stood for k in (0.5, 0.85, 1)], 0)
    # Cars that drove there that day: small spots much lighter or darker than the road round them.
    light = air[..., :3].mean(-1)
    odd = abs(light - nd.zoom(nd.median_filter(light[::4, ::4], 7), 4, order=1, mode="nearest", grid_mode=True)) > 34
    hidden |= nd.binary_dilation(odd & (nd.gaussian_filter(green, 2) < np.percentile(green, 45)), iterations=2)
    # SH 71 lies in a cut with paved sides. Its floor goes on as floor, and what lies above as what lies above.
    up_there = nd.zoom(nd.maximum_filter(low, 25), DOTS_9 / n, order=1, mode="nearest", grid_mode=True) - nd.zoom(low, DOTS_9 / n, order=1, mode="nearest", grid_mode=True)
    deep = up_there > 5.6
    whole = np.where(deep[..., None], patched(air[..., :3], ~hidden & deep & (green < 0.05)), patched(air[..., :3], ~hidden & ~deep))
    whole = woven(air[..., :3], whole, hidden, deep)
    folder = HERE.parent / "media/air"
    save = lambda a, name, quality: PIL.Image.fromarray(a.clip(0, 255).round().astype("u1")).save(folder / name, quality=quality, method=6)
    save(whole, "austin-2010.webp", 64)
    half_mile = photo("air/austin-2010-round.tif", ROUND_PLANT, 0, turned=False)[..., :3]
    PIL.Image.fromarray(half_mile.clip(0, 255).round().astype("u1")).resize((1536, 1536), PIL.Image.LANCZOS).save(folder / "austin-2010-round.webp", quality=50, method=6)
    far = photo("air/austin-wide-2010.tif", 4 * ROUND_PLANT, 0, turned=False)[..., :3]
    PIL.Image.fromarray(far.clip(0, 255).round().astype("u1")).resize((1024, 1024), PIL.Image.LANCZOS).save(folder / "austin-2010-far.webp", quality=48, method=6)

    all_ = lambda *v: [round(float(x)) for x in v]
    write("interchange.json", dict(
        half=AROUND_9, ground=steps(low * 10),
        bands=[dict(name=b["name"], stood=b["stood"], **({"bridge": b["bridge"], "at": all_(*b["at"])} if "bridge" in b else {}), **({"road": True} if "road" in b else {}),
                    line=[v for (x, z), h, y, f in zip(b["middle"], b["half"], b["high"], b["slope"]) for v in all_(x * 100, z * 100, y * 100, h * 100, f * 1000)]) for b in bands],
        columns={name: [v for q in list_ for v in all_(*(c * 10 for c in q))] for name, list_ in COLUMNS_9.items()},
        joints={name: [round(v * by) for q in list_ for v, by in zip(q, (10, 100))] for name, list_ in JOINTS_9.items()},
        buildings=[all_(tall * 10, *(v * 10 for q in line for v in q)) for line, tall in built],
        trees=[v for x, z, h, w in trees for v in all_(x * 10, z * 10, h * 10, w * 10)],
        masts=[all_(x * 10, z * 10, y * 10) for x, z, y in masts]))

    # ---- The half mile round it, the way San Antonio's plants have theirs. The cubes of this survey are three times as wide.
    box = box_of(ROUND_PLANT)

    def apart(x, y):
        a, b = place(x - ROUND_PLANT + COLUMN_9[0], y - ROUND_PLANT + COLUMN_9[1])
        return max(abs(a), abs(b)) < AROUND_9

    measured("austin", box, lambda lon, lat: ((lon - box[0]) * east, (lat - box[1]) * north), points(ROUND_PLANT, (0, 11)), only_seen=True, apart=apart)


def column():
    """
    The column's five days: FrankenSim's cross-section every six hours, and beside it what the University of Texas read in the
    column and what the state's own program told, both kept in the solver's case. The solution is the solver's output, in the
    cache as fsim/austin-column-9.json. In workers/fsim: cargo run --release -- solve cases/austin-column-9.json --inputs LOD1
    """
    solved = json.loads((CACHE / "fsim/austin-column-9.json").read_text())
    case = json.loads((REPO / "workers/fsim/cases/austin-column-9.json").read_text())
    nums = lambda text: [None if v == "-" else float(v) for v in text.split()]
    f = lambda c: c * 9 / 5 + 32
    tenths = lambda values: [None if v is None else round(v * 10) for v in values]
    hours = [int(v) for v in solved["hours"].split()] if isinstance(solved["hours"], str) else [int(v) for v in solved["hours"]]
    assert hours == list(range(1, len(hours) + 1)) and solved["inputs"] == "LOD1"
    fields = solved["fields"]
    assert [int(q["hour"]) for q in fields] == list(range(6, 6 * len(fields) + 1, 6))
    seen = {(s["name"], s["corner"]): nums(s["f"]) for s in case["measured"]["sensors"]}
    told = {(s["name"].split()[0], s["name"].split()[1]): nums(s["temperature_c"]) for s in solved["sensors"]}
    assert seen.keys() == told.keys()
    start = case["weather"]["start_local"]
    placed = case["placed"]["local_time"]
    assert start[:10] == placed[:10] and start.endswith("T00:00") and case["weather"]["step_min"] in (15, "15")
    clock = int(placed[11:13]) + int(placed[14:16]) / 60
    # The day's total so far, which starts over at midnight: what it gains in an hour is the hour's mean sunlight.
    total = nums(case["weather"]["solar_wh_m2_today"])
    gained = [max(0.0, b - a) if b >= a else b for a, b in zip([0.0] + total, total)]
    sun = []
    for h in range(len(hours)):
        i = round((clock + h) * 4)
        sun.append(round(sum(gained[i + 1:i + 5])))
    grid = lambda text: [round(v, 4) for v in nums(text)]
    write("column.json", dict(
        frankensim=solved["frankensim"], tetrahedra=int(solved["mesh_tetrahedra"]), step_min=int(solved["settings"]["step_min"]),
        placed=placed, stripped_h=int(case["placed"]["stripped_h"]),
        # Metres from the two outer faces to the middle; the fields run along the second within each step of the first.
        x=grid(solved["lines_m"][0]), z=grid(solved["lines_m"][1]),
        hours=[int(q["hour"]) for q in fields],
        f=[tenths(map(f, nums(q["temperature_c"]))) for q in fields],
        age=[tenths(nums(q["equivalent_age_h"])) for q in fields],
        air=tenths(map(f, nums(solved["air_c"]))), sun=sun,
        works=tenths(next(nums(p["f"]) for p in case["concreteworks_centre"]["predicted"] if p["name"] == "LOD1")),
        cylinders=[[int(a), int(p)] for a, p in zip(nums(case["cylinder_psi"]["age_h"]), nums(case["cylinder_psi"]["f_c"]))],
        # In inches from the narrow face and from the wide face that its bar runs toward.
        probes=[dict(name=s["name"], corner=s["corner"], at=[float(v) for v in s["at_in"]],
                     seen=tenths(seen[s["name"], s["corner"]]), told=tenths(f(v) for v in told[s["name"], s["corner"]]))
                for s in case["measured"]["sensors"]],
    ))


LOOK = sys.argv.pop() if len(sys.argv) > 3 and "/" in sys.argv[-1] else ""
STEPS = {"pittsburgh": pittsburgh, "country": country, "yards": yards, "rails": rails, "ways": ways, "regions": regions, "tape": tape, "san-antonio": san_antonio, "rounds": rounds, "drives": drives, "grounds": grounds, "rises": rises, "austin": austin, "column": column, "colors": colors, "near": near, "around": around}
for step in sys.argv[2:] or STEPS:
    STEPS[step]()
