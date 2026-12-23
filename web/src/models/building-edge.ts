/**
 * What keeps concrete in and people from falling: the top deck's edge form with the working platform and mesh barriers
 * round it, and on the finished floors posts clamped to the slab edge with rails, toe boards and debris nets. Metres.
 */
import * as THREE from "three";
import { cyl, grime, paint, rng, smoothstep, v3 } from "./kit";
import { DECK, FORM, FORMS, FRAME, TOWER, WALK } from "./building-size";
import { DOORS } from "./building-frame";
import { HIGH, at, faces, ply, timber, zinc } from "./building-forms";
import { member, rect, sides, slab } from "./crane-steel";
import { repeat, welding } from "./crane-weld";

const [L, W] = [FRAME.length / 2, FRAME.width / 2];
const { core } = FRAME;

/** One free edge of the plan: along it from `a` to `b`, and out from it. */
interface Edge {
  a: number;
  b: number;
  /** The place `out` metres outside the edge. */
  lay(along: number, out: number): [x: number, z: number];
  /** Turn that puts +z outwards. */
  turn: number;
  /** Whether the edge runs along x. */
  flat: boolean;
}
export const EDGES: Edge[] = [
  { a: -L, b: L, lay: (a, o) => [a, W + o], turn: 0, flat: true },
  { a: -L, b: core.x0, lay: (a, o) => [a, -W - o], turn: Math.PI, flat: true },
  { a: core.x1, b: L, lay: (a, o) => [a, -W - o], turn: Math.PI, flat: true },
  { a: -W, b: W, lay: (a, o) => [L + o, a], turn: Math.PI / 2, flat: false },
  { a: -W, b: W, lay: (a, o) => [-L - o, a], turn: -Math.PI / 2, flat: false },
];
/** The opening that the stair tower's bridge comes through, on the +x edge. */
const gateOf = (turn: number): [number, number] | undefined => (turn === Math.PI / 2 ? [TOWER.z0 - 0.04, TOWER.z0 + TOWER.gate + 0.04] : undefined);
const HIGH_RAIL = DECK + 1.15 - WALK;

/** One metre of barrier, stretched to its bay: a welded mesh in a tube frame, with a toe board. */
function barrier(fine: boolean): THREE.Group {
  const g = new THREE.Group();
  const [tube, wire] = [paint("#c2401d", { rough: 0.5, coat: 0.25, dustAmount: 0.5 }), paint("#b8401f", { rough: 0.6, coat: 0.1, dustAmount: 0.4 })];
  const h = HIGH_RAIL;
  const rod = (ax: number, ay: number, bx: number, by: number, t: number, m: THREE.Material, z = 0) => member(g, m, rect(t, t), v3(ax, ay, z), v3(bx, by, z), v3(0, 0, 1), false);
  for (const y of fine ? [0.24, h * 0.62, h] : [h * 0.6, h]) rod(-0.5, y, 0.5, y, 0.028, tube);
  if (fine) {
    for (const s of sides) rod(s * 0.496, 0.2, s * 0.496, h, 0.01, tube);
    for (let i = 1; i < 26; i++) rod(-0.5 + i / 26, 0.22, -0.5 + i / 26, h, 0.0018, wire, 0.008);
    for (let i = 1; i < 9; i++) rod(-0.5, 0.24 + ((h - 0.24) * i) / 9, 0.5, 0.24 + ((h - 0.24) * i) / 9, 0.0045, wire, -0.006);
  }
  faces(g, timber(), "bnts", 0.998, 0.2, 0.025, 0, 0.1, 0.02);
  return g;
}

/** Edge form, platform and barriers of the deck being poured. All of it stands outside the slab's edge. */
export function* platform(parent: THREE.Object3D, fine: boolean) {
  const still = new THREE.Group();
  const [board, stick, steel] = [ply(), timber(), zinc()];
  const walk = FORMS.walk;
  const r = rng(77);
  const [posts, arms, fences]: [THREE.Matrix4[], THREE.Matrix4[], THREE.Matrix4[]] = [[], [], []];
  for (const { a, b, lay, turn, flat } of EDGES) {
    const put = (m: THREE.Material, a0: number, a1: number, o0: number, o1: number, y0: number, y1: number) => {
      const [x, z] = lay((a0 + a1) / 2, (o0 + o1) / 2);
      slab(still, m, flat ? a1 - a0 : o1 - o0, y1 - y0, flat ? o1 - o0 : a1 - a0, x, (y0 + y1) / 2, z);
    };
    // Edge form with a batten along its top and bottom, in lengths of about 2.5 m.
    const cuts = fine ? Math.ceil((b - a) / 2.5) : 1;
    for (let i = 0; i < cuts; i++) {
      const [p, q] = [a + ((b - a) * i) / cuts, a + ((b - a) * (i + 1)) / cuts - 0.004];
      put(board, p, q, 0.0, 0.021, FORM - 0.12, DECK + 0.004);
      if (!fine) continue;
      put(stick, p, q, 0.021, 0.066, DECK - 0.08, DECK);
      put(stick, p, q, 0.021, 0.066, FORM - 0.1, FORM - 0.02);
    }
    // Platform boards. Those along x go on round the corners.
    const [from, to] = flat ? [a > -L ? a + 0.02 : a - walk, b < L ? b - 0.02 : b + walk] : [a, b];
    const rows = fine ? 5 : 1;
    for (let k = 0; k < rows; k++) {
      const wide = (walk - 0.09) / rows;
      let p = from;
      while (p < to - 0.01) {
        const q = Math.min(to, fine ? p + (k % 2 && p === from ? 1.7 : 3.4) : to);
        const lift = r() * 0.004;
        put(stick, p + 0.003, q - 0.003, 0.09 + wide * k, 0.09 + wide * (k + 1) - 0.008, WALK - 0.04, WALK - lift);
        p = q;
      }
    }
    // Beams under the boards pass below the forms, midway between the props, and step aside for a column.
    const spots: number[] = [];
    if (flat) for (let x = -11.25; x < L; x += 1.5) spots.push(x + (Math.abs(Math.abs(x) - 11.25) < 0.1 || Math.abs(Math.abs(x) - 3.75) < 0.1 ? 0.42 * (x > 0 ? -1 : 1) : 0));
    else spots.push(-8.85, -6.7, -4.6, -2.3, 0.42, 2.3, 4.6, 6.7, 8.85);
    const here = spots.filter((s) => s > a + 0.1 && s < b - 0.1);
    for (const s of here) {
      const [x, z] = lay(s, 0);
      arms.push(at(x, 0, z, turn));
    }
    const ends = flat ? here.filter((_, i) => i % 2 === 0) : here;
    const gate = gateOf(turn);
    const near = (s: number) => gate !== undefined && s > gate[0] - 0.4 && s < gate[1] + 0.4;
    const line = [from + 0.05, ...ends.filter((s) => s > from + 0.5 && s < to - 0.5 && !near(s)), ...(gate ?? []), to - 0.05].sort((p, q) => p - q);
    line.forEach((s, i) => {
      const [x, z] = lay(s, walk - 0.03);
      posts.push(at(x, WALK, z, turn));
      const next = line[i + 1];
      if (next === undefined || s === gate?.[0]) return;
      const [mx, mz] = lay((s + next) / 2, walk - 0.075);
      fences.push(at(mx, WALK, mz, turn).multiply(new THREE.Matrix4().makeScale(next - s - 0.05, 1, 1)));
    });
  }
  parent.add(yield* welding(still, HIGH));

  const post = new THREE.Group();
  member(post, steel, rect(0.045, 0.045), v3(0, -0.24, 0), v3(0, HIGH_RAIL + 0.05, 0), v3(1, 0, 0));
  if (fine) {
    slab(post, steel, 0.12, 0.16, 0.012, 0, -0.14, -0.03);
    for (const h of [0.3, HIGH_RAIL * 0.62, HIGH_RAIL - 0.03]) slab(post, steel, 0.075, 0.04, 0.05, 0, h, -0.02);
  }
  repeat(yield* welding(post, HIGH), posts, parent);
  const arm = new THREE.Group();
  member(arm, stick, rect(0.08, 0.2), v3(0, WALK - 0.141, -1.7), v3(0, WALK - 0.141, walk), v3(0, 1, 0));
  if (fine) {
    // A folding brace from the beam's end holds the edge form plumb.
    member(arm, steel, rect(0.03, 0.03), v3(0, WALK + 0.012, 0.36), v3(0, DECK - 0.07, 0.075), v3(1, 0, 0));
    slab(arm, steel, 0.05, 0.3, 0.008, 0, DECK - 0.16, 0.071);
    slab(arm, steel, 0.05, 0.012, 0.34, 0, WALK + 0.006, 0.24);
  }
  repeat(yield* welding(arm, HIGH), arms, parent);
  repeat(yield* welding(barrier(fine), HIGH), fences, parent);
}

/** Posts, rails and toe boards round the finished floors, and rails across the open top of the core. */
export function* rails(parent: THREE.Object3D, fine: boolean) {
  const still = new THREE.Group();
  const [steel, stick] = [zinc(), timber()];
  const posts: THREE.Matrix4[] = [];
  const r = rng(31);
  FRAME.decks.slice(0, -1).forEach((y) => {
    for (const { a, b, lay, turn } of EDGES.flatMap((e) => {
      const gate = gateOf(e.turn);
      return gate ? [{ ...e, b: gate[0] }, { ...e, a: gate[1] }] : [e];
    })) {
      const bays = Math.round((b - a) / (fine ? 2.4 : 6));
      for (let i = 0; i <= bays; i++) {
        const s = Math.max(a + 0.12, Math.min(b - 0.12, a + ((b - a) * i) / bays));
        const [x, z] = lay(s, -0.09);
        posts.push(at(x, y, z, turn));
      }
      const long = fine ? 4.8 : 30;
      for (const [h, t] of [[1.08, 0.13], [0.58, 0.13], [0.085, 0.16]] as const) {
        if (!fine && h < 0.5) continue;
        for (let s = a; s < b - 0.1; s += long) {
          const e = Math.min(b, s + long + 0.15);
          const [p, q] = [lay(s + 0.02, -0.055 + (Math.round(s / long) % 2 ? 0.026 : 0)), lay(e - 0.02, -0.055 + (Math.round(s / long) % 2 ? 0.026 : 0))];
          member(still, stick, rect(0.024, t), v3(p[0], y + h + (r() - 0.5) * 0.02, p[1]), v3(q[0], y + h + (r() - 0.5) * 0.02, q[1]), v3(0, 1, 0));
        }
      }
    }
  });
  // Boards across the openings of the lift shafts, on every floor.
  if (fine)
    for (const y of FRAME.decks.slice(0, -1))
      for (const [a, b] of DOORS.slice(0, 2)) for (const h of [0.09, 0.58, 1.08]) slab(still, stick, b - a + 0.3, h < 0.2 ? 0.16 : 0.13, 0.024, (a + b) / 2, y + h, core.z1 + 0.014);
  const post = new THREE.Group();
  member(post, steel, rect(0.035, 0.035), v3(0, 0, 0), v3(0, 1.2, 0), v3(1, 0, 0), fine);
  if (fine) {
    // The foot clamps over and under the slab's edge.
    slab(post, steel, 0.06, 0.01, 0.2, 0, 0.005, -0.04);
    slab(post, steel, 0.05, FRAME.slab + 0.06, 0.012, 0, -FRAME.slab / 2, 0.105);
    faces(post, steel, "bewn", 0.05, 0.012, 0.18, 0, -FRAME.slab - 0.018, 0.02);
    cyl(post, steel, 0.009, 0.07, 0, -FRAME.slab - 0.05, -0.04, { seg: 4, open: true });
    for (const h of [0.58, 1.08]) faces(post, steel, "nt", 0.05, 0.07, 0.01, 0, h - 0.03, 0.026);
  }
  repeat(yield* welding(post, HIGH), posts, parent);

  // A hanging platform round the core's last lift, below its top.
  const { x0, x1, z0, z1, top } = core;
  const y = top - 1.15;
  const o = 0.95;
  const boards: [number, number, number, number][] = [[x0 - o, x1 + o, z0 - o, z0 - 0.06], [x0 - o, x1 + o, z1 + 0.06, z1 + o], [x0 - o, x0 - 0.06, z0 - 0.06, z1 + 0.06], [x1 + 0.06, x1 + o, z0 - 0.06, z1 + 0.06]];
  for (const [a, b, c, d] of boards) slab(still, stick, b - a, 0.045, d - c, (a + b) / 2, y - 0.0225, (c + d) / 2);
  const ring = [v3(x0 - o + 0.03, y, z0 - o + 0.03), v3(x1 + o - 0.03, y, z0 - o + 0.03), v3(x1 + o - 0.03, y, z1 + o - 0.03), v3(x0 - o + 0.03, y, z1 + o - 0.03)];
  const middle = v3((x0 + x1) / 2, 0, (z0 + z1) / 2);
  ring.forEach((p, i) => {
    const q = ring[(i + 1) % 4]!;
    for (const [h, t] of [[1.1, 0.13], [0.58, 0.13], [0.09, 0.16]] as const) member(still, stick, rect(0.024, t), v3(p.x, y + h, p.z), v3(q.x, y + h, q.z), v3(0, 1, 0));
    const long = p.distanceTo(q);
    const n = Math.round((long - 2 * o) / 1.8);
    const out = v3(p.z - q.z, 0, q.x - p.x).normalize();
    if (out.dot(p.clone().sub(middle)) < 0) out.negate();
    for (let k = 0; k <= n; k++) {
      // Brackets need wall behind them, so none stand in the corners.
      const s = p.clone().lerp(q, (o + 0.2 + ((long - 2 * o - 0.4) * k) / n) / long);
      member(still, steel, rect(0.04, 0.04), s.clone().add(v3(0, -0.1, 0)), s.clone().add(v3(0, 1.2, 0)), v3(1, 0, 0));
      if (!fine) continue;
      // Bracket: a tie back to the wall and a strut from below.
      const wall = s.clone().addScaledVector(out, 0.03 - o);
      member(still, steel, rect(0.05, 0.08), s.clone().setY(y - 0.09), wall.clone().setY(y - 0.09), v3(0, 1, 0));
      member(still, steel, rect(0.045, 0.045), s.clone().setY(y - 0.13), wall.clone().setY(y - 0.95), v3(1, 0, 0));
      slab(still, steel, 0.12, 0.18, 0.12, wall.x + out.x * 0.06, y - 0.98, wall.z + out.z * 0.06);
    }
  });
  parent.add(yield* welding(still, HIGH));
}

/* ---------- Nets ---------- */

let mesh: THREE.DataTexture | undefined;
/** A knitted net: strands every few millimetres that open to a see-through weave. */
function weave(): THREE.DataTexture {
  if (mesh) return mesh;
  const n = 64;
  const px = new Uint8Array(n * n * 4);
  for (let j = 0; j < n; j++)
    for (let i = 0; i < n; i++) {
      const [u, v] = [(i % 16) / 16, (j % 16) / 16];
      const strand = Math.abs(u - 0.5) < 0.17 || Math.abs(v - 0.5 - 0.16 * Math.sin(u * 6.283)) < 0.13;
      px.set([255, 255, 255, strand ? 255 : 70], (j * n + i) * 4);
    }
  mesh = new THREE.DataTexture(px, n, n);
  mesh.wrapS = mesh.wrapT = THREE.RepeatWrapping;
  mesh.magFilter = THREE.LinearFilter;
  mesh.minFilter = THREE.LinearMipmapLinearFilter;
  mesh.generateMipmaps = true;
  mesh.anisotropy = 4;
  mesh.needsUpdate = true;
  return mesh;
}
let netting: THREE.MeshStandardMaterial | undefined;
export const netMat = () =>
  (netting ??= grime(new THREE.MeshStandardMaterial({ name: "net", color: "#2f6f58", map: weave(), transparent: true, opacity: 0.82, side: THREE.DoubleSide, roughness: 0.85, depthWrite: false }), { mudAmount: 0, dustAmount: 0.8, scale: 0.4 }));

/** A net between two points, `h` high, tied along both edges and slack between. `out` is the way it bellies. */
export function net(list: THREE.BufferGeometry[], a: THREE.Vector3, b: THREE.Vector3, h: number, out: THREE.Vector3, seed: number) {
  const r = rng(seed);
  const w = a.distanceTo(b);
  const [nx, ny] = [Math.max(4, Math.round(w / 0.3)), Math.max(4, Math.round(h / 0.45))];
  const g = new THREE.PlaneGeometry(1, 1, nx, ny);
  const [p, uv] = [g.getAttribute("position"), g.getAttribute("uv")];
  const [f1, f2, sag] = [r() * 6, r() * 6, 0.05 + r() * 0.06];
  const q = v3();
  for (let i = 0; i < p.count; i++) {
    const [s, t] = [p.getX(i) + 0.5, p.getY(i) + 0.5];
    const loose = Math.sin(Math.PI * t) ** 0.7 * (0.35 + 0.65 * Math.abs(Math.sin((s * w * Math.PI) / 1.2)));
    const fold = 0.035 * Math.sin(s * w * 3.1 + f1 + 2 * t) + 0.02 * Math.sin(s * w * 7.3 + f2 - 3 * t);
    q.lerpVectors(a, b, s).addScaledVector(out, loose * sag + fold * smoothstep(0, 0.2, t) * smoothstep(1, 0.8, t));
    const scallop = 0.045 * Math.abs(Math.sin((s * w * Math.PI) / 0.6));
    p.setXYZ(i, q.x, q.y + t * h + (t > 0.5 ? -scallop : scallop) * Math.abs(2 * t - 1) ** 6, q.z);
    uv.setXY(i, (s * w) / 0.05, (t * h) / 0.05);
  }
  g.computeVertexNormals();
  g.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(p.count * 3).map((_, i) => (i % 3 === 1 ? 0.25 : 0)), 3));
  list.push(g);
}
