"""Rebuild austin-column-8.json and austin-column-9.json from the report they come from.

    python3 -I extract_austin.py REPORT.pdf OUT_DIR

The report is TxDOT 5-4563-01-1 (2011), https://library.ctr.utexas.edu/ctr-publications/5-4563-01-1.pdf. Its charts
are vector drawings, so the measured curves are read from the drawn paths, not from pixels. The numbers typed in below
come from its tables and from the ConcreteWorks input screens in appendices D and E. Needs `mutool` (MuPDF).
"""
import hashlib
import json
import pathlib
import re
import subprocess
import sys

SHA256 = "33e250ea507f43f90c6c7f396641befc7d581aba1bc53fb8d13852ba083401df"
TOKEN = re.compile(r"[MLHVCZ]|-?(?:\d+\.?\d*|\.\d+)(?:e-?\d+)?")
SOURCE = {
    "title": "ConcreteWorks Implementation: Final Report, FHWA/TX-12/5-4563-01-1",
    "url": "https://library.ctr.utexas.edu/ctr-publications/5-4563-01-1.pdf",
    "sha256": SHA256,
    "bytes": "16340317",
}
# Chart areas in page points, y down: (x at 0, x at the end, span, y at v0, v0, y at v1, v1).
UPPER, LOWER = (319.68, 137.94), (588.48, 406.74)
SOLAR_Y = (261.18, 79.44)
HOURS_8, HOURS_9 = (149.70, 419.16, 168), (149.34, 418.92, 168)
TOP, BOTTOM = (266.22, 81.48), (535.02, 350.28)
MODEL_8, MODEL_9 = (149.34, 418.92, 72, (339.24, 154.50)), (149.34, 418.92, 72, (266.22, 81.48))


def page(pdf, number):
    """The drawn paths of a page, in drawing order: a list of sub-paths per path, as (x, y) points."""
    svg = subprocess.run(["mutool", "draw", "-q", "-F", "svg", "-o", "-", pdf, str(number)], check=True,
                         capture_output=True, text=True).stdout
    out = []
    for tag in re.findall(r"<path ([^>]*)/>", svg[svg.index("</defs>"):]):
        at = dict(re.findall(r'([\w:-]+)="([^"]*)"', tag))
        if "transform" in at:
            a, b, c, d, e, f = (float(v) for v in TOKEN.findall(at["transform"].split("(")[1]))
            out.append([[(a * x + c * y + e, b * x + d * y + f) for x, y in s] for s in flatten(at["d"])])
    return out


def flatten(d):
    """Sub-paths of an absolute path string, each curve cut into eight chords."""
    tok, i, cmd, cur, subs, x, y = TOKEN.findall(d), 0, "", [], [], 0.0, 0.0
    while i < len(tok):
        if tok[i].isalpha():
            cmd = tok[i]
            i += 1
        if cmd == "Z":
            subs.append(cur + cur[:1])
            cur = []
            continue
        n = {"M": 2, "L": 2, "H": 1, "V": 1, "C": 6}[cmd]
        a = [float(v) for v in tok[i:i + n]]
        i += n
        if cmd == "M":
            if cur:
                subs.append(cur)
            cur, cmd = [], "L"
        if cmd == "C":
            for k in range(1, 9):
                t, u = k / 8, 1 - k / 8
                w = (u**3, 3 * u * u * t, 3 * u * t * t, t**3)
                cur.append((w[0] * x + w[1] * a[0] + w[2] * a[2] + w[3] * a[4],
                            w[0] * y + w[1] * a[1] + w[2] * a[3] + w[3] * a[5]))
            x, y = a[4], a[5]
        else:
            x, y = (a[0], y) if cmd == "H" else (x, a[0]) if cmd == "V" else (a[0], a[1])
            cur.append((x, y))
    return subs + ([cur] if cur else [])


def curve(paths, index, axis, y, v, hours):
    """A drawn line's value at each hour: the middle of the stroke, or the nearest drawn part of a dashed line."""
    x0, x1, span = axis
    edges = [e for i in index for s in paths[i] for e in zip(s, s[1:]) if e[0][0] != e[1][0]]
    out = []
    for h in hours:
        for off in (0, .05, -.05, .1, -.1, .2, -.2, .4, -.4, .7, -.7, 1, -1, 1.4, -1.4):
            at = x0 + (h + off) / span * (x1 - x0)
            cross = [p[1] + (q[1] - p[1]) * (at - p[0]) / (q[0] - p[0]) for p, q in edges
                     if min(p[0], q[0]) <= at <= max(p[0], q[0])]
            if cross:
                mid = (min(cross) + max(cross)) / 2
                value = v[0] + (mid - y[0]) / (y[1] - y[0]) * (v[1] - v[0])
                out.append(f"{value:.1f}".replace("-0.0", "0.0"))
                break
        else:
            raise SystemExit(f"path {index}: nothing drawn near hour {h}")
    return " ".join(out)


def logged(series):
    """A sensor's curve up to its failure: a dead sensor drops to 0 F at the foot of the chart."""
    v = [float(x) for x in series.split()]
    if 0.0 not in v:
        return series
    end = v.index(0.0)
    while v[end - 1] - v[end] > 3:
        end -= 1
    return " ".join(series.split()[:end])


def circles(paths, y, v, digits):
    """The 577 observations of one weather chart: six days of drawn circles, 15 minutes apart, from midnight."""
    found = []
    for subs in paths:
        xs, ys = [p[0] for s in subs for p in s], [p[1] for s in subs for p in s]
        cx, cy = (min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2
        small = 2.5 < max(xs) - min(xs) < 5 and 2.5 < max(ys) - min(ys) < 5
        if small and cx < 430 and min(y) - 4 < cy < max(y) + 4:
            found.append((cx, v[0] + (cy - y[0]) / (y[1] - y[0]) * (v[1] - v[0])))
    found.sort()
    step = (found[-1][0] - found[0][0]) / 576
    if len(found) != 577 or any(abs(x - found[0][0] - k * step) > step / 2 for k, (x, _) in enumerate(found)):
        raise SystemExit(f"expected 577 evenly spaced observations, found {len(found)}")
    return " ".join(f"{max(0.0, value) + 0.0:.{digits}f}" for _, value in found)


def inputs(rows):
    """The hydration and thermal inputs of ConcreteWorks' four levels of detail, as its screens show them."""
    keys = ("name", "activation_j_mol", "tau_h", "beta", "alpha_u", "hu_j_kg", "k_btu_h_ft_f", "cp_aggregate_btu_lb_f")
    return [dict(zip(keys, row.split())) for row in rows]


def column_8(pdf):
    bars, model, air, sun = (page(pdf, n) for n in (68, 69, 183, 184))
    hours, temps = range(1, 141), (20, 160)
    line = lambda i, y: logged(curve(bars, [i], HOURS_8, y, temps, hours))
    d = lambda depth: [f"{depth * 61 / 45:.2f}", str(depth)]
    axis = MODEL_8[:3]
    return {
        "case": "austin-column-8",
        "what": "IH 35 / SH 71 interchange, Austin, Texas: column 8 of ramp WBSB, 10 ft 2 in by 7 ft 6 in, 53 ft up",
        "source": SOURCE,
        "read_from": "Tables 3.9, 3.13, 5.1, 5.2; pp. 47-53; figures 5.4, 5.7-5.9, D-1 to D-3, D-5 to D-14",
        "caveats": [
            "The cement samples behind LOD 2 to 4 were probably contaminated with fly ash (p. 64); LOD 1 uses none.",
            "Of 29 sensors 22 failed (p. 51); a curve here stops where its sensor did.",
            "The text says 3:30 a.m. (p. 51); ConcreteWorks was given 4 a.m.",
        ],
        "site": {"latitude_deg": "30.22"},
        "section": {"width_in": "122", "depth_in": "90"},
        "placed": {"local_time": "2010-11-18T03:30", "temperature_f": "64", "stripped_h": "101"},
        "mix_lb_per_yd3": {"cement": "428.0", "fly_ash": "107.5", "water": "231.2", "coarse": "1934.0",
                           "fine": "1356.0"},
        "inputs": inputs([
            "LOD1 35958.4 16.231 0.965 0.74846 448602 1.84 0.20",
            "LOD2 36594.4 19.801 1.138 0.76846 410244 2.46 0.20",
            "LOD3 48838.5 13.481 1.097 0.78246 469159 2.46 0.20",
            "LOD4 27122 18.483 1.032 0.868 435953 2.46 0.20",
        ]),
        "weather": {"start_local": "2010-11-18T00:00", "step_min": "15",
                    "air_f": circles(air, UPPER, (40, 90), 1), "wind_mph": circles(air, LOWER, (0, 16), 1),
                    "solar_wh_m2_today": circles(sun, SOLAR_Y, (0, 5000), 0)},
        "cylinder_psi": {"age_h": "12 24 72 168 336 672", "f_c": "164 1712 4235 4990 5643 6634"},
        "measured": {"from_h": "1", "step_h": "1", "sensors": [
            {"name": "C", "corner": "centre", "at_in": ["61", "45"], "f": line(7, TOP)},
            {"name": "D9", "corner": "south", "at_in": d(9), "f": line(8, TOP)},
            {"name": "D7", "corner": "south", "at_in": d(7), "f": line(9, TOP)},
            {"name": "D5", "corner": "south", "at_in": d(5), "f": line(10, TOP)},
            {"name": "D3", "corner": "south", "at_in": d(3), "f": line(11, TOP)},
            {"name": "D1", "corner": "south", "at_in": d(1), "f": line(12, TOP)},
            {"name": "D17", "corner": "north", "at_in": d(17), "f": line(29, BOTTOM)},
            {"name": "D7", "corner": "north", "at_in": d(7), "f": line(30, BOTTOM)},
            {"name": "D5", "corner": "north", "at_in": d(5), "f": line(31, BOTTOM)},
            {"name": "D3", "corner": "north", "at_in": d(3), "f": line(32, BOTTOM)},
            {"name": "D1", "corner": "north", "at_in": d(1), "f": line(33, BOTTOM)},
        ]},
        "concreteworks_centre": {"from_h": "1", "step_h": "1", "predicted": [
            {"name": f"LOD{n}", "f": curve(model, [45 - n], axis, MODEL_8[3], (0, 160), range(1, 73))}
            for n in (1, 2, 3, 4)]},
    }


def column_9(pdf):
    faces, diagonals, model, air, sun = (page(pdf, n) for n in (77, 78, 79, 193, 194))
    hours, temps = range(1, 132), (20, 160)
    line = lambda paths, i, y: logged(curve(paths, i, HOURS_9, y, temps, hours))
    d = lambda depth: [f"{depth * 71 / 45:.2f}", str(depth)]
    sensors = [{"name": "C", "corner": "centre", "at_in": ["71", "45"], "f": line(faces, [7, 8], TOP)}]
    for corner, y, first in (("south", TOP, 9), ("north", BOTTOM, 37)):
        for k, depth in enumerate((20, 12, 8, 6, 4)):
            i = first + 2 * k
            sensors.append({"name": f"F{depth}", "corner": corner, "at_in": ["71", str(depth)],
                            "f": line(faces, [i, i + 1], y)})
    for corner, y, index in (("south", TOP, ([9, 10], [11, 12], [13, 14], [15, 16], [17, 18])),
                             ("north", BOTTOM, ([37], [39], [41, 42], [43, 44], [45, 46]))):
        for i, depth in zip(index, (17, 9, 5, 3, 1)):
            sensors.append({"name": f"D{depth}", "corner": corner, "at_in": d(depth), "f": line(diagonals, i, y)})
    axis = MODEL_9[:3]
    return {
        "case": "austin-column-9",
        "what": "IH 35 / SH 71 interchange, Austin, Texas: column 9 of ramp WBSB, 11 ft 10 in by 7 ft 6 in, 75 ft up",
        "source": SOURCE,
        "read_from": "Tables 3.9, 3.14, 5.6, 5.7; pp. 54-63; figures 5.15, 5.18-5.22, E-1 to E-3, E-5 to E-14",
        "caveats": [
            "The cement samples behind LOD 2 to 4 were probably contaminated with fly ash (p. 64); LOD 1 uses none.",
            "Each wide face has an inset 3 ft wide and 3 in deep behind insulating formwork. The section here is the "
            "plain rectangle the report models, so the F sensors, which sit behind the inset, read warmer than it can.",
            "The text says 12:30 p.m. (p. 60), and the air temperature drawn beside the sensors agrees with the "
            "weather station to 0.24 F from that time; ConcreteWorks was given 1 p.m.",
        ],
        "site": {"latitude_deg": "30.22"},
        "section": {"width_in": "142", "depth_in": "90"},
        "placed": {"local_time": "2010-12-20T12:30", "temperature_f": "71", "stripped_h": "120"},
        "mix_lb_per_yd3": {"cement": "431.5", "fly_ash": "107.5", "water": "231.2", "coarse": "1906.0",
                           "fine": "1348.0"},
        "inputs": inputs([
            "LOD1 35959.0 16.207 0.965 0.74846 448776 1.84 0.20",
            "LOD2 36332.2 17.786 1.116 0.77246 436329 2.45 0.20",
            "LOD3 46722.0 14.034 1.095 0.78046 443901 2.45 0.20",
            "LOD4 26914 18.495 0.812 0.895 462578 2.45 0.20",
        ]),
        "weather": {"start_local": "2010-12-20T00:00", "step_min": "15",
                    "air_f": circles(air, UPPER, (30, 80), 1), "wind_mph": circles(air, LOWER, (0, 16), 1),
                    "solar_wh_m2_today": circles(sun, SOLAR_Y, (0, 3000), 0)},
        "cylinder_psi": {"age_h": "12 24 72 168 336 672", "f_c": "292 2117 4039 4879 5748 6454"},
        "measured": {"from_h": "1", "step_h": "1", "sensors": sensors},
        "concreteworks_centre": {"from_h": "1", "step_h": "1", "predicted": [
            {"name": f"LOD{n}", "f": curve(model, [46 - n], axis, MODEL_9[3], (0, 160), range(1, 73))}
            for n in (1, 2, 3, 4)]},
    }


if __name__ == "__main__":
    report, out = sys.argv[1], pathlib.Path(sys.argv[2])
    if hashlib.sha256(pathlib.Path(report).read_bytes()).hexdigest() != SHA256:
        raise SystemExit("not the report these page positions were read from")
    for case in (column_8(report), column_9(report)):
        (out / f"{case['case']}.json").write_text(json.dumps(case, indent=1) + "\n")
        print(case["case"], "written")
