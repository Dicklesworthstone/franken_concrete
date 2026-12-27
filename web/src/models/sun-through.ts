/**
 * The sunlight that a clear cylinder of water throws on level ground: its shadow, and the bright line in it.
 *
 * Every patch of ground asks where its light would have come from. If the vessel stands in the way, that light is taken
 * off there and followed through wall and water by Snell's and Fresnel's laws, up to four times from wall to wall, and
 * put down where it lands. Metres, y up, the vessel over the origin.
 */
import { VESSEL } from "./vessel";

/** Refractive index of water, and of the acrylic round it. */
export const [WATER, ACRYLIC] = [1.333, 1.49];
/** The ground it is worked out for: away from the sun from `from` on, and `wide` across. */
export const SHADE = { from: -0.35, long: 2.8, wide: 1.3 } as const;

/** The share of light that a surface sends back, unpolarized, from index `n1` into `n2`; 1 where all of it stays inside. */
export function fresnel(cos: number, n1: number, n2: number): number {
  const q = n1 / n2;
  const sin2 = q * q * (1 - cos * cos);
  if (sin2 >= 1) return 1;
  const c = Math.sqrt(1 - sin2);
  const s = (n1 * cos - n2 * c) / (n1 * cos + n2 * c);
  const p = (n2 * cos - n1 * c) / (n2 * cos + n1 * c);
  return (s * s + p * p) / 2;
}

/**
 * How much of the sun's light reaches each patch, 1 being open ground, with the water standing `level` above the ground
 * and the sun at `elevation`, in short steps for `slowly`. `na` patches along the light by `nb` across, which is even, and
 * `fine` by `fine` rays to a patch.
 */
export function* throughInSteps(level: number, elevation: number, [na, nb]: readonly [along: number, across: number], fine = 3): Generator<void, Float32Array> {
  const { r, h, wall, base } = VESSEL;
  const R = r + wall;
  const top = h + base;
  const { from, long, wide } = SHADE;
  const [flat, down, tan] = [Math.cos(elevation), -Math.sin(elevation), Math.tan(elevation)];
  const out = new Float32Array(na * nb);
  const add = (i: number, j: number, much: number) => {
    if (i >= 0 && i < na && j >= 0 && j < nb) out[j * na + i]! += much;
  };
  const put = (a: number, b: number, much: number) => {
    const x = ((a - from) / long) * na - 0.5;
    const y = (b / wide + 0.5) * nb - 0.5;
    const i = Math.floor(x);
    const j = Math.floor(y);
    const u = x - i;
    const v = y - j;
    add(i, j, much * (1 - u) * (1 - v));
    add(i + 1, j, much * u * (1 - v));
    add(i, j + 1, much * (1 - u) * v);
    add(i + 1, j + 1, much * u * v);
  };
  const share = 1 / (fine * fine);
  const [da, db] = [long / (na * fine), wide / (nb * fine)];
  const last = R + top / tan;
  // One side of the light is the other in a mirror, so only one is followed.
  const rows = (nb / 2) * fine;
  for (let j = Math.max(0, rows - Math.floor(R / db)); j < rows; j++) {
    if (j % 6 === 5) yield;
    const b = (j + 0.5) * db - wide / 2;
    const half = Math.sqrt(R * R - b * b);
    const cos = (half / R) * flat;
    const front = fresnel(cos, 1, ACRYLIC);
    // One pass through a wall of acrylic in air.
    const clear = (1 - front) / (1 + front);
    const onto = 1 - fresnel(-down, 1, WATER);
    for (let i = Math.ceil((half - from) / da - 0.5); i < na * fine; i++) {
      const a = from + (i + 0.5) * da;
      if (a > last) break;
      // Where the ray comes in and goes out: a along the light, b across it.
      const y0 = (a + half) * tan;
      const y1 = (a - half) * tan;
      if (y1 >= top) break;
      let light = share;
      let x = -half;
      let y = y0;
      let z = b;
      // Which way the surface faces, into the water.
      let nx = half / R;
      let ny = 0;
      let nz = -b / R;
      if (y0 <= level) {
        // What the wall sends back lands in front of it.
        put(x + ((flat - 2 * cos * nx) * y0) / -down, z - (2 * cos * nz * y0) / -down, light * front);
        light *= 1 - front;
      } else {
        if (y0 < top) light *= clear;
        if (y1 >= level) {
          put(a, b, light * clear - share);
          continue;
        }
        // Down through the open top or the empty part, onto the water.
        x = a - level / tan;
        y = level;
        nx = nz = 0;
        ny = -1;
        light *= onto;
      }
      put(a, b, -share);
      // In, by Snell's law.
      const c = flat * nx + down * ny;
      const q = 1 / WATER;
      const g = Math.sqrt(1 - q * q * (1 - c * c)) - q * c;
      let dx = q * flat + g * nx;
      let dy = q * down + g * ny;
      let dz = g * nz;
      for (let hop = 0; hop < 4 && light > share * 0.01; hop++) {
        const e = dx * dx + dz * dz;
        const f = x * dx + z * dz;
        const side = (-f + Math.sqrt(Math.max(0, f * f - e * (x * x + z * z - R * R)))) / e;
        const cap = dy > 1e-6 ? (level - y) / dy : dy < -1e-6 ? -y / dy : 1e9;
        const go = Math.max(0, Math.min(side, cap));
        x += dx * go;
        y += dy * go;
        z += dz * go;
        const up = cap < side;
        // The base takes it.
        if (up && dy < 0) break;
        const mx = up ? 0 : x / R;
        const my = up ? 1 : 0;
        const mz = up ? 0 : z / R;
        const into = dx * mx + dy * my + dz * mz;
        const back = fresnel(into, WATER, 1);
        if (back < 1) {
          const s = Math.sqrt(1 - WATER * WATER * (1 - into * into)) - WATER * into;
          const fall = -(WATER * dy + s * my);
          if (fall > 0) put(x + ((WATER * dx + s * mx) * y) / fall, z + ((WATER * dz + s * mz) * y) / fall, light * (1 - back));
        }
        light *= back;
        dx -= 2 * into * mx;
        dy -= 2 * into * my;
        dz -= 2 * into * mz;
      }
    }
  }
  yield;
  for (let j = 0; j < nb / 2; j++)
    for (let i = 0; i < na; i++) {
      const k = j * na + i;
      const l = (nb - 1 - j) * na + i;
      out[k] = out[l] = 1 + out[k]! + out[l]!;
    }
  // The sun is half a degree wide, which blurs an edge by a centimetre for every metre the light has gone.
  yield;
  const soft = new Float32Array(out.length);
  const at = (i: number, j: number) => out[Math.min(nb - 1, Math.max(0, j)) * na + Math.min(na - 1, Math.max(0, i))]!;
  for (let j = 0; j < nb; j++) {
    if (j % 40 === 39) yield;
    for (let i = 0; i < na; i++) soft[j * na + i] = (at(i - 1, j - 1) + at(i + 1, j - 1) + at(i - 1, j + 1) + at(i + 1, j + 1) + 2 * (at(i - 1, j) + at(i + 1, j) + at(i, j - 1) + at(i, j + 1)) + 4 * at(i, j)) / 16;
  }
  return soft;
}
