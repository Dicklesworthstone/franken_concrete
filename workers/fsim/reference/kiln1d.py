"""A dry cement kiln along its length: gas, bed, inner wall and shell temperature, clinker minerals, fill and time.

    python3 kiln1d.py CASE.json [--fit OTHER.json] [--cells N] [--json | --spread]

Steady state, one dimension, gas and bed in opposite directions. x = 0 is the burner end.

Without --fit, the resistance of coating and lost brick is fitted, zone by zone, to this kiln's measured shell, so its
shell errors test nothing but the shape inside a zone. With --fit, the wall is the one fitted to the other kiln, laid
out by share of the length, and nothing at all is fitted to this kiln: its errors are a test.
--spread changes each assumed input in turn and prints what moves. Each equation's source is in
../../../planning/research/R10_kiln_equations.md; each input's source is in the case file.
"""
import argparse
import json
import math

import numpy as np

SIGMA, R_GAS, T0 = 5.670374e-8, 8.314462, 298.15
CAL = 4.1868
GRID = np.arange(250.0, 3201.0)  # K; heat contents are tables on this grid


def table(pieces):
    """Heat content above 25 C in J/mol, from heat capacity pieces (upper limit in K, function of K)."""
    cp = np.empty_like(GRID)
    low = 0.0
    for high, f in pieces:
        part = (GRID >= low) & (GRID <= high)
        cp[part] = f(GRID[part])
        low = high
    h = np.concatenate([[0.0], np.cumsum(0.5 * (cp[1:] + cp[:-1]))])
    return h - np.interp(T0, GRID, h)


def shomate(a, b, c, d, e):
    return lambda t: a + b * t / 1e3 + c * (t / 1e3) ** 2 + d * (t / 1e3) ** 3 + e / (t / 1e3) ** 2


GAS = {  # NIST Shomate
    "co2": table([(1200, shomate(24.99735, 55.18696, -33.69137, 7.948387, -0.136638)),
                  (9999, shomate(58.16639, 2.720074, -0.492289, 0.038844, -6.447293))]),
    "h2o": table([(1700, shomate(30.09200, 6.832514, 6.793435, -2.534480, 0.082139)),
                  (9999, shomate(41.96426, 8.622053, -1.499780, 0.098119, -11.15764))]),
    "n2": table([(500, shomate(28.98641, 1.853978, -9.647459, 16.63537, 0.000117)),
                 (2000, shomate(19.50583, 19.88705, -8.598535, 1.369784, 0.527601)),
                 (9999, shomate(35.51872, 1.128728, -0.196103, 0.014662, -4.553760))]),
    "o2": table([(700, shomate(31.32234, -20.23531, 57.86644, -36.50624, -0.007374)),
                 (2000, shomate(30.03235, 8.772972, -3.988133, 0.788313, -0.741599)),
                 (9999, shomate(20.91111, 10.72071, -2.020498, 0.146449, 9.245722))]),
}
M_GAS = {"co2": 0.04401, "h2o": 0.018015, "n2": 0.028014, "o2": 0.031998}
# conductivity (W/mK) and viscosity (Pa s) at 300 and 1000 K; steam only at 1000 K, so it is left out
CARRY = {"co2": (16.77e-3, 70.78e-3, 15.0e-6, 41.18e-6), "n2": (25.97e-3, 65.36e-3, 17.89e-6, 41.54e-6),
         "o2": (26.49e-3, 71.55e-3, 20.65e-6, 49.12e-6)}

M = {"caco3": 0.1000869, "cao": 0.0560774, "sio2": 0.0600843, "al2o3": 0.1019613, "fe2o3": 0.1596882,
     "mgo": 0.0403044, "c2s": 0.1722391, "c3s": 0.2283165, "c3a": 0.2701935, "c4af": 0.4859591}
SOLID = {  # J/mol above 25 C, reaction heats left out
    "caco3": table([(600, lambda t: 23.12 + 0.2634 * t - 19.86e-5 * t * t), (9999, lambda t: 0 * t + 109.66)]),
    "cao": table([(9999, shomate(49.95403, 4.887916, -0.352056, 0.046187, -0.825097))]),
    "sio2": table([(847, shomate(-6.076591, 251.6755, -324.7964, 168.5604, 0.002548)),
                   (9999, shomate(58.75340, 10.27925, -0.131384, 0.025210, 0.025601))]),
    "al2o3": table([(9999, shomate(102.4290, 38.74980, -15.91090, 2.628181, -3.007551))]),
    "fe2o3": table([(9999, lambda t: 0 * t + 103.9)]),
    "mgo": table([(9999, shomate(47.25995, 5.681621, -0.872665, 0.104300, -1.053955))]),
    "c2s": table([(970, lambda t: 249.689 - 2094.286 / np.sqrt(t)), (1700, lambda t: 161.6203 + 1.8897e-5 * t * t),
                  (9999, lambda t: 0 * t + 199.6)]),
    "c3s": table([(9999, lambda t: 333.9197 - 2.325287e-3 * t - 2766.085 / np.sqrt(t) - 65259.72 / t ** 2)]),
    "c3a": table([(9999, lambda t: 260.57952 + 4.79068e-3 * t - 50.24984e5 / t ** 2)]),
    "c4af": table([(9999, lambda t: 374.42616 + 18.2004e-3 * t)]),
}
HEAT = {"c2s": -717e3, "c3s": -528e3, "c3a": -15e3, "c4af": -84e3}  # J/kg at 25 C, from the oxides
CALCINE = 178321.0  # J/mol of calcite at 25 C, as in fconc-core
WINDOW = {"c2s": (800, 1200), "alum": (1095, 1205), "c3s": (1260, 1455)}  # C
LIQUID_FROM, LIQUID_TO, CLINKER_1450 = 1338.0, 1450.0, 383.235 * CAL * 1e3  # C, C, J/kg above 0 C
BRICK_C = np.array([266, 404, 543, 682, 821, 960.0])
BRICK_K = np.array([4.59, 3.55, 3.36, 3.49, 3.71, 3.72])  # magnesite-spinel, US 4,833,109; ends held outside
BRICK = np.concatenate([[0.0], np.cumsum(0.5 * (np.interp(GRID[1:] - 273.15, BRICK_C, BRICK_K)
                                                + np.interp(GRID[:-1] - 273.15, BRICK_C, BRICK_K)))])
BURNT_AT = np.array([0, 24, 30, 33, 38, 45, 100]) / 100  # share of the flame's length
BURNT = np.array([0, 63, 74, 79, 84, 87, 100]) / 100
SMITH = {  # Smith, Shen and Friedman 1982: k (1/atm m), b1..b4, by steam / CO2
    0.0: [(0.3966, 0.4334e-1, 2.620e-4, -1.560e-7, 2.565e-11), (15.64, -0.4814e-1, 2.822e-4, -1.794e-7, 3.274e-11),
          (394.3, 0.5492e-1, 0.1087e-4, -0.3500e-7, 0.9123e-11)],
    0.5: [(0.4303, 5.150e-1, -2.303e-4, 0.9779e-7, -1.494e-11), (7.055, 0.7749e-1, 3.399e-4, -2.297e-7, 3.770e-11),
          (178.1, 1.907e-1, -1.824e-4, 0.5608e-7, -0.5122e-11)]}
EPS_BED, EPS_WALL, EPS_FLAME, DUST_M2_KG = 0.90, 0.85, 0.85, 7.01
HOT = [0, 1, 2, 3, 9]  # rows of the state that are temperatures, in 1000 K


def at(tab, t):
    return np.interp(t, GRID, tab)


def smith(t, p_co2, p_h2o, length):
    """Total emissivity of the gas; between CO2 alone and equal parts, on the line in steam / (steam + CO2)."""
    t = np.clip(t, 600, 2400)
    e = {}
    for key, rows in SMITH.items():
        e[key] = sum((b1 + b2 * t + b3 * t ** 2 + b4 * t ** 3) * (1 - np.exp(-k * (p_co2 + p_h2o) * length))
                     for k, b1, b2, b3, b4 in rows)
    share = np.minimum(p_h2o / (p_h2o + p_co2), 0.5) / 0.5
    return (1 - share) * e[0.0] + share * e[0.5]


def shell_flux(ts, diameter, ambient, wind, pressure):
    """W/m2 leaving the shell: radiation, and the larger of forced and natural convection (Jenkins 1977; Silva 2020)."""
    film = 0.5 * (ts + ambient)
    k = 25.97e-3 * (film / 300) ** (math.log(65.36 / 25.97) / math.log(1000 / 300))
    mu = 17.89e-6 * (film / 300) ** (math.log(41.54 / 17.89) / math.log(1000 / 300))
    nu = mu / (pressure * 101325 * 0.028965 / (R_GAS * film))
    pr = 0.70
    forced = 0.027 * (wind * diameter / nu) ** 0.805 * pr ** (1 / 3)
    natural = 0.13 * (9.80665 / film * np.maximum(ts - ambient, 0) * diameter ** 3 / nu ** 2 * pr) ** 0.33
    emissivity = 0.95 - 4.0e-4 * (ts - 273.15)
    return SIGMA * emissivity * (ts ** 4 - ambient ** 4) + np.maximum(forced, natural) * k / diameter * (ts - ambient)


class Kiln:
    unexplained = 0.0  # share of the fuel's heat that the published figures leave over; see close()

    def __init__(self, case, cells=120, along=False, **change):
        self.case = case
        v = {}
        for row in case["inputs"]:
            v[row["name"]] = float(row["value"])
        v.update(change)
        self.v, self.n, self.along = v, cells, along
        self.length = v["length_m"]
        self.dx = self.length / cells
        self.x = (np.arange(cells) + 0.5) * self.dx
        self.r_out = v["shell_diameter_m"] / 2
        self.r_brick = self.r_out - v["shell_thickness_m"]
        self.r_in = self.r_brick - v["brick_thickness_m"]
        self.clinker = v["clinker_t_h"] / 3.6  # kg/s
        self.motion()
        self.chemistry()
        self.combustion()
        self.wall = np.full(cells, 0.03)  # m2K/W of coating, less lost brick
        self.ambient = v["ambient_c"] + 273.15
        # Calcite gives way once its equilibrium pressure, 4.137e7 exp(-20474 / T) atm (Stanmore and Gilot 2005, Eq. 1),
        # passes that of the CO2 in the kiln gas, about a fifth of the whole, and is gone where it reaches the whole:
        # 796 and 894 C at 1 atm.
        gives = lambda share: 20474 / math.log(4.137e7 / (share * v["pressure_atm"])) - 273.15
        self.window = {"calcite": (gives(0.2), gives(1.0)), **WINDOW}

    # -- how the bed lies and moves ------------------------------------------------------------------------------
    def motion(self):
        v, d = self.v, 2 * self.r_in
        slope = math.atan(v["slope_percent"] / 100)
        shape = 1.77 * math.sqrt(v["repose_deg"]) * self.length / (math.degrees(slope) * d)  # min x rpm
        self.rpm = v["rpm"] if "rpm" in v else shape / v["residence_min"]
        self.minutes = shape / self.rpm
        flow = self.clinker / v["bed_density_kg_m3"]
        lift = 3 * math.tan(math.radians(v["repose_deg"])) / (4 * math.pi * self.rpm / 60) * flow
        fall = math.tan(slope) / math.cos(math.radians(v["repose_deg"]))
        rate = lambda h: lift * max(self.r_in ** 2 - (h - self.r_in) ** 2, 1e-9) ** -1.5 - fall
        h, steps, depth = 0.02 * self.r_in, 200, []  # Saeman, from the discharge lip up the kiln
        for _ in range(self.n):
            for _ in range(steps):
                s = self.dx / steps
                h += s * rate(h + 0.5 * s * rate(h))
            depth.append(h)
        self.depth = np.array(depth)
        self.angle = 2 * np.arccos(1 - self.depth / self.r_in)  # full angle of the bed, rad
        self.fill = (self.angle - np.sin(self.angle)) / (2 * math.pi)
        self.bed_area = self.fill * math.pi * self.r_in ** 2
        self.speed = flow / self.bed_area
        self.saeman_minutes = float(np.sum(self.dx / self.speed)) / 60
        self.chord = 2 * self.r_in * np.sin(self.angle / 2)
        self.open_wall = self.r_in * (2 * math.pi - self.angle)
        self.covered = self.r_in * self.angle
        self.gas_area = math.pi * self.r_in ** 2 - self.bed_area
        self.width = 4 * self.gas_area / (self.open_wall + self.chord)
        self.omega = 2 * math.pi * self.rpm / 60

    # -- what a kilogram of clinker is made of ---------------------------------------------------------------------
    def chemistry(self):
        ox = {k: self.v[f"clinker_{k}_pct"] / 100 for k in ("cao", "sio2", "al2o3", "fe2o3", "mgo")}
        rest = 1 - sum(ox.values())  # alkalis, sulphate, phosphate: carried with lime's heat capacity
        c3s = 4.071 * ox["cao"] - 7.600 * ox["sio2"] - 6.718 * ox["al2o3"] - 1.430 * ox["fe2o3"]  # Bogue
        c4af = ox["fe2o3"] / M["fe2o3"]
        c3a = ox["al2o3"] / M["al2o3"] - c4af
        silica = ox["sio2"] / M["sio2"]
        lime = ox["cao"] / M["cao"]
        alite = min(max(c3s, 0) / M["c3s"], silica, lime - 2 * silica - 3 * c3a - 4 * c4af)
        self.minerals = {"c3s": alite, "c2s": silica - alite, "c3a": c3a, "c4af": c4af,
                         "cao": lime - 2 * silica - alite - 3 * c3a - 4 * c4af}  # mol/kg at full reaction
        raw = 1 - self.v["calcined_at_inlet"]
        self.co2_left = raw * lime * self.clinker  # mol/s still in the meal
        s = {k: tab.copy() for k, tab in SOLID.items()}
        for k, q in HEAT.items():
            s[k] += q * M[k]
        self.h0 = (lime * s["cao"] + silica * s["sio2"] + ox["al2o3"] / M["al2o3"] * s["al2o3"]
                   + c4af * s["fe2o3"] + ox["mgo"] / M["mgo"] * s["mgo"] + rest / M["cao"] * s["cao"])
        # what each reaction adds to the heat content of the products of one kg of clinker, at full extent
        self.h_calcite = raw * lime * (s["caco3"] - s["cao"] - CALCINE)  # per unit of carbonate still present
        self.h_c2s = silica * (s["c2s"] - 2 * s["cao"] - s["sio2"])
        self.h_alum = (c3a * (s["c3a"] - 3 * s["cao"] - s["al2o3"])
                       + c4af * (s["c4af"] - 4 * s["cao"] - s["al2o3"] - s["fe2o3"]))
        self.h_c3s = alite * (s["c3s"] - s["c2s"] - s["cao"])
        solid = float(at(self.h0 + self.h_c2s + self.h_alum + self.h_c3s, 1723.15)
                      - at(self.h0 + self.h_c2s + self.h_alum + self.h_c3s, 273.15))
        self.melt = CLINKER_1450 - solid  # J/kg: what the plant's own heat content leaves for the liquid
        self.h0 = self.h0 + self.melt * np.clip((GRID - 273.15 - LIQUID_FROM) / (LIQUID_TO - LIQUID_FROM), 0, 1)
        self.h_clinker = self.h0 + self.h_c2s + self.h_alum + self.h_c3s

    def bed_heat(self, t, ext, dust=0.0):
        """J/s carried by the bed; ext = extents of calcite, C2S, aluminates, C3S; dust = kg/s of clinker fallen in."""
        h = (at(self.h0, t) + (1 - ext[0]) * at(self.h_calcite, t) + ext[1] * at(self.h_c2s, t)
             + ext[2] * at(self.h_alum, t) + ext[3] * at(self.h_c3s, t))
        return self.clinker * h + dust * at(self.h_clinker, t)

    # -- fuel and air ------------------------------------------------------------------------------------------------
    def combustion(self):
        v = self.v
        fuel = v["fuel_kg_h"] / 3600
        c = v["fuel_c_pct"] / 100 / 0.012011 + v["fuel_s_pct"] / 100 / 0.03206  # mol/kg; SO2 counted as CO2
        h2 = v["fuel_h_pct"] / 100 / 0.002016
        need = fuel * (c + h2 / 2)  # mol O2/s
        self.o2_need, self.made_co2, self.made_h2o = need, fuel * c, fuel * h2
        self.o2_in = (1 + v["excess_air"]) * need
        self.n2 = self.o2_in * 79.05 / 20.95
        self.air = (self.o2_in + self.n2) * 0.028965  # kg/s
        self.release = fuel * v["fuel_net_kj_kg"] * 1e3 * (1 - self.unexplained)  # W
        first = min(v["primary_air_kg_h"] / 3600 / self.air, 1.0)
        mix = lambda t: self.o2_in * at(GAS["o2"], t) + self.n2 * at(GAS["n2"], t)
        cold, warm = mix(v["primary_air_c"] + 273.15), mix(v["secondary_air_c"] + 273.15)
        self.air_heat = float(first * cold + (1 - first) * warm)
        self.flame = v["flame_diameters"] * 2 * self.r_in
        edge = np.arange(self.n + 1) * self.dx
        self.burnt = np.interp(edge / self.flame, BURNT_AT, BURNT)
        self.burnt[-1] = 1.0
        # clinker dust blown in from the cooler at the secondary air's heat falls evenly over the flame's length
        dust = v["dust_kg_per_kg_clinker"] * self.clinker
        self.aloft = dust * np.clip(1 - edge / self.flame, 0, 1)
        self.dust_heat = float(dust * at(self.h_clinker, v["secondary_air_c"] + 273.15))

    def gas_flow(self, co2):
        f = self.burnt[1:]
        return {"co2": f * self.made_co2 + co2, "h2o": f * self.made_h2o, "n2": self.n2 + 0 * co2,
                "o2": self.o2_in - f * self.o2_need}

    @staticmethod
    def gas_heat(flow, t):
        return sum(flow[k] * at(GAS[k], t) for k in flow)

    # -- heat exchanged in each cell, W/m ----------------------------------------------------------------------------
    def exchange(self, tg, tb, tw, co2, top):
        v = self.v
        flow = self.gas_flow(co2)
        total = sum(flow.values())
        share = {k: f / total for k, f in flow.items()}
        dry = 1 - share["h2o"]
        power = lambda lo, hi: lo * (tg / 300) ** (math.log(hi / lo) / math.log(1000 / 300))
        k_g = sum(share[g] / dry * power(a, b) for g, (a, b, _, _) in CARRY.items())
        mu = sum(share[g] / dry * power(a, b) for g, (_, _, a, b) in CARRY.items())
        volume = total * R_GAS * tg / (v["pressure_atm"] * 101325)  # m3/s
        mass = sum(flow[g] * M_GAS[g] for g in flow)
        density = mass / volume
        re = density * volume / self.gas_area * self.width / mu
        spin = density * self.omega * self.width ** 2 / mu
        h_gb = 0.46 * k_g / self.width * re ** 0.535 * spin ** 0.104 * self.fill ** -0.341
        h_gw = 1.54 * k_g / self.width * re ** 0.575 * spin ** -0.292
        path = 0.95 * (2 * self.r_in - self.depth)
        clear = 1 - smith(tg, share["co2"] * v["pressure_atm"], share["h2o"] * v["pressure_atm"], path)
        dust = v["dust_kg_per_kg_clinker"] * self.clinker / volume
        e_g = 1 - clear * np.exp(-DUST_M2_KG * dust * path)
        e_g = np.where(self.x < self.flame, np.maximum(e_g, EPS_FLAME), e_g)
        # radiation between the gas and two grey surfaces that see each other through it
        eg, eb, ew = SIGMA * tg ** 4, SIGMA * top ** 4, SIGMA * tw ** 4
        a, b = self.chord, self.open_wall
        sb, sw, across = EPS_BED / (1 - EPS_BED) * a, EPS_WALL / (1 - EPS_WALL) * b, a * (1 - e_g)
        m11, m22 = sb + a * e_g + across, sw + b * e_g + across
        r1, r2 = sb * eb + a * e_g * eg, sw * ew + b * e_g * eg
        det = m11 * m22 - across ** 2
        jb, jw = (r1 * m22 + across * r2) / det, (r2 * m11 + across * r1) / det
        to_bed, to_wall = sb * (jb - eb), sw * (jw - ew)
        # the wall that has just come round under the bed
        k_b = v["bed_conductivity_w_mk"]
        alpha = k_b / (v["bed_density_kg_m3"] * 1050.0)
        # heat enters the bed through grains that lie on top only while they slide down the chord (semi-infinite solid)
        h_top = 2 * k_b / np.sqrt(math.pi * alpha * a / v["surface_speed_m_s"])
        h_wb = 11.6 * k_b / self.covered * (self.omega * self.r_in ** 2 * self.angle / alpha) ** 0.3
        under = h_wb * self.covered * (tw - tb)
        return {"gas_bed": h_gb * a * (tg - top), "gas_wall": h_gw * b * (tg - tw), "rad_bed": to_bed,
                "rad_wall": to_wall, "wall_bed": under, "sink": h_top * a * (top - tb), "e_g": e_g,
                "speed": volume / self.gas_area}

    def fallen(self):
        """kg/s of dust in the bed as it leaves each cell."""
        return self.aloft[0] - self.aloft[1:] if self.along else self.aloft[:-1]

    # -- the equations -----------------------------------------------------------------------------------------------
    def residual(self, u):
        tg, tb, tw, ts = u[0] * 1e3, u[1] * 1e3, u[2] * 1e3, u[3] * 1e3
        ext, co2, top = u[4:8], u[8] * max(self.co2_left, 1.0), u[9] * 1e3
        v, dx = self.v, self.dx
        prev = lambda a, first: np.concatenate([[first], a[:-1]])
        # the bed comes from the feed end, or (a wrong kiln, for the tests) from the burner end
        up = (lambda a, first: prev(a, first)) if self.along else (lambda a, first: np.concatenate([a[1:], [first]]))
        q = self.exchange(tg, tb, tw, co2, top)
        meal = v["meal_c"] + 273.15
        start = np.zeros((4, 1))
        rows = []
        falling = (self.aloft[:-1] - self.aloft[1:]) * at(self.h_clinker, tg)
        gas = self.gas_heat(self.gas_flow(co2), tg) + self.aloft[1:] * at(self.h_clinker, tg)
        gas_in = prev(gas, self.air_heat + self.dust_heat)
        bed = self.bed_heat(tb, ext, self.fallen())
        bed_in = up(bed, float(self.bed_heat(np.array([meal]), start)[0]))
        freed = (ext[0] - up(ext[0], 0.0)) * self.co2_left  # mol/s
        carried = freed * at(GAS["co2"], tb)
        burn = self.release * np.diff(self.burnt)
        to_bed = q["gas_bed"] + q["rad_bed"] + q["wall_bed"]
        from_gas = q["gas_bed"] + q["gas_wall"] + q["rad_bed"] + q["rad_wall"]
        big = self.release / self.n
        rows.append((gas - gas_in - burn + from_gas * dx - carried + falling) / big)
        rows.append((bed - bed_in - to_bed * dx + carried - falling) / big)
        out = 2 * math.pi * self.r_out * shell_flux(ts, 2 * self.r_out, self.ambient, v["wind_m_s"], v["pressure_atm"])
        rows.append((out + q["wall_bed"] - q["gas_wall"] - q["rad_wall"]) * dx / big)
        hot = tw - out * self.wall / (2 * math.pi * self.r_in)
        if self.r_brick > self.r_in:
            through = 2 * math.pi / math.log(self.r_brick / self.r_in) * (at(BRICK, hot) - at(BRICK, ts))
        else:  # bare steel, for the tests: 45 W/mK through its thickness
            through = 2 * math.pi * self.r_in * 45 / v["shell_thickness_m"] * (hot - ts)
        rows.append((out - through) / 1e4)
        lag = (dx / self.speed) / (v["reaction_lag_s"] + dx / self.speed)
        for e, name in zip(ext, ("calcite", "c2s", "alum", "c3s")):
            low, high = self.window[name]
            ready = np.clip((tb - 273.15 - low) / (high - low), 0, 1)
            before = up(e, 0.0)
            rows.append(e - before - lag * np.maximum(ready - before, 0))
        rows.append((co2 - prev(co2, 0.0) - freed) / max(self.co2_left, 1.0))
        rows.append((q["sink"] - q["gas_bed"] - q["rad_bed"]) * dx / big)
        return np.array(rows)

    def solve(self, start=None, tol=1e-9, most=400):
        n = self.n
        if start is None:
            s = self.x / self.length
            start = np.array([2.1 - 0.8 * s, 1.7 - 0.55 * s, 1.75 - 0.5 * s, 0.52 - 0.05 * s,
                              np.ones(n), 1 - 0.8 * s, 1 - s, np.clip(1 - 2 * s, 0, 1), s, 1.8 - 0.6 * s])
        u, step = start.copy(), 0.05
        r = self.residual(u)
        m = len(u)
        size = lambda q: float(np.max(np.abs(q)))
        for turn in range(most):
            if size(r) < tol or not np.isfinite(size(r)):
                break
            # numerical Jacobian: a cell feels only itself and its two neighbours, so 3 m probes give all of it
            low, mid, high = (np.zeros((n, m, m)) for _ in range(3))
            for j in range(m):
                for colour in range(3):
                    probe = u.copy()
                    cells = np.arange(colour, n, 3)
                    probe[j, cells] += 1e-7
                    d = (self.residual(probe) - r) / 1e-7
                    mid[cells, :, j] = d[:, cells].T
                    left, right = cells[cells > 0], cells[cells < n - 1]
                    high[left - 1, :, j] = d[:, left - 1].T
                    low[right + 1, :, j] = d[:, right + 1].T
            mid += np.eye(m) * np.array([1, 1, 1, 0.1, 0, 0, 0, 0, 0, 1]) / step
            du = thomas(low, mid, high, -r.T)
            du = du.T * min(1.0, 0.15 / max(np.max(np.abs(du[:, HOT])), 1e-30))
            new = u + du
            new[HOT] = np.clip(new[HOT], 0.26, 3.1)
            new[4:8] = np.clip(new[4:8], 0, 1)
            fresh = self.residual(new)
            step = min(step * float(np.clip(size(r) / max(size(fresh), 1e-30), 0.3, 3.0)), 1e12)
            u, r = new, fresh
        self.turns, self.left = turn, size(r)
        if not self.left < 1e-6:  # so that a NaN fails too
            raise RuntimeError(f"no steady state found: residual {self.left:.2e} after {turn} turns")
        self.u = u
        return self

    # -- what comes out ----------------------------------------------------------------------------------------------
    def discharge(self):
        return float(self.u[1][0 if not self.along else -1] * 1e3 - 273.15)

    def close(self):
        """Finds the share of the fuel's heat that must be left out for clinker to leave at the stated temperature.

        Plant balances call this the unaccounted loss. Every published input stays as printed."""
        def miss(share):
            self.unexplained = share
            self.combustion()
            self.solve(self.u)
            return self.discharge() - self.v["discharge_c"]

        near = self.unexplained
        f = miss(near)
        while abs(f) >= 0.01:  # walk towards the answer until it is passed
            far = near + math.copysign(0.05, f)
            if not -0.5 < far < 0.9:
                raise RuntimeError("no share of the fuel's heat gives the stated discharge")
            g = miss(far)
            if f * g <= 0:
                break
            near, f = far, g
        while abs(f) >= 0.01:
            middle = near - f * (far - near) / (g - f)
            h = miss(middle)
            if abs(h) < 0.01:
                break
            if h * f < 0:
                far, g, f = middle, h, f * 0.5  # Illinois: halve the side that stays
            else:
                near, f, g = middle, h, g * 0.5
        return self

    def fit(self, rounds=15, close=True):
        """One resistance per zone for coating, less lost brick, so that each zone's mean shell is the measured one."""
        self.solve()
        x0, x1, measured, scored = shell_points(self.case)
        middle = 0.5 * (x0 + x1)
        edge = np.array(self.case["shell"]["wall_zones_m"].split(), float)
        zones = len(edge) - 1
        value = np.full(zones, 0.03)
        flux = lambda t: float(shell_flux(np.array([t]), 2 * self.r_out, self.ambient, self.v["wind_m_s"],
                                          self.v["pressure_atm"])[0]) * self.r_out / self.r_in
        for _ in range(rounds):
            if close:
                self.close()
            shell = self.shell_at(x0, x1)
            worst = 0.0
            for z in range(zones):
                pick = scored & (middle >= edge[z]) & (middle < edge[z + 1])
                cell = (self.x >= edge[z]) & (self.x < edge[z + 1])
                goal, now = measured[pick].mean() + 273.15, shell[pick].mean() + 273.15
                worst = max(worst, abs(goal - now))
                hot = self.u[2][cell].mean() * 1e3
                value[z] += (hot - goal) / flux(goal) - (hot - now) / flux(now)
            if worst < 0.01:
                break
            self.set_wall(edge, value)
            self.solve(self.u)
        self.misfit = worst
        self.zones = [float(q) for q in value]
        return self

    def set_wall(self, edge, value):
        self.wall = value[np.minimum(np.searchsorted(edge, self.x, side="right") - 1, len(value) - 1)]
        self.profile = (edge / self.length, value.copy())

    def use(self, profile):
        share, value = profile
        self.wall = value[np.minimum(np.searchsorted(share, self.x / self.length, side="right") - 1, len(value) - 1)]
        return self

    def shell_at(self, x0, x1):
        """Mean shell temperature (C) between two distances."""
        edge = np.arange(self.n + 1) * self.dx
        whole = np.concatenate([[0], np.cumsum(self.u[3] * 1e3 - 273.15) * self.dx])
        return (np.interp(x1, edge, whole) - np.interp(x0, edge, whole)) / (x1 - x0)

    def account(self):
        """Every stream of heat across the kiln's outside, W above 25 C; counted from the ends, not from the cells."""
        tg, tb, ts = self.u[0] * 1e3, self.u[1] * 1e3, self.u[3] * 1e3
        ext, co2 = self.u[4:8], self.u[8] * max(self.co2_left, 1.0)
        meal = np.array([self.v["meal_c"] + 273.15])
        last = 0 if not self.along else -1
        out = 2 * math.pi * self.r_out * shell_flux(ts, 2 * self.r_out, self.ambient, self.v["wind_m_s"],
                                                    self.v["pressure_atm"])
        return {"fuel": self.release, "air": self.air_heat, "meal": float(self.bed_heat(meal, np.zeros((4, 1)))[0]),
                "dust": self.dust_heat, "gas": float(self.gas_heat(self.gas_flow(co2), tg)[-1]),
                "clinker": float(self.bed_heat(tb, ext, self.fallen())[last]), "shell": float(np.sum(out) * self.dx)}

    def balance(self):
        a = self.account()
        gone = a["gas"] + a["clinker"] + a["shell"]
        return (a["fuel"] + a["air"] + a["dust"] + a["meal"] - gone) / (a["fuel"] + a["air"])

    def o2_dry(self):
        f = {k: float(q[-1]) for k, q in self.gas_flow(self.u[8] * max(self.co2_left, 1.0)).items()}
        return 100 * f["o2"] / (f["o2"] + f["n2"] + f["co2"])


def thomas(low, mid, high, rhs):
    """Block tridiagonal solve; rhs has one row per cell."""
    n = len(mid)
    c, d = np.zeros_like(high), np.zeros_like(rhs)
    c[0], d[0] = np.linalg.solve(mid[0], high[0]), np.linalg.solve(mid[0], rhs[0])
    for i in range(1, n):
        both = np.linalg.solve(mid[i] - low[i] @ c[i - 1], np.column_stack([high[i], rhs[i] - low[i] @ d[i - 1]]))
        c[i], d[i] = both[:, :-1], both[:, -1]
    for i in range(n - 2, -1, -1):
        d[i] -= c[i] @ d[i + 1]
    return d


def shell_points(case):
    s = case["shell"]
    nums = lambda key: np.array(s[key].split(), float)
    skip = {int(q) - 1 for q in s["unscored"].split()}
    t = nums("celsius")
    return nums("from_m"), nums("to_m"), t, np.array([i not in skip for i in range(len(t))])


def errors(k):
    """(root mean square, mean) error of the shell over the scored points, C."""
    x0, x1, measured, scored = shell_points(k.case)
    miss = (k.shell_at(x0, x1) - measured)[scored]
    return float(np.sqrt(np.mean(miss ** 2))), float(np.mean(miss))


def record(k):
    """The whole answer, for other programs: numbers as text, series with single spaces, as in the case files."""
    r = lambda a, d=6: " ".join(f"{float(q):.{d}f}" for q in np.atleast_1d(a))
    c = lambda row: r(k.u[row] * 1e3 - 273.15, 3)
    x0, x1, measured, scored = shell_points(k.case)
    q = k.exchange(k.u[0] * 1e3, k.u[1] * 1e3, k.u[2] * 1e3, k.u[8] * max(k.co2_left, 1.0), k.u[9] * 1e3)
    return {
        "schema": "fconc-kiln-profile/1", "computed_by": "reference/kiln1d.py", "case": k.case["case"],
        "what": k.case["what"], "caveats": k.case["caveats"], "inputs": k.case["inputs"],
        "wall": "radial", "wall_from": getattr(k, "first", k).case["case"],
        "x_m": r(k.x, 4), "gas_c": c(0), "bed_c": c(1), "bed_surface_c": c(9), "wall_c": c(2), "shell_c": c(3),
        "bed_depth_m": r(k.depth), "fill": r(k.fill), "bed_m_s": r(k.speed), "gas_m_s": r(q["speed"], 4),
        "wall_resistance_m2k_w": r(k.wall),
        "reacted": dict(zip(("calcite", "belite", "aluminates", "alite"), (r(e) for e in k.u[4:8]))),
        "co2_mol_s": r(k.u[8] * max(k.co2_left, 1.0), 4),
        "rpm": r(k.rpm, 4), "residence_min": r(k.minutes, 3), "residence_saeman_min": r(k.saeman_minutes, 3),
        "discharge_c": r(k.discharge(), 3), "o2_dry_pct": r(k.o2_dry(), 4),
        "unexplained_share_of_fuel": r(k.unexplained),
        "heat_kj_per_kg": {n: r(w / k.clinker / 1e3, 3) for n, w in k.account().items()},
        "heat_in_minus_out": f"{k.balance():.1e}",
        "shell_points": {"from_m": r(x0, 2), "to_m": r(x1, 2), "measured_c": r(measured, 2),
                         "scored": " ".join("1" if q else "0" for q in scored), "computed_c": r(k.shell_at(x0, x1), 2)},
    }


def report(k, others=()):
    """Prints the answer; others = [(heading, computed shell)] to set beside it, point by point."""
    u, v = k.u, k.v
    print(k.case["what"])
    print(f"  {k.turns} turns, residual {k.left:.1e}; heat in minus out {100 * k.balance():.5f} % of fuel and air")
    print("  heat, kJ/kg clinker: " + ", ".join(f"{n} {q / k.clinker / 1e3:.0f}" for n, q in k.account().items()))
    spare = k.unexplained * v["fuel_kg_h"] / 3600 * v["fuel_net_kj_kg"] / k.clinker
    print(f"  fuel's heat left unexplained {100 * k.unexplained:.1f} %, {spare:.0f} kJ/kg clinker")
    print(f"  clinker leaves at {k.discharge():.0f} C (stated: {v['discharge_c']:.0f}); hottest gas "
          f"{u[0].max() * 1e3 - 273.15:.0f} C, bed {u[1].max() * 1e3 - 273.15:.0f} C; gas at the feed end "
          f"{u[0][-1] * 1e3 - 273.15:.0f} C, O2 {k.o2_dry():.2f} % dry "
          f"(measured {k.case['inlet_o2_dry_pct']['value']})")
    print(f"  {k.rpm:.2f} rpm; residence {k.minutes:.1f} min by the formula, {k.saeman_minutes:.1f} by Saeman; "
          f"fill {100 * k.fill.min():.1f} to {100 * k.fill.max():.1f} %; liquid's heat {k.melt / 1e3:.0f} kJ/kg")
    x0, x1, measured, scored = shell_points(k.case)
    columns = [("computed", k.shell_at(x0, x1)), *others]
    print("  shell, C:    from     to  measured" + "".join(f"{name:>16}  error" for name, _ in columns))
    for i in range(len(measured)):
        print(f"           {x0[i]:7.2f}{x1[i]:7.2f}{measured[i]:10.1f}"
              + "".join(f"{t[i]:16.1f}{t[i] - measured[i]:+7.1f}" for _, t in columns)
              + ("" if scored[i] else "  unscored"))
    for name, t in columns:
        miss = (t - measured)[scored]
        rms = np.sqrt(np.mean(miss ** 2))
        print(f"  {name}: rms error {rms:.1f} C, mean {miss.mean():+.1f} C, {scored.sum()} points")
    print(f"  the measured points' own spread about their mean: {measured[scored].std():.1f} C")


SPREAD = [  # assumed inputs, and the range each could reasonably have
    ("flame_diameters", 3.5, 6.5), ("dust_kg_per_kg_clinker", 0.05, 0.30), ("reaction_lag_s", 20, 180),
    ("bed_conductivity_w_mk", 0.15, 0.6), ("surface_speed_m_s", 1, 3), ("bed_density_kg_m3", 1200, 1600),
    ("repose_deg", 35, 45), ("brick_thickness_m", 0.18, 0.22), ("slope_percent", 3, 4), ("wind_m_s", 0.5, 5)]


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("case")
    p.add_argument("--fit", metavar="OTHER.json", help="take the wall from a fit to this kiln")
    p.add_argument("--cells", type=int, default=120)
    p.add_argument("--json", action="store_true")
    p.add_argument("--spread", action="store_true", help="change each assumed input in turn")
    a = p.parse_args()

    def load(path):
        with open(path, encoding="utf-8") as f:
            return json.load(f)

    case, other = load(a.case), load(a.fit) if a.fit else None

    def run(**change):
        if not a.fit:
            return Kiln(case, a.cells, **change).fit()
        first = Kiln(other, a.cells, **{n: q for n, q in change.items() if n != "slope_percent"}).fit()
        k = Kiln(case, a.cells, **change).use(first.profile).solve()
        k.zones = first.zones
        k.first = first
        return k

    k = run()
    if a.json:
        print(json.dumps(record(k), indent=1))
        return
    others = []
    if a.fit:
        x0, x1, measured, scored = shell_points(case)
        f0, f1, theirs, _ = shell_points(other)
        whole = np.concatenate([[0.0], np.cumsum(theirs * (f1 - f0))]) / k.first.length
        edge = np.concatenate([f0, f1[-1:]]) / k.first.length
        area = lambda x: np.interp(x / k.length, edge, whole)
        bare = Kiln(case, a.cells)
        bare.wall = 0 * bare.wall
        others = [("their shell", (area(x1) - area(x0)) / (x1 - x0) * k.length),
                  ("whole brick", bare.solve().shell_at(x0, x1))]
        print("the wall comes from " + other["what"])
    print("  coating, less lost brick, m2K/W by zone: " + " ".join(f"{q:.4f}" for q in k.zones))
    report(k, others)
    if a.spread:
        base = (k.discharge(), k.u[0][-1] * 1e3 - 273.15, 100 * k.unexplained, *errors(k))
        print("  assumed input changed             clinker C  feed-end gas C  unexplained %  shell rms C  shell mean C")
        for name, low, high in SPREAD:
            for value in (low, high):
                q = run(**{name: float(value)})
                now = (q.discharge(), q.u[0][-1] * 1e3 - 273.15, 100 * q.unexplained, *errors(q))
                print(f"  {name:>24} {value:<7g}" + "".join(f"{n - o:+14.1f}" for n, o in zip(now, base)))


if __name__ == "__main__":
    main()
