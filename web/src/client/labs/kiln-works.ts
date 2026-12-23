/**
 * What stands round a kiln line: the silos that feed it and that it fills, the mills, the filter with its stack, the
 * galleries between them, a quarry in the hill behind, woods, roads and lamps. All at the size such things usually have.
 * The line's own frame: metres, y up, clinker moving to +x, the viewer on the +z side.
 */
import * as THREE from "three";
import { mats, paint, rng, smoothstep, v3, type V3 } from "../../models/kit";
import { BELT, beltAt } from "../../models/cooler-grate";
import { bar, box, casing, concrete, cyl, fromAfar, girder, hbeam, plain, railing, settle, TAU, turn } from "../../models/kiln-parts";
import { Noise3 } from "../../models/maths";
import { TOWER } from "../../models/preheater-dims";
import { belt, DISTANT, land, road } from "../../models/scenery";
import { makeForest, prepareTrees, type Species } from "../../models/trees";

const TREES: Species[] = ["whiteoak", "redoak", "shagbark", "redcedar", "sweetgum"];
const sheet = plain(paint("#8d9aa0", { rough: 0.55, coat: 0.1, metal: 0.25 }));
const pale = plain(paint("#b9b7ae", { rough: 0.6, coat: 0.08, metal: 0.2 }));
const roofing = plain(paint("#5c666b", { rough: 0.6, coat: 0.1, metal: 0.3 }));

/** Level where the plant stands, then hills, with the quarry's benches cut into the one behind. */
const noise = new Noise3(11);
const QUARRY = { x: -330, z: -520 } as const;
function height(x: number, z: number): number {
  const far = Math.hypot(x * 0.8, z);
  const rise = smoothstep(230, 900, far) * (z < 40 ? 1 : 0.35);
  let y = rise * (46 + 40 * noise.fbm(x / 420, 3, z / 420, 4));
  const pit = Math.hypot((x - QUARRY.x) / 250, (z - QUARRY.z) / 170);
  if (pit < 1.25) y = Math.min(y, 6 + 14 * Math.floor(Math.max(0, pit * 5.2 - 0.6)) + 14 * smoothstep(0.86, 1, (pit * 5.2 - 0.6) % 1));
  return y - 0.05;
}
const dug = (x: number, z: number) => smoothstep(1.32, 1.18, Math.hypot((x - QUARRY.x) / 250, (z - QUARRY.z) / 170));
const yard = (x: number, z: number) => smoothstep(1, 0.8, Math.max(Math.abs(x + 5) / 235, Math.abs(z + 25) / 120) + 0.06 * noise.noise(x / 24, 1, z / 24));

/** A gallery with a belt in it, on trestles, from one place up to another. */
function gallery(g: THREE.Object3D, a: V3, b: V3, w = 3.2, legs = 3) {
  const d = b.clone().sub(a);
  const flat = Math.hypot(d.x, d.z);
  const m = box(g, pale, d.length(), 3, w, (a.x + b.x) / 2, (a.y + b.y) / 2, (a.z + b.z) / 2);
  m.rotation.set(0, -Math.atan2(d.z, d.x), Math.atan2(d.y, flat), "YZX");
  for (let i = 1; i <= legs; i++) {
    const p = a.clone().lerp(b, i / (legs + 1));
    const foot = height(p.x, p.z);
    const across = v3(-d.z, 0, d.x).normalize();
    for (const s of [-1, 1]) hbeam(g, girder, p.clone().setY(foot).addScaledVector(across, s * (1.6 + (p.y - foot) * 0.09)), p.clone().addScaledVector(across, s * 1.4), 0.4, 0.4);
    for (let y = foot + 5; y < p.y - 3; y += 7) bar(g, girder, p.clone().setY(y).addScaledVector(across, -2.4), p.clone().setY(y + 4).addScaledVector(across, 2.4), 0.12, 5);
  }
}
/** A concrete silo with its head house and handrail. */
function silo(g: THREE.Object3D, x: number, z: number, r: number, h: number, head = 5) {
  turn(g, concrete, [[r, -0.5], [r, h], [r + 0.25, h], [r + 0.25, h + 0.5], [0, h + 0.7]], x, 0, z, { seg: 64 });
  if (head) box(g, sheet, r * 0.9, head, r * 0.8, x, h + head / 2 + 0.5, z);
  for (let i = 0; i < 24; i++) {
    const [a, b] = [(i * TAU) / 24, ((i + 1) * TAU) / 24];
    bar(g, railing, v3(x + r * Math.cos(a), h + 1.6, z + r * Math.sin(a)), v3(x + r * Math.cos(b), h + 1.6, z + r * Math.sin(b)), 0.05, 4);
  }
}
/** A clad hall with a low gabled roof and a band of ribs. */
function hall(g: THREE.Object3D, x: number, z: number, w: number, h: number, d: number, mat = sheet) {
  box(g, mat, w, h, d, x, h / 2, z);
  box(g, roofing, w + 0.8, 0.8, d + 0.8, x, h + 0.2, z);
  for (let i = 0; i <= w / 6; i++) box(g, roofing, 0.25, h, 0.2, x - w / 2 + (i * w) / Math.floor(w / 6), h / 2, z + d / 2 + 0.05);
  box(g, concrete, w + 0.3, 2.2, d + 0.3, x, 1.1, z);
}

export interface Works {
  group: THREE.Group;
  /** Where lamps hang. */
  lamps: V3[];
}
/** Builds a step at a time. Wait between them, and the page goes on breathing. */
export async function makeWorks(light: boolean, breathe: () => Promise<void>): Promise<Works> {
  const group = new THREE.Group();
  const lamps: V3[] = [];
  const g = new THREE.Group();
  const windows: [V3, number, number][] = [];
  const r = rng(8);

  fromAfar(() => {
    // Raw mill, bag filter and stack, at the end of the preheater's fan duct.
    hall(g, -118, -8, 24, 38, 18);
    hall(g, -118, 14, 14, 20, 16, pale);
    for (let i = 0; i < 5; i++) {
      const x = -94.5 - i * 4.4;
      box(g, casing, 4.2, 9, 9, x, 13.5, 24);
      turn(g, casing, [[0.5, 4.6], [2.9, 9]], x, 0, 24, { seg: 4 });
      for (const s of [-1, 1]) hbeam(g, girder, v3(x, 0, 24 + s * 4.2), v3(x, 9.2, 24 + s * 4.2), 0.35, 0.35);
    }
    turn(g, concrete, [[3.6, -0.5], [2.5, 96], [2.2, 96]], -134, 0, -34, { seg: 40 });
    for (const y of [48, 92]) turn(g, railing, [[3.9 - y * 0.0115 + 0.2, y], [3.9 - y * 0.0115 + 0.2, y + 1.1]], -134, 0, -34, { seg: 32 });
    lamps.push(v3(-134, 97, -34), v3(-134, 50, -30.6));
    // Raw meal silo, with its elevator over to the tower.
    silo(g, -92, -46, 10, 62, 6);
    gallery(g, v3(-88, 66, -40), v3(-62, 96, -6), 2.2, 0);
    // Stone hall and the belt that comes down from the quarry.
    turn(g, pale, [[30, 0], [30, 5], [24, 14], [13, 20.5], [0, 23]], -190, 0, -96, { seg: 64 });
    gallery(g, v3(-262, 34, -330), v3(-190, 26, -96), 3, 6);
    gallery(g, v3(-176, 6, -80), v3(-122, 34, -14), 2.8, 2);
    // Clinker silo at the end of the pan conveyor.
    const end = beltAt(BELT.count * BELT.pitch, v3());
    box(g, sheet, 9, 14, 8, end.x + 4, 7, 0);
    turn(g, concrete, [[17, -0.5], [17, 27], [17.3, 27], [2.6, 36], [0, 36]], 150, 0, -40, { seg: 72 });
    box(g, sheet, 8, 5, 7, 150, 38, -40);
    gallery(g, v3(end.x + 6, 12, -2), v3(147, 38, -38), 3, 2);
    // Finish mills, cement silos and the load-out.
    hall(g, 118, -118, 46, 24, 24);
    hall(g, 84, -118, 18, 33, 20, pale);
    for (let i = 0; i < 3; i++) for (let k = 0; k < 2; k++) silo(g, 26 + i * 17, -112 - k * 17, 7.6, 46, i === 1 ? 4 : 0);
    box(g, sheet, 50, 4, 5, 43, 49, -120);
    // Coal mill, and the control building by the burner.
    hall(g, 58, -40, 14, 26, 12, pale);
    turn(g, casing, [[3.2, 8], [3.2, 18], [0.6, 23]], 72, 0, -38, { seg: 24 });
    box(g, pale, 26, 15, 12, 12, 7.5, -42);
    box(g, roofing, 26.8, 0.7, 12.8, 12, 15.2, -42);
    for (let f = 0; f < 4; f++) for (let i = 0; i < 7; i++) if (r() > 0.25) windows.push([v3(1.6 + i * 3.45, 2 + f * 3.6, -35.94), 2.3, 1.5]);
    for (const [x, z, w, h] of [[118, -105.8, 44, 24], [-118, 1.1, 22, 38]] as const) for (let i = 0; i < w / 5; i++) for (let y = 5; y < h - 3; y += 9) if (r() > 0.45) windows.push([v3(x - w / 2 + 2.4 + i * 5, y, z + 0.06), 1.8, 1.1]);
  });
  await breathe();
  group.add(settle(g, { mudTop: 2, mudBottom: 0, mud: 0.4, dust: 0.9 }));
  await breathe();

  /* ---------- Lit windows ---------- */
  const lit = new THREE.InstancedMesh(new THREE.PlaneGeometry(1, 1), new THREE.MeshBasicMaterial({ color: new THREE.Color("#ffc873").multiplyScalar(2.4) }), windows.length);
  windows.forEach(([p, w, h], i) => lit.setMatrixAt(i, new THREE.Matrix4().makeScale(w, h, 1).setPosition(p)));
  group.add(lit);

  /* ---------- Ground and roads ---------- */
  group.add(land({ kind: "grass", radius: 2600, height, worn: { kind: "gravel", at: (x, z) => Math.max(yard(x, z), dug(x, z)) } }));
  await breathe();
  group.add(road([[-420, 96], [-200, 62], [-60, 46], [80, 44], [240, 66], [460, 150]], { lanes: 2, height, lift: 0.1 }));
  group.add(road([[-60, 46], [-68, 20], [-76, -26], [-40, -72], [60, -78], [130, -76], [172, -30], [150, 20], [80, 44]], { lanes: 1, width: 7, marks: false, concrete: true, height, lift: 0.08 }));
  await breathe();

  /* ---------- Woods ---------- */
  const count = light ? 130 : 620;
  const options = { ...DISTANT, variants: light ? 1 : 2, seed: 4 };
  await prepareTrees(TREES, options);
  const woods = makeForest(
    belt({ near: 190, far: 760, count, mix: TREES, seed: 21, height, where: (x, z) => yard(x, z) < 0.05 && dug(x, z) < 0.05 && z < 30 + Math.abs(x) * 0.25 && Math.abs(z - 62) > 14 && noise.noise(x / 90, 7, z / 90) > -0.25 }),
    options,
  );
  group.add(woods.group);
  await breathe();

  /* ---------- Where lamps hang ---------- */
  const { x, z, floors } = TOWER;
  for (const y of floors) for (const a of x) for (const b of [z[0], z[2]]) lamps.push(v3(a + 1, y + 3.4, b));
  for (let i = 0; i < 9; i++) lamps.push(v3(43 + i * 3.4, 12.6, i % 2 ? 7 : -6));
  for (const p of [-160, -110, -60, -10, 40, 90, 140, 190]) lamps.push(v3(p, 9, 54 - Math.abs(p) * 0.02));
  for (const [a, b] of [[-25.3, 5], [2.5, 6], [31.5, 6], [-4, 9]] as const) lamps.push(v3(a, 14.4 - a * 0.035, b));
  for (const [a, y, b] of [[118, 25, -105], [84, 34, -107], [43, 52, -116], [150, 41, -36], [-118, 39, 2], [-92, 69, -40], [58, 27, -33], [96, 15, 5]] as const) lamps.push(v3(a, y, b));
  return { group, lamps };
}

/** Lamps as a camera sees them from afar: a bright core in a little halo. */
export function glows(at: V3[], color: string, size: number): THREE.Points {
  const g = new THREE.BufferGeometry().setFromPoints(at);
  const m = new THREE.ShaderMaterial({
    name: "lamps",
    transparent: true,
    depthWrite: false,
    blending: THREE.AdditiveBlending,
    uniforms: { uColor: { value: new THREE.Color(color) }, uSize: { value: size } },
    vertexShader: "uniform float uSize; void main() { vec4 p = modelViewMatrix * vec4(position, 1.0); gl_Position = projectionMatrix * p; gl_PointSize = clamp(uSize * projectionMatrix[1][1] / -p.z, 5.0, 90.0); }",
    fragmentShader: "uniform vec3 uColor; void main() { float d = length(gl_PointCoord - 0.5) * 2.0; if (d > 1.0) discard; gl_FragColor = vec4(uColor * (1.2 * exp(-d * d * 60.0) + 0.3 * exp(-d * 5.0)) * (1.0 - d), 1.0); }",
  });
  const points = new THREE.Points(g, m);
  points.renderOrder = 6;
  return points;
}

const NOISE = `
float hash(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float smooth2(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f); return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y); }
float fbm(vec2 p) { float a = 0.5, s = 0.0; for (int i = 0; i < 6; i++) { s += a * smooth2(p); p = mat2(1.6, 1.2, -1.2, 1.6) * p; a *= 0.5; } return s; }`;
/** Thin high cloud, lit from under by the low sun: gold towards it, mauve away from it. */
export function clouds(sunward: V3) {
  const m = new THREE.ShaderMaterial({
    name: "high cloud",
    side: THREE.BackSide,
    transparent: true,
    depthWrite: false,
    uniforms: { uSun: { value: sunward }, uTime: { value: 0 } },
    vertexShader: "varying vec3 vDir; void main() { vDir = position; vec4 p = projectionMatrix * vec4(mat3(viewMatrix) * position, 1.0); gl_Position = p.xyww; }",
    fragmentShader: `uniform vec3 uSun; uniform float uTime; varying vec3 vDir; ${NOISE}
void main() {
  vec3 d = normalize(vDir);
  if (d.y < 0.012) discard;
  // Cloud 8 km up drifts at some 25 m/s.
  vec2 p = d.xz / (d.y + 0.06) + vec2(uTime * 0.003, 0.0);
  vec2 q = mat2(0.8, 0.6, -0.6, 0.8) * p * vec2(0.55, 1.5);
  float bank = fbm(q * 0.6 + 3.0 * fbm(p * 0.35));
  float wisp = fbm(q * vec2(1.4, 5.0) + 2.0 * bank);
  float body = smoothstep(0.38, 0.62, bank) * (0.4 + 0.8 * smoothstep(0.3, 0.75, wisp));
  float near = pow(max(dot(d, uSun), 0.0), 7.0);
  vec3 lit = mix(vec3(0.30, 0.17, 0.24), vec3(2.6, 0.85, 0.22), near);
  gl_FragColor = vec4(lit * (0.7 + 0.6 * wisp), clamp(body, 0.0, 1.0) * smoothstep(0.012, 0.09, d.y) * 0.85);
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}`,
  });
  const mesh = new THREE.Mesh(new THREE.SphereGeometry(10, 32, 16), m);
  mesh.frustumCulled = false;
  mesh.renderOrder = -1;
  return { mesh, drift: (seconds: number) => void (m.uniforms.uTime!.value = seconds) };
}

/** Light on the ground under the lamps of the yard. */
export function pools(lamps: V3[]): THREE.InstancedMesh {
  const m = new THREE.ShaderMaterial({
    name: "lamplight",
    transparent: true,
    depthWrite: false,
    blending: THREE.AdditiveBlending,
    vertexShader: "varying vec2 vAt; void main() { vAt = position.xz; gl_Position = projectionMatrix * viewMatrix * instanceMatrix * vec4(position, 1.0); }",
    fragmentShader: "varying vec2 vAt; void main() { float d = length(vAt); gl_FragColor = vec4(vec3(1.0, 0.72, 0.4) * 0.42 * pow(max(0.0, 1.0 - d), 2.0), 1.0); }",
  });
  const mesh = new THREE.InstancedMesh(new THREE.CircleGeometry(1, 40).rotateX(-Math.PI / 2), m, lamps.length);
  lamps.forEach((p, i) => mesh.setMatrixAt(i, new THREE.Matrix4().makeScale(19, 1, 19).setPosition(p.x, 0.22, p.z)));
  mesh.frustumCulled = false;
  return mesh;
}
