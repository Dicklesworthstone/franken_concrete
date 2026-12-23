"""Slump on the road and at the site, for `day.py` and `load.py` (plan §44.24 and §44.29).

Whole numbers: seconds in the turning drum, micrometres of slump, thousandths of a pound of water per cubic yard.
"""

# WA-RD 831.1 (Trejo and Chen, WSDOT, 2014), table 7-4, p. 268: slump in mm, the mean of two tests, of a Class 4000
# concrete mixed centrally and then turned in a truck mixer; by drum rpm and retarder. The row for 8 rpm with retarder
# disagrees with itself in inches (4.25 in is not 121 mm). The millimetres are the ones the report's own fit used: they
# give its printed R² of 94%, and the inches give 96%.
MINUTES = (5, 15, 60, 90, 120)
SLUMP_MM = {(4, False): (98, 83, 60, 41, 10), (4, True): (102, 92, 35, 19, 10),
            (8, False): (95, 83, 38, 10, 0), (8, True): (121, 70, 41, 16, 6),
            (15, False): (137, 108, 22, 0), (15, True): (146, 98, 13, 6)}
# ASTM C94/C94M-20, 7.1.2: a target slump of 2 to 4 in, ± 1 in, where the concrete is delivered.
TARGET_UM, TOLERANCE_UM = 100_000, 25_000

# What a site may do with a load that is too stiff. ASTM C94/C94M-20, 12.7: water once, on arrival and before discharge,
# within the mix's design water, and then at least 30 turns of the drum; at 12 turns a minute, that takes 150 seconds.
TURNS_S = 150
# NRMCA, CIP 26 (2014), p. 1, "a rule of thumb that works reasonably well": a gallon, or roughly 10 lb, for each cubic
# yard raises the slump by an inch.
RULE_LB_PER_INCH, INCH_UM = 10, 25_400
# How much of the design water the plant kept back: 5% of 302 lb, as in one of the Texas trials below. Assumed.
HELD_MLB = 15_000
# CTR 1117-1 (Texas, 1988), figures 4.1 to 4.4, pp. 45-48, with the water of tables 3.1 to 3.4, pp. 32-35: concrete of
# 90 to 99 °F in truck mixers, tested before and after water went in. Each is (pounds for each cubic yard, quarter
# inches gained). The markers of the figures lie on quarter inches to within 0.06 in.
GAINS = ((12, 7), (24, 14), (12, 5),  # 5 sacks of cement, water after 45 minutes; the last after 75
         (12, 2), (24, 6), (12, 16), (12, 5), (12, 10),  # 5 sacks, after 75 minutes; the last three after 105
         (15, 12), (29, 12), (15, 7), (15, 19), (15, 11),  # 7 sacks, after 45 minutes; the last three after 75
         (15, 11), (24, 7), (15, 13), (15, 14), (15, 8))  # 7 sacks, after 75 minutes; the last three after 105


def along(points, x):
    """The straight line between the two measured points around `x`, rounded down."""
    for (x0, y0), (x1, y1) in zip(points, points[1:]):
        if x0 <= x <= x1:
            return (y0 * (x1 - x) + y1 * (x - x0)) // (x1 - x0)
    raise ValueError(x)


def left(first_um, turning, row=SLUMP_MM[4, False]):
    """The slump after `turning` seconds in the drum, when it was `first_um` after five minutes. A site has to decide
    outside the measured minutes too, and there the nearest of them stands in. No truck on the days' maps gets there."""
    turning = min(max(turning, 60 * MINUTES[0]), 60 * MINUTES[-1])
    return along([(60 * m, first_um * mm // row[0]) for m, mm in zip(MINUTES, row)], turning)


def back(slump_um, turning):
    """The slump after five minutes of a load that has `slump_um` after `turning` seconds."""
    return slump_um * 1_000_000 // left(1_000_000, turning)


def first(way, off):
    """The slump after five minutes when the plant aims at the ordered one after `way` seconds and is `off` by some."""
    return back(TARGET_UM, way) + off


def fits(first_um, turning):
    return abs(left(first_um, turning) - TARGET_UM) <= TOLERANCE_UM


def stiff(first_um, turning):
    return left(first_um, turning) < TARGET_UM - TOLERANCE_UM


def dose(first_um, turning):
    """The water that a site adds to a stiff load: what the rule asks for, and no more than the plant kept back."""
    return min((TARGET_UM - left(first_um, turning)) * 1000 * RULE_LB_PER_INCH // INCH_UM, HELD_MLB)


def after_water(first_um, turning, draw):
    """What the slump after five minutes would have been, had the load always had the slump that the site's water gives
    it after `turning` seconds. A `draw` below 2**32 picks one of the measured gains."""
    pounds, quarters = GAINS[draw * len(GAINS) >> 32]
    gained = dose(first_um, turning) * quarters * INCH_UM // (4000 * pounds)
    return back(left(first_um, turning) + gained, turning)
