/**
 * What stands on the cement map: a small kiln line for each plant, the column of what its records allow, and glyphs for
 * terminals and fly ash. Each kind is one instanced draw.
 */
import * as THREE from "three";
import { mergeGeometries } from "three/examples/jsm/utils/BufferGeometryUtils.js";
import { clamp } from "./stage";

/** Fewer sides to everything round, for a phone. */
let coarse = false;
export const onPhone = (yes: boolean) => void (coarse = yes);
const sides = (n: number) => (coarse ? Math.max(6, Math.round(n * 0.5)) : n);

const paint = (g: THREE.BufferGeometry, color: string) => {
  const c = new THREE.Color(color);
  const flat = g.index ? g.toNonIndexed() : g;
  flat.deleteAttribute("uv");
  flat.setAttribute("color", new THREE.Float32BufferAttribute(Array.from({ length: flat.attributes.position!.count }, () => [c.r, c.g, c.b]).flat(), 3));
  return flat;
};
const box = (w: number, h: number, d: number, x: number, y: number, z: number, color: string) => paint(new THREE.BoxGeometry(w, h, d).translate(x, y, z), color);
const round = (r0: number, r1: number, h: number, x: number, y: number, z: number, color: string, seg = 12) => paint(new THREE.CylinderGeometry(r0, r1, h, sides(seg)).translate(x, y, z), color);

/** The kiln's axis, from the tower down to the cooler. */
const [HIGH, LOW] = [new THREE.Vector3(-1.05, 0.66, 0), new THREE.Vector3(1.05, 0.5, 0)];
const along = (from: number, to: number, r: number, color: string, seg = 14) => {
  const [a, b] = [HIGH.clone().lerp(LOW, from), HIGH.clone().lerp(LOW, to)];
  const g = new THREE.CylinderGeometry(r, r, a.distanceTo(b), sides(seg));
  g.applyQuaternion(new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), b.clone().sub(a).normalize()));
  const m = a.add(b).multiplyScalar(0.5);
  return paint(g.translate(m.x, m.y, m.z), color);
};

/** A kiln line in miniature, with the proportions of the large one: tower, kiln on its piers, cooler, silos and stack. */
export function kilnLine(): { body: THREE.BufferGeometry; hot: THREE.BufferGeometry } {
  const [steel, stone, sheet, shell, dark] = ["#5b7892", "#a8a59d", "#cfcdc4", "#93705a", "#3d4a56"];
  const parts: THREE.BufferGeometry[] = [];
  // Tower: four columns, a floor to each stage, braces, and a string of cyclones with their ducts.
  for (const x of [-1.76, -1.16]) for (const z of [-0.3, 0.3]) parts.push(box(0.055, 2.75, 0.055, x, 1.375, z, steel));
  for (let i = 0; i < 6; i++) {
    const y = 0.5 + i * 0.44;
    parts.push(box(0.7, 0.03, 0.7, -1.46, y, 0, dark));
    if (i === 5) break;
    if (!coarse) for (const z of [-0.3, 0.3]) for (const e of [-1, 1]) parts.push(paint(new THREE.BoxGeometry(0.022, 0.74, 0.022).rotateZ(e * 0.94).translate(-1.46, y + 0.22, z), steel));
    const side = i % 2 ? 0.13 : -0.13;
    parts.push(round(0.17, 0.17, 0.17, -1.46 + side, y + 0.3, side * 0.4, sheet), round(0.17, 0.035, 0.2, -1.46 + side, y + 0.115, side * 0.4, sheet), round(0.05, 0.05, 0.44, -1.46 - side, y + 0.22, side * 0.4, stone, 8));
  }
  parts.push(round(0.12, 0.12, 0.2, -1.33, 2.86, 0, sheet), round(0.12, 0.12, 0.2, -1.6, 2.86, 0, sheet));
  // The duct that brings the gas down to the fan, and the lift for the meal.
  parts.push(paint(new THREE.CylinderGeometry(0.06, 0.06, 2.5, 10).rotateZ(-0.12).translate(-1.95, 1.6, 0.02), sheet), box(0.13, 2.95, 0.13, -1.46, 1.475, -0.42, stone));
  parts.push(along(0, 1, 0.13, shell, 20));
  for (const t of [0.14, 0.5, 0.86]) {
    parts.push(along(t - 0.016, t + 0.016, 0.168, dark, 20));
    const top = 0.52 - t * 0.14;
    parts.push(box(0.2, top - 0.06, 0.42, HIGH.x + (LOW.x - HIGH.x) * t, (top - 0.06) / 2, 0, stone));
  }
  parts.push(along(0.42, 0.45, 0.19, "#e0b23a", 20));
  // The hot-air duct over the kiln, the hood, and the cooler on its legs with its vent.
  parts.push(paint(new THREE.CylinderGeometry(0.05, 0.05, 2.25, 10).rotateZ(Math.PI / 2 - 0.09).translate(0, 0.95, -0.24), sheet));
  parts.push(box(0.24, 0.66, 0.42, 1.15, 0.46, 0, "#b98a62"), box(0.95, 0.2, 0.34, 1.7, 0.3, 0, sheet));
  for (const x of [1.4, 1.7, 2]) for (const z of [-0.13, 0.13]) parts.push(box(0.04, 0.2, 0.04, x, 0.1, z, steel));
  parts.push(round(0.05, 0.05, 0.5, 1.95, 0.62, -0.05, sheet, 8));
  // Clinker and cement silos with the belt that fills them, the raw mill and the stack.
  for (const x of [0.12, 0.56, 1]) parts.push(round(0.2, 0.2, 1.2, x, 0.6, -0.88, stone, 18), round(0.06, 0.2, 0.06, x, 1.23, -0.88, sheet, 18));
  parts.push(box(1.2, 0.09, 0.14, 0.56, 1.32, -0.88, sheet));
  parts.push(paint(new THREE.BoxGeometry(1.35, 0.1, 0.1).rotateZ(-0.8).translate(1.62, 0.84, -0.88), sheet));
  parts.push(box(0.46, 0.85, 0.42, -2.3, 0.425, 0, sheet), box(0.5, 0.05, 0.46, -2.3, 0.87, 0, dark));
  parts.push(round(0.06, 0.095, 2.6, -2.3, 1.3, -0.55, stone, 14), round(0.082, 0.085, 0.14, -2.3, 2.1, -0.55, "#c8553a", 14), round(0.072, 0.075, 0.14, -2.3, 2.4, -0.55, "#c8553a", 14));
  parts.push(paint(new THREE.SphereGeometry(0.46, 20, 8, 0, Math.PI * 2, 0, Math.PI / 2).translate(-0.62, 0, -1), stone));
  const lamps: THREE.BufferGeometry[] = [along(0.72, 0.97, 0.134, "#ff6a14", 20), round(0.025, 0.025, 0.06, -2.3, 2.63, -0.55, "#ff4020", 6)];
  for (let i = 0; i < 6; i++) lamps.push(box(0.04, 0.028, 0.02, -1.62 + (i % 3) * 0.16, 0.6 + i * 0.44, 0.35, "#ffd08a"));
  lamps.push(box(0.36, 0.02, 0.26, 1.42, 0.405, 0, "#d8541a"));
  return { body: mergeGeometries(parts), hot: mergeGeometries(lamps) };
}

/** A cement terminal: two silos on legs with a loading bay under them. */
export function depot(): THREE.BufferGeometry {
  const parts: THREE.BufferGeometry[] = [];
  for (const x of [-0.24, 0.24]) parts.push(round(0.22, 0.22, 0.85, x, 0.85, 0, "#ffffff", 14), round(0.05, 0.22, 0.14, x, 1.345, 0, "#dfe6ea", 14), round(0.22, 0.05, 0.22, x, 0.32, 0, "#cfd8de", 14));
  for (const x of [-0.42, 0.42]) for (const z of [-0.18, 0.18]) parts.push(box(0.05, 0.45, 0.05, x, 0.22, z, "#8b98a4"));
  return mergeGeometries(parts);
}
/** A heap of ash, steeper on one side. */
export function heap(): THREE.BufferGeometry {
  return paint(new THREE.ConeGeometry(1, 0.62, 20, 1).translate(0, 0.31, 0), "#ffffff");
}

export interface Columns {
  mesh: THREE.InstancedMesh;
  /** Bounds in thousands of tonnes, how brightly each stands out, and how badly its records clash. */
  low: Float32Array;
  high: Float32Array;
  lit: Float32Array;
  bad: Float32Array;
  /** Units of height to a thousand tonnes. */
  scale(tall: number): void;
  changed(): void;
}
/** What the records prove is solid; what they still allow is glass above it, up to a rim. */
export function columns(feet: THREE.Vector3[]): Columns {
  const n = feet.length;
  const g = new THREE.CylinderGeometry(1, 1, 1, 28, 1, true).translate(0, 0.5, 0);
  const own = [0, 1, 2, 3].map(() => new Float32Array(n)) as [Float32Array, Float32Array, Float32Array, Float32Array];
  const attributes = own.map((a) => new THREE.InstancedBufferAttribute(a, 1).setUsage(THREE.DynamicDrawUsage));
  ["aLow", "aHigh", "aLit", "aBad"].forEach((name, i) => g.setAttribute(name, attributes[i]!));
  const m = new THREE.ShaderMaterial({
    name: "proof",
    transparent: true,
    depthWrite: false,
    side: THREE.DoubleSide,
    uniforms: { uTall: { value: 0.0165 }, uWide: { value: 1.35 } },
    vertexShader: `
attribute float aLow, aHigh, aLit, aBad; uniform float uTall, uWide; varying float vY, vLow, vHigh, vLit, vBad, vEdge;
void main() {
  vLow = aLow * uTall; vHigh = aHigh * uTall; vLit = aLit; vBad = aBad; vY = position.y * vHigh;
  vec4 at = modelViewMatrix * instanceMatrix * vec4(position.x * uWide, vY, position.z * uWide, 1.0);
  vec3 n = normalize(normalMatrix * vec3(normal.x, 0.0, normal.z));
  vEdge = 1.0 - abs(dot(n, normalize(at.xyz)));
  gl_Position = projectionMatrix * at;
}`,
    fragmentShader: `
varying float vY, vLow, vHigh, vLit, vBad, vEdge;
void main() {
  float w = max(fwidth(vY), 1e-4);
  float solid = 1.0 - smoothstep(vLow - w, vLow + w, vY);
  float rim = 1.0 - smoothstep(1.2 * w, 2.4 * w, vHigh - vY);
  float cut = (1.0 - smoothstep(1.0 * w, 2.0 * w, abs(vY - vLow))) * step(0.01, vLow);
  vec3 go = vec3(0.07, 0.86, 0.68), no = vec3(1.25, 0.12, 0.04);
  vec3 c = mix(mix(vec3(0.34, 0.46, 0.52), go, vLit), no, vBad);
  float a = mix(0.07 + 0.30 * vEdge * vEdge, 0.70 + 0.25 * vEdge, solid);
  // At its foot it lets the plant show through.
  a *= mix(0.45, 1.0, smoothstep(0.0, 3.5, vY));
  a = max(a, max(rim, cut) * 0.95) * mix(0.42, 1.0, max(vLit, vBad));
  gl_FragColor = vec4(c * (0.55 + 0.7 * vEdge) + max(rim, cut) * c, a);
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}`,
  });
  const mesh = new THREE.InstancedMesh(g, m, n);
  feet.forEach((f, i) => mesh.setMatrixAt(i, new THREE.Matrix4().makeTranslation(f)));
  mesh.frustumCulled = false;
  mesh.renderOrder = 4;
  return {
    mesh,
    low: own[0],
    high: own[1],
    lit: own[2],
    bad: own[3],
    scale: (tall) => void (m.uniforms.uTall!.value = tall),
    changed: () => attributes.forEach((a) => (a.needsUpdate = true)),
  };
}

/** Light that a plant throws on the land round it. */
export function glows(at: THREE.Vector3[], size: number[]): THREE.InstancedMesh {
  const m = new THREE.ShaderMaterial({
    name: "kiln glow",
    transparent: true,
    depthWrite: false,
    depthTest: false,
    blending: THREE.AdditiveBlending,
    vertexShader: "varying vec2 vAt; void main() { vAt = position.xz; gl_Position = projectionMatrix * viewMatrix * instanceMatrix * vec4(position, 1.0); }",
    fragmentShader: "varying vec2 vAt; void main() { float d = length(vAt); float a = max(0.0, 1.0 - d); gl_FragColor = vec4(vec3(1.0, 0.36, 0.08) * (0.42 * a * a * a + 0.75 * exp(-d * d * 34.0)), 1.0); }",
  });
  const mesh = new THREE.InstancedMesh(new THREE.CircleGeometry(1, 32).rotateX(-Math.PI / 2), m, at.length);
  at.forEach((p, i) => mesh.setMatrixAt(i, new THREE.Matrix4().makeScale(size[i]!, 1, size[i]!).setPosition(p.x, p.y + 0.15, p.z)));
  mesh.frustumCulled = false;
  mesh.renderOrder = 2;
  return mesh;
}

/** One kind of mark at many places, which can grow out of the ground and go back into it. */
export function crowd(shape: THREE.BufferGeometry, material: THREE.Material, at: THREE.Vector3[], size: number[], colors?: THREE.Color[]) {
  const mesh = new THREE.InstancedMesh(shape, material, Math.max(1, at.length));
  mesh.count = at.length;
  mesh.frustumCulled = false;
  const m = new THREE.Matrix4();
  colors?.forEach((c, i) => mesh.setColorAt(i, c));
  let shown = -1;
  return {
    mesh,
    /** From 0, gone, to 1. Those further east follow a little later. */
    grow(t: number, across = 1) {
      if (t === shown) return;
      shown = t;
      mesh.visible = t > 0;
      at.forEach((p, i) => {
        const k = clamp(t * 1.5 - (0.5 * (p.x + 230)) / 460);
        const s = size[i]! * across * k * k * (3 - 2 * k);
        mesh.setMatrixAt(i, m.makeScale(s || 1e-4, s || 1e-4, s || 1e-4).setPosition(p));
      });
      mesh.instanceMatrix.needsUpdate = true;
    },
  };
}
