"""The prospective RL-CON-03 fixed-look test and its content-addressed size rehearsal (§10.5).

Only locally reviewed harness versions may execute. Preserve an admitted source with the receipt so changing
the working tree cannot change an old calculation. Forecasts still need an external witness.
"""
import functools
import hashlib
import math
import os
from pathlib import Path
import subprocess
import sys
import tempfile


HARNESSES = {"2a096a0c9ddc91ab7b87e33062166a1eda7206b5791a565149a4f151102325ea"}


RERUN_REL_TOL = 1e-9


def departures(sealed, fresh, path=""):
    """Where a re-run receipt departs from the sealed one: any count, flag, string or key that differs, or a float
    more than RERUN_REL_TOL away. The harness draws Gaussians through the platform's libm (log, cos, sin), so a
    re-run on another platform can differ in the last bits of a float. Those errors are about 1e-15, far below the
    tolerance. A count or flag that changed would be a different result."""
    if isinstance(sealed, dict) and isinstance(fresh, dict):
        if sealed.keys() != fresh.keys():
            return [path or "keys"]
        return [d for k in sorted(sealed) for d in departures(sealed[k], fresh[k], f"{path}.{k}" if path else k)]
    if isinstance(sealed, list) and isinstance(fresh, list):
        if len(sealed) != len(fresh):
            return [path or "length"]
        return [d for i, (a, b) in enumerate(zip(sealed, fresh)) for d in departures(a, b, f"{path}[{i}]")]
    if type(sealed) is float and type(fresh) is float:
        return [] if math.isclose(sealed, fresh, rel_tol=RERUN_REL_TOL, abs_tol=0.0) else [path]
    return [] if type(sealed) is type(fresh) and sealed == fresh else [path]


def digest(data):
    return hashlib.sha256(data).hexdigest()


def checked_spec(spec, receipt, protocols, series):
    fields = {"design", "candidate", "baseline", "nuisance_reestimation", "interim_futility"}
    if not isinstance(spec, dict) or set(spec) != fields:
        raise ValueError("incomplete or unsupported test specification")
    design = spec["design"]
    if not isinstance(design, dict) or design != receipt.get("design"):
        raise ValueError("size receipt does not rehearse this exact design")
    if (design.get("lane") != "RL-CON-03" or design.get("series") != list(series)
            or type(design.get("horizon_months")) is not int or design["horizon_months"] != 1
            or (spec["candidate"], spec["baseline"]) != protocols):
        raise ValueError("BLS requires its six ordered WPU series, paired protocols and one-month horizon")
    nuisance = spec["nuisance_reestimation"]
    if (not isinstance(nuisance, dict) or set(nuisance) != {"months", "planning_procedure"}
            or nuisance["months"] != [12, 18] or any(type(i) is not int for i in nuisance["months"])
            or not isinstance(nuisance["planning_procedure"], str)
            or not nuisance["planning_procedure"].strip()):
        raise ValueError("spec must fix the planning-only nuisance re-estimation procedure at months 12 and 18")
    if type(design.get("analysis_month")) is not int or design["analysis_month"] <= 18:
        raise ValueError("analysis must follow both scheduled planning reviews")
    if spec["interim_futility"] is not None:
        raise ValueError("only fixed-look designs with no interim futility rule are supported")


@functools.lru_cache(maxsize=8)
def replay(source, design_bytes, seed):
    """Run the pinned bytes in isolation. Keep each replay's files private to this process."""
    if digest(source) not in HARNESSES:
        raise ValueError("unrecognized forecast-size harness digest")
    with tempfile.TemporaryDirectory() as directory:
        script, design = Path(directory) / "forecast_size.py", Path(directory) / "design.json"
        script.write_bytes(source)
        design.write_bytes(design_bytes)
        out = subprocess.run([sys.executable, "-I", "-S", str(script), "--design", str(design),
                              "--seed", seed], capture_output=True)
    if out.returncode:
        raise ValueError("size rehearsal did not pass its fresh null check" if out.returncode == 4
                         else f"size rehearsal refused the design: {out.stderr.decode(errors='replace').strip()}")
    return out.stdout


def check(spec, data, source, *, protocols, series, canonical, parse):
    receipt = parse(data)
    if not isinstance(receipt, dict) or data != canonical(receipt) + b"\n":
        raise ValueError("expected canonical forecast-size receipt bytes")
    checked_spec(spec, receipt, protocols, series)
    if receipt.get("script_sha256") != digest(source):
        raise ValueError("receipt names a different rehearsal implementation")
    # Keep the preregistered Week-1 seed. Trying successive seeds until a failing test passes is a new test.
    if receipt.get("seed") != "1":
        raise ValueError("expected Week-1 simulation seed 1")
    fresh = parse(replay(source, canonical(spec["design"]), "1"))
    moved = departures(receipt, fresh)
    if moved:
        raise ValueError(f"size receipt differs from the independent reproduction: {', '.join(moved)}")


def publish(directory, name, data):
    """Publish a complete immutable object before tape publication (under the tape writer's lock)."""
    directory.mkdir(exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=directory, delete=False) as file:
        temporary = Path(file.name)
        try:
            file.write(data)
            file.flush()
            os.fsync(file.fileno())
            path = directory / name
            try:
                os.link(temporary, path)
            except FileExistsError:
                if path.read_bytes() != data:
                    raise ValueError("size-evidence digest collision or damaged object")
        finally:
            temporary.unlink(missing_ok=True)
    fd = os.open(directory, os.O_RDONLY | os.O_DIRECTORY)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)
