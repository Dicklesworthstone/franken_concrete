"""Takes the shadows of buildings and raised roads out of the photographs round San Antonio's plants.

The scene throws its own, with the sun where the day has it, so that those of June 7, 2022 would lie beside them. How high
everything stands is measured, and the sun's way over San Antonio on that day is known: so each shadow's place follows from
the hour. What is as dark there as a shadow gets the sunlight back that it lacks.
"""

import base64, math

import numpy as np, PIL.Image, PIL.ImageDraw
import scipy.ndimage as nd

import tops
from bushes import unpack

WIDE = 1600
# When each photograph was taken, in hours from noon by the sun: where the walls' shadows are darkest up to their ends and
# end soonest beyond. Plant 0 has too few walls to tell, and no shadow of one that anybody sees.
HOURS = {1: 0.75, 2: 0.9, 3: 1.2, 4: 1.7, 5: 1.4, 6: -2.8}
LATITUDE, DECLINATION = math.radians(29.45), math.radians(22.75)
# How far the picture of a wall may lie from where it stands, m.
LEAN = 2.0


def shadow(hour):
    """How far east and north the shadow of a metre falls."""
    w = math.radians(15 * hour)
    up = math.asin(math.sin(LATITUDE) * math.sin(DECLINATION) + math.cos(LATITUDE) * math.cos(DECLINATION) * math.cos(w))
    east = -math.cos(DECLINATION) * math.sin(w)
    north = math.cos(LATITUDE) * math.sin(DECLINATION) - math.sin(LATITUDE) * math.cos(DECLINATION) * math.cos(w)
    k = 1 / math.hypot(east, north) / math.tan(up)
    return -east * k, -north * k


def blocks(text):
    """Every building's outline, m from the south-west corner, and its height."""
    for kind, numbers, spots in tops.read(text):
        form, ring = kind % 16, [(x / 4, y / 4) for x, y in spots]
        if form == tops.BOX:
            continue
        if form == 0:
            yield ring, numbers[0] / 10
            continue
        w, d, turn = numbers[0] / 4, numbers[1] / 4, numbers[2] / 256 * math.pi
        c, s = math.cos(turn), math.sin(turn)
        yield [(ring[0][0] + u * c - v * s, ring[0][1] + u * s + v * c) for u, v in ((-w / 2, -d / 2), (w / 2, -d / 2), (w / 2, d / 2), (-w / 2, d / 2))], (numbers[3] + numbers[4] / 2) / 10


def roads(record):
    """The raised roads: each a list of rings, the first its edge and the others its holes, of corners with their height over the ground."""
    grid = record["high"]
    d = np.frombuffer(base64.b64decode(grid["steps"]), np.int8).astype(int).reshape(grid["rows"], grid["cols"])
    d[:, 0] = grid["first"] + np.cumsum(d[:, 0]) - d[0, 0]
    low = np.cumsum(d, 1) / 10
    cell = WIDE / grid["cols"]
    ground = lambda x, y: low[min(grid["rows"] - 1, max(0, int((WIDE - y) / cell))), min(grid["cols"] - 1, max(0, int(x / cell)))]
    it, at = iter(unpack(record["decks"])), [0, 0, 0]
    back = lambda n: n // 2 if n % 2 == 0 else -(n + 1) // 2
    for many in it:
        rings = []
        for _ in range(many):
            ring = []
            for _ in range(next(it)):
                at = [v + back(next(it)) for v in at]
                x, y = at[0] / 4, at[1] / 4
                ring.append((x, y, max(0.0, at[2] / 10 - ground(x, y))))
            rings.append(ring)
        yield rings


def places(record, hour, n):
    """Where the photograph has a building or a raised road, and where the shadows of them fall."""
    (dx, dy), q = shadow(hour), n / WIDE
    solid, dark = PIL.Image.new("L", (n, n)), PIL.Image.new("L", (n, n))
    a, b = PIL.ImageDraw.Draw(solid), PIL.ImageDraw.Draw(dark)
    spot = lambda x, y, h=0: ((x + dx * h) * q, (WIDE - y - dy * h) * q)
    for ring, tall in blocks(record["buildings"]):
        if len(ring) < 3:
            continue
        a.polygon([spot(x, y) for x, y in ring], fill=1)
        steps = math.ceil(tall * math.hypot(dx, dy) * q) + 1
        for k in range(steps + 1):
            b.polygon([spot(x, y, tall * k / steps) for x, y in ring], fill=1)
    for rings in roads(record) if record["decks"] else ():
        for down in (0, 0.8, 1.6):
            one = PIL.Image.new("L", (n, n))
            draw = PIL.ImageDraw.Draw(one)
            for i, ring in enumerate(rings):
                draw.polygon([spot(x, y, max(0, h - down)) for x, y, h in ring], fill=0 if i else 1)
            dark.paste(1, mask=one.point(lambda v: 255 * v))
        one = PIL.Image.new("L", (n, n))
        draw = PIL.ImageDraw.Draw(one)
        for i, ring in enumerate(rings):
            draw.polygon([spot(x, y) for x, y, _ in ring], fill=0 if i else 1)
        solid.paste(1, mask=one.point(lambda v: 255 * v))
    return np.asarray(solid) > 0, np.asarray(dark) > 0


def lit(plant, photo, record):
    """The photograph, 0 to 255, with the sun in those shadows, and how much of each point was shadow."""
    if plant not in HOURS:
        return photo, np.zeros(photo.shape[:2])
    n = photo.shape[0]
    q = n / WIDE
    solid, dark = places(record, HOURS[plant], n)
    wide = nd.distance_transform_edt(~dark) <= LEAN * q
    light = (np.clip(photo, 1, 255) / 255) ** 2.2
    bright = light @ np.array([0.3, 0.6, 0.1])
    # What lies open round about, in the sun: without roofs, shadows, and the darkest fifth, which is trees and their shade.
    open_ = ~wide & ~solid
    open_ &= bright > np.quantile(bright[open_], 0.2)
    beside, seen = np.zeros_like(light), np.zeros((n, n))
    for far in (3, 7, 16):
        weight = nd.gaussian_filter(open_.astype(np.float32), far * q)
        take = np.clip(weight / 0.12, 0, 1) * (1 - seen)
        beside += np.stack([nd.gaussian_filter((light[..., i] * open_).astype(np.float32), far * q) for i in range(3)], -1) / np.maximum(weight, 1e-6)[..., None] * take[..., None]
        seen += take
    beside /= np.maximum(seen, 1e-6)[..., None]
    share = nd.gaussian_filter(bright, 0.6) / np.maximum(1e-4, beside @ np.array([0.3, 0.6, 0.1]))
    # Leaves are dark as well, and stay as they are.
    leaves = (photo[..., 1] - (photo[..., 0] + photo[..., 2]) / 2) / np.maximum(8, photo.mean(-1)) > 0.07
    much = np.clip((0.62 - share) / 0.22, 0, 1) * wide * ~nd.binary_dilation(solid, iterations=1) * ~leaves * (seen > 0.5)
    much = np.clip(nd.gaussian_filter(nd.maximum_filter(much, 3), 0.9), 0, 1)
    full = much > 0.95
    if full.sum() < 200:
        return photo, much
    # All of it lacks the same light: the sun's. So one factor to a colour does for the whole picture.
    more = np.median(beside[full] / np.maximum(light[full], 1e-4), 0)
    new = np.minimum(light * more, beside * 1.25)
    # What is so dark tells light from dark still, but hardly one colour from another. That it has from what lies beside it.
    weigh = np.array([0.3, 0.6, 0.1])
    new = new * 0.25 + beside * ((new @ weigh) / np.maximum(1e-4, beside @ weigh))[..., None] * 0.75
    new = new * 0.7 + beside * 0.3
    out = light * (1 - much[..., None]) + new * much[..., None]
    print(f"plant {plant}: {(much > 0.5).sum() / q / q:.0f} m² of shadow, which lacked {np.round(more, 1)} times its light")
    return (np.clip(out, 0, 1) ** (1 / 2.2) * 255).astype(photo.dtype), much
