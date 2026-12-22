"""Turns public records into the small files the labs draw from.

    uv run --with openpyxl --with pyshp --with numpy --with tifffile python data/make.py CACHE

CACHE is any folder outside the repository. Each source is downloaded into its own folder there, once. Everything else
comes from the repository's own archive of first prints. Writes pittsburgh.json, country.json and tape.json next to this
file. Nothing here is estimated: every number is copied, converted or added up from the record it names.
"""

import base64, collections, io, json, math, pathlib, re, sys, urllib.parse, urllib.request, zipfile

import numpy as np
import openpyxl
import shapefile
import tifffile

HERE = pathlib.Path(__file__).resolve().parent
REPO = HERE.parent.parent
CACHE = pathlib.Path(sys.argv[1]).resolve()
assert REPO not in CACHE.parents and CACHE != REPO, "keep the downloads out of the repository"


def fetch(name, url, **query):
    path = CACHE / name
    if not path.exists():
        path.parent.mkdir(parents=True, exist_ok=True)
        if query:
            url += "?" + urllib.parse.urlencode(query)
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
        interpolation="RSP_BilinearInterpolation", f="image",
    )
    a = tifffile.imread(path).astype(float)
    assert a.shape == (rows, cols), a.shape
    return np.where((a > -100) & (a < 9000), a, 0)


# ---------------------------------------------------------------- Pittsburgh
WEST, SOUTH, EAST, NORTH = -80.045, 40.415, -79.935, 40.470
PER_LON, PER_LAT = 111_320 * math.cos(math.radians((SOUTH + NORTH) / 2)), 111_132
WIDE, TALL = (EAST - WEST) * PER_LON, (NORTH - SOUTH) * PER_LAT
COLS, ROWS, FLOOR = 240, 158, 205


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
             ALLEGH="Allegheny", ALLEG="Allegheny", MONONG="Monongahela", BUSWY="Busway", TWP="Township", PKWY="Parkway", DR="Drive", EXT="Extension", ACC="access", NS="Norfolk Southern", FT="Fort")


def words(text):
    text = re.sub(r"\bSR 0*(\d+)", r"Route \1", " ".join(text.replace(".", ". ").split()))
    out = []
    for i, w in enumerate(text.split()):
        bare = w.strip(".,()").upper()
        if bare in WORDS and (i or bare not in ("N", "S", "E", "W", "R")):
            w = WORDS[bare]
        elif w.isupper() and not re.match(r"^(I-\d+|CSX|SR|US|PAT|LRT|N-S|N&S|RR|[A-Z]|II+)$", w):
            w = w.capitalize() if not w.startswith("MC") else "Mc" + w[2:].capitalize()
        out.append(w)
    return " ".join(out).replace("Mcardle", "McArdle")


def pittsburgh():
    dem = relief("dem/pittsburgh.tif", (WEST, SOUTH, EAST, NORTH), COLS, ROWS)
    water = []
    for s in shapes("water/water.zip", "https://www2.census.gov/geo/tiger/TIGER2024/AREAWATER/tl_2024_42003_areawater.zip").iterShapeRecords():
        starts = list(s.shape.parts) + [len(s.shape.points)]
        for a, b in zip(starts, starts[1:]):
            pts = [here(*p) for p in s.shape.points[a:b]]
            if s.record["AWATER"] > 400_000 and any(0 <= x <= WIDE and 0 <= y <= TALL for x, y in pts):
                water.append(ring(pts, 6))
    lines = collections.defaultdict(list)
    for s in shapes("roads/roads.zip", "https://www2.census.gov/geo/tiger/TIGER2024/ROADS/tl_2024_42003_roads.zip").iterShapeRecords():
        kind = {"S1100": 0, "S1200": 1, "S1630": 1, "S1400": 2}.get(s.record["MTFCC"])
        if kind is not None:
            for run in clips([here(*p) for p in s.shape.points]):
                lines[kind].append(run)

    fields = "STRUCTURE_NUMBER_008,FACILITY_CARRIED_007,FEATURES_DESC_006A,LOCATION_009,OPEN_CLOSED_POSTED_041,OPERATING_RATING_064,INVENTORY_RATING_066,YEAR_BUILT_027,ADT_029,STRUCTURE_LEN_MT_049"
    got = json.loads(fetch(
        "nbi/bridges.json", "https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_National_Bridge_Inventory/FeatureServer/0/query",
        where="1=1", geometry=f"{WEST},{SOUTH},{EAST},{NORTH}", geometryType="esriGeometryEnvelope", inSR=4326, spatialRel="esriSpatialRelIntersects",
        outFields=fields, returnGeometry="true", outSR=4326, resultRecordCount=2000, f="json").read_text())
    assert not got.get("exceededTransferLimit")
    every = [(run, k) for k in (0, 1, 2) for run in lines[k]]

    def deck(x, y, long):
        """The stretch of the nearest road that a bridge of this length covers."""
        best = None
        for run, _ in every:
            for i, ((x0, y0), (x1, y1)) in enumerate(zip(run, run[1:])):
                dx, dy = x1 - x0, y1 - y0
                t = min(1, max(0, ((x - x0) * dx + (y - y0) * dy) / ((dx * dx + dy * dy) or 1)))
                d = math.hypot(x0 + t * dx - x, y0 + t * dy - y)
                if best is None or d < best[0]:
                    best = d, run, i, (x0 + t * dx, y0 + t * dy)
        _, run, i, at = best

        def walk(points, left):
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

        half = max(36, min(620, long)) / 2
        return walk(run[i::-1], half)[::-1] + [at] + walk(run[i + 1 :], half)

    bridges, shut = [], 0
    for f in got["features"]:
        a = f["attributes"]
        x, y = here(f["geometry"]["x"], f["geometry"]["y"])
        if a["OPEN_CLOSED_POSTED_041"] == "K":
            shut += 1
            continue
        if not a["OPERATING_RATING_064"] or not a["INVENTORY_RATING_066"]:
            continue
        lb = lambda t: math.floor(t * 2204.62262185)
        bridges.append(dict(
            id=a["STRUCTURE_NUMBER_008"].strip().lstrip("0"), name=words(a["FACILITY_CARRIED_007"]), over=words(a["FEATURES_DESC_006A"]),
            built=a["YEAR_BUILT_027"], cars=a["ADT_029"], most=lb(a["OPERATING_RATING_064"]), daily=lb(a["INVENTORY_RATING_066"]),
            posted=int(a["OPEN_CLOSED_POSTED_041"] == "P"), long=round(a["STRUCTURE_LEN_MT_049"]), at=[round(x), round(y)], deck=flat(thin(deck(x, y, a["STRUCTURE_LEN_MT_049"]), 2))))
    bridges.sort(key=lambda b: b["id"])
    assert len({b["id"] for b in bridges}) == len(bridges)

    got = json.loads(fetch(
        "buildings/tall.json", "https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/USA_Structures_View/FeatureServer/0/query",
        where="HEIGHT>9 AND SQMETERS>250", geometry=f"{WEST},{SOUTH},{EAST},{NORTH}", geometryType="esriGeometryEnvelope", inSR=4326, outFields="HEIGHT", returnGeometry="true",
        outSR=4326, geometryPrecision=6, resultRecordCount=2000, orderByFields="HEIGHT DESC", f="json").read_text())
    tall = []
    for f in got["features"]:
        outline = ring([here(*p) for p in f["geometry"]["rings"][0]], 4)
        if len(outline) > 3 and all(0 <= x <= WIDE and 0 <= y <= TALL for x, y in outline):
            tall.append([round(f["attributes"]["HEIGHT"]), *flat(outline[:-1])])
    print(len(bridges), "bridges", shut, "closed", len(tall), "buildings", {k: len(v) for k, v in lines.items()})
    for lb in (30000, 62000, 66000, 70000, 74000):
        print(lb, "over daily", sum(b["daily"] < lb for b in bridges), "over most", sum(b["most"] < lb for b in bridges))
    write("pittsburgh.json", dict(
        wide=round(WIDE), tall=round(TALL), cols=COLS, rows=ROWS, floor=FLOOR, land=pack(np.clip(dem - FLOOR, 0, 255).round()), shut=shut,
        water=[flat(w) for w in water], roads=[[flat(thin(r, t)) for r in lines[k]] for k, t in ((0, 4), (1, 5), (2, 12))], towers=tall, bridges=bridges))


# ---------------------------------------------------------------- The country
def albers(lon, lat, p1=math.radians(29.5), p2=math.radians(45.5), p0=math.radians(23), l0=math.radians(-96)):
    n = (math.sin(p1) + math.sin(p2)) / 2
    c = math.cos(p1) ** 2 + 2 * n * math.sin(p1)
    rho = lambda p: math.sqrt(c - 2 * n * math.sin(p)) / n
    t = n * (math.radians(lon) - l0)
    return 6371 * rho(math.radians(lat)) * math.sin(t), 6371 * (rho(p0) - rho(math.radians(lat)) * math.cos(t))


# USGS Minerals Yearbook 2023, table 5: the states in each district as USGS groups them. Its two halves of Texas are added.
DISTRICTS = [["ME NY PA", "Maine, New York, Pennsylvania"], ["IL", "Illinois"], ["IN OH", "Indiana, Ohio"], ["MI", "Michigan"], ["IA NE SD", "Iowa, Nebraska, South Dakota"], ["KS", "Kansas"],
             ["MO", "Missouri"], ["FL", "Florida"], ["GA MD VA WV", "Georgia, Maryland, Virginia, West Virginia"], ["SC", "South Carolina"], ["AL KY TN", "Alabama, Kentucky, Tennessee"],
             ["AR OK", "Arkansas and Oklahoma"], ["TX", "Texas"], ["AZ NM", "Arizona and New Mexico"], ["CO WY", "Colorado and Wyoming"],
             ["MT NV OR UT WA", "Montana, Nevada, Oregon, Utah, Washington"], ["CA", "California"]]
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
    plants = []
    for f in fac:
        if f["facility_id"] in tons and f["state"] in group:
            x, y = albers(f["longitude"], f["latitude"])
            city = f["city"].title().replace("Lasalle", "LaSalle")
            plants.append([city, f["state"], round(x), round(y), round(tons[f["facility_id"]]), group[f["state"]]])
    plants.sort(key=lambda p: (p[5], -p[4]))
    seen = collections.Counter(p[0] + p[1] for p in plants)
    count = collections.Counter()
    for p in plants:
        if seen[p[0] + p[1]] > 1:
            count[p[0] + p[1]] += 1
            p[0] += f" {count[p[0] + p[1]]}"

    keep, lines = [], []
    for s in shapes("states/states.zip", "https://www2.census.gov/geo/tiger/GENZ2023/shp/cb_2023_us_state_20m.zip").iterShapeRecords():
        if s.record["STUSPS"] in ("AK", "HI", "PR"):
            continue
        starts = list(s.shape.parts) + [len(s.shape.points)]
        for a, b in zip(starts, starts[1:]):
            pts = [albers(*p) for p in s.shape.points[a:b]]
            keep.append((group.get(s.record["STUSPS"], -1), pts))
            if len(pts) > 12:
                lines.append([group.get(s.record["STUSPS"], -1), *flat(ring(pts, 9))])
    west, east = min(x for _, r in keep for x, _ in r), max(x for _, r in keep for x, _ in r)
    south, north = min(y for _, r in keep for _, y in r), max(y for _, r in keep for _, y in r)
    cols, rows = 230, round(230 * (north - south) / (east - west))
    box = (-125, 24, -66, 50)
    dem = relief("dem/us.tif", box, 590, 260)
    # Read the heights where each cell of the flat map falls, by walking the globe finely and keeping what lands in it.
    total, hits = np.zeros((rows, cols)), np.zeros((rows, cols))
    for j in range(260):
        for i in range(590):
            x, y = albers(box[0] + (i + 0.5) / 10, box[3] - (j + 0.5) / 10)
            c, r = int((x - west) / (east - west) * cols), int((north - y) / (north - south) * rows)
            if 0 <= c < cols and 0 <= r < rows:
                total[r, c] += dem[j, i]
                hits[r, c] += 1
    land, zone = np.zeros((rows, cols), dtype=np.uint8), np.zeros((rows, cols), dtype=np.uint8)
    boxes = [(min(x for x, _ in r), max(x for x, _ in r), min(y for _, y in r), max(y for _, y in r), g, r) for g, r in keep]
    for r in range(rows):
        for c in range(cols):
            x, y = west + (c + 0.5) / cols * (east - west), north - (r + 0.5) / rows * (north - south)
            home = next((g for a, b, lo, hi, g, edge in boxes if a <= x <= b and lo <= y <= hi and inside(x, y, [edge])), None)
            if home is not None:
                zone[r, c] = home + 1
                land[r, c] = 1 + min(254, max(0, total[r, c] / max(1, hits[r, c])) / 14)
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
    write("country.json", dict(west=round(west), east=round(east), south=round(south), north=round(north), cols=cols, rows=rows, land=pack(land), zone=pack(zone), states=lines, plants=plants, districts=districts))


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


for step in sys.argv[2:] or ("pittsburgh", "country", "tape"):
    {"pittsburgh": pittsburgh, "country": country, "tape": tape}[step]()
