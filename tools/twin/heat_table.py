#!/usr/bin/env python3
"""Build archive/twin/heat.json: what FrankenSim computed for two real columns and two real kilns, beside what was
measured there (plan §44.23 and §44.24, BD-109 and BD-111).

    python3 -I tools/twin/heat_table.py --check | --write
    python3 -I tools/twin/heat_table.py --take FOLDER COMMIT     after tools/fsim_job.py: keep its results

`workers/fsim` solves each case with FrankenSim's fs-conduction. It is built apart from `fconc`, so its solutions
travel as files. `--take` copies them from the job's folder into `archive/twin/fsim/`, with the outcome of every test,
the versions that made them, and the SHA-256 of every file of the worker at COMMIT. `--check` refuses when one of those
files is no longer the same: the solutions are then not this worker's, and the job has to run again.

Every error is worked out here, from the solution and the measured series in `workers/fsim/cases/`. It is not taken
over from what the worker printed. `CONTRACT.md` prints the same errors, and `--check` holds it to them.

- A column's thermometer is compared at each whole hour after placing, for as long as it worked.
- `widest_difference` is how much warmer the centre was, at most, than the thermometer that fell furthest behind it.
- `reaches` is the hour at which a place has the strength, once by the computed and once by the measured temperature.
  Both read that concrete's cylinder tests at the equivalent age: the hours at 22.8 C that would have done as much for
  the strength. The two hours therefore differ only by the temperatures. Neither says what a core would have shown.
- `what_moves_it` comes from tools/twin/heat_moves.py: what a tenth more and a tenth less of each input does to the
  computed centre of a column. It is refused when the model or a case has changed since.
- A kiln's shell is compared over each stretch for which a temperature was published. The lining of `kiln-elizabeth`
  was fitted to its own shell, ten metres at a time. `kiln-mugher` got that lining; nothing was fitted to Mugher.
"""

import argparse
import hashlib
import json
import math
from pathlib import Path
import re
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
WORKER = ROOT / "workers/fsim"
KEPT = ROOT / "archive/twin/fsim"
TABLE = ROOT / "archive/twin/heat.json"
COLUMNS = ("austin-column-8", "austin-column-9")
KILNS = ("kiln-elizabeth", "kiln-mugher")
INPUTS = "LOD1"  # the only input set that needs no sample of the cement, which fly ash had contaminated
GAS, WARM_K = 8.314, 295.95  # as workers/fsim/src/hydration.rs has them, from the reports
STRENGTHS = (1000, 2000, 3000)  # psi; cylinders were broken below the first and above the last
PROFILE = ("gas_c", "bed_c", "wall_c", "shell_c")
EVERY = 4  # of the 120 cells along a kiln, every fourth is shown
FILES = [f"{name}.json" for name in COLUMNS] + [f"{name}-solid.json" for name in KILNS]
CREDIT = ("Column temperatures and mixes: ConcreteWorks Implementation, FHWA/TX-12/5-4563-01-1, Center for "
          "Transportation Research, The University of Texas at Austin. Kiln measurements: V. de L. Mochizuki, UFPB, "
          "2017, and Feleke Bayu, Addis Ababa University, 2014. Solved with FrankenSim.")


class Refusal(Exception):
    """Something that the table must not be built from."""


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def numbers(series):
    """A series as the worker writes it: numbers with spaces between, and a dash where there is none."""
    return [None if word == "-" else float(word) for word in series.split()]


def show(value, places=1):
    """A number as text, a half rounded away from zero and never a negative zero."""
    scaled = math.floor(abs(value) * 10 ** places + 0.5)
    sign = "-" if value < 0 and scaled else ""
    whole, part = divmod(scaled, 10 ** places)
    return f"{sign}{whole}.{part:0{places}}" if places else f"{sign}{whole}"


def error(got, want):
    """Root mean square and mean of `got` less `want`, over what both have."""
    gaps = [a - b for a, b in zip(got, want)]
    return math.sqrt(sum(g * g for g in gaps) / len(gaps)), sum(gaps) / len(gaps)


def printed(contract, name):
    """What the worker printed of a column's thermometers, by name: both errors, and both peaks with their hours."""
    text = contract.split(f"Column {name[-1]}:\n", 1)[-1].split("\n\n", 1)[0]
    row = r"^\| (\S+ \S+) \| (\S+) \| (\S+) \| (\S+) at (\d+) h \| (\S+) at (\d+) h \|$"
    return {said[0]: said[1:] for said in re.findall(row, text, re.M)}


def agreed(said, found, what):
    """The number that the worker printed, if it is `found`. The kept solution is rounded: the last digit can differ."""
    if abs(float(said) - found) > 0.05 + 0.02:
        raise Refusal(f"workers/fsim/CONTRACT.md prints {said} for {what}, and the solution gives {found:.3f}")
    return show(float(said))


def peak(hourly, said, hour, what):
    """The warmest hour. Hours can tie in the kept solution; the one that the worker printed has to be among them."""
    top, hour = max(hourly), int(hour)
    if not 1 <= hour <= len(hourly) or top - hourly[hour - 1] > 0.02:
        raise Refusal(f"workers/fsim/CONTRACT.md has the peak of {what} at {hour} h, where the solution has none")
    return {"f": agreed(said, top, f"the peak of {what}"), "hour": str(hour)}


def widest(first, other):
    """The most by which one thermometer was above another in the same hour, computed and measured, each with its hour."""
    out = {"warm": first["name"], "cold": other["name"]}
    for how in ("computed", "measured"):
        gaps = [float(a) - float(b) for a, b in zip(first[how + "_f"], other[how + "_f"])]
        out[how + "_f"], out[how + "_hour"] = show(max(gaps)), str(gaps.index(max(gaps)) + 1)
    return out


def ages(kelvin, placed_k, activation):
    """The equivalent age at each whole hour. Between two hours the temperature moves in a straight line."""
    out, age, before = [], 0.0, placed_k
    for now in kelvin:
        parts = 12
        steps = [before + (now - before) * (n + 0.5) / parts for n in range(parts)]
        age += sum(math.exp(activation / GAS * (1 / WARM_K - 1 / k)) for k in steps) / parts
        out.append(age)
        before = now
    return out


def age_of(psi, cylinders):
    """The equivalent age at which the cylinders had a strength: between tests, a line over the logarithm of age."""
    for (t0, f0), (t1, f1) in zip(cylinders, cylinders[1:]):
        if f0 <= psi <= f1:
            return t0 * (t1 / t0) ** ((psi - f0) / (f1 - f0))
    raise Refusal(f"no two tests of the cylinders hold {psi} psi between them")


def hour_of(age, hourly):
    """The hour at which an equivalent age is reached, None if the record ends before."""
    before = 0.0
    for hour, now in enumerate(hourly, 1):
        if now >= age:
            return hour - 1 + (age - before) / (now - before)
        before = now
    return None


def kelvin(fahrenheit):
    return (fahrenheit - 32) / 1.8 + 273.15


def column(name, case, solved, contract):
    """One placed column: each thermometer beside the temperature that was computed for its place."""
    given = next(i for i in case["inputs"] if i["name"] == INPUTS)
    activation, placed = float(given["activation_j_mol"]), kelvin(float(case["placed"]["temperature_f"]))
    cylinders = list(zip(numbers(case["cylinder_psi"]["age_h"]), numbers(case["cylinder_psi"]["f_c"])))
    released, stored, lost = (float(solved["heat_kj"][k]) for k in ("released", "stored", "lost_to_air"))
    if abs(released - stored - lost) > 1e-6 * released:
        raise Refusal(f"{name}: {released} kJ released, {stored} stored and {lost} lost do not add up")
    if len(solved["sensors"]) != len(case["measured"]["sensors"]):
        raise Refusal(f"{name}: the solution has other thermometers than the case")
    said_there = printed(contract, name)
    if list(said_there) != [s["name"] for s in solved["sensors"]]:
        raise Refusal(f"workers/fsim/CONTRACT.md has no line for each thermometer of {name}")
    thermometers = []
    for ours, theirs in zip(solved["sensors"], case["measured"]["sensors"]):
        said = f"{theirs['name']} {theirs['corner']}"
        measured = numbers(theirs["f"])
        computed = [c * 1.8 + 32 for c in numbers(ours["temperature_c"])][:len(measured)]
        if ours["name"] != said or len(computed) != len(measured):
            raise Refusal(f"{name}: {ours['name']} is not {said}, or is shorter than it")
        what, (rms, mean, *peaks) = f"{name}, {said}", said_there[said]
        found = error(computed, measured)
        aged = [ages([kelvin(f) for f in series], placed, activation) for series in (computed, measured)]
        reaches = []
        for psi in STRENGTHS:
            at = [hour_of(age_of(psi, cylinders), hourly) for hourly in aged]
            computed_hour, measured_hour = (hour and show(hour) for hour in at)
            reaches.append({"psi": str(psi), "computed_hour": computed_hour, "measured_hour": measured_hour})
        thermometers.append({
            "name": said, "inches_from_a_corner": [str(v) for v in theirs["at_in"]], "hours": str(len(measured)),
            "mean_error_f": agreed(mean, found[1], f"the mean error of {what}"),
            "rms_error_f": agreed(rms, found[0], f"the rms error of {what}"),
            "computed_peak": peak(computed, *peaks[:2], what), "measured_peak": peak(measured, *peaks[2:], what),
            "reaches": reaches,
            "computed_f": [show(f) for f in computed], "measured_f": [show(f) for f in measured],
        })
    first = thermometers[0]
    apart = max((widest(first, other) for other in thermometers[1:]), key=lambda one: float(one["measured_f"]))
    centre = [c * 1.8 + 32 for c in numbers(solved["sensors"][0]["temperature_c"])]
    predicted = next(p for p in case["concreteworks_centre"]["predicted"] if p["name"] == INPUTS)
    rms, mean = error(centre, numbers(predicted["f"]))
    late = [float(r["computed_hour"]) - float(r["measured_hour"]) for t in thermometers for r in t["reaches"]
            if r["psi"] == str(STRENGTHS[-1]) and r["computed_hour"] and r["measured_hour"]]
    return {
        "id": name, "kind": "column", "what": case["what"], "source": case["source"]["title"],
        "source_url": case["source"]["url"], "read_from": case["read_from"], "caveats": case["caveats"],
        "placed": case["placed"]["local_time"], "placed_f": str(case["placed"]["temperature_f"]),
        "section_in": [str(case["section"][k]) for k in ("width_in", "depth_in")], "inputs": INPUTS,
        "tetrahedra": str(solved["mesh_tetrahedra"]),
        "far_off": {
            "centre_mean_f": first["mean_error_f"],
            "centre_peak_f": show(float(first["computed_peak"]["f"]) - float(first["measured_peak"]["f"])),
            "widest_difference_f": show(float(apart["computed_f"]) - float(apart["measured_f"])),
            "least_rms_f": min((t["rms_error_f"] for t in thermometers), key=float),
            "most_rms_f": max((t["rms_error_f"] for t in thermometers), key=float),
            "hours_late_to_3000_psi_at_most": show(max(0.0, max(late))),
            "hours_early_to_3000_psi_at_most": show(max(0.0, -min(late))),
            "centre_rms_from_concreteworks_f": show(rms), "centre_mean_from_concreteworks_f": show(mean),
        },
        "widest_difference": apart, "thermometers": thermometers,
    }


def over(x, values, start, end):
    """The mean of a profile given at the cells' centres, over a stretch of the kiln: each cell counts by its share."""
    half = (x[1] - x[0]) / 2
    parts = [(max(0.0, min(at + half, end) - max(at - half, start)), v) for at, v in zip(x, values)]
    return sum(w * v for w, v in parts) / sum(w for w, _ in parts)


def kiln(name, case, solved):
    """One kiln from its outlet up: the shell beside the published one, and the inside, which nobody measured."""
    if solved["wall"] != "solid" or abs(float(solved["heat_in_minus_out"])) > 1e-3:
        raise Refusal(f"{name}: not the solid wall, or heat in is not heat out")
    x, shell = numbers(solved["x_m"]), numbers(solved["shell_c"])
    points = case["shell"]
    unscored = {int(n) for n in points["unscored"].split()}
    rows = []
    for n, (start, end, seen) in enumerate(zip(*(numbers(points[k]) for k in ("from_m", "to_m", "celsius"))), 1):
        rows.append({"from_m": show(start, 2), "to_m": show(end, 2), "measured_c": show(seen),
                     "computed_c": show(over(x, shell, start, end)), "counts": n not in unscored})
    told = numbers(solved["shell_points"]["computed_c"])
    if max(abs(float(r["computed_c"]) - t) for r, t in zip(rows, told)) > 0.3:
        raise Refusal(f"{name}: the shell over the published stretches is not what the worker says")
    scored = [r for r in rows if r["counts"]]
    rms, mean = error([float(r["computed_c"]) for r in scored], [float(r["measured_c"]) for r in scored])
    seen = [float(r["measured_c"]) for r in scored]
    middle = sum(seen) / len(seen)
    profile = [numbers(solved[k]) for k in PROFILE]
    sources = {s["id"]: s for s in case["sources"]}
    own = sources[points["source"].split()[0]]
    return {
        "id": name, "kind": "kiln", "what": case["what"], "source": own["title"], "source_url": own["url"],
        "read_from": points["source"], "caveats": case["caveats"], "lining_from": solved["wall_from"],
        "fitted_to_its_own_shell": solved["wall_from"] == name, "tetrahedra": str(solved["wall_tetrahedra"]),
        "far_off": {"shell_mean_c": show(mean), "shell_rms_c": show(rms), "stretches_counted": str(len(scored)),
                    "measured_shell_varies_by_c": show(math.sqrt(sum((s - middle) ** 2 for s in seen) / len(seen)))},
        "hottest_gas_c": show(max(profile[0]), 0), "clinker_leaves_at_c": show(float(solved["discharge_c"]), 0),
        "residence_minutes": show(float(solved["residence_min"])), "turns_a_minute": show(float(solved["rpm"]), 2),
        "heat_kj_per_kg_clinker": {k: show(float(v), 0) for k, v in solved["heat_kj_per_kg"].items()},
        "fuel_heat_unexplained_percent": show(100 * float(solved["unexplained_share_of_fuel"])),
        "shell": rows,
        "inside": [{"at_m": show(x[n], 2), **{k: show(p[n], 0) for k, p in zip(PROFILE, profile)}}
                   for n in range(0, len(x), EVERY)],
    }


def moves():
    """What each input does to the computed columns, if it was worked out from this model and these cases."""
    kept = json.loads((KEPT / "moves.json").read_text(encoding="utf-8"))
    changed = sorted(name for name, digest in kept["made_from"].items() if sha256(ROOT / name) != digest)
    if changed:
        raise Refusal(f"moves.json was made with another {changed[0]}: run tools/twin/heat_moves.py --write")
    return kept["columns"]


def of_the_worker():
    """Every file that decides what the worker computes, and what its tests ask. The two texts are not among them."""
    folders = [WORKER, *(WORKER / name for name in ("src", "tests", "cases", "reference"))]
    return sorted(p for folder in folders for p in folder.iterdir() if p.suffix in (".rs", ".toml", ".lock", ".json"))


def build():
    made = json.loads((KEPT / "made_from.json").read_text(encoding="utf-8"))
    now = {p.relative_to(ROOT).as_posix(): sha256(p) for p in of_the_worker()}
    changed = sorted(k for k in now.keys() | made["files"].keys() if now.get(k) != made["files"].get(k))
    if changed:
        raise Refusal(f"this worker did not make the solutions, see {changed[:5]}: run tools/fsim_job.py and --take")
    pins = re.search(r'^frankensim = "([0-9a-f]{40})"$', (WORKER / "Cargo.toml").read_text(encoding="utf-8"), re.M)[1]
    solved = {}
    for name in FILES:
        path = KEPT / name
        if sha256(path) != made["results"].get(name):
            raise Refusal(f"{name} is not the file that was taken")
        solved[name] = json.loads(path.read_text(encoding="utf-8"))
        if solved[name]["frankensim"] != pins or made["pins"]["frankensim"] != pins:
            raise Refusal(f"{name} was made with another FrankenSim than {pins}")
    if sha256(KEPT / "tests.txt") != made["results"].get("tests.txt"):
        raise Refusal("tests.txt is not the file that was taken")
    outcomes = [line.split() for line in (KEPT / "tests.txt").read_text(encoding="utf-8").splitlines()]
    case = lambda name: json.loads((WORKER / f"cases/{name}.json").read_text(encoding="utf-8"))
    contract = (WORKER / "CONTRACT.md").read_text(encoding="utf-8")
    moved = moves()
    cases = [column(name, case(name), solved[f"{name}.json"], contract) | {"what_moves_it": moved[name]}
             for name in COLUMNS]
    cases += [kiln(name, case(name), solved[f"{name}-solid.json"]) for name in KILNS]
    return {
        "schema": "fconc.twin-heat.v1", "last_evidence_us": made["taken_us"], "credit": CREDIT,
        "made_with": {"solver": "FrankenSim fs-conduction, in three dimensions", "frankensim": pins,
                      "rustc": made["rustc"], "worker_commit": made["commit"], "tests_run": str(len(outcomes)),
                      "tests_passed": str(sum(how == "ok" for _, how in outcomes))},
        "cases": cases,
    }


def take(folder, commit, now_us):
    """Copies what tools/fsim_job.py brought back, and notes what it was made from."""
    def git(*args):
        return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True).stdout

    commit = git("rev-parse", "--verify", f"{commit}^{{commit}}").decode().strip()
    built = json.loads((folder / "build.json").read_text(encoding="utf-8"))
    log = (folder / "test.log").read_text(encoding="utf-8", errors="replace")
    tests = re.findall(r"^test (\S+) \.\.\. (\S+)$", log, re.M)
    if len(tests) < 31:
        raise Refusal(f"only {len(tests)} tests in {folder / 'test.log'}")
    files = {}
    for path in of_the_worker():
        name = path.relative_to(ROOT).as_posix()
        files[name] = hashlib.sha256(git("show", f"{commit}:{name}")).hexdigest()
    KEPT.mkdir(parents=True, exist_ok=True)
    for name in FILES:
        shutil.copyfile(folder / name, KEPT / name)
    (KEPT / "tests.txt").write_text("".join(f"{name} {how}\n" for name, how in sorted(tests)), encoding="utf-8")
    results = {name: sha256(KEPT / name) for name in [*FILES, "tests.txt"]}
    note = {"commit": commit, "taken_us": str(now_us), "pins": built["pins"], "rustc": built["rustc"].splitlines()[0],
            "program_sha256": built["sha256"], "files": files, "results": results}
    (KEPT / "made_from.json").write_text(json.dumps(note, indent=1) + "\n", encoding="utf-8")


def encode(table):
    """The table's bytes: one line for each thermometer and row, so that a change can be read."""
    text = json.dumps(table, ensure_ascii=False, separators=(",", ":"))
    return re.sub(r'(?<=[\[,])(?=\{"(?:id|name|from_m|at_m|input)":)', "\n", text).encode() + b"\n"


def main():
    parser = argparse.ArgumentParser(allow_abbrev=False)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--check", action="store_true")
    action.add_argument("--write", action="store_true")
    action.add_argument("--take", nargs=2, metavar=("FOLDER", "COMMIT"))
    args = parser.parse_args()
    if args.take:
        folder = Path(args.take[0])
        take(folder, args.take[1], (folder / "build.json").stat().st_mtime_ns // 1000)
        print(f"kept in {KEPT.relative_to(ROOT)}; now --write")
        return 0
    data = encode(build())
    if args.write:
        TABLE.write_bytes(data)
    elif not TABLE.exists() or TABLE.read_bytes() != data:
        print(f"{TABLE} is not what the solutions give; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(COLUMNS)} columns and {len(KILNS)} kilns, {len(data)} bytes, "
          f"sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as why:
        print(f"refused: {why}", file=sys.stderr)
        sys.exit(3)
