#!/usr/bin/env python3
"""What moves the temperature in the two Austin columns: each input of the model changed alone (plan §44.23, BD-109).

    python3 -I tools/twin/heat_moves.py --check | --write      needs numpy, and takes about a minute

`workers/fsim/reference/section2d.py` solves the columns again and again. It agrees with FrankenSim within half a degree
Fahrenheit at every thermometer. Each number is multiplied by 1.1 and by 0.9, both temperatures are moved by 5 °F, and
everything else stays. Nothing is fitted, and no thermometer is read: a row says what the model does, not what is true.

The result goes to `archive/twin/fsim/moves.json`, with the SHA-256 of the program and of both cases. `heat_table.py`
takes it into its table and refuses it when one of these files has changed.
"""

import argparse
import copy
import functools
import hashlib
import importlib.util
import json
from multiprocessing import get_context
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
WORKER = ROOT / "workers/fsim"
KEPT = ROOT / "archive/twin/fsim/moves.json"
MODEL = WORKER / "reference/section2d.py"
COLUMNS = ("austin-column-8", "austin-column-9")
INPUTS, SUN, CELLS = "LOD1", 0.45, 16  # the input set and the sunlight of the solutions
SHARE, DEGREES = 0.1, 5.0
OF_THE_CEMENT = {
    "heat of a pound of cement and fly ash": "hu_j_kg",
    "share of it that reacts in the end": "alpha_u",
    "hours that the reaction takes (tau)": "tau_h",
    "how sharply it sets in (beta)": "beta",
    "how much warmth speeds it up (activation energy)": "activation_j_mol",
    "heat conductivity": "k_btu_h_ft_f",
    "heat capacity of the aggregate": "cp_aggregate_btu_lb_f",
}
OTHERS = ("pounds of cement and fly ash", "width and depth", "wind", "sunlight", "temperature at placing",
          "temperature of the air")
WHAT = (*OF_THE_CEMENT, *OTHERS)


@functools.cache
def model():
    spec = importlib.util.spec_from_file_location("section2d", MODEL)
    found = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(found)
    return found


def changed(case, given, what, sign):
    """The case, its inputs and its sunlight with one of them changed: up for +1, down for -1, none for 0."""
    case, given, sun, factor = copy.deepcopy(case), dict(given), SUN, 1 + SHARE * sign
    scaled = lambda series: " ".join(repr(float(v) * factor) for v in series.split())
    if what in OF_THE_CEMENT:
        given[OF_THE_CEMENT[what]] = float(given[OF_THE_CEMENT[what]]) * factor
    elif what == "pounds of cement and fly ash":
        for part in ("cement", "fly_ash"):
            case["mix_lb_per_yd3"][part] = float(case["mix_lb_per_yd3"][part]) * factor
    elif what == "width and depth":  # each thermometer keeps its share of the way from the corner to the centre
        for side in ("width_in", "depth_in"):
            case["section"][side] = float(case["section"][side]) * factor
        for sensor in case["measured"]["sensors"]:
            sensor["at_in"] = [float(v) * factor for v in sensor["at_in"]]
    elif what == "wind":
        case["weather"]["wind_mph"] = scaled(case["weather"]["wind_mph"])
    elif what == "sunlight":
        sun *= factor
    elif what == "temperature at placing":
        case["placed"]["temperature_f"] = float(case["placed"]["temperature_f"]) + DEGREES * sign
    elif what == "temperature of the air":
        case["weather"]["air_f"] = " ".join(repr(float(v) + DEGREES * sign) for v in case["weather"]["air_f"].split())
    else:
        raise ValueError(what)
    return case, given, sun


def solve(job):
    """The centre's peak, and the most by which the centre was above any other thermometer while that one worked."""
    name, what, sign = job
    case = json.loads((WORKER / f"cases/{name}.json").read_text(encoding="utf-8"))
    given = next(i for i in case["inputs"] if i["name"] == INPUTS)
    hours = {f"{s['name']} {s['corner']}": len(s["f"].split()) for s in case["measured"]["sensors"]}
    case, given, sun = changed(case, given, what, sign)
    got = model().run(case, given, cells=CELLS, sun=sun)
    centre = got.pop("C centre")
    ahead = max(c - o for place, other in got.items() for c, o in zip(centre[:hours[place]], other))
    return max(centre), ahead


def show(value):
    """A tenth of a degree, and never a negative zero."""
    return f"{round(value, 1) + 0.0:.1f}"


def digests():
    files = [MODEL, *(WORKER / f"cases/{name}.json" for name in COLUMNS)]
    return {path.relative_to(ROOT).as_posix(): hashlib.sha256(path.read_bytes()).hexdigest() for path in files}


def build(columns=COLUMNS, what=WHAT, workers=4):
    jobs = [(name, one, sign) for name in columns for one in what for sign in (1, -1)]
    jobs += [(name, what[0], 0) for name in columns]
    if workers > 1:
        with get_context("spawn").Pool(workers) as pool:
            found = dict(zip(jobs, pool.map(solve, jobs, chunksize=1)))
    else:
        found = dict(zip(jobs, map(solve, jobs)))
    out = {}
    for name in columns:
        base, rows = found[name, what[0], 0], []
        for one in what:
            up, down = found[name, one, 1], found[name, one, -1]
            by = f"{DEGREES:.0f} F" if one.startswith("temperature") else f"{SHARE:.0%}"
            rows.append({"input": one, "by": by,
                         "centre_peak_f": [show(x[0] - base[0]) for x in (up, down)],
                         "widest_difference_f": [show(x[1] - base[1]) for x in (up, down)]})
        rows.sort(key=lambda row: -abs(float(row["centre_peak_f"][0])))
        out[name] = rows
    return out


def same(kept, found):
    """Whether two results agree within a tenth of a degree: another numpy may round the last digit otherwise."""
    flat = lambda rows: {(r["input"], r["by"], k, n): float(v) for r in rows for k in
                         ("centre_peak_f", "widest_difference_f") for n, v in enumerate(r[k])}
    return kept.keys() == found.keys() and all(
        flat(kept[name]).keys() == flat(rows).keys()
        and all(abs(flat(kept[name])[key] - value) < 0.15 for key, value in flat(rows).items())
        for name, rows in found.items())


def main():
    parser = argparse.ArgumentParser(allow_abbrev=False)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--check", action="store_true")
    action.add_argument("--write", action="store_true")
    args = parser.parse_args()
    found = {"made_from": digests(), "columns": build()}
    if args.write:
        text = json.dumps(found, ensure_ascii=False, indent=None, separators=(",", ":"))
        KEPT.write_text(text.replace('{"input"', '\n{"input"') + "\n", encoding="utf-8")
    else:
        kept = json.loads(KEPT.read_text(encoding="utf-8"))
        if kept["made_from"] != found["made_from"] or not same(kept["columns"], found["columns"]):
            print(f"{KEPT} is not what the model gives; see --write", file=sys.stderr)
            return 3
    print(f"{KEPT.relative_to(ROOT)}: {len(WHAT)} inputs of {len(COLUMNS)} columns")
    return 0


if __name__ == "__main__":
    sys.exit(main())
