#!/usr/bin/env python3
"""Measured weather by the hour, and how fast it dries fresh concrete: the reference for `fconc-world`'s `weather`
module (plan §44.25, BD-112).

    python3 -I weather.py day FILE DATE OFFSET CONCRETE_F     24 lines for one day by local time, for tests/weather.rs
    python3 -I weather.py year FILE CONCRETE_F                one line per hour of the file: the evaporation

FILE is one of `archive/twin/weather/`. A line of `day` is the air's temperature in thousandths of a °F and the
evaporation in millionths of a lb/ft²/h, with `-` for what the station did not give.

Evaporation is Menzel's equation, 0.44 (es - ed) (0.253 + 0.096 v), with pressures in psi and v in miles an hour (Texas
CTR 0-5106-1, eq. 3-35, p. 43). Saturated vapour has 0.61094 exp(17.625 t / (t + 243.04)) kPa at t °C (Alduchov and
Eskridge, 1996). The numbers here are decimals of 40 digits, rounded once at the end.
"""

import datetime
from decimal import ROUND_HALF_UP, Decimal, getcontext
import functools
import sys

getcontext().prec = 40
KPA_PER_PSI = Decimal("6.894757293168")
MPS_PER_MPH = Decimal("0.44704")


@functools.lru_cache(maxsize=None)
def psi(celsius):
    return Decimal("0.61094") * (Decimal("17.625") * celsius / (celsius + Decimal("243.04"))).exp() / KPA_PER_PSI


def evaporation(concrete_f, dew_point, wind):
    """Millionths of a lb/ft²/h, from whole °F, tenths of a °C and tenths of a metre a second."""
    if dew_point is None or wind is None:
        return None
    gap = psi((Decimal(concrete_f) - 32) * 5 / 9) - psi(Decimal(dew_point) / 10)
    lost = Decimal("0.44") * gap * (Decimal("0.253") + Decimal("0.096") * Decimal(wind) / 10 / MPS_PER_MPH)
    return max(0, int((lost * 1_000_000).quantize(Decimal(1), ROUND_HALF_UP)))


def read(path):
    """{UTC time: (temperature, dew point, wind)}."""
    hours = {}
    with open(path, encoding="ascii") as f:
        for line in f:
            date, *cells = line.split()
            for h, cell in enumerate(cells):
                at = datetime.datetime.fromisoformat(date) + datetime.timedelta(hours=h)
                hours[at] = tuple(None if v == "-" else int(v) for v in cell.split(","))
    return hours


def shown(value):
    return "-" if value is None else str(value)


def main(args):
    if args[0] == "year":
        for _, dew, wind in read(args[1]).values():
            print(shown(evaporation(int(args[2]), dew, wind)))
        return
    hours, midnight = read(args[1]), datetime.datetime.fromisoformat(args[2])
    for h in range(24):
        at = midnight + datetime.timedelta(hours=h) - datetime.timedelta(hours=int(args[3]))
        warm, dew, wind = hours.get(at, (None, None, None))
        air = None if warm is None else int(Decimal(warm) / 10 * 9 / 5 * 1000 + 32_000)
        print(shown(air), shown(evaporation(int(args[4]), dew, wind)))


if __name__ == "__main__":
    main(sys.argv[1:])
