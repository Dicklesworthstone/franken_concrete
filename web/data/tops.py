"""What the laser survey of 2017 shows on the large flat roofs round San Antonio's plants: their steps and what stands on them.

`make.py` calls `add` in its step `rounds`, after the buildings are written into `round-N.json` with one height each. Here a
hall gets a block for each level of its roof, and each block the boxes that were measured on it: coolers, fans, hatches.
Which of these a box is, the survey doesn't say.
"""

import base64, json, math, pathlib

import numpy as np
import scipy.ndimage as nd
import shapely, shapely.affinity

from bushes import pack, signed, unpack

HERE = pathlib.Path(__file__).resolve().parent
# Metres to a side of a cell, least area of a roof that is looked at, m², and the least step between two of its levels, m.
CELL, LARGE, STEP = 0.5, 220, 0.6
# The mark of a box that stands on the block before it, where a building has its kind.
BOX = 8


def read(text):
    """The buildings of a file, one after the other: kind (and sixteen times its use), its numbers, and for a flat one its outline in quarters of a metre."""
    it, at = iter(unpack(text)), [0, 0]
    back = lambda n: n // 2 if n % 2 == 0 else -(n + 1) // 2

    def spot():
        at[0] += back(next(it))
        at[1] += back(next(it))
        return tuple(at)

    for kind in it:
        if kind % 16 == 0:
            many, tall = next(it), next(it)
            yield kind, [tall], [spot() for _ in range(many)]
        else:
            where = spot()
            yield kind, [next(it) for _ in range(4 if kind == BOX else 5)], [where]


def write(blocks):
    """The same the other way round."""
    out, last = [], (0, 0)
    for kind, numbers, spots in blocks:
        out += [kind, len(spots), *numbers] if kind % 16 == 0 else [kind]
        for x, y in spots:
            out += [signed(x - last[0]), signed(y - last[1])]
            last = x, y
        if kind % 16:
            out += numbers
    return pack(out)


def rings(mask, u0, v0):
    """The outlines of a mask's parts in the frame of its building, straight where a step of a cell is no more than the grid's."""
    out = []
    marks, n = nd.label(mask)
    for i, where in enumerate(nd.find_objects(marks), 1):
        rows, cols = np.nonzero(marks[where] == i)
        part = shapely.union_all(shapely.box(cols + where[1].start, rows + where[0].start, cols + where[1].start + 1, rows + where[0].start + 1))
        part = shapely.Polygon(part.exterior) if part.geom_type == "Polygon" else part.convex_hull
        part = part.simplify(1.6)
        # The median has rounded its corners off. What fills its rectangle is one.
        if part.area > 0.88 * part.envelope.area:
            part = part.envelope
        out.append(shapely.affinity.affine_transform(part, [CELL, 0, 0, CELL, u0, v0]))
    return out


def levels(shape, x, y, z, hard):
    """
    The levels of one roof and what stands on them, in the building's own frame: for each level its outline, its height and
    its boxes. None if the survey has too few points there. `shape` and the points are in that frame already. `hard` are the
    points that the survey itself takes for a building's.
    """
    u0, v0, u1, v1 = shape.bounds
    nu, nv = math.ceil((u1 - u0) / CELL) + 2, math.ceil((v1 - v0) / CELL) + 2
    u0, v0 = u0 - CELL, v0 - CELL
    i, j = ((y - v0) / CELL).astype(int), ((x - u0) / CELL).astype(int)
    ok = (i >= 0) & (i < nv) & (j >= 0) & (j < nu)
    i, j, z, hard = i[ok], j[ok], z[ok], hard[ok]
    gu, gv = np.meshgrid(u0 + (np.arange(nu) + 0.5) * CELL, v0 + (np.arange(nv) + 0.5) * CELL)
    inside = shapely.contains_xy(shape, gu, gv)
    high = np.full((nv, nu), -np.inf)
    np.maximum.at(high, (i, j), z)
    hit = ~np.isinf(high) & inside
    if hit.sum() < 0.35 * inside.sum():
        return None
    near = tuple(nd.distance_transform_edt(~hit, return_distances=False, return_indices=True))
    high = high[near]
    # The roof without what is narrower than four metres.
    soft = nd.median_filter(high, 9)
    even = (nd.maximum_filter(soft, 3) - nd.minimum_filter(soft, 3) < 0.34) & inside
    marks, n = nd.label(even)
    size = np.bincount(marks.ravel(), minlength=n + 1) * CELL**2
    keep = [k for k in range(1, n + 1) if size[k] > 36]
    if not keep:
        return None
    own = np.where(np.isin(marks, keep), marks, 0)
    own = np.where(inside, own[tuple(nd.distance_transform_edt(own == 0, return_distances=False, return_indices=True))], 0)
    # Parts that lie level with one another are one.
    at = {k: float(np.median(soft[own == k])) for k in keep}
    order = sorted(keep, key=lambda k: -size[k])
    same = {}
    for k in order:
        twin = next((m for m in same.values() if abs(at[m] - at[k]) < STEP), None)
        same[k] = twin or k
    own = np.select([own == k for k in keep], [same[k] for k in keep], 0)
    tops = sorted(set(same.values()), key=lambda k: at[k])
    main = max(tops, key=lambda k: (own == k).sum())
    parts, left = [], shape
    for k in sorted(tops, key=lambda k: -at[k]):
        if k == main:
            continue
        mask = nd.binary_opening(nd.binary_closing(own == k, np.ones((5, 5))) & inside, np.ones((6, 6)))
        for ring in rings(mask, u0, v0):
            # Flush with the walls where it comes near them.
            ring = ring.buffer(0).intersection(shape)
            if ring.area < 30 or ring.geom_type != "Polygon":
                continue
            # One that touches no wall stands on the roof. Every other is cut out of it.
            if at[k] < at[main] or not shape.buffer(-0.8).contains(ring):
                ring = ring.intersection(left)
                rest = left.difference(ring)
                if rest.geom_type != "Polygon" or ring.geom_type != "Polygon" or rest.interiors or rest.area < 30 or ring.area < 30:
                    continue
                left = rest
            parts.append([ring, at[k], []])
    parts.insert(0, [left, at[main], []])
    # What stands on a level: higher than the plane that fits it, and no larger than a small lorry.
    for part in parts:
        on = shapely.contains_xy(part[0].buffer(-1.1), gu, gv)
        if part is parts[0]:
            for other in parts[1:]:
                on &= ~shapely.contains_xy(other[0].buffer(1.1), gu, gv)
        if on.sum() < 40:
            continue
        a = np.stack([gu[on], gv[on], np.ones(on.sum())], 1)
        flat = np.abs(high[on] - part[1]) < 1.0
        for _ in range(3):
            if flat.sum() < 20:
                break
            fit = np.linalg.lstsq(a[flat], high[on][flat], rcond=None)[0]
            flat = np.abs(high[on] - a @ fit) < 0.25
        if flat.sum() < 20:
            continue
        over_plane = fit[0] * gu + fit[1] * gv + fit[2]
        over = np.where(on, high - over_plane, 0)
        found, many = nd.label(nd.binary_closing((over > 0.42) & (over < 5), np.ones((2, 2))) & on)
        above = z - over_plane[i, j]
        its = np.where((above > 0.42) & on[i, j], found[i, j], 0)
        for k, where in enumerate(nd.find_objects(found), 1):
            mine = found[where] == k
            # A tree that hangs over a roof has no flat top, and the survey takes it for leaves. So it does some low coolers.
            up = above[its == k]
            if len(up) < 3 or (hard[its == k].mean() < 0.5 and (up.max() > 1.8 or np.ptp(np.percentile(up, (30, 90))) > 0.3)) or up.max() > 5:
                continue
            l, w = (s.stop - s.start for s in where[::-1])
            if mine.sum() * CELL**2 < 0.7 or mine.sum() * CELL**2 > 70 or mine.mean() < 0.5 or max(l, w) * CELL > 15 or (hit[where] & mine).sum() < 2:
                continue
            # High and thin it is the edge of a higher part, or a pole.
            if (tall := float(np.percentile(over[where][mine], 75))) > max(1.8, 2 * min(l, w) * CELL):
                continue
            part[2].append((u0 + (where[1].start + l / 2) * CELL, v0 + (where[0].start + w / 2) * CELL, l * CELL, w * CELL, tall))
    return parts


def split(text, ground, x, y, z, hard):
    """The buildings of a file with the steps of their roofs and their boxes. `ground` tells its height at a place, by which the points' heights `z` are, and `hard` which of them the survey takes for a building's."""
    import shapely.geometry

    order = np.argsort(y)
    x, y, z, hard = x[order], y[order], z[order], hard[order]
    out, count = [], [0, 0, 0]
    for kind, numbers, spots in read(text):
        outline = [(a / 4, b / 4) for a, b in spots]
        shape = shapely.Polygon(outline).buffer(0) if kind % 16 == 0 and len(outline) > 2 else None
        if shape is None or shape.area < LARGE or shape.geom_type != "Polygon":
            out.append((kind, numbers, spots))
            continue
        x0, y0, x1, y1 = shape.bounds
        a, b = np.searchsorted(y, (y0 - 1, y1 + 1))
        ok = (x[a:b] > x0 - 1) & (x[a:b] < x1 + 1)
        # Along its longest side.
        (ax, ay), (bx, by) = max(zip(outline, outline[1:] + outline[:1]), key=lambda s: math.dist(*s))
        turn = math.atan2(by - ay, bx - ax) % math.pi
        c, s = math.cos(turn), math.sin(turn)
        px, py = x[a:b][ok], y[a:b][ok]
        own = shapely.affinity.affine_transform(shape, [c, s, -s, c, 0, 0])
        parts = levels(own, px * c + py * s, py * c - px * s, z[a:b][ok], hard[a:b][ok])
        if parts is None or parts[0][1] - ground(shape.centroid.x, shape.centroid.y) < 1.8:
            out.append((kind, numbers, spots))
            continue
        count[0] += 1
        for ring, at, boxes in parts:
            ring = shapely.affinity.affine_transform(ring, [c, -s, s, c, 0, 0]).simplify(0.3)
            corners = [(round(a * 4), round(b * 4)) for a, b in list(shapely.geometry.polygon.orient(ring).exterior.coords)[:-1]]
            corners = [p for p, q in zip(corners, corners[1:] + corners[:1]) if p != q]
            # The scene puts a block on the ground below the mean of its corners.
            foot = ground(sum(p[0] for p in corners) / 4 / len(corners), sum(p[1] for p in corners) / 4 / len(corners))
            out.append((kind, [max(18, round((at - foot) * 10))], corners))
            count[1] += 1
            for u, v, l, w, tall in boxes:
                out.append((BOX, [round(l * 4), round(w * 4), round(turn / math.pi * 256) % 256, round(tall * 10)], [(round((u * c - v * s) * 4), round((u * s + v * c) * 4))]))
                count[2] += 1
    return write(out), count


def add(plant, points):
    """Writes the steps and the boxes into one plant's file. `points`: x and y, m from the south-west corner, height over the sea, whether the survey takes it for a building's, and the ground to the metre."""
    x, y, z, hard, low = points
    path = HERE / f"round-{plant}.json"
    record = json.loads(path.read_text())
    n = low.shape[0]
    ground = lambda a, b: float(low[min(n - 1, max(0, int(b))), min(n - 1, max(0, int(a)))])
    before = len(record["buildings"])
    record["buildings"], (halls, blocks, boxes) = split(record["buildings"], ground, x, y, z, hard)
    path.write_text(json.dumps(record, separators=(",", ":"), ensure_ascii=False) + "\n")
    print(f"round-{plant}.json: {halls} large flat roofs of {blocks} levels with {boxes} boxes on them, {(len(record['buildings']) - before) / 1000:.1f} kB more")
