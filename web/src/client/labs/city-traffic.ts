/**
 * Cars and pickups on Pittsburgh's roads and bridges, as many as the vehicles a day in the public record make at a busy
 * hour, each at the speed of its road. In the map's meters, like the ground.
 */
import * as THREE from "three";
import { rng } from "../../models/maths";
import { clamp, mix } from "./stage";

export interface Lane {
  /** Points along the middle of the road, y up. */
  line: readonly (readonly [x: number, y: number, z: number])[];
  /** Vehicles a day, both ways. */
  cars: number;
  lanes: number;
}
/** Share of a day's traffic that passes in its busiest hour. */
const PEAK = 0.09;

interface Path {
  at: readonly (readonly [number, number, number])[];
  /** Distance to each point. */
  far: number[];
  long: number;
  /** Meters a second. */
  pace: number;
  lanes: number;
}
interface Car {
  path: Path;
  s: number;
  /** The point of the path it last passed. */
  on: number;
  back: boolean;
  side: number;
  pace: number;
  size: number;
}

/** A car of one unit: 4.7 m long, 1.8 m wide and 1.5 m high, nose toward +z. Its glass and tires are painted in. */
function shape(): THREE.BufferGeometry {
  const [at, color, index]: [number[], number[], number[]] = [[], [], []];
  const loft = (rings: [y: number, z0: number, z1: number, half: number][], shade: number[]) => {
    rings.forEach(([y, z0, z1, x], k) => {
      if (!k) return;
      const [v, a, b, h] = rings[k - 1]!;
      const [low, high] = [[[-h, v, b], [h, v, b], [h, v, a], [-h, v, a]], [[-x, y, z1], [x, y, z1], [x, y, z0], [-x, y, z0]]];
      for (let i = 0; i < 4; i++) {
        const j = (i + 1) % 4;
        const n = at.length / 3;
        at.push(...low[i]!, ...low[j]!, ...high[j]!, ...high[i]!);
        for (let q = 0; q < 4; q++) color.push(shade[k - 1]!, shade[k - 1]!, shade[k - 1]!);
        index.push(n, n + 1, n + 2, n, n + 2, n + 3);
      }
    });
    const [y, z0, z1, x] = rings.at(-1)!;
    const n = at.length / 3;
    at.push(-x, y, z1, x, y, z1, x, y, z0, -x, y, z0);
    for (let q = 0; q < 4; q++) color.push(1, 1, 1);
    index.push(n, n + 1, n + 2, n, n + 2, n + 3);
  };
  loft([[0.05, -2.1, 2.1, 0.8], [0.32, -2.3, 2.3, 0.88], [0.78, -2.35, 2.3, 0.9], [0.92, -2.2, 2.1, 0.84]], [0.04, 0.9, 1]);
  loft([[0.9, -1.9, 1.05, 0.8], [1.4, -1.25, 0.25, 0.64], [1.47, -1.1, 0.1, 0.58]], [0.06, 1]);
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
  g.setAttribute("color", new THREE.Float32BufferAttribute(color, 3));
  g.setIndex(index);
  const own = g.toNonIndexed();
  own.computeVertexNormals();
  return own;
}
const PAINTS = ["#d9dadb", "#17181a", "#8d9196", "#3b3f45", "#b9bcc0", "#7a1c1c", "#24405f", "#e7e4da", "#50555a", "#5b2a22"];

export interface Traffic {
  parts: THREE.Object3D[];
  /** Cars are drawn as cars within this of the place, and as their lamps alone beyond it. They grow into it unless told to `jump`. */
  near(x: number, y: number, reach: number, jump?: boolean): void;
  /** Keeps one side of a road free for a scene's own truck, by its place among the lanes given. -1 opens all. */
  hold(lane: number, back: boolean): void;
  step(seconds: number): void;
}
export function traffic(lanes: Lane[], most: number): Traffic {
  const r = rng(19);
  const paths: [Path, number][] = [];
  const byLane = new Map<number, Path>();
  let total = 0;
  for (const [k, l] of lanes.entries()) {
    const far = [0];
    for (let i = 1; i < l.line.length; i++) far.push(far[i - 1]! + Math.hypot(l.line[i]![0] - l.line[i - 1]![0], l.line[i]![1] - l.line[i - 1]![1], l.line[i]![2] - l.line[i - 1]![2]));
    const long = far.at(-1)!;
    if (long < 30 || !l.cars) continue;
    // 35 mph in town, 55 on the parkways.
    const pace = l.cars > 40_000 ? 24.6 : 15.6;
    const many = (l.cars * PEAK * long) / (3600 * pace);
    const path: Path = { at: l.line, far, long, pace, lanes: l.lanes };
    paths.push([path, many]);
    byLane.set(k, path);
    total += many;
  }
  const share = Math.min(1, most / total);
  const all: Car[] = [];
  let owed = 0;
  for (const [path, many] of paths) {
    owed += many * share;
    for (; owed >= 1; owed--) {
      const back = path.lanes > 1 && r() < 0.5;
      const each = Math.max(1, Math.floor(path.lanes / 2));
      all.push({ path, s: r() * path.long, on: 0, back, side: path.lanes > 1 ? 1.8 + 3.5 * Math.floor(r() * each) : 0, pace: path.pace * (0.86 + r() * 0.26), size: 0.94 + r() * 0.18 });
    }
  }
  const mesh = new THREE.InstancedMesh(shape(), new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.35, metalness: 0.25 }), all.length);
  mesh.castShadow = true;
  mesh.frustumCulled = false;
  mesh.name = "cars";
  const paint = all.map(() => new THREE.Color(PAINTS[Math.floor(r() * PAINTS.length)]!));

  // Two lamps to a car: white ahead, red behind. Which of them shows depends on where the camera is.
  const lamps = new THREE.BufferGeometry();
  const [where, ahead, red] = [new Float32Array(all.length * 6), new Float32Array(all.length * 6), new Float32Array(all.length * 2)];
  all.forEach((_, i) => (red[i * 2 + 1] = 1));
  const [a0, a1] = [new THREE.BufferAttribute(where, 3), new THREE.BufferAttribute(ahead, 3)];
  lamps.setAttribute("position", a0);
  lamps.setAttribute("ahead", a1);
  lamps.setAttribute("red", new THREE.BufferAttribute(red, 1));
  const glow = new THREE.Points(
    lamps,
    new THREE.ShaderMaterial({
      transparent: true,
      depthWrite: false,
      blending: THREE.AdditiveBlending,
      vertexShader: `attribute vec3 ahead;
attribute float red;
varying vec3 vTint;
void main() {
  vec4 at = modelViewMatrix * vec4(position, 1.);
  vec3 way = normalize(mat3(modelViewMatrix) * ahead) * (1. - 2. * red);
  float seen = pow(max(0., dot(way, normalize(-at.xyz))), red > .5 ? 1. : 2.);
  float far = length(at.xyz);
  float size = 1500. / far;
  // Never smaller than a dot, and dimmer instead.
  vTint = mix(vec3(1., .9, .72), vec3(1., .07, .03), red) * seen * min(1., size / 1.6) * mix(.9, .75, red);
  gl_PointSize = seen < .02 ? 0. : clamp(size, 1.6, 26.);
  gl_Position = projectionMatrix * at;
}`,
      fragmentShader: `varying vec3 vTint;
void main() {
  float d = length(gl_PointCoord - .5) * 2.;
  gl_FragColor = vec4(vTint * pow(max(0., 1. - d), 1.8), 1.);
}`,
    }),
  );
  glow.frustumCulled = false;
  glow.renderOrder = 5;
  glow.name = "lamps";

  let held: Path | undefined;
  let heldBack = false;
  /** Where cars are drawn as cars, and how large they are there yet, 0 to 1. */
  let [cx, cz, reach, grown] = [0, 0, 0, 0];
  let next: readonly [number, number, number] | undefined;
  const at = mesh.instanceMatrix.array;
  const step = (seconds: number) => {
    // The last place's cars shrink away before the next one's grow.
    grown = clamp(grown + (next ? -seconds : seconds) / 0.4);
    if (next && (!grown || !reach)) {
      [cx, cz, reach] = next;
      grown = 0;
      next = undefined;
    }
    let shown = 0;
    for (let i = 0; i < all.length; i++) {
      const c = all[i]!;
      const { path } = c;
      if (path === held && c.back === heldBack) {
        for (let k = i * 6; k < i * 6 + 6; k++) where[k] = -1e5;
        continue;
      }
      const way = c.back ? -1 : 1;
      c.s = (((c.s + way * c.pace * seconds) % path.long) + path.long) % path.long;
      const { far } = path;
      while (c.on > 0 && far[c.on]! > c.s) c.on--;
      while (c.on < far.length - 2 && far[c.on + 1]! <= c.s) c.on++;
      const a = path.at[c.on]!;
      const b = path.at[c.on + 1]!;
      const l = far[c.on + 1]! - far[c.on]! || 1;
      const t = (c.s - far[c.on]!) / l;
      const dx = ((b[0] - a[0]) / l) * way;
      const dy = ((b[1] - a[1]) / l) * way;
      const dz = ((b[2] - a[2]) / l) * way;
      const flat = Math.hypot(dx, dz) || 1;
      // They keep to the right.
      const x = mix(a[0], b[0], t) - (dz / flat) * c.side;
      const y = mix(a[1], b[1], t);
      const z = mix(a[2], b[2], t) + (dx / flat) * c.side;
      const j = i * 6;
      where[j] = x + dx * 2.3;
      where[j + 1] = y + 0.75;
      where[j + 2] = z + dz * 2.3;
      where[j + 3] = x - dx * 2.3;
      where[j + 4] = y + 0.85;
      where[j + 5] = z - dz * 2.3;
      ahead[j] = ahead[j + 3] = dx;
      ahead[j + 1] = ahead[j + 4] = dy;
      ahead[j + 2] = ahead[j + 5] = dz;
      const off = Math.hypot(x - cx, z - cz);
      if (off > reach || !grown) continue;
      // They come and go at the ends of a road, where the next one's record begins, and at the edge of what is near.
      const k = c.size * grown * clamp(Math.min(c.s, path.long - c.s) / 8, 0.01, 1) * clamp((reach - off) / 120, 0.01, 1);
      const m = shown * 16;
      at[m] = (dz / flat) * k;
      at[m + 1] = 0;
      at[m + 2] = (-dx / flat) * k;
      at[m + 4] = -dx * dy * k;
      at[m + 5] = flat * k;
      at[m + 6] = -dz * dy * k;
      at[m + 8] = dx * k;
      at[m + 9] = dy * k;
      at[m + 10] = dz * k;
      at[m + 12] = x;
      at[m + 13] = y;
      at[m + 14] = z;
      at[m + 15] = 1;
      mesh.setColorAt(shown, paint[i]!);
      shown++;
    }
    mesh.count = shown;
    mesh.instanceMatrix.needsUpdate = true;
    if (mesh.instanceColor) mesh.instanceColor.needsUpdate = true;
    a0.needsUpdate = a1.needsUpdate = true;
  };
  step(0);
  return {
    parts: [mesh, glow],
    near(x, y, far, jump = false) {
      next = [x, -y, far];
      if (!jump) return;
      step(9);
      step(9);
    },
    hold(lane, back) {
      held = byLane.get(lane);
      heldBack = back;
    },
    step,
  };
}
