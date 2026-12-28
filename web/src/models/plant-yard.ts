/**
 * The yard that feeds the batch plant: sand and three sizes of stone in bays of stacked concrete blocks, a ground hopper
 * with a belt feeder under it that loads the plant's inclined belt, and the front-end loader that carries between them.
 *
 * Bays are of the usual 2 x 2 x 6 ft interlocking bin block, about 1.6 t each, laid four high in running bond:
 *   https://48barriers.com/products/bin-blocks/2-x-2-x-6-concrete-bin-block-2/
 * Heaps stand at the angles of repose in plant-stone.ts, from
 *   https://www.engineeringtoolbox.com/amp/dumping-angles-d_1531.html
 * The hopper's rim is as high as the loader of plant-loader.ts can dump over. Its slopes, about 49°, its volume and its
 * frame are ordinary practice for a loader-fed hopper.
 *
 * The yard's own frame has its origin on the ground under the tail pulley of the plant's feed belt, with x along that
 * belt, y up, and the bays towards -z. `makeYard` returns it already placed in the plant's frame. Metres, radians.
 */
import * as THREE from "three";
import { Noise3, bakingFree, clamp01, lenses, node, rng, smoothstep, stats, texturesInSteps, v3 } from "./kit";
import { box, coarselyInSteps, gathering } from "./plant-draw";
import { conveyor } from "./plant-belt";
import { COAT, PLAIN, TAU, angle, basePlate, gusset, member, pipe, rigging, sheet, strap, tubing, wide } from "./plant-kit";
import { words } from "./lettering";
import { LOADER, LOADER_MASS, PINS, linkage, loaderInSteps, tiltFor, type LoaderPose } from "./plant-loader";
import { FILLING, FULL_SECTION, PLANT, batching, feederRuns, feederTime, gravel, makePlant, type BeltState } from "./plant";
import { bollard, pole } from "./plant-site";
import { AGGREGATE, type Aggregate } from "./plant-size";
import { chip, fill, massMaterial, ROLLED, rolledMaterial, stoneInSteps, stoneMaterial, stoneShade, tile, tint } from "./plant-stone";
import { tape } from "./running";
import { atOnce } from "./slowly";
import { treadsInSteps, type Print, type Step, type Treads } from "./treads";

export { LOADER, LOADER_MASS, PINS, linkage, tiltFor };

const BLOCK = { long: 1.8288, side: 0.6096, courses: 4, mass: 1633 } as const;
const { feedBelt } = PLANT;
const PITCH = (18 * BLOCK.long - BLOCK.side) / 4;
export const YARD = {
  /** Where the yard's frame stands in the plant's: the tail of the feed belt, and its turn about y. */
  at: { x: PLANT.bin.x + Math.cos(feedBelt.yaw) * feedBelt.tail[0], z: Math.sin(feedBelt.yaw) * feedBelt.tail[0], ry: -feedBelt.yaw },
  block: BLOCK,
  /** Bays from -x: what each holds. `first` is the middle of the wall at the -x end, and the walls run from `back` to `mouth`. */
  bays: { kinds: ["trap", "stone", "sand", "gravel"] as const satisfies readonly Aggregate[], first: 3 - 1.5 * PITCH, pitch: PITCH, back: -33.2, mouth: -33.2 + 6 * BLOCK.long },
  /** Ground hopper: middle along x, half-sizes at the rim and at the slot over the feeder, and their heights. */
  hopper: { x: -2.2, hx: 1.8, hz: 1.3, rim: 2.8, knee: 2.66, slotX: 1.08, slotZ: 0.27, slot: 1.63, back: 3.8 },
  /** Belt feeder under the hopper: centres of its pulleys, and its speed when the plant's belt runs half full. */
  feeder: { tail: [-3.5, 1.33], head: [0.3, 1.33], loadAt: 0.5, speed: 0.95, power: 5600 },
  /** Heights of a full heap and an empty one's remains. */
  heap: { high: 4.4, low: 1.0 },
  /** The hard ground the loader runs on. */
  apron: { x0: -15, x1: 25, z0: -35.4, z1: 3.4 },
} as const;
const { bays: BAYS, hopper: HOP } = YARD;
const INSIDE = (PITCH - BLOCK.side) / 2;
const middle = (i: number) => BAYS.first + (i + 0.5) * PITCH;
/** Level water-line volume of the hopper, m³. */
const HOPPER_VOLUME = (() => {
  const [a, b] = [4 * HOP.hx * HOP.hz, 4 * HOP.slotX * HOP.slotZ];
  return a * (HOP.rim - HOP.knee) + ((HOP.knee - HOP.slot) / 3) * (a + b + Math.sqrt(a * b));
})();

export interface YardPose {
  /** How high each heap stands, 0 to 1, in the order of YARD.bays.kinds. */
  heaps: number[];
  /** How far the loader has cut into the foot of each, 0 to 1 of a bucket. */
  bites: number[];
  /** How full the ground hopper is, 0 to 1. */
  hopper: number;
  feeder: BeltState;
  /** The loader's joints. Its x, z and heading are in the yard's frame. */
  loader: Partial<LoaderPose>;
}

/* ---------- Heaps ---------- */

const rough = new Noise3(907);
/** Shape of one heap: its height, where its ridge starts and ends, and where its foot lies. */
function heap(kind: Aggregate, level: number) {
  const slope = Math.tan(AGGREGATE[kind].repose);
  const high = YARD.heap.low + (YARD.heap.high - YARD.heap.low) * level;
  const from = BAYS.back + Math.max(0.9, (high - 2.15) / slope);
  const to = from + 1.6 * level;
  return { slope, high, from, to, foot: to + high / slope };
}
/** Height of a heap's surface, `x` from the middle of its bay. */
function height(i: number, h: ReturnType<typeof heap>, bite: number, x: number, z: number, still: number) {
  const away = Math.hypot(x - 0.3 * Math.sin(i * 2.3), Math.max(h.from - z, 0, z - h.to));
  let y = h.high - h.slope * (Math.sqrt(away * away + 0.3) - 0.45) + still;
  // The loader has cut a face into the foot. It stands steep when fresh, and slumps.
  const face = h.foot - 0.5 - 0.95 * bite + 0.35 * rough.noise(x * 0.9, i * 5, 2) - 0.09 * x * x;
  const steep = 0.95 + 0.6 * bite;
  const side = 1.05 * (Math.abs(x + 0.3 * rough.noise(z * 0.8, i * 3, 6)) - 1.5);
  const cut = Math.max(steep * (face - z), side, 0) + still * 0.8 + 0.02;
  // Where the two meet the edge has crumbled.
  y = 0.5 * (y + cut - Math.sqrt((y - cut) ** 2 + 0.035));
  // The foot thins out on the ground, and ends just under it.
  return 0.5 * (y + Math.sqrt(y * y + 0.01)) - 0.035;
}
function heaps(parent: THREE.Object3D, fine: boolean) {
  const [nx, nz] = fine ? [44, 66] : [9, 13];
  const far = BAYS.mouth + 1.6;
  const count = (nx + 1) * (nz + 1);
  const each = fine ? 520 : 0;
  const stones = new THREE.InstancedMesh(chip(19), stoneMaterial(), Math.max(1, each * 4));
  stones.frustumCulled = false;
  stones.castShadow = stones.receiveShadow = true;
  stones.name = "stones";
  if (fine) parent.add(stones);
  const [m4, q, e, p, s, c] = [new THREE.Matrix4(), new THREE.Quaternion(), new THREE.Euler(), v3(), v3(), new THREE.Color()];
  return BAYS.kinds.map((kind, i) => {
    const g = new THREE.BufferGeometry();
    const [pos, uv, col, bump] = [new Float32Array(count * 3), new Float32Array(count * 2), new Float32Array(count * 3), new Float32Array(count)];
    const index: number[] = [];
    for (let j = 0; j <= nz; j++)
      for (let k = 0; k <= nx; k++) {
        const n = j * (nx + 1) + k;
        const [x, z] = [((k / nx) * 2 - 1) * INSIDE, BAYS.back + ((far - BAYS.back) * j) / nz];
        pos.set([middle(i) + x, 0, z], n * 3);
        const across = kind === "sand" ? 0.34 : tile(kind);
        uv.set([x / across, (z * 1.2) / across], n * 2);
        bump[n] = fine ? 0.3 * rough.fbm(x * 0.45 + i * 7, z * 0.45, 1, 3) + 0.07 * rough.noise(x * 2.1, z * 2.1, i) : 0.3 * rough.noise(x * 0.5, z * 0.5, i);
        if (j < nz && k < nx) index.push(n, n + nx + 1, n + 1, n + 1, n + nx + 1, n + nx + 2);
      }
    for (const [name, a, size] of [["position", pos, 3], ["uv", uv, 2], ["color", col, 3]] as const) g.setAttribute(name, new THREE.BufferAttribute(a, size));
    g.setIndex(index);
    // Sand is too fine to show its grains.
    const mesh = new THREE.Mesh(g, kind === "sand" ? rolledMaterial() : massMaterial());
    mesh.name = `heap:${kind}`;
    mesh.castShadow = mesh.receiveShadow = true;
    parent.add(mesh);
    const r = rng(400 + i);
    // Bigger stones roll furthest, so they gather round the foot.
    const own = Array.from({ length: each }, (_, k) => {
      const out = k % 3 !== 0;
      return { x: (r() * 2 - 1) * (INSIDE - 0.05), d: out ? 1.5 * r() ** 1.7 - 0.25 : -5 * r(), size: Math.max(0.008, AGGREGATE[kind].size) * (out ? 0.9 + 1.0 * r() : 0.8 + 0.5 * r()), a: r() * TAU, b: r() * TAU };
    });
    own.forEach((_, k) => stones.setColorAt(i * each + k, stoneShade(kind, r).multiplyScalar(0.74)));
    let last = "";
    return (level: number, bite: number) => {
      const key = `${level.toFixed(3)}:${bite.toFixed(2)}`;
      if (key === last) return;
      last = key;
      const h = heap(kind, level);
      for (let n = 0; n < count; n++) {
        const [x, z] = [pos[n * 3]! - middle(i), pos[n * 3 + 2]!];
        const y = height(i, h, bite, x, z, bump[n]!);
        pos[n * 3 + 1] = y;
        tint(kind, x, y, z, 0.18 + 0.4 * smoothstep(0.9, 0.05, y) + 0.5 * bump[n]!, c);
        col.set([c.r, c.g, c.b], n * 3);
      }
      g.getAttribute("position").needsUpdate = g.getAttribute("color").needsUpdate = true;
      g.computeVertexNormals();
      g.computeBoundingSphere();
      own.forEach((o, k) => {
        const z = Math.min(BAYS.mouth + 1.9, h.foot + o.d);
        const y = Math.max(0, height(i, h, bite, o.x, z, 0.3 * rough.fbm(o.x * 0.45 + i * 7, z * 0.45, 1, 3)));
        stones.setMatrixAt(i * each + k, m4.compose(p.set(middle(i) + o.x, y + o.size * 0.25, z), q.setFromEuler(e.set(o.a, o.b, 0)), s.setScalar(o.size)));
      });
      stones.instanceMatrix.needsUpdate = true;
    };
  });
}

/* ---------- Bays ---------- */

function walls(root: THREE.Object3D, still: THREE.Object3D, fine: boolean) {
  const { long, side, courses } = BLOCK;
  const lots: { m: THREE.Matrix4; low: number }[] = [];
  const r = rng(88);
  const put = (x: number, y: number, z: number, along: "x" | "z", l: number) => {
    const m = new THREE.Matrix4().makeRotationY((along === "z" ? Math.PI / 2 : 0) + (r() - 0.5) * 0.012);
    m.multiply(new THREE.Matrix4().makeScale(l / long, 1, 1)).setPosition(x + (r() - 0.5) * 0.016, y, z + (r() - 0.5) * 0.016);
    lots.push({ m, low: y < side ? 1 : 0 });
  };
  /** One course of running bond from `a`, `n` blocks long: every other course starts and ends on a half. */
  const course = (n: number, k: number, each: (at: number, l: number) => void) => {
    if (k % 2 === 0) for (let i = 0; i < n; i++) each((i + 0.5) * long, long);
    else {
      each(long / 4, long / 2);
      for (let i = 0; i < n - 1; i++) each((i + 1) * long, long);
      each((n - 0.25) * long, long / 2);
    }
  };
  for (let k = 0; k < courses; k++) {
    const y = (k + 0.5) * side;
    course(18, k, (at, l) => put(BAYS.first - side / 2 + at, y, BAYS.back - side / 2, "x", l));
    // The top course stops a block short of the mouth.
    for (let i = 0; i <= 4; i++) course(k === courses - 1 ? 5 : 6, k, (at, l) => put(BAYS.first + i * PITCH, y, BAYS.back + at, "z", l));
  }
  const sample = box(new THREE.Group(), COAT.concrete, long - 0.012, side - 0.006, side - 0.008, 0, 0, 0, { r: 0.035 });
  const g = sample.geometry;
  const n = g.getAttribute("position").count;
  const wear = new Float32Array(n * 3);
  for (let i = 0; i < n; i++) wear.set([0.3, g.getAttribute("normal").getY(i) > 0.5 ? 0.7 : 0.15, 0], i * 3);
  g.setAttribute("wear", new THREE.BufferAttribute(wear, 3));
  const blocks = new THREE.InstancedMesh(g, COAT.concrete, lots.length);
  const c = new THREE.Color();
  lots.forEach(({ m, low }, i) => {
    blocks.setMatrixAt(i, m);
    const t = 0.78 + 0.3 * r() - 0.16 * low;
    blocks.setColorAt(i, c.setRGB(t, t * (0.97 + 0.03 * r()), t * (0.92 + 0.05 * r())));
  });
  blocks.castShadow = blocks.receiveShadow = true;
  blocks.name = "blocks";
  blocks.computeBoundingSphere();
  root.add(blocks);
  if (fine)
    // Lifting loops cast into the top of the top course.
    for (const { m } of lots) {
      const at = v3().setFromMatrixPosition(m);
      if (at.y < side * 3 || r() < 0.25) continue;
      const u = v3(1, 0, 0).transformDirection(m).multiplyScalar(0.07);
      const y = side * 4 - 0.02;
      pipe(still, COAT.steel, [v3(at.x, y, at.z).sub(u), v3(at.x, y + 0.075, at.z).sub(u), v3(at.x, y + 0.075, at.z).add(u), v3(at.x, y, at.z).add(u)], 0.007, { seg: 5, bend: 0.03 });
    }
  // A board over the back wall says what each bay is for.
  ["TRAP", "STONE", "SAND", "PEA STONE"].forEach((text, i) => {
    const [x, z] = [middle(i), BAYS.back - side / 2];
    for (const s of [1, -1]) member(still, COAT.galv, tubing(0.05), v3(x + s * 0.8, side * 4 - 0.02, z), v3(x + s * 0.8, side * 4 + 2.0, z));
    box(still, PLAIN.white, 0.5 + text.length * 0.285, 0.62, 0.012, x, side * 4 + 1.68, z + 0.032, { r: 0 });
    if (fine) words(still, PLAIN.ink, text, 0.3, v3(x, side * 4 + 1.68, z + 0.04));
  });
}

/* ---------- Ground hopper ---------- */

function hopper(still: THREE.Object3D, fine: boolean) {
  const { x, hx, hz, rim, knee, slotX, slotZ, slot, back } = HOP;
  const ring = (a: number, b: number, y: number) => [[1, 1], [-1, 1], [-1, -1], [1, -1]].map(([i, k]) => v3(x + i! * a, y, k! * b));
  const [top, mid, low] = [ring(hx, hz, rim), ring(hx, hz, knee), ring(slotX, slotZ, slot)];
  const outward = [v3(0, 0, 1), v3(-1, 0, 0), v3(0, 0, -1), v3(1, 0, 0)];
  for (let i = 0; i < 4; i++) {
    const [j, o] = [(i + 1) % 4, outward[i]!];
    sheet(still, COAT.vessel, COAT.worn, [mid[i]!, mid[j]!, top[j]!, top[i]!], o);
    sheet(still, COAT.vessel, COAT.worn, [low[i]!, low[j]!, mid[j]!, mid[i]!], o.clone().add(v3(0, -0.6, 0)));
    // Ribs stand square to the slope, and an angle goes round at half height.
    const half = (k: number) => low[k]!.clone().lerp(mid[k]!, 0.52).addScaledVector(o, 0.012);
    const n = v3().crossVectors(low[j]!.clone().sub(low[i]!), mid[i]!.clone().sub(low[i]!)).normalize();
    if (n.dot(o) < 0) n.negate();
    // Its leg lies up the slope, where the plate is wider.
    member(still, COAT.frame, angle(0.076, v3().crossVectors(n, half(j).sub(half(i))).y > 0 ? 1 : -1, 1), half(i), half(j), n);
    const ribs = i % 2 ? 2 : 4;
    for (let k = 1; k <= ribs && fine; k++) {
      const t = k / (ribs + 1);
      const [a, b] = [low[i]!.clone().lerp(low[j]!, t), mid[i]!.clone().lerp(mid[j]!, t)];
      strap(still, COAT.frame, a.addScaledVector(o, 0.03), b.addScaledVector(o, 0.03), 0.07, 0.01, v3().crossVectors(o, v3(0, 1, 0)));
    }
    member(still, COAT.frame, tubing(0.15), top[i]!.clone().addScaledVector(o, 0.07).setY(rim - 0.05), top[j]!.clone().addScaledVector(o, 0.07).setY(rim - 0.05));
  }
  /* Spill plates: high at the back, falling away along both sides. */
  const lean = 0.22;
  const [b0, b1] = [v3(x + hx, rim, hz), v3(x - hx, rim, hz)];
  const [t0, t1] = [v3(x + hx + 0.1, back, hz + lean), v3(x - hx - 0.1, back, hz + lean)];
  sheet(still, COAT.vessel, COAT.worn, [b0, b1, t1, t0], v3(0, 0, 1));
  for (const [b, t, s] of [[b0, t0, 1], [b1, t1, -1]] as const) {
    const front = v3(b.x, rim, -hz);
    sheet(still, COAT.vessel, COAT.worn, [b, t, v3(b.x + s * 0.05, rim + 0.42, -hz + 0.45), front], v3(s, 0, 0));
    member(still, COAT.frame, angle(0.064, 1, 1), t, v3(b.x + s * 0.05, rim + 0.42, -hz + 0.45), v3(s, 0, 0), false);
    // Raking struts hold the high end up.
    member(still, COAT.frame, angle(0.064, 1, 1), v3(b.x + s * 0.12, rim - 0.1, 0.2), v3(b.x + s * 0.1, back - 0.25, hz + 0.12), v3(s, 0, 0), false);
  }
  member(still, COAT.frame, angle(0.076, 1, 1), t0, t1, v3(0, 0, 1), false);
  for (const k of [0.25, 0.5, 0.75]) member(still, COAT.frame, angle(0.064, 1, 1), b0.clone().lerp(b1, k).add(v3(0, 0, 0.05)), t0.clone().lerp(t1, k).add(v3(0, 0, 0.012)), v3(0, 0, 1), false);
  /* Bars over the top keep out lumps and boots. */
  const bars = fine ? 27 : 9;
  for (let i = 1; i < bars; i++) box(still, COAT.steel, 0.012, 0.075, 2 * hz - 0.02, x - hx + (2 * hx * i) / bars, rim - 0.06, 0, { r: 0 });
  for (const z of [-0.45, 0.45]) member(still, COAT.steel, wide(0.13, 0.1), v3(x - hx, rim - 0.165, z), v3(x + hx, rim - 0.165, z));

  /* Frame. The loader's side stays open, with nothing in front of the columns. */
  const [cx, cz] = [hx + 0.1, hz - 0.12];
  for (const i of [1, -1])
    for (const k of [1, -1]) {
      const at = v3(x + i * cx, 0, k * cz);
      member(still, COAT.frame, wide(0.2, 0.2), v3(at.x, 0.2, at.z), v3(at.x, rim - 0.12, at.z), v3(1, 0, 0));
      box(still, COAT.concrete, 0.62, 0.3, 0.62, at.x, 0.04, at.z, { r: 0.02 });
      basePlate(still, COAT.frame, at.x, at.z, 0.34, 0.19);
      if (!fine) continue;
      gusset(still, COAT.frame, v3(at.x, rim - 0.14, at.z - k * 0.1), v3(0, 0, -k), v3(0, -1, 0), 0.3);
      gusset(still, COAT.frame, v3(at.x - i * 0.1, rim - 0.14, at.z), v3(-i, 0, 0), v3(0, -1, 0), 0.3);
    }
  for (const i of [1, -1]) {
    // The feeder runs out through both ends, so they are braced over it.
    member(still, COAT.frame, tubing(0.1), v3(x + i * cx, 1.95, -cz), v3(x + i * cx, 1.95, cz));
    for (const k of [1, -1]) member(still, COAT.frame, angle(0.076, 1, 1), v3(x + i * cx, 1.2, k * cz), v3(x + i * cx, 1.93, k * 0.62), v3(1, 0, 0), false);
  }
  for (const s of [1, -1]) member(still, COAT.frame, angle(0.076, 1, 1), v3(x + s * cx, 0.35, cz), v3(x - s * cx, 2.4, cz), v3(0, 0, 1), false);
  // Feeder stands on its own legs.
  const { tail, loadAt } = YARD.feeder;
  const seat = tail[1] - 0.0158 - 0.203;
  for (const u of [0.35, 2.9])
    for (const s of [1, -1]) {
      member(still, COAT.frame, tubing(0.089), v3(tail[0] + u, 0.02, s * 0.5), v3(tail[0] + u, seat, s * 0.5));
      box(still, COAT.frame, 0.22, 0.02, 0.22, tail[0] + u, 0.012, s * 0.5, { r: 0 });
      if (u < 1) member(still, COAT.frame, angle(0.05, 1, 1, 0.006), v3(tail[0] + u, 0.15, s * 0.5), v3(tail[0] + u, seat - 0.1, -s * 0.5), v3(1, 0, 0), false);
    }
  // A gate across the slot sets how deep the stone lies on the belt.
  const gate = tail[0] + loadAt + 2.02;
  box(still, COAT.worn, 0.012, 0.3, 0.5, gate, slot + 0.12, 0, { r: 0 });
  if (!fine) return;
  for (const s of [1, -1]) {
    box(still, COAT.steel, 0.03, 0.4, 0.05, gate, slot + 0.16, s * 0.285, { r: 0.004 });
    tape(still, v3(x + s * (cx + 0.09), rim - 0.05, -hz - 0.146), v3(x + s * (cx - 0.6), rim - 0.05, -hz - 0.146), v3(0, 0, -1), false, 0.1);
    for (let k = 0; k < 5; k++) box(still, k % 2 ? PLAIN.ink : COAT.safety, 0.204, 0.2, 0.204, x + s * cx, 0.5 + k * 0.2, -cz, { r: 0 });
  }
}

/* ---------- Ground ---------- */

/** Stone dust rolled hard, darker where the loader's tyres run, feathered out at its edges. */
function apron(parent: THREE.Object3D, fine: boolean, tracks: Track, treads?: Treads) {
  const { x0, x1, z0, z1 } = YARD.apron;
  const step = fine ? 0.55 : 3;
  const [nx, nz] = [Math.round((x1 - x0) / step), Math.round((z1 - z0) / step)];
  const g = new THREE.PlaneGeometry(x1 - x0, z1 - z0, nx, nz).rotateX(-Math.PI / 2).translate((x0 + x1) / 2, 0, (z0 + z1) / 2);
  const [at, uv] = [g.getAttribute("position"), g.getAttribute("uv")];
  const col = new Float32Array(at.count * 3);
  const run = new Float32Array(at.count);
  if (fine)
    for (const rows of [tracks.out, tracks.across])
      for (let i = 0; i < rows.length; i += 12) {
        const [x, z, heading] = rows[i]!;
        for (const s of [1.12, -1.12]) {
          const [px, pz] = [x + Math.cos(heading) * s, z - Math.sin(heading) * s];
          const [ci, cj] = [Math.round(((px - x0) / (x1 - x0)) * nx), Math.round(((pz - z0) / (z1 - z0)) * nz)];
          for (let j = cj - 2; j <= cj + 2; j++)
            for (let k = ci - 2; k <= ci + 2; k++) {
              if (j < 0 || k < 0 || j > nz || k > nx) continue;
              const n = j * (nx + 1) + k;
              run[n] = Math.max(run[n]!, smoothstep(1.0, 0.25, Math.hypot(at.getX(n) - px, at.getZ(n) - pz)));
            }
        }
      }
  const [a, b, c] = [new THREE.Color("#c9bfac"), new THREE.Color("#a0968a"), new THREE.Color()];
  for (let i = 0; i < at.count; i++) {
    const [x, z] = [at.getX(i), at.getZ(i)];
    const wander = 0.9 * rough.noise(x * 0.3, z * 0.3, 4);
    const edge = Math.min(x - x0, x1 - x, z - z0, z1 - z);
    at.setY(i, edge < 0.01 ? -0.17 : 0.022 * Math.min(0, rough.noise(x * 0.5, z * 0.5, 9)) - 0.018 * run[i]! - 0.05 * smoothstep(2.2 + wander, 0.4, edge));
    c.copy(a).lerp(b, clamp01(0.4 + 0.7 * rough.fbm(x * 0.22, z * 0.22, 3, 3) + 0.42 * run[i]!));
    // Fines washed out of the bays.
    if (z < BAYS.mouth + 5) c.lerp(tint(BAYS.kinds[Math.min(3, Math.max(0, Math.floor((x - BAYS.first) / PITCH)))]!, x, 0, z, 0.4, new THREE.Color()).multiplyScalar(0.9), 0.45 * smoothstep(BAYS.mouth + 5, BAYS.mouth + 0.5, z));
    col.set([c.r, c.g, c.b], i * 3);
    uv.setXY(i, x / ROLLED, z / ROLLED);
  }
  g.setAttribute("color", new THREE.BufferAttribute(col, 3));
  g.computeVertexNormals();
  const m = new THREE.Mesh(g, rolledMaterial(treads));
  m.receiveShadow = true;
  m.name = "apron";
  parent.add(m);
}

/* ---------- The loader's round ---------- */

type Row = [x: number, z: number, heading: number, steer: number, fl: number, fr: number, rl: number, rr: number];
interface Track {
  /** Backing out of the bay, and driving on to the hopper, at every 2 cm that the rear axle runs. */
  out: Row[];
  across: Row[];
}
const STEP = 0.02;
/**
 * Drives the loader from a pose without letting an axle slip sideways: `before` straight, a turn that takes the steering
 * over to `lock`, holds it for `hold` and brings it back, then `after` straight. `way` is 1 forward, -1 back.
 */
function drive(from: Row, way: 1 | -1, before: number, lock: number, hold: number, after: number): Row[] {
  const L = LOADER.hitch;
  const ease = 3.1;
  const steer = (s: number) => {
    const t = s - before;
    const u = clamp01(Math.min(t, 2 * ease + hold - t) / ease);
    return lock * u * u * (3 - 2 * u);
  };
  let [x, z, a, , ...w] = from;
  // Follow the rear axle, and find the hitch from it.
  [x, z] = [x - L * Math.sin(a), z - L * Math.cos(a)];
  const total = before + 2 * ease + hold + after;
  const rows: Row[] = [from];
  const half = LOADER.tyre.track / 2;
  for (let i = 0; i * STEP < total; i++) {
    const [g, dg] = [steer((i + 0.5) * STEP), (steer((i + 1) * STEP) - steer(i * STEP)) / STEP];
    const v = way * STEP;
    const da = (v * Math.sin(g) - L * dg * STEP) / (L * Math.cos(g) + L);
    x += Math.sin(a + da / 2) * v;
    z += Math.cos(a + da / 2) * v;
    a += da;
    const vf = v * Math.cos(g) + L * da * Math.sin(g);
    const df = da + dg * STEP;
    w = [w[0]! + vf - half * df, w[1]! + vf + half * df, w[2]! + v - half * da, w[3]! + v + half * da];
    rows.push([x + L * Math.sin(a), z + L * Math.cos(a), a, steer((i + 1) * STEP), w[0]!, w[1]!, w[2]!, w[3]!]);
  }
  return rows;
}
/** Which bay the loader works, how high its heap stands, and how full the plant's belt runs. */
const WORK = { bay: 1, level: 0.95 } as const;
/** How high the heaps stand when the yard is built. */
const LEVELS: readonly number[] = [0.8, WORK.level, 0.88, 0.72];
const LOCK = 36 * (Math.PI / 180);
const ways = new Map<number, Track>();
/** How long the lock is held, backing and driving on, for a turn that comes out at a quarter circle. */
let quarters: readonly [back: number, on: number] | undefined;
/** The loader's way from a heap to the hopper: back out through a quarter turn, then forward through another. */
export function round(bay: number = WORK.bay): Track {
  const known = ways.get(bay);
  if (known) return known;
  const quarter = (way: 1 | -1, lock: number) => {
    let [a, b] = [0, 12];
    for (let i = 0; i < 24; i++) {
      const m = (a + b) / 2;
      if (Math.abs(drive([0, 0, 0, 0, 0, 0, 0, 0], way, 0, lock, m, 0).at(-1)![2]) < Math.PI / 2) a = m;
      else b = m;
    }
    return (a + b) / 2;
  };
  const [back, on] = (quarters ??= [quarter(-1, -LOCK), quarter(1, LOCK)]);
  const x = middle(bay);
  const lip = linkage(LOADER.lift.low, LOADER.tilt.level).B[0] + 1.393;
  const start: Row = [x, heap(BAYS.kinds[bay]!, LEVELS[bay]!).foot - 1.5 + lip, -Math.PI, 0, 0, 0, 0, 0];
  const first = drive(start, -1, 2.0, -LOCK, back, 0.3);
  // Straight lengths before and after the second turn put the bucket over the hopper.
  const trial = drive(first.at(-1)!, 1, 0, LOCK, on, 0).at(-1)!;
  const stop = -0.62 - (linkage(LOADER.lift.high, tiltFor(LOADER.lift.high, -50 * (Math.PI / 180))).B[0] + 0.64);
  const track = { out: first, across: drive(first.at(-1)!, 1, Math.max(0, trial[0] - HOP.x), LOCK, on, Math.max(0, stop - trial[1])) };
  ways.set(bay, track);
  return track;
}
/** What both rear tyres have pressed into the ground on a way, moved aside by `x` and `z`. */
function printed(rows: readonly Row[], fresh: number, x = 0, z = 0): Print[] {
  const half = LOADER.tyre.track / 2;
  return ([1, -1] as const).map((s) => ({
    fresh,
    steps: rows.map(([hx, hz, a, , , , rl, rr]): Step => [hx - LOADER.hitch * Math.sin(a) + s * half * Math.cos(a) + x, hz - LOADER.hitch * Math.cos(a) - s * half * Math.sin(a) + z, a, s > 0 ? rr : rl]),
  }));
}
/** The day's traces, the oldest first: a few rounds to every bay, and the last ones to the bay that is being worked. */
function* traces(parked?: YardOptions["parked"]): Generator<void, Print[]> {
  const r = rng(58);
  const all: Print[] = [];
  const go = (bay: number, fresh: number) => {
    const { out, across } = round(bay);
    const [x, z] = [(r() - 0.5) * 1.1, (r() - 0.5) * 0.7];
    all.push(...printed(out, fresh, x, z), ...printed(across, fresh, x, z));
  };
  for (const [fresh, bays] of [[0.4, [0, 3, 2, 1]], [0.55, [2, 0, 1, 3]], [0.75, [3, 1]], [0.95, [1]]] as const) for (const bay of bays) yield go(bay, fresh);
  if (parked) all.push(...printed(drive([parked.x, parked.z, parked.heading, 0, 0, 0, 0, 0], -1, 1, 0.3, 5, 6), 1));
  return all;
}
/** Seconds the loader takes to go round once and wait its turn, so that it brings what the feeder takes away. */
const CYCLE = FILLING.period;
const span = (t: number, a: number, b: number) => clamp01((t - a) / (b - a));
const soft = (t: number, a: number, b: number) => smoothstep(a, b, t);
/** Share of a leg covered: a second or so to get up to speed and to stop. */
const glide = (s: number, a: number, b: number) => {
  const u = span(s, a, b);
  const k = 0.2;
  return u < k ? (u * u) / (2 * k * (1 - k)) : u > 1 - k ? 1 - (1 - u) ** 2 / (2 * k * (1 - k)) : (u - k / 2) / (1 - k);
};
/** Where the loader is, and the yard with it, written over at every call of {@link feeding}. */
const here: Row = [0, 0, 0, 0, 0, 0, 0, 0];
const wheels: LoaderPose["wheels"] = [0, 0, 0, 0];
const now = {
  heaps: [...LEVELS],
  bites: [0.35, 0, 0.6, 0.2],
  hopper: 0,
  feeder: { travel: 0, speed: 0, load: 1 },
  loader: { x: 0, z: 0, heading: 0, steer: 0, lift: 0, tilt: 0, wheels, rock: 0, load: 0, pour: 0, poured: 0 },
} satisfies YardPose;
const pick = (rows: Row[], u: number) => {
  const q = clamp01(u) * (rows.length - 1);
  const i = Math.min(rows.length - 2, Math.floor(q));
  const [a, b] = [rows[i]!, rows[i + 1]!];
  for (let k = 0; k < here.length; k++) here[k] = a[k]! + (b[k]! - a[k]!) * (q - i);
};
/** The yard at work, `t` seconds from the start: dig, back out, drive over, dump, and return. The next call writes over it. */
export function feeding(t: number): Partial<YardPose> {
  const s = ((t % CYCLE) + CYCLE) % CYCLE;
  const { out, across } = round();
  const { low, carry, high } = LOADER.lift;
  const deg = Math.PI / 180;
  // It stops a metre short of the heap, and crowds in from there.
  const short = 1.0 / ((out.length - 1) * STEP);
  if (s < 3.6) pick(out, short * (1 - soft(s, 0, 3.4)));
  else if (s < 14.6) pick(out, glide(s, 5, 14.5));
  else if (s < 27) pick(across, glide(s, 14.9, 26.4));
  else if (s < 42.2) pick(across, 1 - glide(s, 30.8, 42));
  else pick(out, 1 - (1 - short) * glide(s, 42.5, 52.6));
  const lift = s < 14 ? low + (carry - low) * soft(s, 2.4, 5) : s < 29 ? carry + (high - carry) * soft(s, 17.5, 24.6) : s < 44 ? high + (carry - high) * soft(s, 33, 40) : carry + (low - carry) * soft(s, 45, 50);
  const lean = 41 * deg * (soft(s, 1.8, 4.6) - soft(s, 26.6, 28.4)) - 50 * deg * (soft(s, 27, 28.8) - soft(s, 32, 34.4));
  const [dug, shed] = [soft(s, 0.6, 4.2), soft(s, 27.2, 29.6)];
  const bucket = 0.98;
  // What comes and goes in a round, as a share of the hopper.
  const share = (FULL_SECTION * YARD.feeder.speed * (FILLING.to - FILLING.from)) / HOPPER_VOLUME;
  const gone = feederTime(t) / (FILLING.to - FILLING.from);
  now.bites[1] = s < 6 ? dug : 1 - soft(s, 12, 50);
  now.hopper = clamp01(0.62 + share * (Math.floor(t / CYCLE) + soft(s, 27.4, 30) - gone));
  now.feeder.travel = feederTime(t) * YARD.feeder.speed;
  now.feeder.speed = feederRuns(t) ? YARD.feeder.speed : 0;
  const l = now.loader;
  [l.x, l.z, l.heading, l.steer] = here;
  for (let i = 0; i < 4; i++) wheels[i] = here[4 + i]!;
  l.lift = lift;
  l.tilt = tiltFor(lift, lean);
  l.rock = 0.012 * Math.sin(here[6] * 1.7) * Math.sin(here[6] * 0.6);
  l.load = s < 6 ? bucket * dug : bucket * (1 - shed);
  l.pour = Math.min(soft(s, 27.1, 27.5), 1 - soft(s, 29, 29.9));
  l.poured = 1.6 * Math.max(0, s - 27.1);
  return now;
}

/* ---------- The yard ---------- */

export interface YardOptions {
  detail?: "full" | "light";
  /** Where the loader stands when it isn't at work: its tires have left a trace on the way there. */
  parked?: { x: number; z: number; heading: number };
  /** How finely its tires' prints are drawn: dots along the longer side of the yard. */
  dots?: number;
}
/** Builds the yard, placed in the plant's frame. `group` holds it, and `set` moves its joints. */
export const makeYard = (o?: YardOptions) => atOnce(yardInSteps(o));
/** The same in short steps, for `slowly`. */
export const yardInSteps = (o: YardOptions = {}) => coarselyInSteps(o.detail === "light", assemble(o));
function* assemble(o: YardOptions) {
  yield* texturesInSteps();
  yield* stoneInSteps();
  const fine = o.detail !== "light";
  const group = node(new THREE.Group(), YARD.at.x, 0, YARD.at.z, { ry: YARD.at.ry });
  group.removeFromParent();
  group.name = "yard";
  const body = node(group);
  const still = new THREE.Group();
  const moving: THREE.Object3D[] = [];
  const lens = lenses();
  const kind = BAYS.kinds[WORK.bay];
  walls(body, still, fine);
  yield;
  hopper(still, fine);
  yield;
  const F = YARD.feeder;
  const feeder = yield* conveyor(still, body, moving, { tail: [...F.tail], head: [...F.head], loadAt: F.loadAt, drop: 0.66, kind, frame: "channel", drive: 1, light: !fine, seed: 23 });
  yield;
  for (const [x, z] of [[HOP.x - 2.45, -1.75], [HOP.x + 2.45, -1.75]] as const) bollard(still, x, z, fine);
  pole(still, lens, HOP.x - 4.4, 1.7, 8.5, Math.PI - 0.4, fine);
  const baked = yield* bakingFree(still, { mudTop: 1.6, mudBottom: 0.05 });
  yield;
  yield* gathering(baked, !fine);
  body.add(baked);
  yield;
  const way = round();
  yield;
  const treads = fine ? yield* treadsInSteps(YARD.apron, { ...LOADER.tyre, lugs: 24 }, yield* traces(o.parked), o.dots) : undefined;
  apron(body, fine, way, treads);
  yield;
  const piles = heaps(body, fine);
  const { hx, hz, slotX, slotZ, knee, slot, x } = HOP;
  const held = fill(body, kind, {
    at: (y) => {
      const t = clamp01((y - slot) / (knee - slot));
      return { hx: slotX + (hx - slotX) * t - 0.012, hz: slotZ + (hz - slotZ) * t - 0.012, x, z: 0 };
    },
    low: slot + 0.12,
    high: knee - 0.12,
    pour: [x, 0.1],
    draw: [x + 0.3, 0],
  }, fine ? 18 : 6, !fine);
  yield* rigging(body, moving, {}, !fine);
  yield;
  const loader = yield* loaderInSteps({ detail: o.detail, kind, drop: 0.75 });
  body.add(loader.group);
  yield;

  const pose: YardPose = { heaps: [...LEVELS], bites: [0.35, 0, 0.6, 0.2], hopper: 0.5, feeder: { travel: 0, speed: 0, load: 1 }, loader: {} };
  const apply = () => {
    piles.forEach((p, i) => p(pose.heaps[i] ?? 0, pose.bites[i] ?? 0));
    held(pose.hopper, 0.45);
    feeder.set({ travel: pose.feeder.travel, speed: Math.max(0.01, pose.feeder.speed), load: pose.feeder.load });
    loader.set(pose.loader);
  };
  Object.assign(pose, feeding(0));
  apply();
  return {
    group,
    pose,
    loader,
    /** Moves the yard's joints. What is left out stays where it was. */
    set(next: Partial<YardPose>) {
      Object.assign(pose, next);
      apply();
    },
    lights(on: boolean) {
      lens.set(on, 5);
      loader.lights(on);
    },
  };
}
export type Yard = ReturnType<typeof makeYard>;

/** The yard at work beside the plant. "light" builds both light, and "near" keeps only the yard in full detail. */
export function exhibit(option: string) {
  const detail = option.includes("light") ? "light" : "full";
  const t0 = performance.now();
  const yard = makeYard({ detail });
  console.log("studio: yard built in", Math.round(performance.now() - t0), "ms", JSON.stringify(stats(yard.group)));
  const plant = makePlant({ detail: option.includes("near") ? "light" : detail });
  const object = new THREE.Group();
  object.add(yard.group, plant.group, gravel());
  yard.lights(option.includes("lamps"));
  plant.lights(true);
  return {
    object,
    at(t: number) {
      yard.set(feeding(t));
      plant.set(batching(t));
    },
    reach: 60,
    grounded: true,
  };
}
