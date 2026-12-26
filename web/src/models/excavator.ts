/**
 * The excavator that loads the quarry's haul trucks: a 94-ton machine with a mass-excavation front, for pictures from a
 * few hundred metres away.
 *
 * Undercarriage, tail swing, counterweight clearance, cab and handrail heights are those of the Cat 395; so are the 2.92 m
 * stick and the 6.5 m³ bucket for heavy rock.
 *   https://www.borusancat.com/en/equipment/new/464/excavators/104201/395
 * The boom's 7.25 m is the size such a front has. Pins, plates and the outline of the house were drawn by us to fit.
 *
 * Metres, y up, the middle of the slewing ring over the origin. The front reaches to +z, and +x is its left.
 */
import * as THREE from "three";
import { lenses, paint, prism, rail, v3, type V3 } from "./kit";
import { rubble } from "./haul-truck";
import { box, cyl, plain, settle } from "./kiln-fuse";
import { meet } from "./plant-kit";

type P2 = [z: number, y: number];
export const DIGGER = {
  boom: 7.25,
  stick: 2.92,
  /** Boom to house, boom cylinder to house and to the boom, stick cylinder to the boom and to the stick. */
  foot: [0.35, 2.35] as P2,
  lift: [[1.75, 1.8], [3.1, 0.95]] as [P2, P2],
  crowd: [[2.9, 1.95], [-1.1, 0.42]] as [P2, P2],
  /** Bucket cylinder to the stick, the rocker's pin on the stick, and the ear of the bucket. */
  curl: [[0.1, 0.8], [2.35, 0.1], [-0.28, 0.5]] as [P2, P2, P2],
  rocker: 0.82,
  link: 0.78,
  /** Seconds from one bucket to the next. */
  cycle: 20,
} as const;
/** How the bucket goes: seconds, from the face (0) to the truck (1), how far out and how high its pin is, and its angle in degrees. */
const ROUND: [t: number, swing: number, out: number, up: number, angle: number][] = [
  [0, 0, 9.2, -0.7, -72],
  [3.6, 0, 7.6, -1.5, -105],
  [6, 0, 6.7, -0.5, -160],
  [7.4, 0, 6.9, 1.6, -176],
  [11, 1, 9.1, 4.9, -174],
  [12, 1, 9.3, 4.9, -150],
  [13.6, 1, 9.3, 5.1, -62],
  [14.6, 1, 9.2, 5.1, -58],
  [18, 0, 9.2, 2.2, -66],
  [20, 0, 9.2, -0.7, -72],
];
/** When the rock falls in a round, as shares of it. */
export const DROPS = [0.6, 0.7] as const;

const turned = ([z, y]: P2, a: number, [oz, oy]: P2 = [0, 0]): P2 => [oz + z * Math.cos(a) - y * Math.sin(a), oy + z * Math.sin(a) + y * Math.cos(a)];

/** Where every pin of the front is, `t` seconds into a round: the bucket's pin is led, and the two arms follow. */
function front(t: number) {
  const { foot, lift, crowd, curl, boom, stick } = DIGGER;
  const next = Math.max(1, ROUND.findIndex((k) => k[0] >= t));
  const [p, r] = [ROUND[next - 1]!, ROUND[next]!];
  const s = THREE.MathUtils.smoothstep(t, p[0], r[0]);
  const [swing, out, high, angle] = [1, 2, 3, 4].map((i) => p[i]! + (r[i]! - p[i]!) * s) as [number, number, number, number];
  const [dz, dy] = [out - foot[0], high - foot[1]];
  const far = Math.min(Math.hypot(dz, dy), boom + stick - 0.02);
  /** Angles over level of the boom, the stick, and the line from the bucket's pin to its teeth. */
  const a = Math.atan2(dy, dz) + Math.acos((boom ** 2 + far ** 2 - stick ** 2) / (2 * boom * far));
  const elbow = turned([boom, 0], a, foot);
  const b = Math.atan2(high - elbow[1], out - elbow[0]);
  const wrist = turned([stick, 0], b, elbow);
  const c = (angle * Math.PI) / 180;
  const [pin, ear] = [turned(curl[1], b, elbow), turned(curl[2], c, wrist)];
  const knee: P2 = meet(pin, DIGGER.rocker, ear, DIGGER.link, 1);
  type Pair = [P2, P2];
  const lifts: Pair = [lift[0], turned(lift[1], a, foot)];
  const crowds: Pair = [turned(crowd[0], a, foot), turned(crowd[1], b, elbow)];
  const curls: Pair = [turned(curl[0], b, elbow), knee];
  return { swing, out, high, a, elbow, b, wrist, c, pin, ear, knee, lifts, crowds, curls };
}
const apart = ([a, b]: readonly [P2, P2]) => Math.hypot(a[0] - b[0], a[1] - b[1]);
/** Lengths of the cylinders between their pins, and by how much the front misses closing. */
export function linkageOf(t: number) {
  const f = front(t);
  const open = Math.max(apart([f.wrist, [f.out, f.high]]), Math.abs(apart([f.pin, f.knee]) - DIGGER.rocker), Math.abs(apart([f.knee, f.ear]) - DIGGER.link));
  return { lift: apart(f.lifts), crowd: apart(f.crowds), curl: apart(f.curls), open };
}
/** How far from the middle of the machine the bucket's pin is. */
export const reachOf = (t: number) => front(t).wrist[0];

/** One digger, on ground whose height is `at.y`, with its tracks along `along` and the face to dig a quarter turn to its right. */
export function makeDigger(at: V3, along: number) {
  const yellow = plain(paint("#d9981a", { rough: 0.5, coat: 0.3 }));
  const dark = plain(paint("#1b1d1e", { rough: 0.7, coat: 0.05 }));
  const steel = plain(paint("#5c5a55", { rough: 0.55, coat: 0, metal: 0.5 }));
  const pane = plain(paint("#10171b", { rough: 0.12, coat: 1 }));
  const lens = lenses();
  lens.set(true, 9);
  const group = new THREE.Group();
  const set = (make: (g: THREE.Group) => void, parent: THREE.Object3D) => {
    const g = new THREE.Group();
    make(g);
    const s = settle(g, { mudTop: 2, mudBottom: 0, mud: 0.6, dust: 0.9 });
    s.traverse((o) => (o.frustumCulled = false));
    parent.add(s);
    return s;
  };

  /* ---------- Undercarriage and house ---------- */
  const under = set((g) => {
    const track: P2[] = [[-3.18, 0.62], [-3, 0.2], [-2.5, 0], [2.5, 0], [3, 0.2], [3.18, 0.62], [3, 1.12], [2.5, 1.3], [-2.5, 1.3], [-3, 1.12]];
    for (const s of [1, -1]) {
      prism(g, dark, track, 0.9, "zy", s * 1.755);
      prism(g, yellow, [[-2.4, 0.35], [2.4, 0.35], [2.2, 1], [-2.2, 1]], 0.96, "zy", s * 1.755);
      for (const z of [-2.56, 2.56]) cyl(g, steel, 0.48, 0.98, s * 1.755, 0.65, z, { axis: "x", seg: 12 });
    }
    box(g, yellow, 2.7, 0.55, 2.4, 0, 1, 0);
    cyl(g, dark, 1.15, 0.5, 0, 1.45, 0, { seg: 20 });
  }, group);
  under.position.copy(at);
  under.rotation.y = along;
  const house = new THREE.Group();
  house.position.copy(at);
  group.add(house);
  set((g) => {
    box(g, dark, 3.3, 0.35, 6.1, 0, 1.82, -1.3);
    prism(g, yellow, [[-4.84, 1.9], [-4.5, 1.64], [-3.5, 1.64], [-3.5, 3.3], [-4.6, 3.3], [-4.84, 2.9]], 3.4, "zy", 0);
    box(g, yellow, 3.34, 1.45, 2.9, 0, 2.7, -2.05);
    box(g, dark, 1.1, 0.3, 1.5, -0.9, 3.55, -2.4);
    cyl(g, dark, 0.13, 1, -0.9, 3.9, -1.5, { seg: 8 });
    box(g, yellow, 1.05, 1.2, 2.3, -1.15, 2.55, 0.55);
    for (const s of [1, -1]) prism(g, yellow, [[-0.6, 1.9], [0.9, 1.9], [0.7, 2.6], [0.35, 2.75], [-0.1, 2.6]], 0.14, "zy", s * 0.62);
    prism(g, dark, [[-0.55, 1.95], [1.75, 1.95], [1.85, 2.7], [1.5, 3.67], [-0.55, 3.67]], 1.05, "zy", 1.2);
    prism(g, pane, [[0.05, 2.5], [1.66, 2.5], [1.68, 2.75], [1.42, 3.5], [0.05, 3.5]], 1.1, "zy", 1.2);
    box(g, pane, 0.9, 0.95, 0.05, 1.2, 3.05, 1.71, { rx: -0.32 });
    rail(g, dark, [v3(-1.65, 3.42, -3.4), v3(-1.65, 3.42, -0.7), v3(0.6, 3.42, -0.7)], { h: 0.95 });
    for (const x of [-1.5, 0.8, 1.6]) box(g, lens.white, 0.24, 0.16, 0.08, x, x > 0 ? 3.76 : 3.2, 1.5);
  }, house);

  /* ---------- Boom, stick and bucket, each with its pin at the origin ---------- */
  const boom = set((g) => prism(g, yellow, [[-0.32, -0.3], [0.3, -0.42], [2.9, 0.75], [4.1, 0.72], [7.1, -0.3], [7.5, 0], [7.2, 0.32], [4.3, 1.75], [2.8, 1.8], [-0.3, 0.34]], 0.86, "zy", 0), house);
  const stick = set((g) => prism(g, yellow, [[-1.3, 0.35], [-1, 0.15], [-0.25, -0.36], [2.75, -0.2], [3.1, 0], [2.85, 0.26], [0.35, 0.72], [-1, 0.72]], 0.72, "zy", 0), house);
  const shell: P2[] = [[-0.1, -0.08], [-0.32, 0.42], [0.1, 1.32], [0.85, 1.66], [1.75, 1.4], [2.45, 0.02], [2.36, 0], [1.68, 1.28], [0.86, 1.52], [0.22, 1.24], [-0.14, 0.42], [0.04, 0]];
  const bucket = set((g) => {
    prism(g, steel, shell, 2.36, "zy", 0);
    for (const s of [1, -1]) {
      prism(g, steel, [[-0.1, -0.02], [-0.32, 0.42], [0.1, 1.32], [0.85, 1.66], [1.75, 1.4], [2.36, 0.02]], 0.08, "zy", s * 1.17);
      prism(g, steel, [[0.18, -0.2], [0.15, 0.6], [-0.42, 0.66], [-0.4, 0.4]], 0.1, "zy", s * 0.42);
    }
    for (const x of [-0.95, -0.48, 0, 0.48, 0.95]) box(g, steel, 0.17, 0.11, 0.42, x, -0.02, 2.56, { rx: 0.35 });
  }, house);
  const full = set((g) => prism(g, rubble, [[0.05, -0.06], [0.7, -0.42], [1.5, -0.38], [2.28, 0], [1.68, 1.28], [0.86, 1.52], [0.22, 1.24], [-0.1, 0.42]], 2.2, "zy", 0), bucket);

  /* ---------- Cylinders, with their rods, and the links that turn the bucket ---------- */
  const rods = new THREE.InstancedMesh(new THREE.CylinderGeometry(1, 1, 1, 10).translate(0, 0.5, 0), new THREE.MeshStandardMaterial({ roughness: 0.35, metalness: 0.3 }), 10);
  rods.frustumCulled = false;
  house.add(rods);
  const [barrel, rod] = [new THREE.Color("#c98a14"), new THREE.Color("#c9ced1")];
  const [m, q, d, up] = [new THREE.Matrix4(), new THREE.Quaternion(), v3(), v3(0, 1, 0)];
  let n = 0;
  const bar = (a: P2, b: P2, x: number, r: number, share: number, tint: THREE.Color) => {
    d.set(0, b[1] - a[1], b[0] - a[0]);
    const long = d.length();
    q.setFromUnitVectors(up, d.divideScalar(long));
    rods.setMatrixAt(n, m.compose(v3(x, a[1], a[0]), q, v3(r, long * share, r)));
    rods.setColorAt(n++, tint);
  };
  const cylinder = (a: P2, b: P2, x: number, r: number, body: number) => {
    bar(a, b, x, r, body / Math.hypot(b[0] - a[0], b[1] - a[1]), barrel);
    bar(a, b, x, r * 0.6, 1, rod);
  };
  const lay = (part: THREE.Object3D, [z, y]: P2, a: number) => {
    part.position.set(0, y, z);
    part.rotation.x = -a;
  };

  /** Moves it to `t` seconds into a round, from 0 to {@link DIGGER.cycle}. */
  const pose = (t: number) => {
    const { swing, a, elbow, b, wrist, c, lifts, crowds, curls, pin, ear, knee } = front(t);
    // The face is on the right of the tracks, the truck behind them.
    house.rotation.y = along - (Math.PI / 2) * (1 + swing);
    lay(boom, DIGGER.foot, a);
    lay(stick, elbow, b);
    lay(bucket, wrist, c);
    full.visible = t > 4.5 && t < 13;
    n = 0;
    for (const x of [0.66, -0.66]) cylinder(...lifts, x, 0.17, 2.1);
    cylinder(...crowds, 0, 0.17, 2);
    cylinder(...curls, 0, 0.14, 1.4);
    bar(pin, knee, 0, 0.12, 1, barrel);
    bar(knee, ear, 0, 0.12, 1, barrel);
    rods.instanceMatrix.needsUpdate = true;
    if (rods.instanceColor) rods.instanceColor.needsUpdate = true;
  };
  pose(0);
  return { group, pose };
}

export function exhibit(option: string) {
  const d = makeDigger(v3(0, 0, 0), 0);
  d.pose(Number(option || 0));
  return { object: d.group, reach: 14 };
}
