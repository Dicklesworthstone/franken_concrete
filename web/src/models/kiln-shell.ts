/**
 * What turns with the kiln: the welded shell with its pads, manhole, nose castings and seal drums, and the riding rings that
 * lie loose round it. Everything is drawn in the kiln frame of kiln-dims.ts.
 */
import * as THREE from "three";
import { node, rng, v3 } from "./kit";
import { STEPS, hot, hotShadow, opening, type Heat, type Hot } from "./kiln-heat";
import { isFar } from "./kiln-fuse";
import { CUT, KILN, PAD_R, RING_BORE, plateAt } from "./kiln-dims";
import { TAU, add, bar, bolt, box, cut, hoop, plain, revolve, settle, spoke, type RX } from "./kiln-parts";

const R = KILN.bore / 2;

const TURN = `
uniform float uShell[${STEPS}]; uniform float uScan;
// A heat camera's colours, from 200 to 420 °C.
vec3 scanned(float x) {
  float t = clamp(x / ${KILN.length.toFixed(1)}, 0.0, 1.0) * ${(STEPS - 1).toFixed(1)};
  int i = int(min(floor(t), ${(STEPS - 2).toFixed(1)}));
  float a = uShell[i], b = uShell[i + 1];
  if (a < 1.0 || b < 1.0) return vec3(0.02, 0.022, 0.03);
  float k = clamp((mix(a, b, smoothstep(0.0, 1.0, t - float(i))) - 200.0) / 220.0, 0.0, 1.0);
  vec3 c = mix(vec3(0.03, 0.02, 0.24), vec3(0.42, 0.02, 0.42), smoothstep(0.0, 0.35, k));
  c = mix(c, vec3(1.0, 0.16, 0.03), smoothstep(0.3, 0.62, k));
  return mix(c, vec3(1.0, 0.78, 0.2), smoothstep(0.6, 0.95, k));
}
float turnOf(vec3 p) { float a = atan(p.z, p.y) / 6.2831853; float b = fract(a); return fwidth(a) <= fwidth(b) + 1e-5 ? a : b; }`;
/** Aluminium heat paint, burnt brown over the sintering zone, rusting where it has gone, with dust drawn round by the turning. */
const SHELL_LOOK = `
float s = vR.x, t = turnOf(vR);
vec4 n1 = texture2D(uNoise, vec2(s * 0.09, t * 2.0)), n2 = texture2D(uNoise, vec2(s * 0.41 + 0.3, t * 6.0));
vec4 n3 = texture2D(uNoise, vec2(s * 1.9, t * 29.0)), run = texture2D(uNoise, vec2(s * 1.3, t));
float hottest = smoothstep(36.0, 49.0, s) * (1.0 - smoothstep(69.5, 72.0, s));
float burnt = smoothstep(0.42, 0.78, n1.r * 0.6 + n2.g * 0.3 + hottest * 0.42 - 0.04);
vec3 c = mix(vec3(0.27, 0.26, 0.245), vec3(0.1, 0.082, 0.07), burnt);
float rust = smoothstep(0.52, 0.74, n2.r * 0.5 + n1.g * 0.42 + run.a * 0.14 + hottest * 0.05);
c = mix(c, mix(vec3(0.125, 0.062, 0.036), vec3(0.2, 0.108, 0.064), n3.b), rust * 0.82);
c = mix(c, vec3(0.42, 0.37, 0.3), smoothstep(0.52, 0.86, run.r * 0.55 + n1.b * 0.4) * 0.34);
diffuseColor.rgb = c * (0.8 + 0.36 * n3.b);
rough = 0.62 + 0.3 * max(rust, burnt * 0.5); metal = 0.45 * (1.0 - rust) * (1.0 - burnt * 0.6);
high = 0.0012 * n3.b;
diffuseColor.rgb = mix(diffuseColor.rgb, vec3(0.02), uScan);
rough = mix(rough, 0.9, uScan); metal *= 1.0 - uScan;`;
/** Painted on after the light, so that the colours mean the same in sun and shade. */
const SHELL_GLOW = "scanned(vR.x) * uScan * (0.55 + 0.45 * max(0.0, dot(normalize(vNormal), normalize(vViewPosition))))";
const IRON_LOOK = `
float n = texture2D(uNoise, vR.yz * 0.4 + vR.x * 0.21).r * 0.6 + texture2D(uNoise, vec2(vR.x * 1.9, vR.y * 1.7 + vR.z)).b * 0.4;
diffuseColor.rgb = mix(vec3(0.1, 0.085, 0.075), vec3(0.2, 0.115, 0.07), smoothstep(0.35, 0.7, n)); rough = 0.72; metal = 0.4;`;

export interface TubeOptions {
  open: boolean;
  /** Start of the part that is built, metres from the feed end. */
  from: number;
  light: boolean;
}

function lengthwise(parent: THREE.Object3D, angle: number, facing: 1 | -1, x0: number) {
  // The sawn edge of the plate, course by course.
  const g = spoke(parent, angle);
  let x = 0;
  for (const [length, t] of KILN.courses) {
    const [a, b] = [Math.max(x, x0), x + length];
    x = b;
    if (b <= a) continue;
    const m = new THREE.PlaneGeometry(b - a, t).translate((a + b) / 2, R + t / 2, 0);
    if (facing < 0) m.rotateX(Math.PI).translate(0, 2 * R + t, 0);
    add(g, cut, m);
  }
}

/** The shell and all that is fixed to it. Turn the group about x and set the heat's `uSpin` to the same angle. */
export function makeTube(heat: Heat, o: TubeOptions): { turning: THREE.Group; still: THREE.Group } {
  const seg = 88;
  const window = o.open ? 0 : undefined;
  const plateOpt: Hot = { key: `shell${o.open ? " open" : ""}`, window, body: SHELL_LOOK, head: TURN, glow: SHELL_GLOW };
  const ironOpt: Hot = { key: `casting${o.open ? " open" : ""}`, window, body: IRON_LOOK };
  const skin = hot(new THREE.MeshStandardMaterial({ roughness: 0.7, metalness: 0.3 }), heat, plateOpt);
  const iron = hot(new THREE.MeshStandardMaterial({ roughness: 0.7, metalness: 0.3 }), heat, ironOpt);
  const g = new THREE.Group();
  const r = rng(41);

  // Plate courses with a weld bead at each joint; the thicker plate is bevelled down to the thinner.
  const line: RX[] = [];
  let x = 0;
  KILN.courses.forEach(([length, t], i) => {
    const [a, b] = [x, x + length];
    x = b;
    if (b <= o.from) return;
    if (o.light) {
      // Only the thick plates under the rings show from afar.
      const last = line.at(-1);
      if (!last) line.push([R + t, Math.max(a, o.from)]);
      else if (Math.abs(last[0] - R - t) > 0.03) line.push([last[0], a], [R + t, a]);
      if (i === KILN.courses.length - 1) line.push([R + t, b], [R, b]);
      return;
    }
    const next = KILN.courses[i + 1]?.[1] ?? t;
    const start = Math.max(a, o.from);
    if (!line.length) line.push([R + t, start]);
    const slope = Math.max(0, t - next) * 4;
    if (next < t) line.push([R + t, b - slope - 0.02], [R + next + 0.0005, b - 0.02]);
    else line.push([R + t, b - 0.02]);
    if (i < KILN.courses.length - 1) {
      const low = Math.min(t, next);
      if (!isFar()) line.push([R + low + 0.007, b - 0.008], [R + low + 0.007, b + 0.008]);
      const rise = Math.max(0, next - t) * 4;
      line.push([R + low, b + 0.02], [R + next, b + 0.021 + rise]);
    } else line.push([R + t, b], [R, b]);
    // One lengthwise seam a course, never in line with its neighbour's.
    const s = spoke(g, (i % 2 ? 0.9 : 3.6) + r() * 1.2, (start + b) / 2, R + t);
    box(s, skin, b - start - 0.3, 0.012, 0.03, 0, 0, 0, { r: 0 });
  });
  add(g, skin, revolve(line, seg));
  if (o.from > 0) add(g, cut, revolve([[R, o.from], [R + plateAt(o.from + 0.01), o.from]], seg));
  if (o.open) add(g, cut, revolve([[R + plateAt(CUT.from) - 0.001, CUT.from], [R, CUT.from]], seg));

  // Pads under each ring, with the blocks that keep it from walking along the shell.
  const { pads, padT, width } = KILN.ring;
  for (const at of KILN.rings) {
    if (at < o.from + 1) continue;
    if (o.light) {
      hoop(g, iron, PAD_R - padT, PAD_R, at - 0.56, at + 0.56, seg);
      continue;
    }
    for (let i = 0; i < pads; i++) {
      const a = (i * TAU) / pads;
      const w = (0.68 * TAU) / pads;
      hoop(g, iron, PAD_R - padT, PAD_R, at - 0.58, at + 0.58, 96, a, w);
      for (const e of [-1, 1]) {
        const s = spoke(g, a + w / 2, at + e * (width / 2 + 0.045), PAD_R);
        box(s, iron, 0.07, 0.13, 0.34, 0, 0.055, 0, { r: 0.008 });
        box(s, iron, 0.012, 0.09, 0.05, e * 0.09, 0.03, 0.08, { r: 0 }).rotation.y = Math.PI / 2;
        box(s, iron, 0.012, 0.09, 0.05, e * 0.09, 0.03, -0.08, { r: 0 }).rotation.y = Math.PI / 2;
      }
    }
  }

  // Manhole: a curved cover on a framed opening.
  if (!o.light && o.from < 24) {
    const m = spoke(g, 1.1, 24.6, R + 0.025);
    box(m, skin, 1.0, 0.05, 0.86, 0, 0.0, 0, { r: 0.02 });
    box(m, iron, 0.8, 0.05, 0.66, 0, 0.05, 0, { r: 0.02 });
    for (const [a, b] of [[-0.44, -0.3], [0, -0.38], [0.44, -0.3], [-0.44, 0.3], [0, 0.38], [0.44, 0.3]] as const) bolt(m, a, 0.03, b, "y", 0.026, 1, iron);
    for (const e of [-1, 1]) {
      bar(m, iron, v3(e * 0.2, 0.07, -0.1), v3(e * 0.2, 0.17, -0.1), 0.012, 6);
      bar(m, iron, v3(e * 0.2, 0.07, 0.1), v3(e * 0.2, 0.17, 0.1), 0.012, 6);
      bar(m, iron, v3(e * 0.2, 0.17, -0.1), v3(e * 0.2, 0.17, 0.1), 0.012, 6);
    }
  }

  // Outlet: cast nose segments bolted to the end of the shell, inside the drum that carries their cooling air.
  const L = KILN.length;
  const noses = o.light ? 0 : 30;
  for (let i = 0; i < noses; i++) {
    const a = (i * TAU) / noses;
    const w = TAU / noses - 0.0045;
    add(g, iron, revolve([[2.47, L - 0.34], [2.47, L + 0.02], [2.4, L + 0.09], [2.17, L + 0.09], [2.145, L + 0.06], [2.145, L + 0.006], [2.4, L + 0.006], [2.44, L - 0.34], [2.47, L - 0.34]], 90, a, w));
    bolt(spoke(g, a + w / 2, L - 0.2, 2.47), 0, 0, 0, "y", 0.026, 1, iron);
  }
  if (o.light) hoop(g, iron, 2.18, 2.47, L - 0.05, L + 0.09, seg);
  add(g, iron, revolve([[2.45, L - 1.5], [2.73, L - 1.36], [2.73, L - 0.02], [2.7, L - 0.02], [2.7, L - 1.34], [2.44, L - 1.47]], seg));

  // Inlet: the drum the graphite blocks run on, and the scoops that throw spilt meal back in.
  if (o.from === 0) {
    add(g, iron, revolve([[2.43, 0.0], [2.62, 0.02], [2.62, 0.86], [2.44, 0.98]], seg));
    if (!o.light)
      for (let i = 0; i < 12; i++) {
        const s = spoke(g, (i * TAU) / 12, 1.06, 2.6);
        box(s, iron, 0.2, 0.34, 0.02, 0, 0, 0, { r: 0 }).rotation.y = 0.5;
      }
  }
  const turning = settle(g, { mud: 0, dust: 0 });
  for (const c of turning.children) {
    const mesh = c as THREE.Mesh;
    if (o.open && mesh.material === skin) hotShadow(mesh, heat, plateOpt);
    if (o.open && mesh.material === iron) hotShadow(mesh, heat, ironOpt);
  }
  const s = new THREE.Group();
  if (o.open) {
    const w = opening(0);
    lengthwise(s, w.a0, 1, CUT.from);
    lengthwise(s, w.a1, -1, CUT.from);
  }
  return { turning, still: settle(s, { mud: 0, dust: 0 }) };
}

/** Lean of a ring's thrust face, so that ring and thrust roller are two cones with one apex on the kiln's axis. */
export const THRUST_LEAN = Math.atan(KILN.thrust.r / KILN.thrust.on);
const FACE_FROM = KILN.thrust.on - 0.1;
/** Where the thrust roller's axis crosses the kiln's, measured from the middle of the ring. */
export const THRUST_X = KILN.ring.width / 2 + FACE_FROM * Math.tan(THRUST_LEAN);

/** The riding rings, which turn a little slower than the shell inside them. */
export function makeRings(tread: THREE.Material, side: THREE.Material, from: number, light: boolean): THREE.Group {
  const g = new THREE.Group();
  const seg = 128;
  const { outer, width } = KILN.ring;
  const h = width / 2;
  const top = h - (outer - 0.02 - FACE_FROM) * Math.tan(THRUST_LEAN);
  for (const x of KILN.rings) {
    if (x < from + 1) continue;
    add(g, tread, revolve([[outer - 0.02, x - top], [outer, x - top + 0.02], [outer, x + top - 0.02], [outer - 0.02, x + top]], seg));
    for (const [a, b] of [[FACE_FROM, outer - 0.02]] as const) {
      add(g, tread, revolve([[b, x + top], [a, x + h]], seg));
      add(g, tread, revolve([[a, x - h], [b, x - top]], seg));
    }
    add(g, side, revolve([[FACE_FROM, x + h], [RING_BORE + 0.03, x + h], [RING_BORE, x + h - 0.03], [RING_BORE, x - h + 0.03], [RING_BORE + 0.03, x - h], [FACE_FROM, x - h]], seg));
    if (light) continue;
    for (const e of [-1, 1]) {
      // Tapped lifting holes, plugged, and the chalk stroke the shift draws to read the creep.
      for (let i = 0; i < 4; i++) bolt(spoke(g, (i * TAU) / 4 + 0.4, x + e * h, 2.718), 0, 0, 0, "x", 0.045, e, side);
      const chalk = node(spoke(g, 1.18, x + e * (h + 0.0015), 2.67));
      box(chalk, CHALK, 0.002, 0.26, 0.022, 0, 0, 0, { r: 0 });
    }
  }
  return settle(g, { mud: 0, dust: 0.1 });
}
export const CHALK = plain(new THREE.MeshStandardMaterial({ color: "#eeeae0", roughness: 0.95, name: "chalk" }));
