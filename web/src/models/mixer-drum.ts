/**
 * The mixing drum: a welded shell of four cones and a belly, two helical fins half a turn apart with wear rods on their
 * inner edges, and the machined ring it rolls on. Sizes and sources are in mixer-size.ts, the concrete in mixer-load.ts.
 *
 * The drum's own frame: the head's flange is the origin, z runs forward along the axis to the gearbox, so a point `s`
 * from the head lies at z = -s. Angles go from x towards y. Seen from behind the truck a growing angle is clockwise,
 * which is the way it turns to mix.
 */
import * as THREE from "three";
import { mergeGeometries } from "three/examples/jsm/utils/BufferGeometryUtils.js";
import { box, cyl, mats, node, paint, smoothstep, v3, type V3 } from "./kit";
import { DRUM, depthAt, onAxis, pitchAt, radiusAt } from "./mixer-size";
import { FULL, TAU, coating, enamel, round, slab, stepsOf, sweep, weld, type Detail } from "./pump-parts";
import { bright, turn } from "./running";

const { length: L, shell: T, fins, ring, profile } = DRUM;
const [sin, cos] = [Math.sin(DRUM.tilt), Math.cos(DRUM.tilt)];

/** The angle a fin has wound through by `s`, from the head. It grows towards the opening. */
const STEPS = 400;
const WOUND = [0];
for (let i = 0; i < STEPS; i++) {
  const s = ((i + 0.5) * L) / STEPS;
  WOUND.push(WOUND[i]! + L / STEPS / (radiusAt(s) * Math.tan(pitchAt(s))));
}
export function wound(s: number): number {
  const at = Math.min(STEPS - 1e-6, Math.max(0, (s / L) * STEPS));
  const i = Math.floor(at);
  return WOUND[i]! + (WOUND[i + 1]! - WOUND[i]!) * (at - i);
}
const point = (r: number, a: number, s: number) => v3(r * Math.cos(a), r * Math.sin(a), -s);

/* ---------- Sheets with a paint of their own at every point ---------- */

interface Coat {
  colour: string;
  metal: number;
  rough: number;
  gloss: number;
}
interface Spot {
  at: V3;
  out: V3;
  /** Splashed concrete, dust and shade, 0 to 1. */
  wear: readonly [number, number, number];
}
/** Gathers sheets into one mesh in the enamel of pump-parts.ts. */
class Sheets {
  private readonly pos: number[] = [];
  private readonly nrm: number[] = [];
  private readonly col: number[] = [];
  private readonly fin: number[] = [];
  private readonly dirt: number[] = [];
  private readonly idx: number[] = [];
  grid(rows: number, cols: number, coat: Coat, spot: (i: number, j: number) => Spot) {
    const base = this.pos.length / 3;
    const c = new THREE.Color(coat.colour);
    const all: Spot[] = [];
    for (let i = 0; i <= rows; i++) for (let j = 0; j <= cols; j++) {
      const p = spot(i, j);
      all.push(p);
      this.pos.push(p.at.x, p.at.y, p.at.z);
      this.nrm.push(p.out.x, p.out.y, p.out.z);
      this.col.push(c.r, c.g, c.b);
      this.fin.push(coat.metal, coat.rough, coat.gloss);
      this.dirt.push(...p.wear);
    }
    const w = cols + 1;
    const [a, b, d] = [all[0]!, all[1]!, all[w]!];
    const flip = b.at.clone().sub(a.at).cross(d.at.clone().sub(a.at)).dot(a.out) < 0;
    for (let i = 0; i < rows; i++) for (let j = 0; j < cols; j++) {
      const [p, q, r, s] = [base + i * w + j, base + i * w + j + 1, base + (i + 1) * w + j + 1, base + (i + 1) * w + j];
      this.idx.push(...(flip ? [p, r, q, p, s, r] : [p, q, r, p, r, s]));
    }
  }
  geometry(): THREE.BufferGeometry {
    const g = new THREE.BufferGeometry();
    for (const [name, list] of [["position", this.pos], ["normal", this.nrm], ["color", this.col], ["finish", this.fin], ["wear", this.dirt]] as const) g.setAttribute(name, new THREE.Float32BufferAttribute(list, 3));
    g.setIndex(new THREE.BufferAttribute(new Uint32Array(this.idx), 1));
    return g;
  }
}

/* ---------- Drum ---------- */

export interface DrumPaint {
  body: string;
  band: string;
}
/** Splashes gather round the opening, where every load leaves. */
const splash = (s: number): readonly [number, number, number] => [0.12 + 0.62 * smoothstep(0.74 * L, L, s), 0.24, 0];
const STEEL: Coat = { colour: "#77736a", metal: 0.35, rough: 0.75, gloss: 0 };
/** Fins are scoured bright by the stone, duller towards the shell. */
const FIN: Coat = { colour: "#8b8880", metal: 0.6, rough: 0.5, gloss: 0 };

function* shell(out: Sheets, d: Detail, look: DrumPaint): Generator<void> {
  const around = d === FULL ? 96 : stepsOf(d, 60, 32);
  const step = d.fine ? (d === FULL ? 0.026 : 0.055) : 0.07;
  const coat = (colour: string): Coat => ({ colour, metal: 0, rough: 0.4, gloss: 0.7 });
  // Two painted bands lie over the fins, so the outside shows how the inside is wound. Columns of the skin follow them.
  const wide = Math.round(around * 0.115);
  const spans: [number, number, string][] = [0, around / 2].flatMap((at): [number, number, string][] => [[at, at + wide, look.band], [at + wide, at + around / 2, look.body]]);
  for (let k = 1; k < profile.length; k++) {
    const [[s0, r0], [s1, r1]] = [profile[k - 1]!, profile[k]!];
    const slope = Math.atan2(r0 - r1, s1 - s0);
    const rows = Math.max(1, Math.ceil((s1 - s0) / step));
    for (const [a, b, colour] of spans)
      out.grid(rows, b - a, coat(colour), (i, j) => {
        const s = s0 + ((s1 - s0) * i) / rows;
        const t = ((a + j - wide / 2) / around) * TAU + wound(s);
        return { at: point(radiusAt(s) + T, t, s), out: v3(Math.cos(t) * Math.cos(slope), Math.sin(t) * Math.cos(slope), -Math.sin(slope)), wear: splash(s) };
      });
    // Inside: bare steel with a skin of old concrete. With few corners it keeps clear of the outside's flats.
    const [n, clear] = d.fine ? [64, 0] : [stepsOf(d, 64, 24), 0.03];
    out.grid(1, n, STEEL, (i, j) => {
      const [s, t] = [i ? s1 : s0, (j / n) * TAU];
      return { at: point(radiusAt(s) - clear, t, s), out: v3(-Math.cos(t) * Math.cos(slope), -Math.sin(t) * Math.cos(slope), Math.sin(slope)), wear: [0.45, 0.2, 0.25] };
    });
    yield;
  }
}

/** A point of fin `k` at `s`: on the shell for `share` 0, on the inner edge for 1. The blade leans into the turn. */
export function finAt(k: number, s: number, share: number): V3 {
  const r = radiusAt(s);
  // The first and last hand's breadth is cut back to a point.
  const h = depthAt(s) * smoothstep(-0.12, 0.34, s) * (1 - 0.62 * smoothstep(L - 0.62, L - 0.1, s)) * share;
  const t = wound(s) + (k * TAU) / fins.n;
  const p = point(r, t, s);
  p.x += h * (-Math.cos(fins.lean) * Math.cos(t) - Math.sin(fins.lean) * Math.sin(t));
  p.y += h * (-Math.cos(fins.lean) * Math.sin(t) + Math.sin(fins.lean) * Math.cos(t));
  return p;
}
const [FIRST, LAST] = [0.1, L - 0.015];
function* blades(d: Detail, out: Sheets): Generator<void> {
  const rows = stepsOf(d, 150, 34);
  const cols = d.fine ? 3 : 1;
  const at = (i: number) => FIRST + ((LAST - FIRST) * i) / rows;
  const [du, dv] = [v3(), v3()];
  for (let k = 0; k < fins.n; k++)
    for (const side of [1, -1]) {
      out.grid(rows, cols, FIN, (i, j) => {
        const s = at(i);
        const p = finAt(k, s, j / cols);
        du.subVectors(finAt(k, Math.min(LAST, s + 0.01), j / cols), finAt(k, Math.max(FIRST, s - 0.01), j / cols));
        dv.subVectors(finAt(k, s, 1), finAt(k, s, 0));
        const n = du.clone().cross(dv).normalize().multiplyScalar(side);
        return { at: p.addScaledVector(n, 0.0024), out: n, wear: [0.5 - 0.4 * (j / cols), 0.12, 0.2 * (1 - j / cols)] };
      });
      yield;
    }
}

/** Welds, ring, hatch and rolled lip: everything on the shell that is not sheet. */
function trim(d: Detail, look: DrumPaint): THREE.Group {
  const g = new THREE.Group();
  const [body, steel] = [paint(look.body, { rough: 0.4, coat: 0.7, mud: "#9d998f", dust: "#b0aba0" }), mats.steel()];
  // Head flange, bolted to the gearbox.
  turn(g, body, [[0, -0.012], [0.33, -0.012], [0.345, -0.004], [0.345, 0.012], [0.335, 0.018], [0, 0.018]], 0, 0, 0, { axis: "z", seg: d.seg(56) });
  // The track: a forged ring on two bands that take up the slope of the cone.
  const [zr, w, rr] = [-ring.at, ring.w, ring.r];
  turn(g, steel, [[rr - 0.055, zr - w / 2], [rr - 0.006, zr - w / 2], [rr, zr - w / 2 + 0.006], [rr, zr + w / 2 - 0.006], [rr - 0.006, zr + w / 2], [rr - 0.055, zr + w / 2]], 0, 0, 0, { axis: "z", seg: stepsOf(d, 128, 32) });
  for (const z of [-0.075, 0.075]) {
    const r = radiusAt(ring.at - z) + T;
    turn(g, body, [[r - 0.004, zr + z - 0.03], [rr - 0.04, zr + z - 0.012], [rr - 0.04, zr + z + 0.012], [r - 0.004, zr + z + 0.03]], 0, 0, 0, { axis: "z", seg: stepsOf(d, 96, 24) });
  }
  // Rolled lip round the opening.
  const lip = radiusAt(L) + T;
  turn(g, body, [[lip - 0.004, -L - 0.012], [lip + 0.02, -L - 0.014], [lip + 0.03, -L], [lip + 0.02, -L + 0.014], [lip, -L + 0.03]], 0, 0, 0, { axis: "z", seg: stepsOf(d, 96, 28) });
  if (!d.fine) return g;
  for (let i = 0; i < 24; i++) {
    const a = (i / 24) * TAU;
    cyl(g, bright, 0.012, 0.02, 0.3 * Math.cos(a), 0.3 * Math.sin(a), -0.02, { axis: "z", seg: 6 });
  }
  // Girth welds where the cones meet, and one lengthwise seam to a cone, each a quarter turn on from the last.
  for (let k = 1; k + 1 < profile.length; k++) {
    const [s, r] = [profile[k]![0], profile[k]![1] + T];
    turn(g, body, [[r - 0.003, -s - 0.009], [r + 0.0025, -s - 0.004], [r + 0.0025, -s + 0.004], [r - 0.003, -s + 0.009]], 0, 0, 0, { axis: "z", seg: 96 });
  }
  for (let k = 2; k < profile.length; k++) {
    const [[s0], [s1]] = [profile[k - 1]!, profile[k]!];
    const a = k * 1.9 + 0.4;
    g.add(new THREE.Mesh(sweep([point(radiusAt(s0 + 0.01) + T - 0.001, a, s0 + 0.01), point(radiusAt(s1 - 0.01) + T - 0.001, a, s1 - 0.01)], 0.0045, 6), body));
  }
  // The hatch, through which a crew chips out what has set: a pressed plate on sixteen studs.
  const [s0, a] = [0.92, 0.3];
  const lean = Math.atan2(profile[2]![1] - profile[1]![1], profile[2]![0] - profile[1]![0]);
  const h = node(g, ...(point(radiusAt(s0) + T, a, s0).toArray() as [number, number, number]));
  // Its z looks out from the shell and its y forward along it.
  h.quaternion.setFromRotationMatrix(new THREE.Matrix4().makeBasis(v3(-Math.sin(a), Math.cos(a), 0), v3(-Math.cos(a) * Math.sin(lean), -Math.sin(a) * Math.sin(lean), Math.cos(lean)), v3(Math.cos(a) * Math.cos(lean), Math.sin(a) * Math.cos(lean), Math.sin(lean))));
  const oval = (x: number, y: number, r: number) => round(d, [[-x, -y, r], [x, -y, r], [-x, y, r], [x, y, r]]);
  slab(h, body, oval(0.15, 0.1, 0.13), 0.05, -0.014, { bevel: 0 });
  slab(h, body, oval(0.13, 0.08, 0.13), 0.014, 0.016, { bevel: 0.004 });
  slab(h, body, oval(0.08, 0.04, 0.11), 0.014, 0.026, { bevel: 0.005 });
  for (const [x, y] of oval(0.13, 0.08, 0.103).filter((_, i, all) => i % Math.max(1, Math.round(all.length / 16)) === 0)) cyl(h, bright, 0.009, 0.024, x, y, 0.03, { axis: "z", seg: 6 });
  for (const s of [1, -1]) box(h, body, 0.03, 0.012, 0.05, s * 0.1, 0, 0.05, { r: 0 });
  return g;
}

/**
 * The turning part. Give it a turn about its own z. What lies behind the plane `cut` is left out. The plane is the
 * world's, and stands still while the drum turns.
 */
export function* drumParts(d: Detail, look: DrumPaint, cut?: THREE.Plane): Generator<void, THREE.Group> {
  const sheets = new Sheets();
  yield* shell(sheets, d, look);
  // Nobody sees the fins in a drum that is closed and some way off.
  const inside = d === FULL || cut;
  if (inside) yield* blades(d, sheets);
  const g = new THREE.Group();
  const parts = trim(d, look);
  yield;
  if (inside) for (let k = 0; k < fins.n; k++)
    // Two rows of 3/8 in rod along the inner edge of each fin take the wear.
    for (const share of [1, 0.955]) parts.add(new THREE.Mesh(sweep(Array.from({ length: 151 }, (_, i) => finAt(k, FIRST + 0.02 + ((LAST - FIRST - 0.04) * i) / 150, share)), fins.rod / 2 + 0.0024, 5), mats.steel()));
  yield;
  const welded = weld(d, parts, { mudTop: 9, mudBottom: 8.9, mud: 0.3, dust: 0.25, under: 0 }, undefined, "concrete");
  const solid = (welded.children as THREE.Mesh[]).find((m) => m.material === enamel("concrete"))!;
  yield;
  const mesh = new THREE.Mesh(mergeGeometries([sheets.geometry(), solid.geometry]), enamel("concrete"));
  solid.removeFromParent();
  if (cut) {
    const open = coating("concrete");
    open.clippingPlanes = [cut];
    open.clipShadows = true;
    mesh.material = open;
  }
  mesh.castShadow = mesh.receiveShadow = true;
  if (cut)
    for (const o of welded.children as THREE.Mesh[]) {
      const m = (o.material as THREE.Material).clone();
      m.clippingPlanes = [cut];
      o.material = m;
    }
  g.add(mesh, ...welded.children);
  return g;
}

/** The lowest point of the opening's rim, on the truck: where concrete leaves the drum. */
export const LIP = (() => {
  const [y, z] = onAxis(L);
  const r = radiusAt(L);
  return v3(0, y - r * cos, z - r * sin);
})();
