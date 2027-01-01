/**
 * What the buildings of San Antonio are drawn with, round a plant (`fleet-round.ts`) and along a truck's way
 * (`fleet-ride.ts`): faces with what the shader has to know of a wall, and the shader's own words for them.
 */
import * as THREE from "three";

/** What a face is, in the last number of `aWall`. A house is from 1 on, a workshop or a store from 2, with what comes after the point to tell one from the next. */
export const [CONCRETE, HOUSE, SHOP, ROAD, ROOF, DOOR, LAMP] = [-1, 1, 2, 3, 4, 5, 6];

export const NOISE = `
float hash(vec2 p) { vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float noise(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f); return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + 1.0), f.x), f.y); }`;

/** Takes `uSky` and `uBeam`. */
export const TONE = `
// The photographs were taken under a high sun in haze. This gives them back their depth and their colour. Those round the
// plants are paler still, and what is grey in them has a tenth less green than red: fine sets both right.
vec3 deepen(vec3 c, float fine) {
  c = pow(c * mix(vec3(1.0), vec3(0.915, 1.0, 0.985), fine), vec3(mix(1.25, 1.42, fine))) * mix(1.3, 1.12, fine);
  return max(mix(vec3(dot(c, vec3(0.3, 0.6, 0.1))), c, mix(1.32, 1.18, fine)), 0.0);
}
/** What reaches the shade: the sky, and up close also what the sunlit ground round about throws back. */
vec3 shaded(float up, float fine) { return mix(uSky, vec3(dot(uSky, vec3(0.3, 0.6, 0.1))), 0.4 * fine) * (0.62 + 0.38 * up) + uBeam * 0.13 * fine; }`;

/**
 * A wall by its four numbers: metres along it and up it, its height, and what it is. `glow` is what comes out of its
 * windows. Takes `uSky` and `uNight`.
 */
export const WALL = `
float seam(float at, float every, float wide, float px) { float d = abs(fract(at / every + 0.5) - 0.5) * every; return smoothstep(wide + px, wide, d) * min(1.0, wide * 2.0 / max(px, 1e-4)); }
vec3 wall(vec4 w, out vec3 glow) {
  float id = fract(w.w), shop = step(2.0, w.w);
  vec2 at = w.xy; glow = vec3(0.0);
  float px = max(fwidth(at.x), fwidth(at.y));
  if (w.w < 0.0) return vec3(0.42, 0.40, 0.37) * (0.9 + 0.2 * noise(at * 0.7)) * (0.94 + 0.12 * noise(at * 9.0));
  // A street lamp: galvanised steel, and what shines at its end has a one for its first number.
  if (w.w >= 6.0) { glow = vec3(1.0, 0.70, 0.36) * 3.0 * step(0.5, w.x); return vec3(0.40, 0.41, 0.42); }
  if (w.w >= 5.0) {
    // A sectional door: four rows of pressed panels.
    vec2 cell = abs(fract(at / vec2(0.61, 0.53)) - 0.5) * vec2(0.61, 0.53);
    float press = smoothstep(0.0, 0.03 + px, max(cell.x - 0.22, cell.y - 0.17));
    vec3 c = mix(vec3(0.70, 0.68, 0.63), vec3(0.42, 0.34, 0.26), step(0.7, id)) * (0.97 - 0.14 * press) * (1.0 - 0.4 * seam(at.y, 0.53, 0.008, px));
    return c;
  }
  // Limestone, brick, siding and stucco, and sheet steel or cast walls for the larger ones.
  vec3 c = shop > 0.5
    ? (id < 0.35 ? vec3(0.62, 0.60, 0.55) : id < 0.6 ? vec3(0.50, 0.52, 0.52) : id < 0.8 ? vec3(0.55, 0.47, 0.36) : vec3(0.70, 0.69, 0.66))
    : (id < 0.3 ? vec3(0.60, 0.52, 0.40) : id < 0.5 ? vec3(0.36, 0.20, 0.14) : id < 0.75 ? vec3(0.66, 0.64, 0.58) : id < 0.9 ? vec3(0.40, 0.45, 0.44) : vec3(0.52, 0.43, 0.30));
  c *= 0.92 + 0.16 * noise(at * vec2(0.6, 0.9) + id * 40.0);
  if (shop > 0.5) c *= 1.0 - 0.18 * smoothstep(0.25, 0.05, px) * step(0.62, fract(at.x * 1.6));
  else if (px < 0.16) {
    float near = smoothstep(0.16, 0.05, px);
    if (id < 0.5) {
      // Blocks of limestone, or bricks, in courses with broken joints.
      vec2 block = id < 0.3 ? vec2(0.56, 0.26) : vec2(0.215, 0.076);
      float row = floor(at.y / block.y), u = at.x / block.x + (id < 0.3 ? hash(vec2(row, id * 77.0)) : 0.5 * mod(row, 2.0));
      vec2 in_ = abs(fract(vec2(u, at.y / block.y)) - 0.5) * block;
      float joint = 1.0 - smoothstep(0.004, 0.012 + px, min(block.x * 0.5 - in_.x, block.y * 0.5 - in_.y));
      c *= mix(1.0, (0.80 + 0.36 * hash(vec2(floor(u), row) + id * 31.0)) * (1.0 - 0.30 * joint), near * (id < 0.3 ? 1.0 : smoothstep(0.075, 0.02, px)));
    } else if (id < 0.9) c *= 1.0 - 0.30 * near * seam(at.y, 0.19, 0.012, px);
    else c *= 1.0 + 0.12 * near * (noise(at * 14.0) - 0.5);
  }
  // A window or a door to a bay, on every floor. Not every bay has one.
  float bay = shop > 0.5 ? 6.5 : 3.1, floor_ = 3.0;
  float level = floor(at.y / floor_);
  vec2 cell = vec2(floor(at.x / bay), level), in_ = vec2(fract(at.x / bay) * bay, at.y - level * floor_);
  float pick = hash(cell + id * 91.0);
  bool door = shop > 0.5 && pick < 0.45;
  vec2 half_ = shop > 0.5 ? (door ? vec2(1.8, 2.0) : vec2(1.1, 0.5)) : vec2(0.62, 0.68);
  float high = shop > 0.5 ? (door ? 2.0 : 2.2) : 1.55;
  bool has = at.y > 0.0 && (level + 1.0) * floor_ < w.z + 0.9 && pick < (shop > 0.5 ? 0.62 : 0.74) && !(door && level > 0.0);
  vec2 mid = in_ - vec2(bay * 0.5, high), off = abs(mid) - half_;
  float out_ = max(off.x, off.y);
  float pane = has ? smoothstep(px, -px, out_) : 0.0;
  float rim = has ? smoothstep(px, -px, out_ - 0.09) - pane : 0.0;
  c *= 1.0 - (has ? 0.35 * smoothstep(0.16, 0.0, abs(mid.y + half_.y + 0.14)) * step(abs(mid.x), half_.x + 0.12) * smoothstep(0.2, 0.06, px) : 0.0);
  c = mix(c, vec3(0.72, 0.70, 0.66), rim);
  float lit = step(hash(cell.yx + id * 57.0), shop > 0.5 ? 0.12 : 0.42);
  if (door) c = mix(c, vec3(0.58, 0.58, 0.56) * (0.85 + 0.15 * step(0.5, fract(at.y * 2.0))), pane);
  else {
    // Glass has the sky in it, more of it towards its top, over whatever hangs behind.
    vec3 glass = vec3(0.030, 0.036, 0.042) + uSky * (0.05 + 0.10 * smoothstep(-half_.y, half_.y, mid.y)) + vec3(0.16, 0.15, 0.13) * step(0.55, pick * 1.7) * step(mid.y, half_.y * (pick * 3.0 - 1.4)) * (1.0 - uNight);
    // Two sashes, one over the other.
    float bars = max(smoothstep(0.025 + px, 0.02, abs(mid.y)), smoothstep(0.02 + px, 0.012, abs(mid.x)) * step(0.5, shop + step(id, 0.6))) * smoothstep(0.09, 0.03, px);
    c = mix(c, mix(glass, vec3(0.68, 0.66, 0.62), bars), pane);
    glow = vec3(1.0, 0.66, 0.34) * pane * lit * (0.6 + 0.8 * pick) * (1.0 - bars);
  }
  // The footing, and the shade of the eaves.
  if (shop < 0.5) {
    c = mix(c, vec3(0.40, 0.385, 0.36), smoothstep(px, -px, at.y - 0.2));
    c *= 1.0 - 0.30 * smoothstep(0.55, 0.0, w.z - at.y) * smoothstep(0.3, 0.06, px);
  }
  return c;
}`;

export type P = readonly [x: number, y: number, z: number];

/**
 * A ring of corners [x, z], against the clock seen from above with south at +z, moved inwards by so many metres. Less
 * where it is so narrow that the sides would meet.
 */
export function inset(ring: readonly (readonly [number, number])[], by: number): [number, number][] {
  const n = ring.length;
  let [area, round] = [0, 0];
  const inward = ring.map(([x, z], i) => {
    const [a, b] = ring[(i + 1) % n]!;
    const long = Math.hypot(a - x, b - z) || 1;
    area += (a * z - x * b) / 2;
    round += long;
    return [(b - z) / long, (x - a) / long] as const;
  });
  const d = Math.min(by, area / round);
  return ring.map(([x, z], i) => {
    const [[a, b], [c, e]] = [inward[(i + n - 1) % n]!, inward[i]!];
    const k = d / Math.max(0.3, 1 + a * c + b * e);
    return [x + (a + c) * k, z + (b + e) * k];
  });
}

/** Collects faces with what the shader wants to know of each corner. */
export function faces() {
  const [at, normal, wall]: [number[], number[], number[]] = [[], [], []];
  const [e, f, n] = [new THREE.Vector3(), new THREE.Vector3(), new THREE.Vector3()];
  /** One face, corners against the clock seen from outside. `w` holds the four numbers for each corner. A road is lit as if it were level. */
  const face = (p: readonly P[], w?: readonly (readonly [number, number, number, number])[], level = false) => {
    e.set(p[1]![0] - p[0]![0], p[1]![1] - p[0]![1], p[1]![2] - p[0]![2]);
    f.set(p[2]![0] - p[0]![0], p[2]![1] - p[0]![1], p[2]![2] - p[0]![2]);
    if (level) n.set(0, 1, 0);
    else n.crossVectors(e, f).normalize();
    for (let i = 2; i < p.length; i++)
      for (const k of [0, i - 1, i]) {
        at.push(...p[k]!);
        normal.push(n.x, n.y, n.z);
        wall.push(...(w ? w[k]! : [0, 0, 0, 0]));
      }
  };
  return {
    face,
    /** A roof or a floor: turned over if it looks the wrong way. */
    lid(p: readonly P[], what = 0, up = true) {
      const y = (p[1]![2] - p[0]![2]) * (p[2]![0] - p[0]![0]) - (p[1]![0] - p[0]![0]) * (p[2]![2] - p[0]![2]);
      face(y > 0 === up ? p : [...p].reverse(), what ? p.map(() => [0, 0, 0, what] as const) : undefined, what === ROAD);
    },
    /**
     * A roof under a photograph. Each corner has its colour from a place `from`, [x, z], further in: along its edge the
     * photograph has the shade of its walls and the grass beside it. Its sheets lie along `turn`, half turns from 0 to 1.
     */
    roof(p: readonly P[], from: readonly (readonly [number, number])[], turn: number) {
      const w = p.map(([x, , z], i) => [from[i]![0] - x, from[i]![1] - z, 1 + turn, 0] as const);
      const y = (p[1]![2] - p[0]![2]) * (p[2]![0] - p[0]![0]) - (p[1]![0] - p[0]![0]) * (p[2]![2] - p[0]![2]);
      if (y > 0) face(p, w);
      else face([...p].reverse(), w.reverse());
    },
    /** An upright wall from a to b, seen with a on the left, from `foot` up to a height at each end. */
    wall(a: readonly [number, number], b: readonly [number, number], base: number, down: number, ya: number, yb: number, what: number, peak?: number) {
      const long = Math.hypot(b[0] - a[0], b[1] - a[1]);
      const high = Math.min(ya, yb) - base;
      const p: P[] = [[a[0], base - down, a[1]], [b[0], base - down, b[1]], [b[0], yb, b[1]]];
      const w: [number, number, number, number][] = [[0, -down, high, what], [long, -down, high, what], [long, yb - base, high, what]];
      if (peak !== undefined) {
        p.push([(a[0] + b[0]) / 2, peak, (a[1] + b[1]) / 2]);
        w.push([long / 2, peak - base, high, what]);
      }
      p.push([a[0], ya, a[1]]);
      w.push([0, ya - base, high, what]);
      face(p, w);
    },
    done() {
      const g = new THREE.BufferGeometry();
      g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
      g.setAttribute("normal", new THREE.Float32BufferAttribute(normal, 3));
      g.setAttribute("aWall", new THREE.Float32BufferAttribute(wall, 4));
      return g;
    },
  };
}
