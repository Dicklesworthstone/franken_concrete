/**
 * What stands round the batch plant: the slab and the pit under the truck lane, the batch office, the water tank, heater
 * and meter, the admixture tanks in their bund, the compressor, the truck wash-down rack, bollards and yard lights.
 *
 * Metres. y is up and the top of the slab is y = 0.
 */
import * as THREE from "three";
import { gravelNormal, grime, node, noiseTexture, rng, v3, type Lenses, type V3 } from "./kit";
import { bar, box, cyl, lamp, rail, stairs, turn } from "./plant-draw";
import { makePerson } from "./person";
import { motor } from "./plant-belt";
import { COAT, FILM, PLAIN, TAU, angle, band, basePlate, bolt, boltRing, channel, gratingDeck, member, pipe, sheeting, stain, strap, tubing } from "./plant-kit";
import { PLANT } from "./plant-size";
import { loose } from "./plant-stone";
import { EARTH, STONES } from "./scenery";

const UP = v3(0, 1, 0);
const PIT = PLANT.pit;

/* ---------- Slab ---------- */

let slabMat: THREE.MeshStandardMaterial | undefined;
/** Broom-finished concrete with sawn joints, tyre tracks down the lane, dried splashes under the discharge, and wet patches. */
function slabMaterial() {
  if (slabMat) return slabMat;
  const m = (slabMat = new THREE.MeshStandardMaterial({ color: "#ffffff", roughness: 0.93 }));
  m.name = "slab";
  m.onBeforeCompile = (s) => {
    s.uniforms.sNoise = { value: noiseTexture() };
    // The land's gravel bends its light with this picture, at the same size and in the same place.
    s.uniforms.sGrain = { value: gravelNormal() };
    const { x0, x1, z0, z1 } = PLANT.slab;
    s.uniforms.sGravel = { value: new THREE.Color(EARTH.gravel.color) };
    s.uniforms.sPlan = { value: new THREE.Vector4(x0, x1, z0, z1) };
    s.vertexShader = s.vertexShader.replace("#include <common>", "#include <common>\nvarying vec3 vSlab, vAlong, vAcross;\nvarying vec2 vLand;").replace("#include <begin_vertex>", "#include <begin_vertex>\nvSlab = position;\nvLand = (modelMatrix * vec4(position, 1.0)).xz;\nvAlong = normalMatrix * vec3(1.0, 0.0, 0.0);\nvAcross = normalMatrix * vec3(0.0, 0.0, 1.0);");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", `#include <common>\nvarying vec3 vSlab, vAlong, vAcross;\nvarying vec2 vLand;\nuniform sampler2D sNoise, sGrain;\nuniform vec4 sPlan;\nuniform vec3 sGravel;\nfloat sWet, sLies;\nvec3 sBent;\n#define gNoise sNoise\n${STONES}`)
      .replace(
        "#include <color_fragment>",
        `#include <color_fragment>
vec2 p = vSlab.xz;
vec4 a = texture2D(sNoise, p * 0.031);
vec4 b = texture2D(sNoise, p * 0.17 + 0.37);
vec4 c = texture2D(sNoise, p * 1.3);
vec4 d = texture2D(sNoise, mat2(0.8, 0.6, -0.6, 0.8) * p * 0.61 + 0.71);
vec2 bay = floor(p / 4.5);
float tone = fract(sin(dot(bay, vec2(12.7, 78.2))) * 437.5);
vec3 col = mix(vec3(0.21, 0.195, 0.165), vec3(0.40, 0.38, 0.335), smoothstep(0.28, 0.78, a.r * 0.5 + b.g * 0.34 + d.g * 0.24));
col *= 0.93 + 0.1 * tone + 0.24 * (c.b - 0.5) + 0.14 * (d.b - 0.5) + 0.05 * sin(p.y * 420.0) * smoothstep(0.02, 0.005, fwidth(p.y));
// Broomed across the lane. From further off, bristles that stuck together show as streaks a finger wide.
col *= 1.0 + 0.3 * (texture2D(sNoise, vec2(p.x * 0.07 + tone, p.y * 1.7)).b - 0.5) * smoothstep(0.05, 0.012, fwidth(p.y));
vec2 edge = abs(fract(p / 4.5) - 0.5) * 4.5;
float joint = min(2.25 - edge.x, 2.25 - edge.y);
float px = max(fwidth(p.x), fwidth(p.y));
col *= 1.0 - 0.68 * smoothstep(0.009 + px, 0.003, joint) * min(1.0, 0.012 / px);
col *= mix(1.0, 0.8, smoothstep(0.25, 0.0, joint) * b.r * 1.5);
float ruts = exp(-pow((abs(p.x) - 1.05) / 0.36, 2.0));
col = mix(col, vec3(0.115, 0.108, 0.098), clamp(ruts * (0.18 + 0.75 * smoothstep(0.3, 0.75, texture2D(sNoise, vec2(p.x * 0.9, p.y * 0.05)).a)) * 0.72, 0.0, 0.8));
float oil = smoothstep(0.62, 0.78, b.r + 0.25 * exp(-p.x * p.x * 1.6));
col *= 1.0 - 0.45 * oil * exp(-p.x * p.x * 0.6);
float load = length(p * vec2(1.0, 0.72));
float splash = smoothstep(0.47, 0.62, b.g * 0.62 + c.r * 0.33 + 0.42 * exp(-load * load / 9.0) - 0.08) * exp(-load * load / 26.0);
col = mix(col, vec3(0.60, 0.585, 0.545) * (0.85 + 0.3 * c.b), splash * 0.85);
float scale = length((p - vec2(-15.2, 0.0)) * vec2(0.7, 1.0));
col = mix(col, vec3(0.36, 0.30, 0.215) * (0.75 + 0.5 * c.b), smoothstep(0.35, 0.7, b.b * 0.5 + 0.7 * exp(-scale * scale / 9.0)) * 0.8);
// Stones that wheels have carried over the edge from the gravel outside, most where the trucks come on.
float inside = max(min(min(p.x - sPlan.x, sPlan.y - p.x), min(p.y - sPlan.z, 12.0 - p.y)), min(4.6 - abs(p.x), min(p.y, sPlan.w - p.y)));
float reach = 0.1 + 1.5 * smoothstep(0.42, 0.8, 0.6 * d.g + 0.4 * a.b) + 1.6 * exp(-max(sPlan.w - p.y, 0.0) / 1.5) * b.g;
float spilled = smoothstep(0.32, 0.52, smoothstep(reach, 0.15 * reach, inside) + (c.a - 0.5) * 0.9);
spilled = max(spilled * step(inside, 2.0 * reach), step(vSlab.y, -0.003));
float lying;
sBent = texture2D(sGrain, vLand * 1.2).xyz;
sLies = spilled;
// In the land's own places, or its wide patches break off at the slab's edge where the plant stands off the land's middle.
col = mix(col, sGravel * rolled(vLand) * stones(vLand, vLand, sBent.z, lying), spilled);
// 0.1855 and 0.37 are where the land's own shader takes this noise from.
float low = sunk(vLand, texture2D(sNoise, vLand * 0.1855 + 0.37).r) + 0.04 * (texture2D(sNoise, vLand * 1.9).r - 0.5);
col *= 1.0 - 0.4 * spilled * smoothstep(0.625, 0.685, low);
float pool = 0.62 * exp(-pow((p.y - 16.5) / 3.2, 2.0) - pow((p.x - 0.6) / 4.0, 2.0)) + 0.34 * exp(-pow((load - 2.6) / 1.5, 2.0));
// Water stands in the low places. Round it the concrete is damp: dark without a shine, with a ragged edge where it dries.
float water = pool + a.g * 0.3 + b.r * 0.2 + (d.r - 0.5) * 0.16 + (c.r - 0.5) * 0.07;
sWet = max(smoothstep(0.615, 0.66, water), spilled * smoothstep(0.7, 0.718, low));
col *= mix(1.0, 0.66, smoothstep(0.49, 0.545, water + (c.b - 0.5) * 0.05)) * mix(1.0, 0.74, sWet);
diffuseColor.rgb = col;`,
      )
      .replace("#include <roughnessmap_fragment>", "#include <roughnessmap_fragment>\nroughnessFactor = mix(0.86 + 0.12 * c.b, 0.16, sWet * sWet);")
      .replace("#include <normal_fragment_maps>", "#include <normal_fragment_maps>\nsBent = (sBent * 2.0 - 1.0) * 0.5 * sLies * (1.0 - sWet);\nnormal = normalize(normal + normalize(vAlong) * sBent.x + normalize(vAcross) * sBent.y);");
  };
  m.customProgramCacheKey = () => "plant-slab-6";
  return m;
}
/** The slab, in plan a yard with the lane running on out of it: the lane and the plant's own yard, with the pit left open. */
export function slab(parent: THREE.Object3D) {
  const { x0, x1, z0, z1 } = PLANT.slab;
  const shape = new THREE.Shape([[x0, -z0], [x1, -z0], [x1, -12], [4.6, -12], [4.6, -z1], [-4.6, -z1], [-4.6, -12], [x0, -12]].map(([x, z]) => new THREE.Vector2(x, z)));
  shape.holes.push(new THREE.Path([[PIT.x, PIT.z], [-PIT.x, PIT.z], [-PIT.x, -PIT.z], [PIT.x, -PIT.z]].map(([x, z]) => new THREE.Vector2(x, z))));
  const g = new THREE.ExtrudeGeometry(shape, { depth: 0.22, bevelEnabled: false }).rotateX(-Math.PI / 2).translate(0, -0.22, 0);
  // Gravel is banked up against it all round, so that wheels come on without a step.
  const rim = shape.getPoints();
  const [at, index]: [number[], number[]] = [[], []];
  rim.forEach((b, i) => {
    const [a, c] = [rim[(i + rim.length - 1) % rim.length]!, rim[(i + 1) % rim.length]!];
    // Outward on both sides of the corner. Every corner is square.
    const out = [[a, b], [b, c]].map(([p, q]) => q!.clone().sub(p!).normalize()).reduce((sum, d) => sum.add(new THREE.Vector2(-d.y, d.x)), new THREE.Vector2());
    const way = THREE.ShapeUtils.isClockWise(rim) ? 0.9 : -0.9;
    at.push(b.x, -0.004, -b.y, b.x + out.x * way, -0.125, -(b.y + out.y * way));
    const [k, n] = [i * 2, ((i + 1) % rim.length) * 2];
    index.push(...(way < 0 ? [k, k + 1, n, n, k + 1, n + 1] : [k, n, k + 1, n, n + 1, k + 1]));
  });
  const bank = new THREE.BufferGeometry();
  bank.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
  bank.setAttribute("normal", new THREE.Float32BufferAttribute(at.map((_, i) => (i % 3 === 1 ? 1 : 0)), 3));
  bank.setIndex(index);
  for (const shaped of [g, bank]) {
    const m = new THREE.Mesh(shaped, slabMaterial());
    m.receiveShadow = true;
    parent.add(m);
  }
}
/** The pit under the lane: walls, a sloped floor with grey water in it, and drive-over grating on beams. */
export function pit(still: THREE.Object3D, fine: boolean) {
  const { x, z, deep } = PIT;
  const g = node(still);
  const t = 0.2;
  for (const s of [1, -1]) {
    box(g, COAT.concrete, t, deep, 2 * z + 2 * t, s * (x + t / 2), -deep / 2 - 0.02, 0, { r: 0 });
    box(g, COAT.concrete, 2 * x, deep, t, 0, -deep / 2 - 0.02, s * (z + t / 2), { r: 0 });
    // Steel angle cast into the edge.
    member(g, COAT.galv, angle(0.076, 1, -1, 0.01), v3(-x, 0.001, s * z), v3(x, 0.001, s * z), v3(0, 1, 0));
    member(g, COAT.galv, angle(0.076, 1, -1, 0.01), v3(s * x, 0.001, -z), v3(s * x, 0.001, z), v3(0, 1, 0));
  }
  box(g, COAT.concrete, 2 * x, 0.1, 2 * z, 0, -deep, 0, { r: 0, rx: 0.03 });
  box(g, SLURRY, 2 * x, 0.02, 2 * z, 0, -deep + 0.16, 0, { r: 0 });
  const w = (2 * x - 0.06) / 3;
  for (const i of [-1, 0, 1]) gratingDeck(g, COAT.galv, w - 0.02, 2 * z - 0.05, v3(i * w, -0.004, 0), 0, fine);
  for (const i of [-0.5, 0.5, -1.35, 1.35]) member(g, COAT.dark, channel(0.18, 0.07), v3(i * w, -0.15, -z), v3(i * w, -0.15, z));
}
const SLURRY = new THREE.MeshStandardMaterial({ color: "#6d6a60", roughness: 0.12, metalness: 0 });

/** A pipe bollard filled with concrete, with reflective bands. */
export function bollard(g: THREE.Object3D, x: number, z: number, fine: boolean) {
  const seg = fine ? 20 : 8;
  cyl(g, COAT.safety, 0.084, 1.02, x, 0.51, z, { seg });
  turn(g, COAT.concrete, [[0.082, 1.02], [0.07, 1.05], [0.04, 1.075], [0, 1.085]], x, 0, z, { seg });
  if (fine) for (const y of [0.72, 0.88]) band(g, PLAIN.red, v3(x, y, z), 0.0845, 0.06, 0.0015, 0, TAU, 20);
}

/* ---------- Batch office ---------- */

const block = grime(new THREE.MeshStandardMaterial({ color: "#a7a49a", roughness: 0.93 }), { ...FILM, mud: "#7d776c", scale: 0.3, mudAmount: 0.8 });
const mortar = grime(new THREE.MeshStandardMaterial({ color: "#87847b", roughness: 0.96 }), { ...FILM, scale: 0.3 });
const cladding = grime(new THREE.MeshStandardMaterial({ color: "#dcd9cd", roughness: 0.5, metalness: 0.15, side: THREE.DoubleSide }), { ...FILM, mudAmount: 0.4, scale: 0.15 });
const trim = grime(new THREE.MeshStandardMaterial({ color: "#2f4b5e", roughness: 0.5, metalness: 0.2 }), { ...FILM, mudAmount: 0.3 });
const desk = new THREE.MeshStandardMaterial({ color: "#8c7458", roughness: 0.6 });

/** A wall of concrete blocks laid in running bond, from `a` along `u` for `courses`, its face towards `out`. Openings are [from, to, bottom, top]. */
function blockwork(g: THREE.Object3D, a: V3, u: V3, len: number, courses: number, out: V3, holes: [number, number, number, number][], fine: boolean) {
  const [L, H] = [0.406, 0.203];
  const n = v3().crossVectors(u, UP);
  const ry = Math.atan2(-u.z, u.x);
  const flip = n.dot(out) < 0 ? -1 : 1;
  const put = (mat: THREE.Material, x0: number, x1: number, y0: number, y1: number, t: number, r: number) => {
    const p = a.clone().addScaledVector(u, (x0 + x1) / 2).addScaledVector(n, (flip * (t - 0.18)) / 2);
    box(g, mat, x1 - x0, y1 - y0, 0.18 + t, p.x, a.y + (y0 + y1) / 2, p.z, { ry, r });
  };
  // Mortar behind, cut round the openings.
  let from = 0;
  for (const [h0, h1, b, t] of [...holes, [len, len, 0, 0]] as [number, number, number, number][]) {
    if (h0 > from) put(mortar, from, h0, 0, courses * H, 0, 0);
    if (h1 > h0) {
      if (b > 0) put(mortar, h0, h1, 0, b, 0, 0);
      put(mortar, h0, h1, t, courses * H, 0, 0);
    }
    from = h1;
  }
  if (!fine) return;
  const faces: number[] = [];
  for (let c = 0; c < courses; c++) {
    const [y0, y1] = [c * H + 0.004, (c + 1) * H - 0.004];
    for (let x = c % 2 ? -L / 2 : 0; x < len; x += L) {
      let [x0, x1] = [Math.max(0, x) + 0.004, Math.min(len, x + L) - 0.004];
      const hole = holes.find(([h0, h1, b, t]) => x1 > h0 && x0 < h1 && y1 > b + 0.05 && y0 < t - 0.05);
      if (hole) {
        if (x0 < hole[0]) x1 = Math.min(x1, hole[0]);
        else if (x1 > hole[1]) x0 = Math.max(x0, hole[1]);
        else continue;
      }
      if (x1 - x0 < 0.03) continue;
      // Only the block's face shows, a little proud of its joints.
      const at = (x: number, y: number) => a.clone().addScaledVector(u, x).addScaledVector(n, flip * 0.008).setY(a.y + y);
      const [A, B, C, D] = [at(x0, y0), at(x1, y0), at(x1, y1), at(x0, y1)];
      for (const q of flip > 0 ? [A, B, C, A, C, D] : [A, C, B, A, D, C]) faces.push(q.x, q.y, q.z);
    }
  }
  const wall = new THREE.BufferGeometry();
  wall.setAttribute("position", new THREE.Float32BufferAttribute(faces, 3));
  wall.computeVertexNormals();
  g.add(new THREE.Mesh(wall, block));
}

/** A window in a wall: frame, sill, panes. The wall's face looks along local +z and the opening is centred on the node. */
function pane(g: THREE.Object3D, glass: THREE.Object3D, w: number, h: number, lights: number) {
  for (const s of [1, -1]) {
    box(g, trim, 0.06, h + 0.12, 0.12, s * (w / 2 + 0.03), 0, 0.0, { r: 0.004 });
    box(g, trim, w + 0.12, 0.06, 0.12, 0, s * (h / 2 + 0.03), 0.0, { r: 0.004 });
  }
  box(g, trim, w + 0.22, 0.03, 0.2, 0, -h / 2 - 0.075, 0.04, { r: 0.004 });
  for (let i = 1; i < lights; i++) box(g, trim, 0.045, h, 0.06, -w / 2 + (w * i) / lights, 0, 0, { r: 0 });
  const p = box(glass, WINDOW, w, h, 0.012, 0, 0, 0, { r: 0 });
  p.castShadow = false;
}

const WINDOW = new THREE.MeshPhysicalMaterial({ color: "#1b2b2c", roughness: 0.03, transparent: true, opacity: 0.2, envMapIntensity: 1.6, depthWrite: false });

export interface Room { walls: THREE.MeshStandardMaterial; screens: THREE.MeshStandardMaterial }
/** The office: electrical room of blockwork below, control room above with windows over the lane and the yard. */
export function* office(still: THREE.Object3D, glass: THREE.Object3D, lens: Lenses, room: Room, fine: boolean) {
  const { x, z, w, d } = PLANT.office;
  const g = node(still, x, 0, z);
  const gl = node(glass, x, 0, z);
  const [hw, hd] = [w / 2, d / 2];
  const floor = 2.95;
  const top = 5.75;

  yield;
  /* Ground floor. */
  const door: [number, number, number, number] = [3.9, 4.9, 0, 2.13];
  blockwork(g, v3(-hw, 0, hd), v3(1, 0, 0), w, 14, v3(0, 0, 1), [door], fine);
  blockwork(g, v3(-hw, 0, -hd), v3(0, 0, 1), d, 14, v3(-1, 0, 0), [[0.9, 1.7, 1.3, 1.9]], fine);
  blockwork(g, v3(hw, 0, -hd), v3(0, 0, 1), d, 14, v3(1, 0, 0), [], fine);
  blockwork(g, v3(-hw, 0, -hd), v3(1, 0, 0), w, 14, v3(0, 0, -1), [], fine);
  // Steel door, louvre, and the switchgear's conduits.
  const dx = -hw + 4.4;
  box(g, trim, 0.94, 2.08, 0.05, dx, 1.05, hd - 0.06, { r: 0.004 });
  if (fine) {
    for (const s of [1, -1]) box(g, COAT.dark, 0.05, 2.15, 0.16, dx + s * 0.49, 1.07, hd - 0.04, { r: 0 });
    box(g, COAT.dark, 1.03, 0.05, 0.16, dx, 2.12, hd - 0.04, { r: 0 });
    cyl(g, PLAIN.alu, 0.028, 0.06, dx - 0.38, 1.02, hd - 0.01, { axis: "z", seg: 14 });
    box(g, PLAIN.alu, 0.13, 0.02, 0.02, dx - 0.33, 1.02, hd + 0.025, { r: 0.005 });
    box(g, PLAIN.white, 0.3, 0.2, 0.004, dx, 1.62, hd - 0.03, { r: 0 });
    box(g, PLAIN.red, 0.3, 0.06, 0.006, dx, 1.69, hd - 0.03, { r: 0 });
    for (let i = 0; i < 6; i++) box(g, COAT.galv, 0.02, 0.012, 0.78, -hw - 0.015, 1.36 + i * 0.1, -hd + 1.3, { rz: 0.6, r: 0 });
  }

  yield;
  /* Control room. */
  const y0 = floor;
  box(g, COAT.concrete, w + 0.3, 0.16, d + 0.3, 0, floor - 0.06, 0, { r: 0.01 });
  const wall = (a: V3, u: V3, len: number, holes: [number, number, number, number][]) => {
    const face = (x0: number, x1: number, b: number, t: number) => {
      if (x1 - x0 < 0.02 || t - b < 0.02) return;
      const at = a.clone().addScaledVector(u, x0).setY(b);
      const [across, tall] = [u.clone().multiplyScalar(x1 - x0), v3(0, t - b, 0)];
      sheeting(g, cladding, at, across, tall, 0.2, 0.024);
      // Lining inside.
      const inner = v3().crossVectors(across, tall).normalize().multiplyScalar(-0.1);
      const p = at.clone().addScaledVector(across, 0.5).add(inner);
      box(g, room.walls, x1 - x0, t - b, 0.01, p.x, (b + t) / 2, p.z, { ry: Math.atan2(-u.z, u.x), r: 0 });
    };
    let from = 0;
    for (const [h0, h1, b, t] of [...holes, [len, len, 0, 0]] as [number, number, number, number][]) {
      face(from, h0, y0, top);
      if (h1 > h0) {
        face(h0, h1, y0, b);
        face(h0, h1, t, top);
        const mid = a.clone().addScaledVector(u, (h0 + h1) / 2).setY((b + t) / 2);
        const ry = Math.atan2(-u.z, u.x);
        if (b > y0) pane(node(g, mid.x, mid.y, mid.z, { ry }), node(gl, mid.x, mid.y, mid.z, { ry }), h1 - h0, t - b, Math.max(1, Math.round((h1 - h0) / 0.95)));
      }
      from = h1;
    }
  };
  wall(v3(-hw, 0, hd), v3(1, 0, 0), w, [[0.35, 2.75, 3.85, 5.15], [3.4, 5.2, 3.85, 5.15]]);
  wall(v3(-hw, 0, -hd), v3(0, 0, 1), d, [[0.35, d - 0.35, 3.75, 5.2]]);
  wall(v3(hw, 0, hd), v3(0, 0, -1), d, [[1.75, 2.65, y0, 5.05]]);
  wall(v3(hw, 0, -hd), v3(-1, 0, 0), w, []);
  for (const sx of [1, -1]) for (const sz of [1, -1]) box(g, trim, 0.14, top - y0, 0.14, sx * hw, (top + y0) / 2, sz * hd, { r: 0.004 });
  // Upper door with a glazed panel.
  box(g, trim, 0.045, 2.06, 0.86, hw - 0.02, y0 + 1.04, -0.7, { r: 0.004 });
  if (fine) box(g, PLAIN.white, 0.01, 0.6, 0.45, hw + 0.006, y0 + 1.5, -0.7, { r: 0 });
  // Roof, fascia, gutter, cooler and aerials.
  sheeting(g, cladding, v3(-hw - 0.32, top + 0.09, hd + 0.32), v3(w + 0.64, 0, 0), v3(0, 0.12, -(d + 0.64)), 0.3, 0.03);
  for (const s of [1, -1]) {
    box(g, trim, w + 0.68, 0.2, 0.04, 0, top + (s > 0 ? 0.02 : 0.14), s * (hd + 0.33), { r: 0.004 });
    box(g, trim, 0.04, 0.24, d + 0.68, s * (hw + 0.33), top + 0.06, 0, { r: 0.004, rx: 0 });
  }
  box(g, room.walls, w - 0.1, 0.02, d - 0.1, 0, top - 0.06, 0, { r: 0 });
  if (fine) {
    const c = node(g, 1.6, top + 0.16, -0.3);
    box(c, COAT.sheet, 1.0, 0.72, 0.85, 0, 0.42, 0, { r: 0.02 });
    for (let i = 0; i < 9; i++) box(c, PLAIN.ink, 0.86, 0.02, 0.01, 0, 0.2 + i * 0.055, 0.428, { r: 0 });
    cyl(c, PLAIN.ink, 0.3, 0.02, 0, 0.79, 0, { seg: 24 });
    for (const s of [1, -1]) box(c, COAT.dark, 0.06, 0.08, 0.9, s * 0.42, 0.03, 0, { r: 0 });
    bar(g, COAT.galv, v3(-2.4, top, -hd - 0.05), v3(-2.4, top + 2.6, -hd - 0.05), 0.02, 8);
    bar(g, PLAIN.white, v3(-2.4, top + 2.6, -hd - 0.05), v3(-2.4, top + 4.2, -hd - 0.05), 0.008, 6);
    pipe(g, trim, [v3(-hw - 0.2, top - 0.1, hd + 0.3), v3(-hw - 0.09, top - 0.5, hd + 0.06), v3(-hw - 0.09, 0.3, hd + 0.06), v3(-hw - 0.09, 0.12, hd + 0.35)], 0.045, { seg: 10, bend: 0.1 });
    for (let i = 0; i < 7; i++) stain(g, i % 2 ? "rust" : "cement", v3(-2.7 + i * 0.9, floor - 0.13, hd + 0.02), v3(0, 0, 1), 0.3, 0.8 + (i % 3) * 0.4, i + 170);
  }

  yield;
  /* Inside: the batch console over the lane, screens, an operator, ceiling lights. */
  box(g, desk, 0.75, 0.04, d - 0.5, -hw + 0.6, y0 + 0.75, 0, { r: 0.006 });
  box(g, desk, 2.2, 0.04, 0.6, -0.6, y0 + 0.75, hd - 0.45, { r: 0.006 });
  if (fine) for (const s of [1, -1]) box(g, COAT.dark, 0.6, 0.72, 0.04, -hw + 0.6, y0 + 0.37, s * (d / 2 - 0.3), { r: 0 });
  [[-0.85, 0.32], [-0.2, 0], [0.45, -0.32]].forEach(([mz, turnBy]) => {
    const m = node(g, -hw + 0.42, y0 + 0.77, mz, { ry: Math.PI / 2 + turnBy! });
    box(m, PLAIN.ink, 0.56, 0.34, 0.035, 0, 0.3, 0, { r: 0.006 });
    box(m, room.screens, 0.52, 0.3, 0.004, 0, 0.3, 0.019, { r: 0 });
    box(m, PLAIN.ink, 0.05, 0.16, 0.03, 0, 0.09, -0.02, { r: 0 });
    box(m, PLAIN.ink, 0.22, 0.012, 0.16, 0, 0.006, 0, { r: 0 });
  });
  for (const lx of [-1.6, 1.2]) box(g, lens.white, 1.2, 0.03, 0.16, lx, top - 0.09, 0, { r: 0 });
  if (fine) {
    box(g, PLAIN.ink, 0.18, 0.025, 0.42, -hw + 0.78, y0 + 0.785, -0.2, { r: 0.004 });
    const who = node(g, -hw + 1.42, y0 + 0.02, -0.2, { ry: -Math.PI / 2 });
    box(who, PLAIN.ink, 0.46, 0.08, 0.46, 0, 0.46, -0.06, { r: 0.03 });
    box(who, PLAIN.ink, 0.42, 0.5, 0.07, 0, 0.82, -0.3, { r: 0.03, rx: -0.12 });
    cyl(who, PLAIN.ink, 0.03, 0.4, 0, 0.24, -0.05, { seg: 10 });
    for (let i = 0; i < 5; i++) box(who, PLAIN.ink, 0.04, 0.04, 0.3, Math.sin((i * TAU) / 5) * 0.15, 0.04, Math.cos((i * TAU) / 5) * 0.15 - 0.05, { ry: (i * TAU) / 5, r: 0.01 });
    yield;
    makePerson(who, { who: 1, far: true, cushion: 0.5, hands: [v3(0.12, 0.8, 0.52), v3(-0.12, 0.8, 0.52)] });
  }

  yield;
  /* Stairs and landing on the far end from the lane. */
  const sx = hw + 0.6;
  gratingDeck(g, COAT.galv, 1.1, 1.3, v3(sx, y0, -0.75), 0, fine);
  for (const lz of [-1.35, -0.12]) {
    member(g, COAT.frame, channel(0.15, 0.05, lz < -0.5 ? 1 : -1), v3(hw, y0 - 0.12, lz), v3(sx + 0.55, y0 - 0.12, lz));
    member(g, COAT.frame, tubing(0.089), v3(sx + 0.5, 0.1, lz), v3(sx + 0.5, y0 - 0.05, lz));
    box(g, COAT.concrete, 0.4, 0.14, 0.4, sx + 0.5, 0.04, lz, { r: 0.02 });
  }
  stairs(g, COAT.frame, COAT.galv, COAT.safety, v3(sx, 0.02, 3.55), v3(sx, y0, -0.12), 0.95, { rise: 0.19 });
  rail(g, COAT.safety, [v3(sx - 0.5, y0, -1.38), v3(sx + 0.53, y0, -1.38), v3(sx + 0.53, y0, -0.1)], { h: 1.067, r: 0.021, posts: 1.1, toe: fine ? COAT.safety : undefined });
  lamp(g, COAT.dark, lens.white, hw + 0.14, y0 + 2.35, -0.7, { w: 0.26, h: 0.18, yaw: Math.PI / 2, pitch: 0.7 });
  lamp(g, COAT.dark, lens.white, dx, 2.55, hd + 0.16, { w: 0.26, h: 0.18, pitch: 0.7 });
}

/* ---------- Water ---------- */

/** Tank, heater, pump and meter. `set` turns the hand of the meter to the water used, m³. */
export function water(still: THREE.Object3D, live: THREE.Object3D, moving: THREE.Object3D[], fine: boolean) {
  const { x, z, r, h } = PLANT.water;
  const g = node(still);
  const seg = fine ? 34 : 14;
  cyl(g, COAT.concrete, r + 0.25, 0.2, x, 0.1, z, { seg });
  // Shell of bolted corrugated rings.
  const wave: [number, number][] = [[r, 0.2]];
  const n = fine ? 21 : 0;
  for (let i = 0; i < n; i++) for (const [t, out] of [[0.25, 0.013], [0.5, 0.026], [0.75, 0.013], [1, 0]] as const) wave.push([r + out, 0.2 + (h * (i + t)) / n]);
  wave.push([r, 0.2 + h]);
  const shell = new THREE.LatheGeometry(wave.map(([a, b]) => new THREE.Vector2(a, b)), seg);
  const m = new THREE.Mesh(shell, COAT.galv);
  m.position.set(x, 0, z);
  g.add(m);
  turn(g, COAT.galv, [[r + 0.05, 0.16 + h], [r + 0.05, 0.22 + h], [0.25, 0.62 + h], [0.25, 0.7 + h], [0, 0.72 + h]], x, 0, z, { seg });
  if (fine) {
    for (let i = 0; i < 8; i++) {
      const a = (i / 8) * TAU + 0.2;
      const u = v3(Math.sin(a), 0, Math.cos(a));
      strap(g, COAT.galv, v3(x, 0.22, z).addScaledVector(u, r + 0.02), v3(x, 0.18 + h, z).addScaledVector(u, r + 0.02), 0.07, 0.008, u);
      for (let k = 0; k < 6; k++) bolt(g, v3(x, 0.4 + k * 0.56, z).addScaledVector(u, r + 0.024), u, 0.01);
    }
    // Sight tube on the lane side.
    const u = v3(0.45, 0, 0.9).normalize();
    pipe(g, PLAIN.poly, [v3(x, 0.5, z).addScaledVector(u, r), v3(x, 0.5, z).addScaledVector(u, r + 0.1), v3(x, 0.1 + h, z).addScaledVector(u, r + 0.1), v3(x, 0.1 + h, z).addScaledVector(u, r)], 0.012, { seg: 6, bend: 0.04 });
  }

  /* Heater on its skid: a drum with a burner at one end and a stack at the other. */
  const [bx, bz] = [x - 2.75, z + 0.1];
  for (const s of [1, -1]) {
    member(g, COAT.dark, channel(0.12, 0.05, s), v3(bx - 0.95, 0.08, bz + s * 0.36), v3(bx + 0.95, 0.08, bz + s * 0.36));
    box(g, COAT.dark, 0.08, 0.5, 0.8, bx + s * 0.55, 0.36, bz, { r: 0 });
  }
  cyl(g, COAT.vessel, 0.55, 1.75, bx, 1.05, bz, { axis: "x", seg: fine ? 36 : 12 });
  for (const s of [1, -1]) turn(g, COAT.dark, [[0.55, 0], [0.57, 0.005], [0.57, 0.05], [0.4, 0.09], [0, 0.1]], bx + s * 0.875, 1.05, bz, { axis: "x", seg: fine ? 36 : 12, ry: s < 0 ? Math.PI : 0 });
  cyl(g, COAT.galv, 0.13, 3.1, bx + 0.55, 3.1, bz, { seg: fine ? 22 : 8 });
  if (fine) {
    turn(g, COAT.galv, [[0.24, 0], [0.23, 0.02], [0, 0.12]], bx + 0.55, 4.75, bz, { seg: 20 });
    for (let i = 0; i < 3; i++) strap(g, COAT.galv, v3(bx + 0.55 + Math.sin((i * TAU) / 3) * 0.135, 4.55, bz + Math.cos((i * TAU) / 3) * 0.135), v3(bx + 0.55 + Math.sin((i * TAU) / 3) * 0.135, 4.76, bz + Math.cos((i * TAU) / 3) * 0.135), 0.025, 0.004, v3(Math.sin((i * TAU) / 3), 0, Math.cos((i * TAU) / 3)));
    // Burner: blower scroll, motor and gas train.
    const e = bx - 0.97;
    cyl(g, COAT.dark, 0.15, 0.26, e - 0.1, 1.0, bz, { axis: "x", seg: 22 });
    cyl(g, PLAIN.red, 0.2, 0.16, e - 0.28, 1.05, bz + 0.05, { axis: "z", seg: 24 });
    motor(g, e - 0.28, 1.05, bz - 0.04, { r: 0.08, len: 0.18 });
    pipe(g, COAT.safety, [v3(e - 0.1, 0.86, bz), v3(e - 0.1, 0.4, bz), v3(e - 0.1, 0.4, bz + 0.9), v3(e - 0.1, -0.05, bz + 0.9)], 0.024, { seg: 8, bend: 0.05 });
    box(g, COAT.dark, 0.12, 0.13, 0.12, e - 0.1, 0.42, bz + 0.42, { r: 0.01 });
    box(g, PLAIN.white, 0.32, 0.4, 0.14, bx - 0.2, 1.72, bz + 0.12, { r: 0.01 });
    for (let i = 0; i < 3; i++) stain(g, i % 2 ? "cement" : "rust", v3(bx - 0.5 + i * 0.45, 1.05, bz + 0.553), v3(0, 0, 1), 0.14, 0.42, i + 190);
  }
  pipe(g, COAT.galv, [v3(bx + 0.2, 1.55, bz), v3(bx + 0.2, 1.85, bz), v3(x - r - 0.02, 1.85, bz)], 0.045, { seg: 10, bend: 0.1, flanges: fine ? COAT.dark : undefined });
  pipe(g, COAT.galv, [v3(bx + 0.9, 0.55, bz + 0.2), v3(x - r - 0.02, 0.55, bz + 0.2)], 0.045, { seg: 10 });

  /* Pump and meter run to the tower. */
  const [px, pz] = [x + r + 0.95, z - 0.4];
  pipe(g, COAT.galv, [v3(x + r - 0.05, 0.55, pz), v3(px - 0.12, 0.55, pz)], 0.051, { seg: fine ? 14 : 8 });
  turn(g, COAT.motor, [[0.05, -0.07], [0.17, -0.07], [0.18, 0], [0.17, 0.07], [0.05, 0.07]], px, 0.55, pz, { axis: "x", seg: fine ? 26 : 10 });
  box(g, COAT.concrete, 0.95, 0.24, 0.5, px + 0.22, 0.12, pz, { r: 0.02 });
  box(g, COAT.dark, 0.8, 0.12, 0.3, px + 0.24, 0.3, pz, { r: 0.006 });
  if (fine) motor(g, px + 0.12, 0.55, pz, { ry: -Math.PI / 2, r: 0.12, len: 0.34 });
  const [cx, cz] = [-PLANT.tower.x, PLANT.tower.z];
  const line = 1.15;
  const riser = cx - 0.24;
  pipe(g, COAT.galv, [v3(px, 0.68, pz), v3(px, line, pz), v3(px, line, cz + 0.02), v3(riser, line, cz + 0.02), v3(riser, 5.3, cz + 0.02), v3(riser, 5.3, 0.86), v3(-0.95, 5.3, 0.86), v3(-0.95, 5.48, 0.6), v3(-0.72, 5.58, 0.42)], 0.045, { seg: fine ? 14 : 6, bend: 0.12, flanges: fine ? COAT.dark : undefined });
  // Meter with its dial tipped up to be read, between flanges, with a strainer before it and an air valve after.
  const [mx, my] = [(px + riser) / 2 + 0.08, line];
  const dial = node(g, mx, my + 0.17, cz + 0.05, { rx: Math.PI / 2 - 0.55 });
  if (fine) {
    turn(g, COAT.motor, [[0.095, -0.2], [0.095, -0.17], [0.06, -0.165], [0.1, -0.06], [0.1, 0.06], [0.06, 0.165], [0.095, 0.17], [0.095, 0.2]], mx, my, cz + 0.02, { axis: "x", seg: 24 });
    for (const s of [1, -1]) boltRing(g, v3(mx + s * 0.17, my, cz + 0.02), v3(-s, 0, 0), 0.078, 6, 0.009);
    turn(g, COAT.dark, [[0.05, -0.16], [0.07, -0.1], [0.14, -0.05], [0.15, 0], [0.15, 0.02], [0.13, 0.03], [0, 0.03]], dial.position.x, dial.position.y, dial.position.z, { rx: Math.PI / 2 - 0.55, seg: 32 });
    cyl(dial, PLAIN.white, 0.128, 0.004, 0, 0.031, 0, { seg: 32 });
    for (let i = 0; i < 20; i++) box(dial, PLAIN.ink, 0.004, 0.002, i % 2 ? 0.012 : 0.024, Math.sin((i * TAU) / 20) * 0.108, 0.034, Math.cos((i * TAU) / 20) * 0.108, { ry: (i * TAU) / 20, r: 0 });
    // Butterfly valve and actuator.
    box(g, PLAIN.red, 0.12, 0.16, 0.12, mx - 0.42, my + 0.2, cz + 0.02, { r: 0.01 });
    cyl(g, COAT.dark, 0.085, 0.05, mx - 0.42, my, cz + 0.02, { axis: "x", seg: 20 });
    for (const sx of [mx + 0.35, mx - 0.62]) {
      member(g, COAT.frame, tubing(0.05), v3(sx, 0.02, cz + 0.02), v3(sx, my - 0.05, cz + 0.02));
      box(g, COAT.frame, 0.16, 0.012, 0.16, sx, 0.01, cz + 0.02, { r: 0 });
    }
    for (const y of [2.2, 3.6]) strap(g, COAT.galv, v3(riser, y, cz + 0.02), v3(cx - 0.1, y, cz + 0.02), 0.05, 0.008, UP);
  }
  const hand = node(live, dial.position.x, dial.position.y, dial.position.z, { rx: Math.PI / 2 - 0.55 });
  const needle = node(hand, 0, 0.038, 0);
  box(needle, PLAIN.red, 0.008, 0.003, 0.12, 0, 0, 0.04, { r: 0 });
  cyl(needle, PLAIN.ink, 0.012, 0.006, 0, 0.001, 0, { seg: 12 });
  moving.push(needle);
  return (used: number) => {
    // Once round for each cubic metre, clockwise.
    needle.rotation.y = -used * TAU + Math.PI;
  };
}

/* ---------- Admixtures ---------- */

const tank = grime(new THREE.MeshPhysicalMaterial({ color: "#dcdacb", roughness: 0.5, transmission: 0 }), { ...FILM, mudAmount: 0.4 });
const LIQUID = ["#5b3a1c", "#b98a3a", "#7a1d1d", "#caa86a"];
/** Four admixture tanks in a bund under a roof, each with its pump and its sight bottle, and the tubes to the tower. */
export function admixtures(still: THREE.Object3D, lens: Lenses, fine: boolean) {
  const { x, z, w, d } = PLANT.admix;
  const g = node(still, x, 0, z);
  const [hw, hd] = [w / 2, d / 2];
  const seg = fine ? 24 : 8;
  // Bund: a tray of two courses, painted inside.
  for (const s of [1, -1]) {
    box(g, COAT.concrete, w, 0.42, 0.2, 0, 0.21, s * (hd - 0.1), { r: 0.012 });
    box(g, COAT.concrete, 0.2, 0.42, d - 0.4, s * (hw - 0.1), 0.21, 0, { r: 0.012 });
  }
  box(g, COAT.dark, w - 0.4, 0.02, d - 0.4, 0, 0.012, 0, { r: 0 });
  const r = 0.44;
  for (let i = 0; i < 4; i++) {
    const tx = -hw + 0.72 + (i * (w - 1.44)) / 3;
    turn(g, tank, [[0, 0.05], [r - 0.03, 0.05], [r, 0.09], [r, 0.42], [r + 0.015, 0.45], [r, 0.48], [r, 0.92], [r + 0.015, 0.95], [r, 0.98], [r, 1.4], [r - 0.06, 1.52], [0.2, 1.64], [0.2, 1.7], [0, 1.71]], tx, 0, -0.32, { seg });
    if (!fine) continue;
    cyl(g, PLAIN.ink, 0.19, 0.05, tx, 1.72, -0.32, { seg: 20 });
    box(g, PLAIN.white, 0.22, 0.3, 0.004, tx, 1.12, -0.32 + r + 0.002, { r: 0 });
    box(g, new THREE.MeshStandardMaterial({ color: LIQUID[i], roughness: 0.7 }), 0.22, 0.07, 0.006, tx, 1.225, -0.32 + r + 0.002, { r: 0 });
    // Pump in front, with its suction, and the tube up to the sight bottle on the rail.
    box(g, COAT.dark, 0.3, 0.05, 0.22, tx, 0.05, 0.42, { r: 0.004 });
    motor(g, tx - 0.06, 0.18, 0.42, { ry: -Math.PI / 2, r: 0.065, len: 0.16 });
    cyl(g, PLAIN.poly, 0.055, 0.07, tx - 0.1, 0.17, 0.42, { axis: "x", seg: 16 });
    pipe(g, PLAIN.hose, [v3(tx, 0.16, -0.32 + r - 0.01), v3(tx, 0.16, 0.3), v3(tx - 0.12, 0.16, 0.36)], 0.014, { seg: 6, bend: 0.06 });
    const bz = hd - 0.02;
    pipe(g, PLAIN.poly, [v3(tx - 0.1, 0.22, 0.42), v3(tx - 0.1, 0.95, 0.5), v3(tx - 0.1, 0.95, bz), v3(tx - 0.1, 1.1, bz)], 0.009, { seg: 6, bend: 0.06 });
    cyl(g, BOTTLE, 0.055, 0.52, tx - 0.1, 1.38, bz, { seg: 18 });
    cyl(g, new THREE.MeshStandardMaterial({ color: LIQUID[i], roughness: 0.25 }), 0.046, 0.3 - i * 0.05, tx - 0.1, 1.13 + (0.3 - i * 0.05) / 2, bz, { seg: 14 });
    for (const y of [1.11, 1.65]) cyl(g, PLAIN.ink, 0.062, 0.03, tx - 0.1, y, bz, { seg: 18 });
    pipe(g, PLAIN.poly, [v3(tx - 0.1, 1.66, bz), v3(tx - 0.1, 2.08, bz), v3(hw - 0.12, 2.08 + i * 0.028, bz)], 0.009, { seg: 6, bend: 0.05 });
  }
  // Lean-to on six posts, open to the yard, its back and ends sheeted.
  const [yb, yf] = [2.2, 2.62];
  for (const px of [-hw + 0.05, 0, hw - 0.05]) {
    member(g, COAT.frame, tubing(0.076), v3(px, 0.02, -hd + 0.05), v3(px, yb, -hd + 0.05));
    member(g, COAT.frame, tubing(0.076), v3(px, 0.02, hd + 0.12), v3(px, yf, hd + 0.12));
    member(g, COAT.frame, tubing(0.05, 0.1), v3(px, yb, -hd - 0.1), v3(px, yf + 0.03, hd + 0.35));
  }
  member(g, COAT.frame, tubing(0.05, 0.1), v3(-hw, 1.02, hd + 0.05), v3(hw, 1.02, hd + 0.05));
  sheeting(g, cladding, v3(-hw - 0.2, yf + 0.13, hd + 0.4), v3(w + 0.4, 0, 0), v3(0, yb - yf - 0.03, -(d + 0.55)), 0.2, 0.026);
  sheeting(g, cladding, v3(hw, 0.45, -hd), v3(-w, 0, 0), v3(0, yb - 0.45, 0), 0.2, 0.026);
  sheeting(g, cladding, v3(-hw, 0.45, -hd), v3(0, 0, d), v3(0, yb - 0.45, 0), 0.2, 0.026);
  lamp(g, COAT.dark, lens.white, 0, yf - 0.1, hd + 0.1, { w: 0.5, h: 0.12, d: 0.08, pitch: 1.2 });
}
const BOTTLE = new THREE.MeshPhysicalMaterial({ color: "#d8e4e4", roughness: 0.05, transparent: true, opacity: 0.28, depthWrite: false });

/* ---------- Air ---------- */

/** A two-stage compressor on its receiver, with a guarded belt drive, an aftercooler and the relief valve. */
export function compressor(still: THREE.Object3D, fine: boolean) {
  const { x, z } = PLANT.air;
  const g = node(still, x, 0, z);
  const seg = fine ? 32 : 10;
  box(g, COAT.concrete, 2.3, 0.14, 1.1, 0, 0.07, 0, { r: 0.02 });
  const [r, l, y] = [0.3, 1.5, 0.62];
  cyl(g, COAT.motor, r, l, 0, y, 0, { axis: "x", seg });
  for (const s of [1, -1]) {
    turn(g, COAT.motor, [[r, 0], [r * 0.97, 0.05], [r * 0.8, 0.11], [r * 0.5, 0.15], [0, 0.165]], (s * l) / 2, y, 0, { axis: "x", seg, ry: s < 0 ? Math.PI : 0 });
    for (const e of [1, -1]) member(g, COAT.dark, angle(0.06, 1, 1, 0.008), v3(s * 0.55, 0.14, e * 0.24), v3(s * 0.55, y - 0.18, e * 0.24), v3(0, 0, e));
  }
  box(g, COAT.dark, 1.25, 0.02, 0.5, 0, y + r + 0.06, 0, { r: 0.004 });
  for (const s of [1, -1]) box(g, COAT.dark, 0.02, 0.14, 0.4, s * 0.5, y + r, 0, { r: 0 });
  const top = y + r + 0.07;
  if (fine) {
    // Crankcase with two finned cylinders in a vee.
    box(g, COAT.dark, 0.3, 0.26, 0.26, 0.32, top + 0.14, 0, { r: 0.05 });
    for (const [a, rr] of [[0.6, 0.075], [-0.6, 0.055]] as const) {
      const c = node(g, 0.32, top + 0.2, 0, { rz: a });
      for (let i = 0; i < 9; i++) cyl(c, COAT.dark, rr * 1.35, 0.008, 0, 0.12 + i * 0.02, 0, { seg: 20 });
      cyl(c, COAT.dark, rr, 0.26, 0, 0.2, 0, { seg: 16 });
      cyl(c, PLAIN.alu, rr * 1.2, 0.04, 0, 0.32, 0, { seg: 18 });
    }
    pipe(g, PLAIN.brass, [v3(0.14, top + 0.5, 0.06), v3(0.14, top + 0.62, 0.06), v3(0.5, top + 0.62, 0.06), v3(0.5, top + 0.48, 0.06)], 0.014, { seg: 8, bend: 0.05 });
    pipe(g, PLAIN.brass, [v3(0.52, top + 0.44, -0.05), v3(0.72, top + 0.44, -0.05), v3(0.72, y + 0.2, -0.05), v3(0.6, y + 0.2, -0.05)], 0.014, { seg: 8, bend: 0.05 });
    motor(g, -0.34, top + 0.15, 0.02, { r: 0.115, len: 0.3 });
    // Belt guard over the flywheel.
    box(g, COAT.safety, 0.95, 0.5, 0.07, 0.02, top + 0.23, 0.24, { r: 0.05, seg: 3 });
    for (let i = 0; i < 7; i++) for (let j = 0; j < 3; j++) box(g, PLAIN.ink, 0.08, 0.05, 0.004, -0.33 + i * 0.115, top + 0.1 + j * 0.13, 0.277, { r: 0 });
    // Relief valve, gauge, drain and the main to the plant.
    cyl(g, PLAIN.brass, 0.018, 0.09, -0.62, y + r + 0.04, 0.1, { seg: 10 });
    cyl(g, PLAIN.white, 0.045, 0.02, -0.66, y + 0.12, 0.285, { axis: "z", seg: 18, rx: -0.4 });
    cyl(g, PLAIN.brass, 0.012, 0.1, 0, y - r - 0.03, 0, { seg: 8 });
    const main = node(still);
    pipe(main, COAT.galv, [v3(x - 0.7, y + r, z - 0.1), v3(x - 0.7, 1.9, z - 0.1), v3(x - 0.7, 1.9, z - 0.85), v3(x - 0.7, 0.35, z - 0.85), v3(x - 0.7, 0.35, z - 1.1), v3(x - 0.7, -0.05, z - 1.1)], 0.021, { seg: 8, bend: 0.06 });
    for (let i = 0; i < 3; i++) stain(g, "rust", v3(-0.4 + i * 0.4, y, r + 0.004), v3(0, 0, 1), 0.09, 0.22, i + 200);
  }
  // Rain hood on four posts.
  for (const sx of [1, -1]) for (const sz of [1, -1]) member(g, COAT.frame, tubing(0.06), v3(sx * 1.05, 0.12, sz * 0.62), v3(sx * 1.05, sz > 0 ? 2.32 : 2.12, sz * 0.62));
  sheeting(g, cladding, v3(-1.25, 2.38, 0.85), v3(2.5, 0, 0), v3(0, -0.26, -1.7), 0.2, 0.026);
  for (const sz of [1, -1]) member(g, COAT.frame, tubing(0.05), v3(-1.2, sz > 0 ? 2.32 : 2.12, sz * 0.62), v3(1.2, sz > 0 ? 2.32 : 2.12, sz * 0.62));
}

/* ---------- Wash-down rack ---------- */

/** The rack where a loaded truck stops to be hosed down: a platform at hopper height with stairs, two hoses on swing arms, and a drain. */
export function washRack(still: THREE.Object3D, lens: Lenses, fine: boolean) {
  const { x, z, long, deck, wide } = PLANT.wash;
  const g = node(still, x, 0, z);
  const [hw, hl] = [wide / 2, long / 2];
  gratingDeck(g, COAT.galv, wide, long, v3(0, deck, 0), 0, fine);
  for (const s of [1, -1]) {
    member(g, COAT.frame, channel(0.18, 0.06, -s), v3(s * hw, deck - 0.13, -hl), v3(s * hw, deck - 0.13, hl));
    for (const e of [-1, 0, 1]) {
      const pz = e * (hl - 0.1);
      member(g, COAT.frame, tubing(0.102), v3(s * (hw - 0.06), 0.185, pz), v3(s * (hw - 0.06), deck - 0.04, pz));
      basePlate(g, COAT.frame, s * (hw - 0.06), pz, 0.13);
      if (s > 0) member(g, COAT.frame, tubing(0.076), v3(-hw + 0.06, deck - 0.2, pz), v3(hw - 0.06, deck - 0.2, pz));
    }
    for (const e of [1, -1]) member(g, COAT.frame, angle(0.05), v3(s * (hw - 0.02), 0.5, 0), v3(s * (hw - 0.02), deck - 0.3, e * (hl - 0.15)), v3(s, 0, 0));
  }
  const R = { h: 1.067, r: 0.021, posts: 1.3, toe: fine ? COAT.safety : undefined };
  rail(g, COAT.safety, [v3(-hw, deck, hl), v3(-hw, deck, 0.7)], R);
  rail(g, COAT.safety, [v3(-hw, deck, -0.7), v3(-hw, deck, -hl), v3(hw, deck, -hl), v3(hw, deck, hl)], R);
  stairs(g, COAT.frame, COAT.galv, COAT.safety, v3(0, 0.02, hl + 3.0), v3(0, deck, hl), wide - 0.1, { rise: 0.19 });
  if (fine) {
    // Chains across the gap where the driver reaches the hopper.
    for (const y of [0.55, 1.03]) for (let i = 0; i < 26; i++) {
      const t = (i + 0.5) / 26;
      cyl(g, COAT.galv, 0.007, 0.05, -hw, deck + y - 0.24 * t * (1 - t), -0.7 + 1.4 * t, { axis: "z", seg: 5 });
    }
  }
  /* Water: a riser at each end, a swing arm, and a hose that hangs in a coil. */
  for (const s of [1, -1]) {
    const pz = s * (hl - 0.35);
    pipe(g, COAT.galv, [v3(hw + 0.12, -0.05, pz), v3(hw + 0.12, deck + 2.3, pz), v3(-hw + 0.1, deck + 2.3, pz - s * 0.35), v3(-hw + 0.1, deck + 2.1, pz - s * 0.35)], 0.027, { seg: 8, bend: 0.12 });
    if (!fine) continue;
    cyl(g, PLAIN.brass, 0.035, 0.09, hw + 0.12, deck + 1.0, pz, { seg: 10 });
    box(g, PLAIN.red, 0.14, 0.014, 0.024, hw + 0.05, deck + 1.02, pz, { r: 0.003 });
    for (const y of [0.9, deck + 0.45]) strap(g, COAT.galv, v3(hw + 0.12, y, pz), v3(hw - 0.04, y, pz), 0.04, 0.006, UP);
    const hose: V3[] = [];
    const [ox, oz] = [-hw + 0.1, pz - s * 0.35];
    for (let i = 0; i <= 54; i++) {
      const t = i / 54;
      const a = t * TAU * 3.2;
      hose.push(v3(ox + 0.03 + Math.sin(a) * 0.17 * Math.min(1, t * 6), deck + 2.1 - Math.min(t * 6, 1) * 0.55 - (1 - Math.cos(a)) * 0.24, oz + (t - 0.5) * 0.14));
    }
    pipe(g, PLAIN.hose, hose, 0.016, { seg: 6 });
    const last = hose[hose.length - 1]!;
    bar(g, PLAIN.brass, last, last.clone().add(v3(0.02, -0.2, 0)), 0.016, 10, 0.011, false);
  }
  // Mast with a light over the platform.
  member(g, COAT.galv, tubing(0.076), v3(hw + 0.12, 0, 0), v3(hw + 0.12, deck + 3.0, 0));
  lamp(g, COAT.dark, lens.white, hw - 0.05, deck + 2.95, 0, { w: 0.4, h: 0.26, yaw: -Math.PI / 2, pitch: 0.75 });
  // Drain across the lane, and the settling pit's cover.
  gratingDeck(g, COAT.galv, 5.4, 0.36, v3(-x, 0.006, -hl - 0.6), 0, fine);
  for (const s of [1, -1]) box(g, COAT.dark, 5.5, 0.05, 0.04, -x, -0.015, -hl - 0.6 + s * 0.2, { r: 0 });
}

/** A lighting column with two floodlights aimed `yaw` round. */
export function pole(still: THREE.Object3D, lens: Lenses, x: number, z: number, h: number, yaw: number, fine: boolean) {
  const g = node(still, x, 0, z, { ry: yaw });
  cyl(g, COAT.concrete, 0.3, 0.7, 0, 0.35, 0, { seg: fine ? 24 : 8 });
  turn(g, COAT.galv, [[0.09, 0.7], [0.052, h]], 0, 0, 0, { seg: fine ? 16 : 6 });
  box(g, COAT.galv, 1.1, 0.07, 0.07, 0, h, 0, { r: 0.004 });
  for (const s of [1, -1]) lamp(g, COAT.dark, lens.white, s * 0.42, h + 0.17, 0.12, { w: 0.44, h: 0.32, d: 0.12, pitch: 0.62, yaw: s * 0.25 });
  if (fine) {
    box(g, COAT.steel, 0.3, 0.02, 0.3, 0, 0.71, 0, { r: 0 });
    for (const [ax, az] of [[1, 1], [1, -1], [-1, 1], [-1, -1]] as const) bolt(g, v3(ax * 0.11, 0.72, az * 0.11), UP, 0.016);
    box(g, COAT.galv, 0.09, 0.2, 0.02, 0, 1.2, 0.09, { r: 0.004 });
  }
}

/** Stone and grit that has fallen where stone is handled, thickest near each of `spots`. */
export function spill(parent: THREE.Object3D, spots: { x: number; z: number; r: number; n: number }[]) {
  const all = spots.flatMap((s) => Array.from({ length: s.n }, () => s));
  const taken = rng(77);
  parent.add(
    loose(all.length, 61, (i, r) => {
      const s = all[i]!;
      const a = r() * TAU;
      const d = s.r * r() ** 0.8;
      const [x, z] = [s.x + Math.cos(a) * d, s.z + Math.sin(a) * d * 0.7];
      if (Math.abs(x) < PIT.x && Math.abs(z) < PIT.z) return undefined;
      const size = 0.006 + 0.016 * taken() ** 2;
      return { at: v3(x, size * 0.3, z), size, kind: (["stone", "gravel", "trap"] as const)[i % 3]! };
    }, 2),
  );
}

/** Packed gravel over a shape drawn in plan (x, -z), 8 cm under the slab. For photographs. */
export function ground(plan: THREE.Shape) {
  const g = new THREE.ShapeGeometry(plan).rotateX(-Math.PI / 2).translate(0, -0.08, 0);
  const uv = g.getAttribute("uv");
  for (let i = 0; i < uv.count; i++) uv.setXY(i, uv.getX(i) / 1.4, uv.getY(i) / 1.4);
  g.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(uv.count * 3), 3));
  const m = new THREE.Mesh(g, grime(new THREE.MeshStandardMaterial({ color: "#8d867a", roughness: 0.97, normalMap: gravelNormal(), normalScale: new THREE.Vector2(0.6, 0.6) }), { mud: "#6f675b", dust: "#a8a192", scale: 0.05, variation: 1 }));
  m.receiveShadow = true;
  return m;
}
