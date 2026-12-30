/**
 * A bridge column a day or more after it was cast: 11 ft 10 in by 7 ft 6 in, with a recess down each wide face, sawn off
 * where its thermometers sit and with one quarter taken out, so that the heat inside shows on every cut. FrankenSim's
 * solution of its cross-section colors the concrete (`Inside`).
 *
 * From the bridge's plan, figure 5.32 of FHWA/TX-12/5-4563-01-1: the outline, the recesses, 84 upright bars and where each
 * stands, the ties and the 2 1/2 in of cover. The bars are drawn as No. 11, which makes them 1 percent of the section, and
 * the ties as No. 5 a foot apart; the plan gives neither. The thermometers lie where the report has them, epoxied to 1/4 in
 * tubes across the column and along its diagonal. The photographs show yellow steel forms with a red box in them that
 * leaves the recess. How the panels are divided and stiffened is ours.
 *
 * Metres. y = 0 is the top of the footing, +z faces along the ramp and +x to the left of that. The quarter x > 0, z > 0 is out.
 */
import * as THREE from "three";
import { HALF, HIGH, INCH, INSET, LIMIT, PLACED, RAMP, resample, STRONG, strength, type ColumnRecord } from "../scenarios/column";
import { HIGH as DRY, timber, zinc } from "./building-forms";
import { Bars, cap } from "./building-steel";
import { sides, slab } from "./crane-steel";
import { repeat, welding } from "./crane-weld";
import { concrete, plain } from "./cubic";
import { cyl, mats, node, paint, rng, tube, v3, type V3 } from "./kit";
import { clamp01 } from "./maths";

const { x: X, z: Z } = HALF;
const { half: I, deep: D } = INSET;
/** Where the notch's floor is, under the cut that has the thermometers. */
export const NOTCH = HIGH.cut - 1.3;

/* ---------- What goes on inside ---------- */

const [ACROSS, DEEP] = [168, 112];
const linear = (hex: string) => {
  const c = new THREE.Color(hex);
  return `vec3(${c.r.toFixed(4)}, ${c.g.toFixed(4)}, ${c.b.toFixed(4)})`;
};
const ladder = (steps: [number, string][], v: string, unit: number) =>
  `tone = ${linear(steps[0]![1])};\n  ${steps
    .slice(1)
    .map(([at, hex], i) => `tone = mix(tone, ${linear(hex)}, clamp((${v} - ${(steps[i]![0] / unit).toFixed(3)}) / ${((at - steps[i]![0]) / unit).toFixed(3)}, 0.0, 1.0));`)
    .join("\n  ")}`;

type Lines = Pick<ColumnRecord, "x" | "z">;
/** A solution of the section laid smoothly over the cut: °F and thousands of psi, one kept field after the other. */
export class Laid {
  readonly hours = [0];
  readonly heat: Float32Array[];
  readonly psi = [new Float32Array(ACROSS * DEEP)];
  constructor(
    private readonly cylinders: ColumnRecord["cylinders"],
    placed: number,
  ) {
    this.heat = [new Float32Array(ACROSS * DEEP).fill(placed)];
  }
  /** The last hour it is known for. */
  get end() {
    return this.hours.at(-1)!;
  }
  /** Tenths of °F and tenths of an hour of equivalent age, at every crossing of the solution's lines. */
  add(hour: number, { x, z }: Lines, f: number[] | Float32Array, age: number[] | Float32Array) {
    this.hours.push(hour);
    this.heat.push(spread(x, z, f).map((v) => v / 10));
    this.psi.push(spread(x, z, age).map((v) => strength(this.cylinders, v / 10) / 1000));
  }
}
const [IX, IZ] = [Array.from({ length: ACROSS }, (_, i) => ((i + 0.5) / ACROSS) * X), Array.from({ length: DEEP }, (_, j) => ((j + 0.5) / DEEP) * Z)];
/** Smooth curves through the solution's lines, read at every dot of the picture. */
function spread(x: number[], z: number[], field: number[] | Float32Array): Float32Array {
  const rows = x.map((_, i) => resample(z, field.slice(i * z.length, (i + 1) * z.length), IZ));
  const out = new Float32Array(ACROSS * DEEP);
  for (let j = 0; j < DEEP; j++) out.set(resample(x, rows.map((r) => r[j]!), IX), j * ACROSS);
  return out;
}

/** Temperature and strength through the section, drawn on the concrete of every cut, with a line every 10 °F or 500 psi. */
export class Inside {
  readonly material: THREE.MeshStandardMaterial;
  /** 0 shows the heat and 1 the strength. */
  readonly strong = { value: 0 };
  /** Degrees above the limit, and thousands of psi. Half floats are fine near zero, but go by eighths at 160. */
  private readonly map = new THREE.DataTexture(new Uint16Array(ACROSS * DEEP * 2), ACROSS, DEEP, THREE.RGFormat, THREE.HalfFloatType);
  /** The solution that is shown. */
  laid: Laid;
  constructor(private readonly rec: ColumnRecord) {
    this.laid = new Laid(rec.cylinders, PLACED);
    this.map.minFilter = this.map.magFilter = THREE.LinearFilter;
    this.map.generateMipmaps = false;
    const m = concrete("sawn", { coarse: true, own: true });
    const sawn = m.onBeforeCompile;
    m.name = "inside of the column";
    m.onBeforeCompile = (s, r) => {
      sawn.call(m, s, r);
      Object.assign(s.uniforms, { iMap: { value: this.map }, iStrong: this.strong });
      s.fragmentShader = s.fragmentShader
        .replace("#include <common>", "#include <common>\nuniform sampler2D iMap;\nuniform float iStrong;")
        // The color says what is inside, so the light of the day may shade it a little and not change it.
        .replace(
          "#include <tonemapping_fragment>",
          `#include <tonemapping_fragment>
{
  vec2 inside = texture2D(iMap, 1.0 - abs(vRest.xz) / vec2(${X.toFixed(4)}, ${Z.toFixed(4)})).rg;
  float over = inside.x, warm = over + ${LIMIT.toFixed(1)}, held = inside.y;
  vec3 tone;
  ${ladder(RAMP, "warm", 1)}
  vec3 heat = tone;
  ${ladder(STRONG, "held", 1000)}
  tone = mix(heat, tone, iStrong);
  float lit = dot(gl_FragColor.rgb, vec3(0.2126, 0.7152, 0.0722));
  vec3 shown = tone * clamp(0.42 + 1.3 * lit, 0.0, 1.3);
  float step1 = iStrong > 0.5 ? held * 2.0 : over / 10.0, wide = fwidth(step1);
  float line = (1.0 - smoothstep(0.3, 1.3, abs(fract(step1 - 0.5) - 0.5) / max(wide, 1e-5))) * (1.0 - smoothstep(0.25, 0.5, wide));
  gl_FragColor.rgb = mix(shown, shown * 0.62, line * 0.75);
}`,
        );
    };
    m.customProgramCacheKey = () => "inside of the column";
    this.material = m;
  }
  /** Lays out the record's solution, and gives it back. */
  *read(): Generator<void, Laid> {
    const { rec, laid } = this;
    for (let k = 0; k < rec.hours.length; k++) {
      laid.add(rec.hours[k]!, rec, rec.f[k]!, rec.age[k]!);
      yield;
    }
    return laid;
  }
  /** Shows it so many hours after the pour. Between two kept fields it goes over from one to the other. */
  at(hour: number) {
    const { hours, heat, psi } = this.laid;
    let k = 0;
    while (k < hours.length - 2 && hours[k + 1]! <= hour) k++;
    // A solution that has only begun has nothing but the pour itself.
    const n = Math.min(k + 1, hours.length - 1);
    const t = n > k ? clamp01((hour - hours[k]!) / (hours[n]! - hours[k]!)) : 0;
    const [a, b, p, q] = [heat[k]!, heat[n]!, psi[k]!, psi[n]!];
    const to = this.map.image.data as unknown as Uint16Array;
    for (let i = 0; i < a.length; i++) {
      to[i * 2] = THREE.DataUtils.toHalfFloat(a[i]! + (b[i]! - a[i]!) * t - LIMIT);
      to[i * 2 + 1] = THREE.DataUtils.toHalfFloat(p[i]! + (q[i]! - p[i]!) * t);
    }
    this.map.needsUpdate = true;
  }
}

/* ---------- The steel ---------- */

const [BAR, TIE] = [0.0358, 0.0159];
/** From a face to the middle of the bars along it. */
const IN = 4.1 * INCH;
const [BX, BZ] = [X - IN, Z - IN];
/** Where the 84 upright bars stand. */
export function uprights(): [x: number, z: number][] {
  const out: [number, number][] = [];
  const outer = Array.from({ length: 9 }, (_, k) => BX + ((I + IN - BX) * k) / 8);
  for (const s of sides) {
    for (const x of outer) out.push([x, s * BZ], [-x, s * BZ]);
    for (let k = -3; k <= 3; k++) out.push([(k * 2 * I) / 8, s * (BZ - D)]);
    for (let k = 1; k <= 17; k++) out.push([s * BX, -BZ + (k * 2 * BZ) / 18]);
  }
  return out;
}

/** The outline, against the clock seen from above, from the west end of the south face on. */
export const OUTLINE: [number, number][] = [
  [-X, Z], [-I, Z], [-I, Z - D], [0, Z - D], [I, Z - D], [I, Z], [X, Z], [X, 0],
  [X, -Z], [I, -Z], [I, -Z + D], [0, -Z + D], [-I, -Z + D], [-I, -Z], [-X, -Z], [-X, 0],
];
const out = (x: number, z: number) => x > 1e-6 && z > 1e-6;

/** The bars and ties that stand out of the cuts. */
function* steel(group: THREE.Group, fine: boolean): Generator<void> {
  const list = new Bars();
  const r = rng(91);
  const seg = fine ? 9 : 5;
  const ends: V3[] = [];
  for (const [x, z] of uprights()) {
    const top = HIGH.cut + 0.19 + r() * 0.035;
    list.line(x, (x > -1e-6 && z > -1e-6 ? NOTCH : HIGH.cut) - 0.03, z, x, top, z, BAR / 2, seg);
    ends.push(v3(x, top + 0.0006, z));
  }
  yield;
  // In the notch the ties are bare. They end in hooks round the bars.
  const off = (BAR + TIE) / 2;
  const t = TIE / 2;
  const turn = fine ? 5 : 3;
  /** A tie from inside the concrete at `a` to a hook round the bar at `b`; `side` is the way that the hook turns. */
  const hooked = (a: V3, b: V3, side: V3) => {
    const along = b.clone().sub(a).normalize();
    const pts = [a];
    for (let k = 0; k <= turn; k++) {
      const q = (k / turn) * Math.PI;
      pts.push(b.clone().addScaledVector(side, off * Math.cos(q)).addScaledVector(along, off * Math.sin(q)));
    }
    pts.push(b.clone().addScaledVector(side, -off).addScaledVector(along, -0.16));
    pts[0] = a.clone().addScaledVector(side, off);
    list.add(pts, t, fine ? 7 : 4);
  };
  for (let y = HIGH.cut - 0.14; y > NOTCH + 0.05; y -= 0.3048) {
    // The hoop round the outer bars turns in beside the recess, and a straight tie runs behind it.
    const [hx, hz, ex] = [BX + off, BZ + off, I + IN - off];
    const bend = 0.045;
    list.add([v3(hx, y, -0.03), v3(hx, y, hz - bend), v3(hx - bend * 0.3, y, hz - bend * 0.3), v3(hx - bend, y, hz), v3(ex + bend, y, hz), v3(ex + bend * 0.3, y, hz - bend * 0.3), v3(ex, y, hz - bend), v3(ex, y, hz - 0.34)], t, fine ? 7 : 4);
    list.line(-0.03, y + TIE, BZ - D + off, I + IN + 0.3, y + TIE, BZ - D + off, t, fine ? 7 : 4);
    // One lengthways on the quarter line and one across the middle of the outer bars.
    const row = Math.round((BZ / 2 + BZ) / ((2 * BZ) / 18));
    hooked(v3(-0.03, y - TIE, -BZ + (row * 2 * BZ) / 18), v3(BX, y - TIE, -BZ + (row * 2 * BZ) / 18), v3(0, 0, 1));
    const middle = BX + ((I + IN - BX) * 4) / 8;
    hooked(v3(middle, y - 2 * TIE, -0.03), v3(middle, y - 2 * TIE, BZ), v3(1, 0, 0));
  }
  list.mesh(group);
  yield;
  const bright = new THREE.InstancedMesh(new THREE.CircleGeometry(BAR / 2, fine ? 14 : 7).rotateX(-Math.PI / 2), zinc(), ends.length);
  bright.geometry.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(bright.geometry.getAttribute("position").count * 3), 3));
  ends.forEach((e, i) => bright.setMatrixAt(i, new THREE.Matrix4().setPosition(e)));
  bright.receiveShadow = true;
  group.add(bright);
}

/* ---------- The forms ---------- */

const yellow = () => paint("#d9a514", { rough: 0.55, coat: 0.25, dustAmount: 0.55 });
const red = () => paint("#8f3324", { rough: 0.6, coat: 0.15, dustAmount: 0.45 });
const SKIN = 0.005;

/**
 * Panels of steel round the column from `y0` up. `notched` leaves the quarter that is out at the notch's floor and the rest at
 * the cut; otherwise they go up to `y0 + high`.
 */
function* forms(parent: THREE.Object3D, y0: number, high: number, notched: boolean, fine: boolean): Generator<void> {
  const [skin, box, stick, bright] = [yellow(), red(), timber(), zinc()];
  const topOf = (x: number, z: number) => (notched ? (out(x, z) ? NOTCH : HIGH.cut) : y0 + high);
  const bolts: { at: V3; along: "x" | "z" }[] = [];
  /** A block at a stretch along a face: `a` runs along it, `o` out of it. */
  const on = (face: "s" | "n" | "e" | "w") => {
    const s = face === "s" || face === "e" ? 1 : -1;
    const long = face === "s" || face === "n";
    return {
      long: long ? X : Z,
      put(mat: THREE.Material, a0: number, a1: number, o0: number, o1: number, b0: number, b1: number) {
        if (b1 - b0 < 0.002) return;
        const [a, o] = [(a0 + a1) / 2, s * ((long ? Z : X) + (o0 + o1) / 2)];
        if (long) slab(parent, mat, a1 - a0, b1 - b0, o1 - o0, a, (b0 + b1) / 2, o);
        else slab(parent, mat, o1 - o0, b1 - b0, a1 - a0, o, (b0 + b1) / 2, a);
      },
      spot: (a: number, o: number, y: number) => (long ? v3(a, y, s * (Z + o)) : v3(s * (X + o), y, a)),
      top: (a: number) => (long ? topOf(a, s) : topOf(s, a)),
      along: (long ? "x" : "z") as "x" | "z",
    };
  };
  for (const face of ["s", "e", "n", "w"] as const) {
    const f = on(face);
    // The panels between the corners, and where the sawn quarter parts one of them.
    const joints = f.long === X ? [-X, -0.62, 0.62, X] : [-Z, 0, Z];
    const parts = [...new Set([...joints, 0])].sort((a, b) => a - b);
    for (let i = 0; i + 1 < parts.length; i++) {
      const [a0, a1] = [parts[i]!, parts[i + 1]!];
      const top = f.top((a0 + a1) / 2);
      f.put(skin, a0, a1, 0, SKIN, y0, top);
      const pitch = fine ? 0.3048 : 0.6096;
      for (let y = y0 + 0.1; y < top - 0.02; y += pitch) {
        // Angles lie across it, and a pair of channels with every fourth.
        f.put(skin, a0 + 0.012, a1 - 0.012, SKIN, 0.08, y, y + 0.006);
        f.put(skin, a0 + 0.012, a1 - 0.012, 0.074, 0.08, y - 0.034, y);
        const n = Math.round((y - y0 - 0.1) / 0.3048);
        if (n % 4 !== 2 || y + 0.24 > top) continue;
        const [end0, end1] = [a0 === -f.long ? -f.long - 0.2 : a0, a1 === f.long ? f.long + 0.2 : a1];
        for (const k of [0, 0.13]) {
          f.put(skin, end0, end1, 0.082, 0.182, y + 0.03 + k, y + 0.036 + k);
          f.put(skin, end0, end1, 0.082, 0.182, y + 0.074 + k, y + 0.08 + k);
          f.put(skin, end0, end1, 0.082, 0.088, y + 0.036 + k, y + 0.074 + k);
        }
      }
    }
    yield;
    // Where two panels meet, both have a flange, with a row of bolts through them.
    for (const a of joints) {
      const corner = Math.abs(a) === f.long;
      const top = Math.min(f.top(a - 0.01), f.top(a + 0.01));
      for (const s of corner ? [-Math.sign(a)] : sides) f.put(skin, Math.min(a, a + s * 0.01), Math.max(a, a + s * 0.01), SKIN, 0.1, y0, corner ? f.top(a * 0.99) : f.top(a + s * 0.01));
      if (corner && f.along === "z") continue;
      for (let y = y0 + 0.1; y < top - 0.05; y += fine ? 0.1524 : 0.6096) bolts.push({ at: f.spot(a, 0.06, y + 0.07), along: f.along });
    }
    // The box that leaves the recess: red boards, on uprights between them and the steel.
    if (f.long === X)
      for (const [a0, a1] of [[-I, 0], [0, I]] as const) {
        const top = f.top((a0 + a1) / 2);
        f.put(box, a0, a1, -D, -D + 0.019, y0, top);
        const end = a0 < 0 ? a0 : a1 - 0.019;
        f.put(box, end, end + 0.019, -D + 0.019, -0.001, y0, top);
        for (const k of [0.08, 0.5, 0.92]) {
          const at = a0 + (a1 - a0) * k;
          f.put(stick, at - 0.019, at + 0.019, -D + 0.019, -0.001, y0, top - 0.004);
        }
      }
    yield;
  }
  // The corners: an angle over both flanges.
  for (const sx of sides)
    for (const sz of sides) {
      const top = topOf(sx, sz);
      slab(parent, skin, 0.1, top - y0, 0.008, sx * (X + 0.055), (y0 + top) / 2, sz * (Z + 0.104));
      slab(parent, skin, 0.008, top - y0, 0.1, sx * (X + 0.104), (y0 + top) / 2, sz * (Z + 0.055));
    }
  const nut = new THREE.Group();
  cyl(nut, bright, 0.0145, 0.05, 0, 0, 0, { axis: "x", seg: fine ? 6 : 4 });
  cyl(nut, bright, 0.0085, 0.085, 0, 0, 0, { axis: "x", seg: fine ? 6 : 4 });
  const quarter = new THREE.Matrix4().makeRotationY(Math.PI / 2);
  repeat(yield* welding(nut, DRY), bolts.map(({ at, along }) => (along === "x" ? new THREE.Matrix4() : quarter.clone()).setPosition(at)), parent);
}

/* ---------- The column ---------- */

export interface BridgeColumn {
  group: THREE.Group;
  /** Sawn off at the thermometers, or whole up to the top of its second pour. */
  set(o: { whole: boolean; forms: boolean }): void;
  /** Where a thermometer lies. `south` and `north` are its two wide faces. */
  probe(at: readonly [x: number, z: number], corner: string, name: string): V3;
  dispose(): void;
}
export function* columnInSteps(inside: Inside, rec: ColumnRecord, detail: "full" | "light"): Generator<void, BridgeColumn> {
  const fine = detail === "full";
  const group = new THREE.Group();
  const [cut, tall, dressed, dressedTall] = [new THREE.Group(), new THREE.Group(), new THREE.Group(), new THREE.Group()];
  group.add(cut, tall, dressed, dressedTall);

  // The cuts: what is left at the height of the thermometers, the floor of the notch and its two walls.
  const flat = (corners: [number, number][], y: number) => {
    const g = new THREE.ShapeGeometry(new THREE.Shape(corners.map(([x, z]) => new THREE.Vector2(x, -z)))).rotateX(-Math.PI / 2);
    g.translate(0, y, 0);
    return g;
  };
  const wall = (w: number, along: "x" | "z") => {
    const g = new THREE.PlaneGeometry(w, HIGH.cut - NOTCH);
    if (along === "z") g.rotateY(Math.PI / 2);
    g.translate(along === "x" ? w / 2 : 0, (HIGH.cut + NOTCH) / 2, along === "z" ? w / 2 : 0);
    return g;
  };
  const left = OUTLINE.filter(([x, z]) => !out(x, z) && !(x === 0 && z > 0) && !(z === 0 && x > 0));
  const at = left.findIndex(([x, z]) => x === X && z === -Z);
  // Round from the west of the south face, then in along the notch.
  const rest: [number, number][] = [[X, 0], [0, 0], [0, Z - D], ...left.slice(1, 3).reverse(), left[0]!, ...left.slice(at).reverse()];
  const faces: THREE.BufferGeometry[] = [flat(rest, HIGH.cut), flat([[0, 0], [X, 0], [X, Z], [I, Z], [I, Z - D], [0, Z - D]], NOTCH), wall(X, "x"), wall(Z - D, "z")];
  for (const g of faces) {
    const m = new THREE.Mesh(plain(g), inside.material);
    m.receiveShadow = true;
    m.castShadow = true;
    cut.add(m);
  }
  yield;

  // What is under them: the first pour, which has had weeks to dry, and the second in its forms.
  const shafts = (parent: THREE.Object3D, mat: THREE.Material, y0: number, topOf: (x: number, z: number) => number, lid?: number) => {
    const at: number[] = [];
    const tri = (...p: [number, number, number][]) => p.forEach((q) => at.push(...q));
    OUTLINE.forEach(([ax, az], i) => {
      const [bx, bz] = OUTLINE[(i + 1) % OUTLINE.length]!;
      const top = topOf((ax + bx) / 2, (az + bz) / 2);
      tri([ax, y0, az], [bx, y0, bz], [bx, top, bz]);
      tri([ax, y0, az], [bx, top, bz], [ax, top, az]);
    });
    if (lid) tri([-X, lid, Z], [X, lid, Z], [X, lid, -Z], [-X, lid, Z], [X, lid, -Z], [-X, lid, -Z]);
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
    g.computeVertexNormals();
    parent.add(new THREE.Mesh(g, mat));
  };
  const [first, second, whole] = [new THREE.Group(), new THREE.Group(), new THREE.Group()];
  const damp = paint("#8f8b82", { rough: 0.9, coat: 0, dustAmount: 0.3 });
  shafts(first, mats.concrete(), 0.8, () => HIGH.lift);
  shafts(second, damp, HIGH.lift, (x, z) => (out(x, z) ? NOTCH : HIGH.cut));
  shafts(whole, damp, HIGH.lift, () => HIGH.top, HIGH.top);
  group.add(yield* welding(first, { ...DRY, mudTop: HIGH.ground + 0.7, mudBottom: HIGH.ground - 0.2, mud: 0.5 }));
  cut.add(yield* welding(second, DRY));
  tall.add(yield* welding(whole, DRY));
  yield;
  yield* steel(cut, fine);

  // The thermometers and the tubes they are fixed to, half sunk in the cut.
  const spot = ([x, z]: readonly [number, number], corner: string, name: string) => {
    if (corner === "centre") return v3(0, HIGH.cut, 0);
    const s = corner === "south" ? 1 : -1;
    // Those along the middle lie beside the notch, and those of the diagonal go to the corners that are left.
    return name.startsWith("F") ? v3(0, HIGH.cut, s * (Z - z * INCH)) : v3(-X + x * INCH, HIGH.cut, s * (Z - z * INCH));
  };
  const fit = new THREE.Group();
  const [pipe, can, glue, wire] = [zinc(), paint("#c9cdd0", { rough: 0.25, coat: 0.3, metal: 0.8, dustAmount: 0.05 }), paint("#d9d2b8", { rough: 0.45, coat: 0.3, dustAmount: 0.1 }), paint("#6d7276", { rough: 0.7, dustAmount: 0.1 })];
  const seg = fine ? 8 : 5;
  const run = (a: V3, b: V3) => {
    const y = v3(0, 0.0012, 0);
    tube(fit, pipe, [a.clone().add(y), b.clone().add(y)], 0.0032, { seg: 1, radial: seg });
  };
  run(v3(-0.004, HIGH.cut, -Z + D + 0.004), v3(-0.004, HIGH.cut, Z - D - 0.004));
  for (const s of sides) run(v3(0, HIGH.cut, 0), v3(-X + 0.012, HIGH.cut, s * (Z - 0.0076)));
  for (const p of rec.probes) {
    const q = spot(p.at, p.corner, p.name);
    cyl(fit, glue, 0.0125, 0.007, q.x - 0.004, q.y + 0.0036, q.z, { seg: fine ? 14 : 8 });
    cyl(fit, can, 0.0087, 0.006, q.x - 0.004, q.y + 0.0088, q.z, { seg: fine ? 16 : 8 });
    tube(fit, wire, [v3(q.x - 0.004, q.y + 0.011, q.z), v3(q.x - 0.03, q.y + 0.016, q.z + 0.014), v3(q.x - 0.05, q.y + 0.004, q.z + 0.03)], 0.0013, { seg: 5, radial: 4 });
  }
  cut.add(yield* welding(fit, DRY));
  yield;

  const cutForms = new THREE.Group();
  yield* forms(cutForms, HIGH.lift, HIGH.cut - HIGH.lift, true, fine);
  const bolted = cutForms.children.filter((c) => c instanceof THREE.InstancedMesh);
  for (const b of bolted) b.removeFromParent();
  dressed.add(yield* welding(cutForms, DRY), ...bolted);
  yield;

  /* ---------- Whole: the forms go on up to 100 ft, with a platform round them and the bars for the column's head ---------- */
  const tallForms = new THREE.Group();
  yield* forms(tallForms, HIGH.lift, HIGH.top - HIGH.lift + 0.06, false, false);
  const screwed = tallForms.children.filter((c) => c instanceof THREE.InstancedMesh);
  for (const b of screwed) b.removeFromParent();
  dressedTall.add(yield* welding(tallForms, DRY), ...screwed);
  yield;
  const starters = new Bars();
  const r = rng(17);
  const tips: V3[] = [];
  for (const [x, z] of uprights()) {
    const top = HIGH.top + (tips.length % 2 ? 1.25 : 2.1) + r() * 0.03;
    starters.line(x, HIGH.top - 0.02, z, x + (r() - 0.5) * 0.02, top, z + (r() - 0.5) * 0.02, BAR / 2, fine ? 6 : 3);
    tips.push(v3(x, top, z));
  }
  for (const y of [0.32, 0.64, 0.96]) starters.add([v3(-BX, HIGH.top + y, -BZ - 0.026), v3(BX, HIGH.top + y, -BZ - 0.026), v3(BX + 0.026, HIGH.top + y, -BZ), v3(BX + 0.026, HIGH.top + y, BZ), v3(BX, HIGH.top + y, BZ + 0.026), v3(-BX, HIGH.top + y, BZ + 0.026), v3(-BX - 0.026, HIGH.top + y, BZ), v3(-BX - 0.026, HIGH.top + y, -BZ), v3(-BX, HIGH.top + y, -BZ - 0.026)], TIE / 2, 4);
  starters.mesh(tall);
  repeat(yield* welding(cap(fine), DRY), tips.map((p) => new THREE.Matrix4().setPosition(p)), tall);
  yield;
  // Brackets on the uppermost channels carry planks a step under the top, with a guard rail outside them.
  const deck = new THREE.Group();
  const [stick, metal] = [timber(), zinc()];
  const [floor, wide] = [HIGH.top - 0.95, 0.72];
  const o = 0.2;
  const [px, pz] = [X + o + wide, Z + o + wide];
  for (const s of sides) {
    for (let k = 0; k < 3; k++) {
      const w = wide / 3;
      slab(deck, stick, 2 * px, 0.05, w - 0.012, (r() - 0.5) * 0.06, floor, s * (Z + o + (k + 0.5) * w));
      slab(deck, stick, w - 0.012, 0.05, 2 * (Z + o) - 0.03, s * (X + o + (k + 0.5) * w), floor, (r() - 0.5) * 0.02);
    }
    for (const [h, t] of [[0.09, 0.14], [0.55, 0.09], [1.07, 0.09]] as const) {
      slab(deck, stick, 2 * px + 0.1, t, 0.038, 0, floor + h, s * (pz + 0.03));
      slab(deck, stick, 0.038, t, 2 * pz, s * (px + 0.03), floor + h, 0);
    }
    for (let k = 0; k <= 4; k++) {
      const x = -px + 0.06 + (k * (2 * px - 0.12)) / 4;
      slab(deck, metal, 0.05, 1.16, 0.05, x, floor + 0.52, s * (pz + 0.075));
      const arm = node(deck, x, floor - 0.06, s * (Z + 0.1));
      slab(arm, metal, 0.05, 0.07, wide + 0.18, 0, 0, s * ((wide + 0.18) / 2));
      slab(arm, metal, 0.045, 0.045, 1.02, 0, -0.36, s * 0.43, 0, s * -0.79);
    }
    for (let k = 0; k <= 2; k++) {
      const z = -pz + 0.2 + (k * (2 * pz - 0.4)) / 2;
      slab(deck, metal, 0.05, 1.16, 0.05, s * (px + 0.075), floor + 0.52, z);
      const arm = node(deck, s * (X + 0.1), floor - 0.06, z);
      slab(arm, metal, wide + 0.18, 0.07, 0.05, s * ((wide + 0.18) / 2), 0, 0);
      slab(arm, metal, 1.02, 0.045, 0.045, s * 0.43, -0.36, 0, 0, 0, s * 0.79);
    }
  }
  const platform = yield* welding(deck, DRY);
  dressedTall.add(platform);
  mats.yellow();
  yield;

  group.traverse((q) => {
    if (q instanceof THREE.Mesh) q.receiveShadow = true;
  });
  return {
    group,
    set({ whole, forms }) {
      cut.visible = !whole;
      tall.visible = whole;
      dressed.visible = forms && !whole;
      dressedTall.visible = forms && whole;
    },
    probe: spot,
    dispose() {
      group.traverse((q) => void (q instanceof THREE.Mesh && q.geometry.dispose()));
    },
  };
}
/** Where one stands on the platform round the top of the forms. */
export const PLATFORM = { y: HIGH.top - 0.925, x: X + 0.2 + 0.36, z: Z + 0.2 + 0.36 } as const;
