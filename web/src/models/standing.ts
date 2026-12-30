/**
 * Someone at work on foot: an adult 1.78 m tall in a hard hat, safety glasses, high-visibility vest, long sleeves, work
 * trousers, gloves and boots. The skeleton is posed by where the hips, hands and feet are; elbows and knees follow from
 * the length of the bones, and clothes are skins stretched over oval sections that move with them.
 *
 * Bone lengths are an average adult's, as shares of standing height: thigh and shin 0.24 each, upper arm 0.17, forearm
 * 0.15, shoulders 0.21 across at the joints. Metres and radians. The person faces +z with their left at +x, and stands
 * on y = 0.
 */
import * as THREE from "three";
import { box, cyl, mats, node, paint, tube, v3, type V3 } from "./kit";
import { safetyGlasses, sculptFace } from "./face";
import { FULL, LIGHT, coating, enamel, pipe, weld, type Detail } from "./pump-parts";

const BODY = { height: 1.78, mass: 82, thigh: 0.43, shin: 0.42, ankle: 0.095, upperArm: 0.3, forearm: 0.265, shoulder: 0.187, hip: 0.095 } as const;
/** Whoever screeds stands in the fresh concrete: height of its surface, and of the straightedge's underside, over their soles. */
export const SLAB = 0.1;
/** Metres walked in one cycle of two steps. */
export const STRIDE = 1.36;

type Three = readonly [x: number, y: number, z: number];
export interface Hand {
  /** Middle of what the hand holds, or would hold. */
  at: Three;
  /** Way the fingers point from the wrist, and way the palm faces. */
  fingers: Three;
  palm: Three;
  /** 0 open, 1 closed to a fist. */
  grip: number;
  /** Turns the elbow out from hanging straight down. */
  out?: number;
}
export interface Foot {
  /** Ground under the ankle when the foot is flat. */
  at: Three;
  /** Toes out from straight ahead: positive to the person's left. */
  yaw: number;
  /** Heel up when positive, turning on the ball; toes up when negative, turning on the heel. */
  pitch: number;
}
export interface StandingPose {
  /** Middle of the line between the hip joints. */
  hips: Three;
  /** Pelvis: turned left, tipped forward. */
  turn: number;
  lean: number;
  /** The back between pelvis and shoulders: bent forward and twisted left. */
  bend: number;
  twist: number;
  /** Head against the chest: down when positive, and to the left. */
  look: readonly [down: number, left: number];
  /** Left, then right. */
  hands: readonly [Hand, Hand];
  feet: readonly [Foot, Foot];
}

/** Left and right copies of a hand, given for the left. */
const pair = (h: Hand): [Hand, Hand] => [h, { ...h, at: [-h.at[0], h.at[1], h.at[2]], fingers: [-h.fingers[0], h.fingers[1], h.fingers[2]], palm: [-h.palm[0], h.palm[1], h.palm[2]] }];

/** At ease, arms hanging. */
const EASE: StandingPose = {
  hips: [0, 0.93, 0], turn: 0, lean: 0.02, bend: 0.03, twist: 0, look: [0.05, 0],
  hands: pair({ at: [0.25, 0.8, 0.06], fingers: [-0.05, -1, 0.1], palm: [-1, 0, -0.1], grip: 0.35 }),
  feet: [{ at: [0.12, 0, 0.02], yaw: 0.16, pitch: 0 }, { at: [-0.12, 0, -0.03], yaw: -0.18, pitch: 0 }],
};
/** Poses to start from. Any of them can be changed in part. */
export const POSES = {
  ease: EASE,
  /** Working the levers of a radio remote slung in front, watching the boom. */
  remote: {
    ...EASE, hips: [0, 0.925, -0.03], bend: 0.06, look: [-0.28, 0.35],
    hands: pair({ at: [0.078, 1.078, 0.262], fingers: [-0.3, -0.3, 1], palm: [-0.45, -1, -0.2], grip: 0.6, out: 0.35 }),
  },
  /** Holding the end of a boom hose that hangs at HOSE, one hand either side. */
  hose: {
    ...EASE, hips: [0, 0.875, -0.08], turn: -0.12, lean: 0.1, bend: 0.16, twist: 0.12, look: [0.42, 0],
    hands: [
      { at: [0.092, 1.13, 0.4], fingers: [-0.45, 0.1, 1], palm: [-1, 0, -0.35], grip: 0.46, out: 0.5 },
      { at: [-0.092, 0.94, 0.4], fingers: [0.45, -0.15, 1], palm: [1, 0, -0.35], grip: 0.46, out: 0.4 },
    ],
    feet: [{ at: [0.17, 0, 0.17], yaw: 0.12, pitch: 0 }, { at: [-0.18, 0, -0.27], yaw: -0.4, pitch: 0.1 }],
  },
  /** Bent over a straightedge that lies across 0.1 m over the slab, drawing it back over fresh concrete. */
  screed: {
    ...EASE, hips: [0, 0.725, -0.27], lean: 1.12, bend: 0.62, look: [-0.75, 0],
    hands: pair({ at: [0.27, SLAB + 0.1, 0.34], fingers: [0.05, -0.65, 0.75], palm: [0, -0.75, -0.65], grip: 0.85, out: 0.25 }),
    feet: [{ at: [0.24, 0, -0.1], yaw: 0.22, pitch: 0 }, { at: [-0.24, 0, -0.24], yaw: -0.22, pitch: 0 }],
  },
  walk: EASE,
} satisfies Record<string, StandingPose>;
export type PoseName = keyof typeof POSES;
/** Where a hose passes through the hands in those poses. */
export const HOSE: Three = [0, 1.03, 0.4];

/** How far the heel has come up when the toes leave the ground. */
const TOE_OFF = 1.1;
/**
 * The pose after walking `distance` metres ahead. Moving the group by the same distance keeps the planted foot still. Heights
 * and heels are such that a knee bends much as people's do: by 16 degrees when the heel touches down, 5 to 19 while the leg
 * carries, and up to 48 from push-off through the swing.
 */
export function walking(distance: number): StandingPose {
  const phase = (((distance / STRIDE) % 1) + 1) % 1;
  const swing = Math.cos(phase * Math.PI * 2);
  const foot = (p: number, s: number): Foot => {
    // On the ground for three fifths of the cycle, then carried forward.
    const [front, stance] = [0.33, 0.6];
    if (p < stance) {
      const heel = p > 0.32 ? ((p - 0.32) / (stance - 0.32)) ** 1.4 * TOE_OFF : 0;
      return { at: [s * 0.075, 0, front - p * STRIDE], yaw: s * 0.09, pitch: p < 0.09 ? -0.3 * (1 - p / 0.09) : heel };
    }
    const u = (p - stance) / (1 - stance);
    const e = u * u * (3 - 2 * u);
    const from = front - stance * STRIDE;
    return { at: [s * 0.075, 0.055 * Math.sin(Math.PI * u), from + (front - from) * e], yaw: s * 0.09, pitch: u < 0.6 ? TOE_OFF * (1 - u / 0.6) ** 1.2 : (-0.3 * (u - 0.6)) / 0.4 };
  };
  const arm = (s: number): Hand => {
    const a = -s * 0.42 * swing + 0.06;
    const flex = 0.28 + 0.28 * Math.max(0, a);
    const [y, z] = [1.473 - 0.3 * Math.cos(a) - 0.35 * Math.cos(a + flex), 0.3 * Math.sin(a) + 0.35 * Math.sin(a + flex)];
    return { at: [s * 0.235, y, z], fingers: [-s * 0.05, -Math.cos(a + flex + 0.1), Math.sin(a + flex + 0.1)], palm: [-s, 0, -0.1], grip: 0.4, out: 0.25 };
  };
  return {
    hips: [0.018 * Math.sin(phase * Math.PI * 2), 0.943 - 0.021 * Math.cos(phase * Math.PI * 4), 0], turn: -0.08 * swing, lean: 0.05, bend: 0.03, twist: 0.17 * swing, look: [0.08, -0.08 * swing],
    hands: [arm(1), arm(-1)], feet: [foot(phase, 1), foot((phase + 0.5) % 1, -1)],
  };
}
/** Screeding: `saw` slides the straightedge along its length, -1 to 1, and `pull` draws it 0.2 m back. */
export function screeding(saw: number, pull: number): StandingPose {
  const p = POSES.screed;
  const [dx, dz] = [saw * 0.1, 0.06 - pull * 0.2];
  const move = (h: Hand): Hand => ({ ...h, at: [h.at[0] + dx, h.at[1], h.at[2] + dz] });
  return { ...p, hips: [dx * 0.25, p.hips[1], p.hips[2] + dz * 0.6], twist: dx * 0.7, hands: [move(p.hands[0]), move(p.hands[1])] };
}

/* ---------- Skins ---------- */

/** An oval section: its middle and its two half-axes. */
type Oval = readonly [middle: V3, across: V3, through: V3];
interface Part {
  /** First point and how many. */
  start: number;
  count: number;
}
interface Skin extends Part {
  rows: number;
  round: number;
  steps: number;
  /** Each point of every section, as shares of its two half-axes. */
  shape: Float32Array;
  creases?: Creases;
}
type Look = { color: string; rough: number; coat?: number; metal?: number; mud?: (y: number) => number };
/** How deep cloth creases at a share of a skin's length, in millimetres. */
type Creases = (share: number) => number;
/** Creases that gather round a joint at `at` and reach `far` to either side. */
const bunch = (at: number, far: number, deep: number) => (x: number) => deep * Math.exp(-(((x - at) / far) ** 2));

let cloth: THREE.MeshPhysicalMaterial | undefined;
/** The enamel, creased where a skin says so. Creases run round a limb, slant, and fork like those of heavy cotton. */
function clothing(): THREE.MeshPhysicalMaterial {
  if (cloth) return cloth;
  cloth = coating("concrete");
  const before = cloth.onBeforeCompile;
  cloth.onBeforeCompile = (s, r) => {
    before.call(cloth!, s, r);
    s.vertexShader = s.vertexShader
      .replace("#include <common>", "#include <common>\nattribute vec4 drape;\nvarying vec4 vDrape;")
      .replace("#include <begin_vertex>", "#include <begin_vertex>\nvDrape = drape;");
    s.fragmentShader = s.fragmentShader
      .replace("void main() {", `varying vec4 vDrape;
// Metres along the limb, and the way round it as a cosine and a sine, so that no seam shows.
float crease(vec3 d) {
  float bend = texture2D(gNoise, vec2(d.x * 0.9 + d.y * 0.09, d.z * 0.11 + 0.4)).r - 0.5;
  float slant = d.x * 118.0 + d.y * 1.5 + d.z * 1.1 + bend * 15.0;
  float wave = 0.5 + 0.5 * sin(slant);
  float minor = 0.5 + 0.5 * sin(d.x * 205.0 - d.y * 2.1 + d.z * 1.7 - bend * 21.0);
  float here = texture2D(gNoise, vec2(d.x * 1.7 + d.z * 0.16, d.y * 0.17)).g;
  return (wave * wave * 0.72 + minor * 0.28) * smoothstep(0.28, 0.66, here);
}
void main() {`)
      .replace("#include <normal_fragment_maps>", `#include <normal_fragment_maps>
if (vDrape.w > 0.02) {
  // A crease is 3 to 5 cm wide. Where a pixel covers more than that, it fades instead of flickering.
  float cSeen = 1.0 - smoothstep(0.006, 0.022, fwidth(vDrape.x));
  float cH = crease(vDrape.xyz) * vDrape.w * 0.001 * cSeen;
  vec3 cX = dFdx(-vViewPosition), cY = dFdy(-vViewPosition);
  vec3 cA = cross(cY, normal), cB = cross(normal, cX);
  float cD = dot(cX, cA);
  normal = normalize(abs(cD) * normal - sign(cD) * (dFdx(cH) * cA + dFdy(cH) * cB));
}`);
  };
  cloth.customProgramCacheKey = () => "standing-cloth";
  cloth.name = "cloth";
  return cloth;
}

/** One mesh that holds every part of a figure. Skins are redrawn from their sections and solid parts are carried by a matrix. */
class Figure {
  private readonly index: number[] = [];
  private readonly look: { color: THREE.Color; own?: ArrayLike<number>; finish: Three; mud: Look["mud"]; part: Part }[] = [];
  private readonly creased: Skin[] = [];
  private total = 0;
  private pos = new Float32Array();
  private nrm = new Float32Array();
  mesh!: THREE.Mesh;

  private take(count: number, l: Look, own?: ArrayLike<number>): Part {
    const part = { start: this.total, count };
    this.total += count;
    this.look.push({ color: new THREE.Color(l.color), ...(own ? { own } : {}), finish: [l.metal ?? 0, l.rough, l.coat ?? 0], mud: l.mud, part });
    return part;
  }
  skin(l: Look, sections: number, round: number, steps: number, o: { folds?: number; square?: number; creases?: Creases } = {}): Skin {
    const rows = (sections - 1) * steps + 1;
    const part = this.take(rows * round + 2, l);
    const at = (r: number, k: number) => part.start + r * round + (k % round);
    for (let r = 0; r + 1 < rows; r++) for (let k = 0; k < round; k++) this.index.push(at(r, k), at(r, k + 1), at(r + 1, k), at(r, k + 1), at(r + 1, k + 1), at(r + 1, k));
    const end = part.start + rows * round;
    for (let k = 0; k < round; k++) this.index.push(end, at(0, k + 1), at(0, k), end + 1, at(rows - 1, k), at(rows - 1, k + 1));
    const [folds, e] = [o.folds ?? 0, 2 / (o.square ?? 2)];
    const shape = new Float32Array(rows * round * 2);
    for (let r = 0; r < rows; r++) for (let k = 0; k < round; k++) {
      const t = (k / round) * Math.PI * 2;
      const [cos, sin] = [Math.cos(t), Math.sin(t)];
      // Creases run round a limb and slant.
      const fold = 1 + folds * (Math.sin(r * 1.9 + 2.2 * Math.sin(t + r * 0.35)) * 0.6 + Math.sin(r * 0.8 - t * 2) * 0.4);
      const i = (r * round + k) * 2;
      shape[i] = Math.sign(cos) * Math.abs(cos) ** e * fold;
      shape[i + 1] = Math.sign(sin) * Math.abs(sin) ** e * fold;
    }
    const skin: Skin = { ...part, rows, round, steps, shape, ...(o.creases ? { creases: o.creases } : {}) };
    if (o.creases) this.creased.push(skin);
    return skin;
  }
  solid(l: Look, g: THREE.BufferGeometry): Part & { pos: ArrayLike<number>; nrm: ArrayLike<number> } {
    const p = g.getAttribute("position");
    const part = this.take(p.count, l, g.getAttribute("color")?.array);
    if (g.index) for (let i = 0; i < g.index.count; i++) this.index.push(part.start + g.index.getX(i));
    else for (let i = 0; i < p.count; i++) this.index.push(part.start + i);
    return { ...part, pos: p.array, nrm: g.getAttribute("normal").array };
  }
  done(material: THREE.Material): THREE.Mesh {
    const g = new THREE.BufferGeometry();
    this.pos = new Float32Array(this.total * 3);
    this.nrm = new Float32Array(this.total * 3);
    const [color, finish] = [new Float32Array(this.total * 3), new Float32Array(this.total * 3)];
    for (const { color: c, own, finish: f, part } of this.look) for (let i = part.start; i < part.start + part.count; i++) {
      const [k, to] = [(i - part.start) * 3, i * 3];
      color[to] = own ? own[k]! : c.r;
      color[to + 1] = own ? own[k + 1]! : c.g;
      color[to + 2] = own ? own[k + 2]! : c.b;
      for (let n = 0; n < 3; n++) finish[to + n] = f[n]!;
    }
    g.setAttribute("position", new THREE.BufferAttribute(this.pos, 3));
    g.setAttribute("normal", new THREE.BufferAttribute(this.nrm, 3));
    g.setAttribute("color", new THREE.BufferAttribute(color, 3));
    g.setAttribute("finish", new THREE.BufferAttribute(finish, 3));
    g.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(this.total * 3), 3));
    g.setAttribute("drape", new THREE.BufferAttribute(new Float32Array(this.total * 4), 4));
    g.setIndex(this.index);
    this.mesh = new THREE.Mesh(g, material);
    this.mesh.castShadow = this.mesh.receiveShadow = true;
    return this.mesh;
  }
  /** Works out where creases lie, once: they stay with the cloth when a limb moves. */
  crease() {
    const drape = this.mesh.geometry.getAttribute("drape") as THREE.BufferAttribute;
    this.creased.forEach((s, n) => {
      const middle = (r: number) => {
        const sum = v3();
        for (let k = 0; k < s.round; k++) sum.add(v3().fromArray(this.pos, (s.start + r * s.round + k) * 3));
        return sum.divideScalar(s.round);
      };
      let [along, last] = [0, middle(0)];
      for (let r = 0; r < s.rows; r++) {
        const here = middle(r);
        along += here.distanceTo(last);
        last = here;
        // No two garments crease alike.
        for (let k = 0; k < s.round; k++) {
          const a = (k / s.round) * Math.PI * 2;
          drape.setXYZW(s.start + r * s.round + k, along + n * 0.73, Math.cos(a), Math.sin(a), s.creases!(r / (s.rows - 1)));
        }
      }
    });
    drape.needsUpdate = true;
  }
  /** Dips one side of a skin, the one that faces `way`: the rubber on a glove's palm and fingertips. */
  dip(s: Skin, way: V3, l: Look, from: number, all: number) {
    const [color, finish] = ["color", "finish"].map((name) => this.mesh.geometry.getAttribute(name) as THREE.BufferAttribute) as [THREE.BufferAttribute, THREE.BufferAttribute];
    const c = new THREE.Color(l.color);
    for (let i = 0; i < s.count; i++) {
      const o = s.start + i;
      const along = i < s.rows * s.round ? Math.floor(i / s.round) / (s.rows - 1) : i - s.rows * s.round;
      const facing = this.nrm[o * 3]! * way.x + this.nrm[o * 3 + 1]! * way.y + this.nrm[o * 3 + 2]! * way.z;
      if (along < from || (facing < -0.12 && along < all)) continue;
      color.setXYZ(o, c.r, c.g, c.b);
      finish.setXYZ(o, l.metal ?? 0, l.rough, l.coat ?? 0);
    }
    color.needsUpdate = finish.needsUpdate = true;
  }
  /** Works out where splashes lie, once, from the pose the figure stands in. */
  dirty() {
    const wear = this.mesh.geometry.getAttribute("wear") as THREE.BufferAttribute;
    for (const { mud, part } of this.look) for (let i = part.start; i < part.start + part.count; i++) wear.setXYZ(i, mud?.(this.pos[i * 3 + 1]!) ?? 0, 0.12, 0);
    wear.needsUpdate = true;
  }
  put(s: Part & { pos: ArrayLike<number>; nrm: ArrayLike<number> }, m: THREE.Matrix4) {
    const e = m.elements;
    for (let i = 0; i < s.count; i++) {
      const x = s.pos[i * 3]!;
      const y = s.pos[i * 3 + 1]!;
      const z = s.pos[i * 3 + 2]!;
      const a = s.nrm[i * 3]!;
      const b = s.nrm[i * 3 + 1]!;
      const c = s.nrm[i * 3 + 2]!;
      const o = (s.start + i) * 3;
      for (let k = 0; k < 3; k++) {
        this.pos[o + k] = e[k]! * x + e[4 + k]! * y + e[8 + k]! * z + e[12 + k]!;
        this.nrm[o + k] = e[k]! * a + e[4 + k]! * b + e[8 + k]! * c;
      }
    }
  }
  stretch(s: Skin, ovals: readonly Oval[]) {
    const { pos, nrm } = this;
    const last = ovals.length - 1;
    const curve = (k: 0 | 1 | 2, axis: "x" | "y" | "z", i: number, f: number) => {
      const b = ovals[i]![k][axis];
      const c = ovals[Math.min(last, i + 1)]![k][axis];
      const a = i ? ovals[i - 1]![k][axis] : 2 * b - c;
      const d = i + 2 <= last ? ovals[i + 2]![k][axis] : 2 * c - b;
      return 0.5 * (2 * b + (c - a) * f + (2 * a - 5 * b + 4 * c - d) * f * f + (3 * b - a - 3 * c + d) * f * f * f);
    };
    const axes = ["x", "y", "z"] as const;
    // Points run round so that the skin faces out whichever way its half-axes are given.
    const way = ovals.slice(1).reduce((sum, b, i) => sum + ovals[i]![1].clone().cross(ovals[i]![2]).normalize().dot(b[0].clone().sub(ovals[i]![0])), 0);
    const hand = way < 0 ? -1 : 1;
    const c = [0, 0, 0];
    const u = [0, 0, 0];
    const w = [0, 0, 0];
    for (let r = 0; r < s.rows; r++) {
      const i = Math.min(last - 1, Math.floor(r / s.steps));
      const f = r / s.steps - i;
      axes.forEach((axis, q) => {
        c[q] = curve(0, axis, i, f);
        u[q] = curve(1, axis, i, f);
        w[q] = curve(2, axis, i, f);
      });
      for (let k = 0; k < s.round; k++) {
        const p = s.shape[(r * s.round + k) * 2]!;
        const q = s.shape[(r * s.round + k) * 2 + 1]! * hand;
        const o = (s.start + r * s.round + k) * 3;
        for (let a = 0; a < 3; a++) pos[o + a] = c[a]! + u[a]! * p + w[a]! * q;
      }
    }
    const at = (r: number, k: number) => (s.start + r * s.round + ((k + s.round) % s.round)) * 3;
    for (let r = 0; r < s.rows; r++) for (let k = 0; k < s.round; k++) {
      const a = at(r, k - 1);
      const b = at(r, k + 1);
      const d = at(Math.max(0, r - 1), k);
      const e = at(Math.min(s.rows - 1, r + 1), k);
      const ux = pos[b]! - pos[a]!;
      const uy = pos[b + 1]! - pos[a + 1]!;
      const uz = pos[b + 2]! - pos[a + 2]!;
      const wx = pos[e]! - pos[d]!;
      const wy = pos[e + 1]! - pos[d + 1]!;
      const wz = pos[e + 2]! - pos[d + 2]!;
      const x = uy * wz - uz * wy;
      const y = uz * wx - ux * wz;
      const z = ux * wy - uy * wx;
      const l = Math.hypot(x, y, z) || 1;
      const o = at(r, k);
      nrm[o] = x / l;
      nrm[o + 1] = y / l;
      nrm[o + 2] = z / l;
    }
    for (const [e, i, j] of [[0, 0, 1], [1, last, last - 1]] as const) {
      const o = (s.start + s.rows * s.round + e) * 3;
      const [p, q] = [ovals[i]![0], ovals[j]![0]];
      const l = p.distanceTo(q) || 1;
      pos.set([p.x, p.y, p.z], o);
      nrm.set([(p.x - q.x) / l, (p.y - q.y) / l, (p.z - q.z) / l], o);
    }
  }
  /** A point `lift` metres off a skin at row `row`, `x` from its middle along `side`, in front or behind. */
  on(s: Skin, row: number, side: V3, x: number, back: boolean, lift: number) {
    const r = Math.min(s.rows - 1.001, Math.max(0, row * (s.rows - 1)));
    const [i, f] = [Math.floor(r), r % 1];
    const read = (from: Float32Array, k: number) => {
      const [a, b] = [(s.start + i * s.round + (k % s.round)) * 3, (s.start + (i + 1) * s.round + (k % s.round)) * 3];
      return v3(from[a]!, from[a + 1]!, from[a + 2]!).lerp(v3(from[b]!, from[b + 1]!, from[b + 2]!), f);
    };
    const ring = Array.from({ length: s.round }, (_, k) => read(this.pos, k));
    const middle = ring.reduce((sum, p) => sum.add(p), v3()).divideScalar(s.round);
    const top = v3();
    for (let k = 0; k < s.round; k++) top.add(v3().fromArray(this.pos, (s.start + (i + 1) * s.round + k) * 3)).sub(v3().fromArray(this.pos, (s.start + i * s.round + k) * 3));
    const across = ring.map((p) => p.clone().sub(middle).dot(side) - x);
    const ahead = side.clone().cross(top).normalize();
    let best = { p: ring[0]!, n: v3(0, 0, 1), way: side.clone(), z: -Infinity };
    for (let k = 0; k < s.round; k++) {
      const [a, b] = [across[k]!, across[(k + 1) % s.round]!];
      if (a > 0 === b > 0) continue;
      const u = a / (a - b);
      const p = ring[k]!.clone().lerp(ring[(k + 1) % s.round]!, u);
      const z = p.clone().sub(middle).dot(ahead) * (back ? -1 : 1);
      if (z < best.z) continue;
      const n = read(this.nrm, k).lerp(read(this.nrm, k + 1), u).normalize();
      const way = ring[(k + 1) % s.round]!.clone().sub(ring[k]!).normalize();
      best = { p, n, way: way.multiplyScalar(Math.sign(way.dot(side)) || 1), z };
    }
    return { at: best.p.addScaledVector(best.n, lift), normal: best.n, way: best.way };
  }
  /** Lays `band` round another skin between two shares of its length, `lift` metres off it. */
  wrap(band: Skin, s: Skin, from: number, to: number, lift: number) {
    for (let q = 0; q < band.rows; q++) {
      const r = Math.min(s.rows - 1.001, (from + ((to - from) * q) / (band.rows - 1)) * (s.rows - 1));
      const [i, f] = [Math.floor(r), r % 1];
      for (let k = 0; k < s.round; k++) {
        const [a, b, o] = [(s.start + i * s.round + k) * 3, (s.start + (i + 1) * s.round + k) * 3, (band.start + q * s.round + k) * 3];
        for (let c = 0; c < 3; c++) {
          const n = this.nrm[a + c]! * (1 - f) + this.nrm[b + c]! * f;
          this.nrm[o + c] = n;
          this.pos[o + c] = this.pos[a + c]! * (1 - f) + this.pos[b + c]! * f + n * lift;
        }
      }
    }
    // Its two ends close inside the skin.
    for (const [e, q] of [[0, 0], [1, band.rows - 1]] as const) {
      const o = (band.start + band.rows * band.round + e) * 3;
      for (let c = 0; c < 3; c++) {
        let sum = 0;
        for (let k = 0; k < s.round; k++) sum += this.pos[(band.start + q * s.round + k) * 3 + c]!;
        this.pos[o + c] = sum / s.round;
      }
    }
  }
  finish() {
    const g = this.mesh.geometry;
    g.getAttribute("position").needsUpdate = true;
    g.getAttribute("normal").needsUpdate = true;
    g.computeBoundingSphere();
    g.computeBoundingBox();
  }
}

/* ---------- Skeleton ---------- */

/** The middle joint of a two-bone limb from `a` to `b`, bent towards `pole`. Pulls `b` in if it is out of reach. */
function hinge(a: V3, b: V3, first: number, second: number, pole: V3) {
  const line = b.clone().sub(a);
  const far = Math.min(line.length(), (first + second) * 0.998);
  line.normalize();
  const end = a.clone().addScaledVector(line, far);
  const along = (first * first - second * second + far * far) / (2 * far);
  const out = pole.clone().addScaledVector(line, -pole.dot(line)).normalize();
  const joint = a.clone().addScaledVector(line, along).addScaledVector(out, Math.sqrt(Math.max(0, first * first - along * along)));
  return { joint, end, axis: out.clone().cross(line).normalize() };
}
/** Stations along a limb: bone 0 or 1, share of the bone, half-width across the hinge, half-depth, and shift to the back. */
type Station = readonly [bone: 0 | 1, share: number, across: number, through: number, shift?: number];
function limb(a: V3, joint: V3, end: V3, axis: V3, stations: readonly Station[]): Oval[] {
  const [d0, d1] = [joint.clone().sub(a).normalize(), end.clone().sub(joint).normalize()];
  const half = Math.acos(Math.min(1, Math.max(-1, d0.dot(d1)))) / 2;
  return stations.map(([bone, share, across, through, shift = 0]) => {
    const [p, q] = bone ? [joint, end] : [a, joint];
    const gap = p.distanceTo(q) * (bone ? share : 1 - share);
    // Sections near the joint lean towards its bisector, and are longer across it.
    const near = Math.max(0, 1 - Math.abs(gap) / 0.12);
    const dir = (bone ? d1 : d0).clone().lerp(d0.clone().add(d1).normalize(), near).normalize();
    const w = axis.clone().cross(dir).normalize();
    return [p.clone().lerp(q, share).addScaledVector(w, shift), axis.clone().multiplyScalar(across), w.multiplyScalar(through * (1 + near * Math.min(0.35, 1 / Math.cos(Math.min(1, half)) - 1)))] as const;
  });
}
const vec = (t: Three) => v3(t[0], t[1], t[2]);

/** Six who turn up in the scenes: how they look, what they wear under the vest, and how tall they are, m. */
const WHO = [
  { skin: "#a8714c", hair: "#1d1612", beard: 0.35, tall: 1.78 },
  { woman: true, skin: "#c98f6b", hair: "#4a2f1e", shirt: "#5a3b38", trousers: "#3b4452", tall: 1.66 },
  { skin: "#6f4630", hair: "#120d0b", beard: 0.8, shirt: "#59616a", trousers: "#51483a", tall: 1.84 },
  { skin: "#d0a07e", hair: "#6b4a2c", beard: 0.95, shirt: "#2f3a33", trousers: "#3f4650", gloves: "#b9a37a", grip: "#4d3a26", tall: 1.75 },
  { woman: true, skin: "#7d5038", hair: "#17110e", shirt: "#3c4a5c", trousers: "#4a4238", tall: 1.63 },
  { skin: "#c08a63", hair: "#85817b", beard: 0.5, shirt: "#465062", trousers: "#2f3743", tall: 1.72 },
] as const satisfies readonly Partial<StandingOptions>[];

export interface StandingOptions {
  /** One of the six. Anything given besides goes before what they bring. */
  who?: 0 | 1 | 2 | 3 | 4 | 5;
  /** Standing height, m. Only for those whose hands are free, since everything about them goes with it. */
  tall?: number;
  /** Someone passing by: no hat, glasses, gloves or bands, and `vest` is the color of their jacket. */
  street?: boolean;
  pose?: PoseName | Partial<StandingPose>;
  vest?: string;
  helmet?: string;
  shirt?: string;
  trousers?: string;
  skin?: string;
  woman?: boolean;
  hair?: string;
  /** 0 shaven, 1 a short beard. */
  beard?: number;
  /** Knit back of the gloves, and the rubber their palms are dipped in. */
  gloves?: string;
  grip?: string;
  /** Knee-high rubber boots for standing in concrete, in place of leather ones. */
  rubberBoots?: boolean;
  /** What they carry: a radio remote on a strap, or an aluminium straightedge 3 m long. */
  tool?: "remote" | "screed";
  detail?: "full" | "light";
  /** The head in full on a light body, for someone seen through a windshield. */
  face?: boolean;
}
export interface Standing {
  group: THREE.Group;
  set(pose: Partial<StandingPose>): void;
}

export function makeStanding(given: StandingOptions = {}): Standing {
  const o: StandingOptions = given.who === undefined ? given : { ...WHO[given.who], ...given };
  const group = new THREE.Group();
  group.scale.setScalar((o.tall ?? BODY.height) / BODY.height);
  const d = o.detail === "light" ? LIGHT : FULL;
  const near = o.face ? FULL : d;
  const fig = new Figure();
  const [round, steps] = d.fine ? [18, 4] : [7, 1];
  const splash = (y: number) => Math.max(0, 0.62 - y * 1.1);
  const shirt: Look = { color: o.shirt ?? "#33424f", rough: 0.92 };
  const denim: Look = { color: o.trousers ?? "#3a4657", rough: 0.95, mud: splash };
  const vest: Look = { color: o.vest ?? "#e8f03a", rough: 0.78 };
  const band: Look = { color: "#d6dadc", rough: 0.34, metal: 0.35 };
  const flesh: Look = { color: o.skin ?? "#a8714c", rough: 0.6 };
  const glove: Look = o.street ? flesh : { color: o.gloves ?? "#9b9d98", rough: 0.95, mud: () => 0.3 };
  const rubber: Look = { color: o.grip ?? "#23272b", rough: 0.6, coat: 0.12 };
  const boot: Look = o.rubberBoots ? { color: "#22241f", rough: 0.42, coat: 0.3, mud: () => 0.6 } : { color: "#5b3d27", rough: 0.7, mud: () => 0.55 };
  const sole: Look = { color: "#1c1a18", rough: 0.9, mud: () => 0.6 };
  const trim: Look = { color: "#1e1c1b", rough: 0.6 };

  /* Trunk. The vest's edges turn in at hem and neck, so a height on it lies between its second section and its last but one. */
  const onVest = (x: number) => (x * 6 + 1) / 8;
  const pelvis = fig.skin(denim, 5, round + 4, steps, { square: 2.3, folds: 0.008, creases: bunch(0.35, 0.35, 5) });
  const trunk = fig.skin(shirt, 7, round + 6, steps, { square: 2.3, folds: 0.006 });
  const jacket = fig.skin(vest, 9, round + 6, steps, { square: 2.35, folds: 0.012, creases: (x) => 1.6 + bunch(onVest(0.42), 0.17, 3)(x) });
  const belt = fig.skin(trim, 2, round + 4, 1, { square: 2.3 });
  const waistBands = (o.street ? [] : [0, 1]).map(() => fig.skin(band, 3, round + 6, 1));
  const braces = (o.street ? [] : [1, -1]).map(() => fig.skin(band, 11, 6, d.fine ? 3 : 1));
  const zip = d.fine ? fig.skin(trim, 12, 6, 2) : undefined;
  /* Limbs. */
  const sleeves = [0, 1].map(() => fig.skin(shirt, 8, round, steps, { folds: 0.028, creases: (x) => 1.5 + bunch(0.57, 0.15, 6)(x) + bunch(0.16, 0.12, 3)(x) + bunch(0.95, 0.1, 3)(x) }));
  const legs = [0, 1].map(() => fig.skin(denim, 9, round + 2, steps, { folds: 0.022, creases: (x) => 1.2 + bunch(0.08, 0.12, 5)(x) + bunch(0.56, 0.12, 6)(x) + bunch(0.97, 0.13, 8)(x) }));
  const palms = [0, 1].map(() => fig.skin(glove, d.fine ? 8 : 5, d.fine ? 16 : 6, d.fine ? 3 : 1, { square: 2.4 }));
  const digits = d.fine ? [0, 1].map(() => Array.from({ length: 5 }, () => fig.skin(glove, 6, 10, 2))) : [];
  const shafts = [0, 1].map(() => fig.skin(boot, 4, d.fine ? 16 : 7, d.fine ? 3 : 1, { folds: 0.012 }));
  const uppers = [0, 1].map(() => fig.skin(boot, 7, d.fine ? 16 : 7, d.fine ? 3 : 1));
  const soles = [0, 1].map(() => fig.skin(sole, 5, d.fine ? 16 : 6, d.fine ? 2 : 1, { square: 3.4 }));
  const neck = fig.skin(flesh, 4, near.fine ? 18 : 7, near.fine ? 3 : 1);
  const collar = fig.skin(shirt, 3, near.fine ? 18 : 7, near.fine ? 2 : 1);
  const skull = head(fig, near, flesh, { color: o.helmet ?? "#f3f1ea", rough: 0.34, coat: 0.6 }, o);
  group.add(fig.done(clothing()));

  /* Tools. */
  const carried = new THREE.Group();
  const strap = o.tool === "remote" ? sling(group, 11, d) : undefined;
  if (o.tool === "remote") carried.add(remote(d));
  if (o.tool === "screed") carried.add(straightedge(d));
  if (o.tool) group.add(carried);

  const named = typeof o.pose === "string" ? POSES[o.pose] : undefined;
  const pose: StandingPose = { ...(named ?? EASE), ...(typeof o.pose === "object" ? o.pose : {}) };
  const m = new THREE.Matrix4();

  const set = (change: Partial<StandingPose>) => {
    Object.assign(pose, change);
    /* Spine: pelvis, then the back in two parts, then the chest. */
    const turnBy = (yaw: number, pitch: number) => new THREE.Quaternion().setFromEuler(new THREE.Euler(pitch, yaw, 0, "YXZ"));
    const qp = turnBy(pose.turn, pose.lean);
    const qm = turnBy(pose.turn + pose.twist * 0.4, pose.lean + pose.bend * 0.5);
    const qc = turnBy(pose.turn + pose.twist, pose.lean + pose.bend);
    const from = (p: V3, q: THREE.Quaternion, x: number, y: number, z: number) => v3(x, y, z).applyQuaternion(q).add(p);
    const root = vec(pose.hips);
    const waist = from(root, qp, 0, 0.13, 0.004);
    const ribs = from(waist, qm, 0, 0.15, 0.004);
    const chest = from(ribs, qc, 0, 0.14, 0.0);
    const ring = (p: V3, q: THREE.Quaternion, across: number, through: number, z = 0, y = 0): Oval => [from(p, q, 0, y, z), v3(across).applyQuaternion(q), v3(0, 0, through).applyQuaternion(q)];
    fig.stretch(pelvis, [ring(root, qp, 0.05, 0.075, -0.01, -0.115), ring(root, qp, 0.125, 0.108, -0.012, -0.075), ring(root, qp, 0.172, 0.125, -0.012, 0), ring(root, qp, 0.163, 0.118, -0.004, 0.07), ring(waist, qp, 0.151, 0.108, 0, 0)]);
    const line = [ring(root, qp, 0.158, 0.115, 0, 0.09), ring(waist, qm, 0.154, 0.112, 0.004, 0.02), ring(ribs, qm, 0.165, 0.117, 0.002, 0), ring(chest, qc, 0.179, 0.122, -0.002, -0.03), ring(chest, qc, 0.17, 0.112, -0.008, 0.055), ring(chest, qc, 0.13, 0.088, -0.014, 0.103), ring(chest, qc, 0.066, 0.064, -0.012, 0.15)];
    fig.stretch(trunk, line);
    const over = (a: Oval, x: number): Oval => [a[0], a[1].clone().multiplyScalar(1 + x / a[1].length()), a[2].clone().multiplyScalar(1 + x / a[2].length())];
    const outer = [over(ring(root, qp, 0.174, 0.13, -0.006, -0.035), 0.016), over(ring(root, qp, 0.165, 0.12, 0, 0.07), 0.016), over(line[2]!, 0.018), over(line[3]!, 0.015), over(line[4]!, 0.013), over(ring(chest, qc, 0.14, 0.09, -0.014, 0.097), 0.012), over(ring(chest, qc, 0.088, 0.085, -0.009, 0.14), 0.008)];
    fig.stretch(jacket, [over(ring(root, qp, 0.17, 0.126, -0.006, -0.026), 0.004), ...outer, over(ring(chest, qc, 0.077, 0.073, -0.009, 0.126), 0)]);
    fig.stretch(belt, [over(ring(root, qp, 0.163, 0.118, -0.002, 0.055), 0.006), over(ring(root, qp, 0.158, 0.114, 0, 0.092), 0.006)]);
    // Reflective bands lie on the vest: two round it and one over each shoulder.
    waistBands.forEach((b, i) => fig.wrap(b, jacket, onVest([0.17, 0.37][i]!), onVest([0.26, 0.46][i]!), 0.0025));
    const right = v3(1).applyQuaternion(qc);
    const lay = (list: [row: number, back: boolean][], x: number, half: number, thick: number, off = 0.003): Oval[] =>
      list.map(([row, back]) => {
        const { at, normal, way } = fig.on(jacket, onVest(row), right, x, back, off);
        return [at, way.multiplyScalar(half), normal.multiplyScalar(-thick)] as const;
      });
    braces.forEach((brace, i) => {
      const s = i ? -1 : 1;
      const up = [0.47, 0.58, 0.68, 0.78, 0.89];
      const front = lay(up.map((r) => [r, false]), s * 0.098, 0.024, 0.003);
      const back = lay(up.map((r) => [r, true]), s * 0.098, 0.024, 0.003);
      const over: Oval = [from(chest, qc, s * 0.096, 0.1445, -0.011), right.clone().addScaledVector(v3(0, 1, 0).applyQuaternion(qc), -0.42 * s).normalize().multiplyScalar(0.024), v3(0, -0.003, -0.001).applyQuaternion(qc)];
      fig.stretch(brace, [...front, over, ...back.reverse()]);
    });
    // The zip lies on the folds.
    if (zip) fig.stretch(zip, lay(Array.from({ length: 12 }, (_, i) => [0.01 + 0.08 * i, false]), 0, 0.006, 0.004, 0.005));

    /* Head: the neck takes a third of the look. */
    const nape = from(chest, qc, 0, 0.1, -0.012);
    const qn = turnBy(pose.turn + pose.twist + pose.look[1] * 0.4, pose.lean + pose.bend + pose.look[0] * 0.4 + 0.1);
    const qh = turnBy(pose.turn + pose.twist + pose.look[1], pose.lean + pose.bend + pose.look[0]);
    const top = from(nape, qn, 0, 0.125, 0.012);
    const thick = o.woman ? 0.95 : 1.09;
    fig.stretch(neck, [ring(nape, qc, 0.066, 0.066), ring(nape, qn, 0.056 * thick, 0.058 * thick, 0.006, 0.07), ring(top, qh, 0.054 * thick, 0.057 * thick, 0.002, 0), ring(top, qh, 0.047, 0.05, 0.004, 0.045)]);
    fig.stretch(collar, [ring(nape, qc, 0.09, 0.083, 0.003, 0.028), ring(nape, qc, 0.074, 0.073, 0.007, 0.062), ring(nape, qn, 0.071, 0.071, 0.008, 0.08)]);
    m.compose(from(top, qh, 0, 0.075, 0.022), qh, v3(1, 1, 1));
    for (const part of skull) fig.put(part, m);

    /* Arms. */
    [1, -1].forEach((s, i) => {
      const h = pose.hands[i]!;
      const f = vec(h.fingers).normalize();
      const n = vec(h.palm);
      n.addScaledVector(f, -n.dot(f)).normalize();
      const wide = f.clone().cross(n).multiplyScalar(s);
      // The palm lies on what it holds, with the wrist behind it.
      const wrist = vec(h.at).addScaledVector(n, -0.026).addScaledVector(f, -0.085);
      const socket = from(chest, qc, s * BODY.shoulder, 0.045, -0.014);
      const pole = v3(s * (0.25 + (h.out ?? 0.15)), -1, -0.55).applyQuaternion(turnBy(pose.turn + pose.twist, Math.min(0.9, (pose.lean + pose.bend) * 0.6)));
      const { joint, end, axis } = hinge(socket, wrist, BODY.upperArm, BODY.forearm, pole);
      const arm = limb(socket, joint, end, axis, [[0, 0.02, 0.064, 0.066], [0, 0.28, 0.061, 0.064], [0, 0.68, 0.052, 0.054], [1, 0, 0.05, 0.053], [1, 0.3, 0.05, 0.05], [1, 0.72, 0.04, 0.04], [1, 0.97, 0.037, 0.035]]);
      // The shoulder rounds over from the collar bone into the arm.
      const down = joint.clone().sub(socket).normalize();
      const along = v3(s, -0.22, 0).applyQuaternion(qc).normalize();
      const round = (p: V3, way: V3, k: number): Oval => {
        const q = new THREE.Quaternion().setFromUnitVectors(down, way.normalize());
        return [p, arm[0]![1].clone().applyQuaternion(q).multiplyScalar(k), arm[0]![2].clone().applyQuaternion(q).multiplyScalar(k)];
      };
      fig.stretch(sleeves[i]!, [round(from(chest, qc, s * 0.105, 0.045, -0.012), along.clone(), 0.7), round(socket.clone().addScaledVector(along, -0.016), along.clone().add(down), 0.9), ...arm.slice(1)]);

      const at = (along: number, side: number, up: number) => end.clone().addScaledVector(f, along).addScaledVector(wide, side).addScaledVector(n, up);
      const flat = (along: number, a: number, b: number, side = 0, up = 0): Oval => [at(along, side, up), wide.clone().multiplyScalar(a), n.clone().multiplyScalar(-b * s)];
      if (d.fine) {
        const back = joint.clone().sub(end).normalize();
        const level = wide.clone().addScaledVector(back, -wide.dot(back)).normalize();
        const cuff = (far: number, a: number, b: number): Oval => [end.clone().addScaledVector(back, far), level.clone().multiplyScalar(a), level.clone().cross(back).multiplyScalar(b)];
        const [c0, c1, w0] = [cuff(0.055, 0.031, 0.028), cuff(0.022, 0.0315, 0.027), flat(0.008, 0.032, 0.0225)];
        // Both ends of the wrist run round the same way.
        const same = (o: Oval): Oval => (o[2].dot(w0[2]) < 0 ? [o[0], o[1], o[2].clone().negate()] : o);
        fig.stretch(palms[i]!, [same(c0), same(c1), w0, flat(0.036, 0.0405, 0.0215), flat(0.066, 0.0455, 0.0185), flat(0.088, 0.0445, 0.0145), flat(0.1, 0.0405, 0.0098), flat(0.106, 0.034, 0.0045)]);
      } else fig.stretch(palms[i]!, [flat(-0.045, 0.04, 0.037), flat(0, 0.035, 0.027), flat(0.05, 0.046, 0.021), flat(0.1, 0.046, 0.02, 0, 0.012 * h.grip), flat(0.15 - 0.03 * h.grip, 0.04, 0.02, 0, 0.055 * h.grip)]);
      digits[i]?.forEach((skin, k) => {
        const thumb = k === 4;
        let p = thumb ? at(0.024, 0.029, 0.008) : at(0.076, 0.0335 - k * 0.0222, 0);
        // Fingers curl towards the palm; the thumb closes across it.
        const axisOf = thumb ? f.clone().multiplyScalar(0.75).addScaledVector(wide, 0.65).normalize() : f.clone().addScaledVector(wide, 0.05 - k * 0.035).normalize();
        const into = thumb ? n.clone().addScaledVector(wide, -0.55 * h.grip).normalize() : n;
        const bones = thumb ? [0.012, 0.031, 0.03, 0.025] : [0.022, 0.041, 0.027, 0.02].map((b, j) => (j ? b * [0.96, 1.05, 1, 0.82][k]! : b));
        const curl = thumb ? [0, 0.25, 0.45, 0.45] : [0, 0.95, 1.25, 0.75];
        const r = thumb ? 0.0132 : 0.0113;
        let a = thumb ? 0.2 : 0.04;
        const joints: Oval[] = [];
        const across = axisOf.clone().cross(into).normalize();
        const section = (rr: number, angle: number): Oval => [p.clone(), across.clone().multiplyScalar(rr), into.clone().multiplyScalar(Math.cos(angle)).addScaledVector(axisOf, -Math.sin(angle)).multiplyScalar(-rr)];
        joints.push(section(r * 1.05, a));
        bones.forEach((b, j) => {
          const next = a + curl[j]! * h.grip + (j ? 0.06 : 0);
          p = p.clone().addScaledVector(axisOf, b * Math.cos(next)).addScaledVector(into, b * Math.sin(next));
          a = next;
          joints.push(section(r * (1.02 - 0.055 * j), a));
        });
        p = p.clone().addScaledVector(axisOf, 0.006 * Math.cos(a)).addScaledVector(into, 0.006 * Math.sin(a));
        joints.push(section(r * 0.5, a));
        fig.stretch(skin, joints);
      });
    });

    /* Legs. */
    [1, -1].forEach((s, i) => {
      const foot = pose.feet[i]!;
      const q = turnBy(foot.yaw, foot.pitch);
      const flat = turnBy(foot.yaw, 0);
      const pivot = foot.pitch > 0 ? 0.13 : -0.08;
      const ground = from(vec(foot.at), flat, 0, 0, pivot);
      const heel = from(ground, q, 0, 0, -pivot);
      const ankle = from(heel, q, 0, BODY.ankle, 0);
      const socket = from(root, qp, s * BODY.hip, -0.02, 0);
      const pole = v3(s * 0.12, 0.15, 1).applyQuaternion(turnBy((pose.turn + foot.yaw) / 2, 0));
      const { joint, end, axis } = hinge(socket, ankle, BODY.thigh, BODY.shin, pole);
      axis.negate();
      const leg = limb(socket, joint, end, axis, [[0, 0.0, 0.086, 0.098], [0, 0.2, 0.086, 0.094], [0, 0.55, 0.075, 0.08], [0, 0.88, 0.064, 0.068], [1, 0.04, 0.063, 0.067], [1, 0.35, 0.065, 0.071, 0.006], ...(o.rubberBoots ? ([[1, 0.5, 0.055, 0.06], [1, 0.58, 0.045, 0.05]] as const) : ([[1, 0.7, 0.062, 0.067], [1, 0.95, 0.066, 0.075]] as const))]);
      const upper: Oval = [from(root, qp, s * 0.07, 0.045, -0.006), leg[0]![1].clone().multiplyScalar(0.86), leg[0]![2].clone().multiplyScalar(0.95)];
      fig.stretch(legs[i]!, [upper, ...leg]);
      const shaft = limb(socket, joint, end, axis, o.rubberBoots ? [[1, 0.3, 0.075, 0.084], [1, 0.55, 0.069, 0.077], [1, 0.85, 0.056, 0.064], [1, 1.04, 0.05, 0.062]] : [[1, 0.6, 0.049, 0.055], [1, 0.75, 0.05, 0.057], [1, 0.9, 0.048, 0.056], [1, 1.04, 0.046, 0.06]]);
      fig.stretch(shafts[i]!, shaft);
      // Sections of the boot from heel to toe, upright across the foot. With the heel up it bends at the ball: the toes lie on the
      // ground, and point down after that only as far as the foot has been lifted.
      const toes = flat.clone().slerp(q, foot.pitch > 0 ? Math.min(1, Math.asin(Math.min(1, Math.max(0, foot.at[1]) / 0.085)) / foot.pitch) : 1);
      const cut = (z: number, y: number, a: number, b: number): Oval => {
        const way = z > pivot ? toes : q;
        return [from(ground, way, 0, y, z - pivot), v3(a).applyQuaternion(way), v3(0, b, 0).applyQuaternion(way)];
      };
      fig.stretch(uppers[i]!, [cut(-0.078, 0.052, 0.018, 0.022), cut(-0.062, 0.062, 0.036, 0.04), cut(-0.01, 0.075, 0.042, 0.053), cut(0.05, 0.068, 0.043, 0.047), cut(0.115, 0.05, 0.049, 0.033), cut(0.17, 0.044, 0.045, 0.028), cut(0.205, 0.038, 0.022, 0.016)]);
      fig.stretch(soles[i]!, [cut(-0.084, 0.014, 0.024, 0.014), cut(-0.05, 0.014, 0.041, 0.0145), cut(0.03, 0.016, 0.037, 0.013), cut(0.12, 0.013, 0.052, 0.0125), cut(0.208, 0.016, 0.024, 0.012)]);
    });

    /* What they carry. */
    if (o.tool === "remote") {
      const middle = from(waist, qm, 0, -0.085, 0.285);
      carried.position.copy(middle);
      carried.quaternion.copy(turnBy(pose.turn + pose.twist * 0.6, -0.12));
      // The strap runs from the box over both shoulders and round the neck.
      const lug = (s: number) => v3(s * 0.176, 0.03, -0.02).applyQuaternion(carried.quaternion).add(middle);
      const side = (s: number) => [lug(s), from(chest, qc, s * 0.115, 0.02, 0.15), from(chest, qc, s * 0.1, 0.108, 0.092), from(chest, qc, s * 0.088, 0.158, 0.0), from(chest, qc, s * 0.06, 0.166, -0.066)];
      strap!([...side(1), from(chest, qc, 0, 0.163, -0.09), ...side(-1).reverse()], qc);
    }
    if (o.tool === "screed") {
      const [a, b] = [vec(pose.hands[0].at), vec(pose.hands[1].at)];
      carried.position.copy(a.clone().add(b).multiplyScalar(0.5)).add(v3(0, -0.05, 0));
      carried.quaternion.setFromUnitVectors(v3(1), a.sub(b).normalize());
    }
    fig.finish();
  };
  set({});
  fig.crease();
  fig.dirty();
  // Palms are dipped up to the wrist, fingers all round at their tips.
  if (!o.street) pose.hands.forEach((h, i) => {
    const n = vec(h.palm).normalize();
    fig.dip(palms[i]!, n, rubber, d.fine ? 0.34 : 0.3, 2);
    digits[i]?.forEach((s) => fig.dip(s, n, rubber, 0, 0.72));
  });
  return { group, set };
}
type Solid = Part & { pos: ArrayLike<number>; nrm: ArrayLike<number> };

/** Hats and glasses made so far, by who wears them and how fine. A figure takes copies of their points. */
const worn = new Map<string, ReturnType<typeof gear>>();

/** A head in its hard hat, glasses on. Its origin is between the ears. */
function head(fig: Figure, d: Detail, flesh: Look, hat: Look, o: StandingOptions): Solid[] {
  const look = { skin: flesh.color, ...(o.woman ? { woman: true } : {}), ...(o.hair ? { hair: o.hair } : {}), beard: o.woman ? 0 : (o.beard ?? 0.35), ...(o.street ? { bare: true } : {}) };
  const face = sculptFace(look, d.fine).map((g) => fig.solid(flesh, g));
  if (o.street) return face;
  const key = `${!!o.woman} ${d.fine}`;
  const things = worn.get(key) ?? gear(d, !!o.woman);
  worn.set(key, things);
  return [...face, ...things.map(([l, g]) => fig.solid(l === "hat" ? hat : l, g))];
}

/** Hard hat, glasses and what holds them. */
function gear(d: Detail, woman: boolean): ["hat" | Look, THREE.BufferGeometry][] {
  const out: ["hat" | Look, THREE.BufferGeometry][] = [];
  const add = (l: "hat" | Look, g: THREE.BufferGeometry, m: THREE.Matrix4) => out.push([l, g.applyMatrix4(m)]);
  const put = (x: number, y: number, z: number, o: { rx?: number; ry?: number; sx?: number; sy?: number; sz?: number } = {}) =>
    new THREE.Matrix4().compose(v3(x, y, z), new THREE.Quaternion().setFromEuler(new THREE.Euler(o.rx ?? 0, o.ry ?? 0, 0)), v3(o.sx ?? 1, o.sy ?? 1, o.sz ?? 1));
  const glasses = safetyGlasses(d.fine, woman);
  out.push([{ color: "#15191c", rough: 0.12, coat: 1 }, glasses.lens]);
  if (d.fine) {
    for (const g of glasses.frame) out.push([{ color: "#1b1d1f", rough: 0.5 }, g]);
    // Suspension band under the shell.
    add({ color: "#26282a", rough: 0.8 }, new THREE.CylinderGeometry(0.0855, 0.0865, 0.02, 28, 1, true), put(0, 0.05, -0.002, { sz: 1.19 }));
  }
  const seg = d.fine ? 32 : 9;
  const shell = [[0, 0.084], [0.05, 0.074], [0.08, 0.048], [0.092, 0.02], [0.097, -0.006], [0.099, -0.0095], [0.114, -0.01], [0.114, -0.006], [0.102, 0], [0.098, 0.025], [0.085, 0.055], [0.06, 0.078], [0.03, 0.09], [0, 0.093]].map(([r, y]) => new THREE.Vector2(r, y));
  add("hat", new THREE.LatheGeometry(d.fine ? shell : shell.filter((_, i) => i > 5 && (i % 2 === 0 || i === 13)), seg), put(0, 0.056, 0, { rx: -0.06, sx: 0.98, sz: 1.16 }));
  // The peak grows out of the front half of the rim.
  const n = d.fine ? 20 : 5;
  const edge = (r: number, far: number) => Array.from({ length: n + 1 }, (_, i) => {
    const a = (i / n - 0.5) * 2.9;
    return new THREE.Vector2(Math.sin(a) * r, Math.cos(a) * r * 1.16 + far * Math.max(0, Math.cos(a)) ** 1.3);
  });
  add("hat", new THREE.ExtrudeGeometry(new THREE.Shape([...edge(0.111, 0.045), ...edge(0.1, 0).reverse()]), { depth: 0.004, bevelEnabled: false }).rotateX(Math.PI / 2), put(0, 0.052, 0, { rx: 0.02 }));
  if (d.fine) for (const x of [-0.03, 0, 0.03]) add("hat", new THREE.TorusGeometry(0.0975, 0.0045, 6, 24, Math.PI).rotateY(Math.PI / 2), put(x, 0.055, 0, { sz: 1.13, sy: 0.93 }));
  return out;
}

/** The strap of the remote: a flat band redrawn through the points it is given. */
function sling(parent: THREE.Object3D, sections: number, d: Detail) {
  const fig = new Figure();
  const s = fig.skin({ color: "#1d1e20", rough: 0.85 }, sections, 6, d.fine ? 4 : 1);
  parent.add(fig.done(enamel("concrete")));
  return (points: V3[], chest: THREE.Quaternion) => {
    fig.stretch(s, points.map((p, k) => {
      const along = points[Math.min(points.length - 1, k + 1)]!.clone().sub(points[Math.max(0, k - 1)]!).normalize();
      // Flat against the chest in front and against the neck behind.
      const out = [v3(0, 0.3, -1), v3(0, 0.8, -0.7), v3(0, 1, 0.1), v3(0, 0.6, 1), v3(0, 0.3, 1), v3(0, 0.3, 1)][Math.abs(k - 5)]!.applyQuaternion(chest);
      out.addScaledVector(along, -out.dot(along)).normalize();
      return [p, along.clone().cross(out).multiplyScalar(0.019), out.multiplyScalar(-0.0025)] as const;
    }));
    fig.finish();
  };
}

/** A boom operator's radio remote: a moulded box with two paddle levers under a guard bar, switches and a stop button. */
function remote(d: Detail): THREE.Group {
  const g = new THREE.Group();
  const [yellow, dark] = [mats.yellow(), paint("#1d1f21", { rough: 0.6, coat: 0.1 })];
  box(g, dark, 0.332, 0.075, 0.165, 0, -0.012, 0, { r: d.fine ? 0.02 : 0, seg: 3 });
  box(g, yellow, 0.322, 0.035, 0.158, 0, 0.032, 0, { r: d.fine ? 0.015 : 0, seg: 3 });
  for (const s of [1, -1]) {
    cyl(g, dark, 0.026, 0.014, s * 0.075, 0.055, 0.0, { seg: d.seg(20), r2: 0.018 });
    cyl(g, dark, 0.006, 0.05, s * 0.075, 0.082, 0.0, { seg: d.seg(8) });
    cyl(g, dark, 0.012, 0.022, s * 0.075, 0.112, 0.0, { seg: d.seg(14), r2: 0.014 });
  }
  if (d.fine) {
    tube(g, mats.black(), [v3(0.153, 0.03, 0.07), v3(0.158, 0.085, 0.085), v3(0.128, 0.095, 0.092), v3(-0.128, 0.095, 0.092), v3(-0.158, 0.085, 0.085), v3(-0.153, 0.03, 0.07)], 0.0075, { seg: 30, radial: 8 });
    cyl(g, yellow, 0.02, 0.008, 0, 0.053, 0.03, { seg: 20 });
    cyl(g, paint("#b3201a"), 0.017, 0.02, 0, 0.064, 0.03, { seg: 20 });
    for (const x of [-0.03, -0.01, 0.01, 0.03]) {
      cyl(g, mats.chrome(), 0.0045, 0.006, x, 0.052, -0.03, { seg: 8 });
      pipe(g, mats.chrome(), d, [v3(x, 0.052, -0.03), v3(x, 0.066, -0.026)], 0.002, 0, 6);
    }
    box(g, mats.glass(), 0.06, 0.003, 0.022, 0, 0.0505, 0.0, { r: 0 });
    for (const s of [1, -1]) box(node(g, s * 0.171, 0.02, -0.02), mats.chrome(), 0.012, 0.022, 0.026, 0, 0, 0, { r: 0 });
    cyl(g, dark, 0.005, 0.11, -0.12, 0.0, 0.09, { axis: "x", seg: 8 });
  }
  return weld(d, g, { mudTop: 0, mudBottom: -1, mud: 0, dust: 0.3 });
}
/** A straightedge of aluminium box, 3 m long, with capped ends. Its origin is on its top edge's middle, less its height. */
function straightedge(d: Detail): THREE.Group {
  const g = new THREE.Group();
  const metal = paint("#b9bdbf", { rough: 0.42, metal: 0.8, coat: 0 });
  box(g, metal, 3.0, 0.1, 0.045, 0, 0, 0, { r: d.fine ? 0.004 : 0 });
  for (const s of [1, -1]) box(g, mats.black(), 0.012, 0.102, 0.047, s * 1.503, 0, 0, { r: 0 });
  return weld(d, g, { mudTop: 0.06, mudBottom: -0.06, mud: 0.7, dust: 0.4 }, undefined, "concrete");
}

/* ---------- For the studio ---------- */

/** `option` is one pose, nothing for all of them in a row, `six` for the six people, or `street` for them off the site. */
export function exhibit(option: string) {
  const group = new THREE.Group();
  const detail = option.includes("light") ? ("light" as const) : ("full" as const);
  const names = (["ease", "remote", "hose", "screed", "walk"] as const).filter((n) => option.includes(n));
  if (option.includes("six") || option.includes("street")) {
    WHO.forEach((_, i) => {
      const who = makeStanding({ who: i as StandingOptions["who"], pose: "ease", detail, ...(option.includes("street") ? { street: true, vest: "#46505c" } : {}) });
      who.group.position.x = (i - 2.5) * 0.75;
      group.add(who.group);
    });
    return { object: group, reach: 3 };
  }
  const cast = (names.length ? names : (["remote", "hose", "screed", "walk"] as const)).map((name, i, all) => {
    const tool = name === "remote" || name === "screed" ? name : undefined;
    const colours = [{}, { vest: "#f2561d", helmet: "#e8b21d", rubberBoots: true, skin: "#7d4f33" }, { helmet: "#2f62a3", rubberBoots: true, skin: "#c08a63" }, { vest: "#f2561d", helmet: "#f3f1ea", trousers: "#5d5544" }][i % 4]!;
    const who = makeStanding({ pose: name, detail, ...colours, ...(tool ? { tool } : {}) });
    who.group.position.x = (i - (all.length - 1) / 2) * -2.3;
    group.add(who.group);
    if (name === "screed") box(group, paint("#77756f", { rough: 0.95, coat: 0 }), 3.1, SLAB, 1.7, who.group.position.x, SLAB / 2, 0.15, { r: 0.02 });
    if (name === "hose") {
      const hose = new THREE.Group();
      pipe(hose, mats.hose(), FULL, [v3(0, 2.6, 0.36), v3(0, 1.9, 0.38), v3(...HOSE), v3(0, 0.62, 0.41)], 0.079, 0.8, 20);
      hose.position.copy(who.group.position);
      group.add(hose);
    }
    return { who, name };
  });
  return {
    object: group,
    reach: 5,
    at(t: number) {
      for (const { who, name } of cast) {
        if (name === "walk") who.set(walking(t * 1.35));
        if (name === "screed") who.set(screeding(Math.sin(t * 4), (t * 0.25) % 1));
      }
    },
  };
}
