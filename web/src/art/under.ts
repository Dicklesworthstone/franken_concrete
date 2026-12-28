/**
 * Works out how much of the sky each machine hides from the ground it stands on, for `models/under.ts`.
 *
 *   bun src/art/under.ts          all of them, into src/models/under-made.ts
 *   bun src/art/under.ts pump     only this one
 *
 * The machine is taken as it is drawn up close, with every triangle. From each dot on the ground rays go up in all directions,
 * as many as light would come from there, and those that meet the machine are counted. Run it again when a machine has
 * changed its shape: `under.test.ts` counts some dots anew and tells.
 */
import { resolve } from "node:path";
import * as THREE from "three";
import { makeCars } from "../models/cars";
import { makeMixer } from "../models/mixer";
import { makePlant } from "../models/plant";
import { makeLoader } from "../models/plant-loader";
import { makeYard } from "../models/plant-yard";
import { makePump, WORKING } from "../models/pump";

// Only shapes count here. What is painted on them goes to a canvas that keeps nothing.
const nothing: object = new Proxy(() => nothing, { get: (_, key) => (key === Symbol.toPrimitive ? () => 0 : nothing), set: () => true, apply: () => nothing });
if (typeof OffscreenCanvas === "undefined") Object.assign(globalThis, { OffscreenCanvas: class { getContext = () => nothing; } });

interface Subject {
  make(): THREE.Object3D;
  /** Size of a dot on the ground, of the small cubes that the subject is cut into, how far the picture reaches past it, and over which stretch it runs out, m. */
  step: number;
  cube: number;
  past: number;
  fade: number;
  /** What is higher than this, and what is farther to the side, is left out: it hides next to nothing. */
  high: number;
  aside: number;
  /** Loose stones and the like that rise no higher than this are smaller than a dot, and left out too. */
  least: number;
  /** The share from which on it counts. A few percent over a whole yard show nothing. */
  from: number;
}
const machine = (make: () => THREE.Object3D): Subject => ({ make, step: 0.15, cube: 0.05, past: 2.6, fade: 1.6, high: 4.6, aside: 4.5, least: 0, from: 0 });
export const SUBJECTS = {
  mixer: machine(() => makeMixer({ detail: "full" }).group),
  booster: machine(() => makeMixer({ detail: "full", booster: true }).group),
  loader: machine(() => makeLoader({ detail: "full", drop: 0.75 }).group),
  // Its boom comes down again far off.
  pump: machine(() => makePump({ detail: "full", pose: { ...WORKING, jacks: [0.2, 0.2, 0.2, 0.2] } }).group),
  sedan: machine(() => makeCars([{ kind: "sedan", x: 0, z: 0, yaw: 0 }], "street").group),
  wagon: machine(() => makeCars([{ kind: "wagon", x: 0, z: 0, yaw: 0 }], "street").group),
  pickup: machine(() => makeCars([{ kind: "pickup", x: 0, z: 0, yaw: 0 }], "street").group),
  van: machine(() => makeCars([{ kind: "van", x: 0, z: 0, yaw: 0 }], "street").group),
  /** The batch plant with its yard: they stand in one frame. The loader brings its own. */
  plant: {
    make: () => {
      const yard = makeYard({ detail: "full" }).group;
      yard.getObjectByName("loader")?.removeFromParent();
      return new THREE.Group().add(makePlant({ detail: "full", noWash: true }).group, yard);
    },
    step: 0.25, cube: 0.1, past: 5, fade: 3.5, high: 20, aside: 60, least: 0.16, from: 0.04,
  },
} satisfies Record<string, Subject>;
export type Named = keyof typeof SUBJECTS;

/** Which cubes of the space above the ground a machine fills. */
function cubes({ make, cube, high: top, aside, least }: Subject) {
  const root = make();
  root.updateMatrixWorld(true);
  const [m, one] = [new THREE.Matrix4(), new THREE.Matrix4()];
  const [a, b, c] = [new THREE.Vector3(), new THREE.Vector3(), new THREE.Vector3()];
  /** Goes over points on every face, closer together than the cubes are wide. */
  const visit = (point: (x: number, y: number, z: number) => void) => root.traverseVisible((o) => {
    if (!(o instanceof THREE.Mesh) || o.userData.noShadow || [o.material].flat().some((k: THREE.Material) => k.transparent)) return;
    const at = o.geometry.getAttribute("position");
    const index = o.geometry.index;
    const copies = o instanceof THREE.InstancedMesh ? (o as THREE.InstancedMesh).count : 1;
    for (let k = 0; k < copies; k++) {
      m.copy(o.matrixWorld);
      if (o instanceof THREE.InstancedMesh) m.multiply((o.getMatrixAt(k, one), one));
      for (let i = 0, n = index?.count ?? at.count; i < n; i += 3) {
        // Of a machine whose parts hang on bones, each point where its bone holds it.
        [a, b, c].forEach((p, j) => o.getVertexPosition(index ? index.getX(i + j) : i + j, p).applyMatrix4(m));
        if (Math.min(a.y, b.y, c.y) > top || Math.max(a.y, b.y, c.y) < least || Math.max(a.x, b.x, c.x) < -aside || Math.min(a.x, b.x, c.x) > aside) continue;
        const parts = Math.max(1, Math.ceil(Math.max(a.distanceTo(b), b.distanceTo(c), c.distanceTo(a)) / (cube * 0.6)));
        for (let u = 0; u <= parts; u++)
          for (let v = 0; v <= parts - u; v++) {
            const [p, q] = [u / parts, v / parts];
            const y = a.y + (b.y - a.y) * p + (c.y - a.y) * q;
            // The tires reach a little into the ground, and what lies below it hides nothing.
            if (y > 0.004 && y < top) point(a.x + (b.x - a.x) * p + (c.x - a.x) * q, y, a.z + (b.z - a.z) * p + (c.z - a.z) * q);
          }
      }
    }
  });
  const [low, high]: [number[], number[]] = [[Infinity, 0, Infinity], [-Infinity, -Infinity, -Infinity]];
  visit((x, y, z) => {
    if (x < low[0]!) low[0] = x;
    if (z < low[2]!) low[2] = z;
    if (x > high[0]!) high[0] = x;
    if (y > high[1]!) high[1] = y;
    if (z > high[2]!) high[2] = z;
  });
  const size = low.map((v, k) => Math.floor((high[k]! - v) / cube) + 1);
  const full = new Uint8Array(size[0]! * size[1]! * size[2]!);
  visit((x, y, z) => {
    full[(Math.floor(y / cube) * size[2]! + Math.floor((z - low[2]!) / cube)) * size[0]! + Math.floor((x - low[0]!) / cube)] = 1;
  });
  return { low, high, size, full, cube };
}
type Cubes = ReturnType<typeof cubes>;

/** Directions spread evenly over the disk below the sky, which is how much of its light each sends to flat ground. */
const skies = new Map<number, Float64Array>();
function sky(rays: number) {
  let all = skies.get(rays);
  if (all) return all;
  all = new Float64Array(rays * 3);
  for (let i = 0; i < rays; i++) {
    const [r, turn] = [Math.sqrt((i + 0.5) / rays), i * 2.399963229728653];
    all.set([r * Math.cos(turn), Math.sqrt(1 - r * r), r * Math.sin(turn)], i * 3);
  }
  skies.set(rays, all);
  return all;
}
/** The share of the light from above that a machine hides from a dot on the ground. Runs some fifty million times for the plant, so with plain numbers only. */
function hides({ low, size, full, cube }: Cubes, x: number, z: number, rays: number) {
  const all = sky(rays);
  const w = size[0]!;
  const h = size[1]!;
  const d = size[2]!;
  const x0 = (x - low[0]!) / cube;
  const z0 = (z - low[2]!) / cube;
  let met = 0;
  for (let i = 0; i < all.length; i += 3) {
    const dx = all[i]!;
    const dy = all[i + 1]!;
    const dz = all[i + 2]!;
    // The stretch of the ray that lies inside the box round the machine.
    const a = -x0 / dx;
    const b = (w - x0) / dx;
    const c = -z0 / dz;
    const e = (d - z0) / dz;
    const from = Math.max(0, Math.min(a, b), Math.min(c, e));
    const to = Math.min(h / dy, Math.max(a, b), Math.max(c, e));
    for (let t = from + 0.01; t < to; t += 0.6) {
      const cx = (x0 + dx * t) | 0;
      const cz = (z0 + dz * t) | 0;
      if (cx < w && cz < d && full[(((dy * t) | 0) * d + cz) * w + cx]) {
        met++;
        break;
      }
    }
  }
  return met / rays;
}

/** A machine's picture: its corner, how many dots across, and one letter for each dot. */
export function under(name: Named) {
  const { step, past, fade, from } = SUBJECTS[name];
  const all = cubes(SUBJECTS[name]);
  const [x0, z0] = [all.low[0]! - past, all.low[2]! - past];
  const [across, along] = [all.high[0]! + past - x0, all.high[2]! + past - z0].map((v) => Math.ceil(v / step)) as [number, number];
  /** One dot, with its edge run out. */
  const dot = (i: number, j: number, rays: number) => {
    const edge = Math.min(i + 0.5, j + 0.5, across - i - 0.5, along - j - 0.5) * step;
    const k = Math.min(1, Math.max(0, (edge - step / 2) / fade));
    const share = hides(all, x0 + (i + 0.5) * step, z0 + (j + 0.5) * step, rays);
    return Math.max(0, (share - from) / (1 - from)) * k * k * (3 - 2 * k);
  };
  return { x: +x0.toFixed(3), z: +z0.toFixed(3), step, across, along, dot };
}

if (import.meta.main) {
  const { letter } = await import("../models/under");
  const { MADE } = await import("../models/under-made");
  const only = process.argv.slice(2);
  const had: Partial<Record<Named, { x: number; z: number; step: number; across: number; along: number; dots: string }>> = MADE;
  const lines = (Object.keys(SUBJECTS) as Named[]).map((name) => {
    let one = had[name];
    if (!one || !only.length || only.includes(name)) {
      const { dot, ...rest } = under(name);
      let dots = "";
      for (let j = 0; j < rest.along; j++) for (let i = 0; i < rest.across; i++) dots += letter(dot(i, j, 1024));
      console.log(name, rest.across, "by", rest.along, "dots");
      one = { ...rest, dots };
    }
    return `  ${name}: { ${Object.entries(one).map(([k, v]) => `${k}: ${JSON.stringify(v)}`).join(", ")} },`;
  });
  const to = resolve(import.meta.dir, "../models/under-made.ts");
  await Bun.write(to, `/** Written by art/under.ts: how much of the sky each machine hides from the ground, a letter to a dot. */\nexport const MADE = {\n${lines.join("\n")}\n};\n`);
}
