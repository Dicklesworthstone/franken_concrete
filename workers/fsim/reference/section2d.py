"""An independent check on the worker: a quarter section by explicit finite volumes in numpy.

    python3 section2d.py CASE.json [--sun ABSORPTIVITY] [--cells N] [--json]

It shares no code with the Rust worker and was written first. Same equations (see ../CONTRACT.md), different method:
cell-centred finite volumes and explicit steps here, linear tetrahedra and backward Euler there.
"""
import argparse
import datetime
import json
import math

import numpy as np

R, SIGMA = 8.314, 5.670374e-8
KG_M3 = 0.45359237 / 0.764554857984  # from lb/yd3
W_M_K = 1.730735  # from BTU/(h ft F)
J_KG_K = 4186.8  # from BTU/(lb F)
MPH = 0.44704


def c_of(f):
    return (np.asarray(f, float) - 32) / 1.8


def nums(text):
    return np.array(text.split(), float)


class Weather:
    """Air temperature (C), wind (m/s) and sunlight on an average vertical face (W/m2), at hours after placement."""

    def __init__(self, case):
        w = case["weather"]
        t0 = datetime.datetime.fromisoformat(w["start_local"])
        placed = datetime.datetime.fromisoformat(case["placed"]["local_time"])
        self.air, self.wind = c_of(nums(w["air_f"])), nums(w["wind_mph"]) * MPH
        self.t = np.arange(len(self.air)) * int(w["step_min"]) / 60 - (placed - t0).total_seconds() / 3600
        today = nums(w["solar_wh_m2_today"])
        level = np.maximum(0, np.diff(today)) * 60 / int(w["step_min"])  # W/m2 over each interval; resets at midnight
        mid = self.t[:-1] + 0.5 * int(w["step_min"]) / 60
        self.sun_t = mid
        lat = math.radians(float(case["site"]["latitude_deg"]))
        self.sun = np.array([vertical(g, lat, placed + datetime.timedelta(hours=h)) for g, h in zip(level, mid)])

    def at(self, t):
        return np.interp(t, self.t, self.air), np.interp(t, self.t, self.wind), np.interp(t, self.sun_t, self.sun)


def vertical(level, latitude, when):
    """Mean over compass directions of the sunlight on a vertical face, from that on level ground.

    Beam and diffuse parts by Erbs et al. (1982); ground reflectance 0.2; clock time taken as solar time."""
    day = when.timetuple().tm_yday
    decl = math.radians(23.45) * math.sin(2 * math.pi * (284 + day) / 365)
    hour = math.radians(15) * (when.hour + when.minute / 60 + when.second / 3600 - 12.5)
    up = math.sin(latitude) * math.sin(decl) + math.cos(latitude) * math.cos(decl) * math.cos(hour)
    if level <= 0:
        return 0.0
    if up < 0.09:  # sun within 5 degrees of the horizon: count all of it as diffuse
        return level * 0.5 * (1 + 0.2)
    kt = min(1.0, level / (1367 * (1 + 0.033 * math.cos(2 * math.pi * day / 365)) * up))
    if kt <= 0.22:
        fd = 1 - 0.09 * kt
    elif kt <= 0.80:
        fd = 0.9511 - 0.1604 * kt + 4.388 * kt**2 - 16.638 * kt**3 + 12.336 * kt**4
    else:
        fd = 0.165
    beam, diffuse = level * (1 - fd), level * fd
    return beam * math.sqrt(1 - up * up) / up / math.pi + 0.5 * diffuse + 0.5 * 0.2 * level


def run(case, given, cells=24, sun=0.0, eps=0.88, hours=None, step=None):
    """Temperatures (F) every hour at the named points, for one set of inputs."""
    g = {k: float(v) for k, v in given.items() if k != "name"}
    mix = {k: float(v) * KG_M3 for k, v in case["mix_lb_per_yd3"].items()}
    wc, ww, wa = mix["cement"] + mix["fly_ash"], mix["water"], mix["coarse"] + mix["fine"]
    a, b = (float(case["section"][k]) / 2 * 0.0254 for k in ("width_in", "depth_in"))
    nx, ny = round(cells * a / b), cells
    dx, dy = a / nx, b / ny
    x, y = (np.arange(nx) + 0.5) * dx, (np.arange(ny) + 0.5) * dy  # from the corner towards the centre
    tref = 22.8  # C, the reference of the equivalent age in both reports
    sky = Weather(case)
    hours = hours or int(sky.t[-1])
    temp = np.full((nx, ny), float(c_of(case["placed"]["temperature_f"])))
    age, alpha = np.zeros_like(temp), np.zeros_like(temp)
    dt = step or (0.02 if cells <= 24 else 0.02 * (24 / cells) ** 2)
    per_hour = round(1 / dt)
    sensors = case["measured"]["sensors"]
    points = {f"{s['name']} {s['corner']}": [float(v) * 0.0254 for v in s["at_in"]] for s in sensors}
    out = {p: [] for p in points}
    for n in range(hours * per_hour):
        air, wind, light = sky.at((n + 0.5) * dt)
        age2 = age + np.exp(-g["activation_j_mol"] / R * (1 / (temp + 273.15) - 1 / (tref + 273.15))) * dt
        alpha2 = g["alpha_u"] * np.exp(-((g["tau_h"] / age2) ** g["beta"]))
        q = wc * g["hu_j_kg"] * (alpha2 - alpha) / (dt * 3600)
        cv = (wc * alpha * (8.4 * temp + 339) + wc * (1 - alpha) * 1140 + wa * g["cp_aggregate_btu_lb_f"] * J_KG_K
              + ww * 4187)
        k = g["k_btu_h_ft_f"] * W_M_K * (1.33 - 0.33 * alpha)
        hc = (20 + 14 * wind) / 3.6 if wind <= 5 else 25.6 * wind**0.78 / 3.6
        div = np.zeros_like(temp)
        fx = 0.5 * (k[1:] + k[:-1]) * (temp[1:] - temp[:-1]) / dx**2
        fy = 0.5 * (k[:, 1:] + k[:, :-1]) * (temp[:, 1:] - temp[:, :-1]) / dy**2
        div[:-1] += fx
        div[1:] -= fx
        div[:, :-1] += fy
        div[:, 1:] -= fy
        for edge, d in (((0, slice(None)), dx), ((slice(None), 0), dy)):
            tb = temp[edge]
            h = hc + 4 * eps * SIGMA * (0.5 * (tb + air) + 273.15) ** 3
            to = air + sun * light / h  # the sun acts like warmer air
            div[edge] -= (tb - to) / (1 / h + 0.5 * d / k[edge]) / d
        temp = temp + dt * 3600 * (div + q) / cv
        age, alpha = age2, alpha2
        if (n + 1) % per_hour == 0:
            for p, (px, py) in points.items():
                i = int(np.clip(px / dx - 0.5, 0, nx - 2))
                j = int(np.clip(py / dy - 0.5, 0, ny - 2))
                u, v = min(1.0, max(0.0, px / dx - 0.5 - i)), min(1.0, max(0.0, py / dy - 0.5 - j))
                t = ((1 - u) * (1 - v) * temp[i, j] + u * (1 - v) * temp[i + 1, j] + (1 - u) * v * temp[i, j + 1]
                     + u * v * temp[i + 1, j + 1])
                out[p].append(float(t) * 1.8 + 32)
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("case")
    ap.add_argument("--sun", type=float, default=0.0)
    ap.add_argument("--cells", type=int, default=24)
    ap.add_argument("--json", metavar="INPUTS", help="print this input set's hourly temperatures, F, as JSON")
    a = ap.parse_args()
    case = json.load(open(a.case))
    theirs = {p["name"]: nums(p["f"]) for p in case["concreteworks_centre"]["predicted"]}
    seen = {f"{s['name']} {s['corner']}": nums(s["f"]) for s in case["measured"]["sensors"]}
    if a.json:
        given = next(g for g in case["inputs"] if g["name"] == a.json)
        got = run(case, given, cells=a.cells, sun=a.sun)
        head = {"made_by": "section2d.py", "case": case["case"], "inputs": a.json, "sun": str(a.sun),
                "cells": str(a.cells)}
        print(json.dumps(head | {"f": {p: " ".join(f"{v:.2f}" for v in s) for p, s in got.items()}}, indent=1))
        return
    for given in case["inputs"]:
        got = run(case, given, cells=a.cells, sun=a.sun)
        centre, cw, obs = np.array(got["C centre"]), theirs[given["name"]], seen["C centre"]
        k = min(len(centre), len(cw))
        print(f"{case['case']} {given['name']}: centre peak {centre.max():.1f} F at {centre.argmax() + 1} h; "
              f"measured {obs.max():.1f} at {obs.argmax() + 1} h; ConcreteWorks {cw.max():.1f} at {cw.argmax() + 1} h; "
              f"rms to ConcreteWorks {np.sqrt(np.mean((centre[:k] - cw[:k])**2)):.1f} F over {k} h")
        for p, o in seen.items():
            m = np.array(got[p])
            n = min(len(m), len(o))
            e = m[:n] - o[:n]
            print(f"    {p:10} rms {np.sqrt(np.mean(e**2)):5.1f}  mean {np.mean(e):+5.1f}  "
                  f"peak {m[:n].max():5.1f} / {o[:n].max():5.1f} F")


if __name__ == "__main__":
    main()
