/**
 * What stands on the cement map: a small kiln line for each plant, the column of what its records allow, and glyphs for
 * terminals and fly ash. Each kind is one instanced draw.
 */
import * as THREE from "three";
import { mergeGeometries } from "three/examples/jsm/utils/BufferGeometryUtils.js";
import { paper } from "../../models/paper";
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

/** How near a mark is to the reader, 0 over the whole country and 1 beside a plant, for a vertex shader of instances. */
const NEARNESS = "(1.0 - smoothstep(74.0, 135.0, -(viewMatrix * instanceMatrix[3]).z))";
const vec3 = (v: THREE.Vector3) => `vec3(${v.toArray().map((n) => n.toFixed(4)).join(", ")})`;
/**
 * Paint for the kiln lines of the map. From afar a kiln is a stroke of fire, and that is all one can make out of a plant.
 * Close by it is a shell of steel, hottest at the burner, whose light falls on the piers, the cooler and the silos.
 */
export function lineWork(): THREE.MeshStandardMaterial {
  const m = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.7, metalness: 0.1, flatShading: true });
  m.onBeforeCompile = (s) => {
    s.vertexShader = `varying vec3 vOwn, vOut; varying float vNear;\n${s.vertexShader}`.replace("#include <begin_vertex>", `#include <begin_vertex>\n  vOwn = position; vOut = normal; vNear = ${NEARNESS};`);
    s.fragmentShader = `varying vec3 vOwn, vOut; varying float vNear;\n${s.fragmentShader}`.replace(
      "#include <emissivemap_fragment>",
      `#include <emissivemap_fragment>
  {
    vec3 a = ${vec3(HIGH)}, b = ${vec3(LOW)} - a, p = vOwn - a;
    float t = dot(p, b) / dot(b, b);
    float shell = step(distance(p, t * b), 0.1345) * step(-0.001, t) * step(t, 1.001);
    float fire = shell * step(0.72, t) * step(t, 0.97) * (1.0 - vNear);
    float heat = smoothstep(0.3, 1.0, t);
    vec3 lamp = vec3(1.12, 0.3, 0.42) - vOwn;
    float falls = max(dot(normalize(vOut), normalize(lamp)), 0.0) / (0.3 + 3.2 * dot(lamp, lamp));
    totalEmissiveRadiance += vNear * (shell * heat * heat * mix(vec3(0.34, 0.03, 0.006), vec3(1.5, 0.36, 0.05), heat * heat) + (1.0 - shell) * falls * diffuseColor.rgb * vec3(1.5, 0.55, 0.14));
    totalEmissiveRadiance = mix(totalEmissiveRadiance, ${vec3(new THREE.Vector3(...new THREE.Color("#ff6a14").toArray()).multiplyScalar(2.6))}, fire);
    diffuseColor.rgb *= 1.0 - fire;
  }`,
    );
  };
  return m;
}
/** The shadow that a thing throws on level ground, as a picture: `x`, `z`, `w` and `d` say where it lies round the thing's foot. */
export function shadowOf(shape: THREE.BufferGeometry, sun: THREE.Vector3, dots = 40) {
  const at = shape.attributes.position!;
  const flat = Array.from({ length: at.count }, (_, i) => [at.getX(i) - (at.getY(i) * sun.x) / sun.y, at.getZ(i) - (at.getY(i) * sun.z) / sun.y] as const);
  const [x, z] = [0, 1].map((k) => Math.min(...flat.map((p) => p[k]!)) - 0.1) as [number, number];
  const [w, d] = [0, 1].map((k) => Math.max(...flat.map((p) => p[k]!)) + 0.1 - [x, z][k]!) as [number, number];
  const picture = paper(Math.ceil(w * dots), Math.ceil(d * dots));
  const g = picture.getContext("2d")!;
  // All triangles in one path would cancel each other out where they turn different ways, so each is filled by itself.
  for (let i = 0; i < flat.length; i += 3) {
    g.beginPath();
    for (const [px, pz] of flat.slice(i, i + 3)) g.lineTo((px - x) * dots, (pz - z) * dots);
    g.fill();
  }
  return { picture, x, z, w, d };
}
/** A kiln line in miniature, with the proportions of the large one: tower, kiln on its piers, cooler, silos and stack. `lineWork` has the fire of the kiln in its paint. */
export function kilnLine(band = true): { body: THREE.BufferGeometry; hot: THREE.BufferGeometry } {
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
  const lamps: THREE.BufferGeometry[] = [...(band ? [along(0.72, 0.97, 0.134, "#ff6a14", 20)] : []), round(0.025, 0.025, 0.06, -2.3, 2.63, -0.55, "#ff4020", 6)];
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
/** A port that takes cement in: a bulk carrier at the quay, the unloader that sucks it out, and the silos it goes to. */
export function harbour(): { body: THREE.BufferGeometry; hot: THREE.BufferGeometry } {
  const [steel, stone, sheet, hull, deck, red] = ["#d8a23a", "#b3b1a8", "#e4e8ea", "#1f3b52", "#7f3d30", "#8c2f27"];
  const parts: THREE.BufferGeometry[] = [box(3.6, 0.16, 0.95, 0, 0.08, -0.62, stone)];
  // The ship: sections from stern to bow, each half as wide as its row says at the keel, the waterline and the deck.
  const rows = [
    [-1.75, 0.1, 0.24, 0.27, 0.4],
    [-1.6, 0.2, 0.29, 0.29, 0.4],
    [-1.2, 0.27, 0.3, 0.3, 0.4],
    [1.0, 0.27, 0.3, 0.3, 0.4],
    [1.4, 0.16, 0.22, 0.27, 0.44],
    [1.68, 0.03, 0.07, 0.17, 0.5],
    [1.82, 0.005, 0.01, 0.03, 0.54],
  ] as const;
  const skin = (from: 0 | 1, color: string) => {
    const at: number[] = [];
    const corner = (r: (typeof rows)[number], level: number, side: number) => [r[0], level === 0 ? 0 : level === 1 ? 0.14 : r[4], 0.18 + side * r[(level + 1) as 1 | 2 | 3]];
    for (let i = 1; i < rows.length; i++)
      for (const side of [-1, 1]) {
        const [a, b, c, d] = [corner(rows[i - 1]!, from, side), corner(rows[i]!, from, side), corner(rows[i]!, from + 1, side), corner(rows[i - 1]!, from + 1, side)];
        at.push(...(side > 0 ? [a, b, c, a, c, d] : [a, c, b, a, d, c]).flat());
      }
    if (from) for (let i = 1; i < rows.length; i++) {
      const [a, b, c, d] = [corner(rows[i - 1]!, 2, 1), corner(rows[i]!, 2, 1), corner(rows[i]!, 2, -1), corner(rows[i - 1]!, 2, -1)];
      at.push(...[a, b, c, a, c, d].flat());
    }
    const [e, f, g, h] = [corner(rows[0]!, from, -1), corner(rows[0]!, from, 1), corner(rows[0]!, from + 1, 1), corner(rows[0]!, from + 1, -1)];
    at.push(...[e, f, g, e, g, h].flat());
    const shape = new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
    shape.setAttribute("uv", new THREE.Float32BufferAttribute(new Float32Array((at.length / 3) * 2), 2));
    shape.computeVertexNormals();
    return paint(shape, color);
  };
  parts.push(skin(0, red), skin(1, hull));
  // Hatches, the bridge aft with its funnel, and the mast.
  for (const x of [-0.72, -0.26, 0.2, 0.66]) parts.push(box(0.36, 0.06, 0.38, x, 0.43, 0.18, deck));
  parts.push(box(0.34, 0.34, 0.46, -1.3, 0.57, 0.18, sheet), box(0.26, 0.12, 0.56, -1.28, 0.8, 0.18, sheet), box(0.14, 0.24, 0.16, -1.52, 0.62, 0.18, red), box(0.03, 0.34, 0.03, 1.5, 0.64, 0.18, sheet));
  // The unloader on its portal, with its arm over the open hatch and the pipe down into it.
  for (const x of [0.02, 0.38]) for (const z of [-0.5, -0.24]) parts.push(box(0.05, 0.72, 0.05, x, 0.5, z, steel));
  parts.push(box(0.46, 0.07, 0.36, 0.2, 0.88, -0.37, steel), box(0.3, 0.22, 0.26, 0.2, 1.02, -0.4, sheet), box(0.07, 0.08, 0.86, 0.2, 1.2, -0.05, steel), box(0.05, 0.86, 0.05, 0.2, 0.8, 0.34, steel));
  // The belt along the quay and the silos.
  parts.push(box(1.5, 0.05, 0.1, -0.5, 0.5, -0.62, sheet));
  for (const x of [-1.5, -1.02, 1.1, 1.52]) parts.push(round(0.21, 0.21, 1.15, x, 0.72, -0.74, stone, 18), round(0.05, 0.21, 0.12, x, 1.35, -0.74, sheet, 18));
  parts.push(box(3.1, 0.06, 0.09, 0, 1.45, -0.74, sheet), box(0.12, 1.4, 0.12, -0.72, 0.75, -0.86, steel));
  const lamps = [-1.4, -1.28, -1.16].map((x) => box(0.05, 0.035, 0.02, x, 0.8, 0.47, "#ffe2a8"));
  for (const x of [-1.5, -0.4, 0.7, 1.52]) lamps.push(box(0.05, 0.05, 0.05, x, 0.42, -0.2, "#bfe6ff"));
  lamps.push(box(0.04, 0.04, 0.04, 0.2, 1.3, -0.4, "#ff5030"));
  return { body: mergeGeometries(parts), hot: mergeGeometries(lamps) };
}
/** Marks in one town would stand inside one another, so each steps aside from the ones before it. */
export function spread(feet: THREE.Vector3[], gap: number, place: (x: number, z: number) => THREE.Vector3) {
  feet.forEach((f, i) => {
    for (let tries = 0; tries < 24; tries++) {
      const near = feet.slice(0, i).find((g) => Math.hypot(g.x - f.x, g.z - f.z) < gap);
      if (!near) break;
      const a = tries * 2.4 + i;
      f.copy(place(f.x + Math.cos(a) * 2, f.z + Math.sin(a) * 2));
    }
  });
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
export function columns(feet: THREE.Vector3[], go = new THREE.Color(0.07, 0.86, 0.68)): Columns {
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
    uniforms: { uTall: { value: 0.0165 }, uWide: { value: 1.35 }, uGo: { value: go } },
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
uniform vec3 uGo; varying float vY, vLow, vHigh, vLit, vBad, vEdge;
void main() {
  float w = max(fwidth(vY), 1e-4);
  float solid = 1.0 - smoothstep(vLow - w, vLow + w, vY);
  float rim = 1.0 - smoothstep(1.2 * w, 2.4 * w, vHigh - vY);
  float cut = (1.0 - smoothstep(1.0 * w, 2.0 * w, abs(vY - vLow))) * step(0.01, vLow);
  vec3 no = vec3(1.25, 0.12, 0.04);
  vec3 c = mix(mix(vec3(0.34, 0.46, 0.52), uGo, vLit), no, vBad);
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

/** Light that a plant throws on the land round it. With `far` it is a sign for plants seen from afar, and goes out close by. */
export function glows(at: THREE.Vector3[], size: number[], far = false): THREE.InstancedMesh {
  const m = new THREE.ShaderMaterial({
    name: "kiln glow",
    transparent: true,
    depthWrite: false,
    depthTest: false,
    blending: THREE.AdditiveBlending,
    vertexShader: `varying vec2 vAt; varying float vOn; void main() { vAt = position.xz; vOn = ${far ? `1.0 - ${NEARNESS}` : "1.0"}; gl_Position = projectionMatrix * viewMatrix * instanceMatrix * vec4(position, 1.0); }`,
    fragmentShader: "varying vec2 vAt; varying float vOn; void main() { if (vOn <= 0.0) discard; float d = length(vAt); float a = max(0.0, 1.0 - d); gl_FragColor = vec4(vec3(1.0, 0.36, 0.08) * (0.42 * a * a * a + 0.75 * exp(-d * d * 34.0)) * vOn, 1.0); }",
  });
  const mesh = new THREE.InstancedMesh(new THREE.CircleGeometry(1, 32).rotateX(-Math.PI / 2), m, at.length);
  at.forEach((p, i) => mesh.setMatrixAt(i, new THREE.Matrix4().makeScale(size[i]!, 1, size[i]!).setPosition(p.x, p.y + 0.15, p.z)));
  mesh.frustumCulled = false;
  mesh.renderOrder = 2;
  return mesh;
}

/** What takes the glow's place close by: the burner's light on the ground under the kiln's hot end and the cooler. It lies under the plant, and is drawn before it. */
export function pools(at: THREE.Vector3[], size: number[]): THREE.InstancedMesh {
  const m = new THREE.ShaderMaterial({
    name: "kiln pool",
    // Among the solid things, which are drawn first, and after the ground.
    transparent: false,
    depthWrite: false,
    depthTest: false,
    blending: THREE.AdditiveBlending,
    vertexShader: `varying vec2 vAt; varying float vOn; void main() { vAt = position.xz; vOn = ${NEARNESS}; gl_Position = projectionMatrix * viewMatrix * instanceMatrix * vec4(position, 1.0); }`,
    fragmentShader: "varying vec2 vAt; varying float vOn; void main() { float a = max(0.0, 1.0 - length(vAt)); if (vOn * a <= 0.0) discard; gl_FragColor = vec4(vec3(0.42, 0.13, 0.025) * a * a * vOn, 1.0); }",
  });
  const mesh = new THREE.InstancedMesh(new THREE.CircleGeometry(1, 32).rotateX(-Math.PI / 2), m, at.length);
  at.forEach((p, i) => mesh.setMatrixAt(i, new THREE.Matrix4().makeScale(size[i]! * 1.7, 1, size[i]! * 1.05).setPosition(p.x + 1.05 * size[i]!, p.y + 0.1, p.z + 0.2 * size[i]!)));
  mesh.frustumCulled = false;
  mesh.renderOrder = 1;
  return mesh;
}

/** A ready-mix yard in miniature: the cement silo, the bins with their belt, and the bay that a truck stands in. */
function yard(): THREE.BufferGeometry {
  const [sheet, steel, belt] = ["#eef1ea", "#7f8f86", "#d9c04e"];
  const parts = [round(0.13, 0.13, 0.62, -0.16, 0.62, 0, sheet, 12), round(0.02, 0.13, 0.09, -0.16, 0.975, 0, sheet, 12), round(0.13, 0.04, 0.16, -0.16, 0.23, 0, steel, 12)];
  parts.push(box(0.36, 0.3, 0.26, 0.2, 0.52, 0, steel), box(0.3, 0.12, 0.2, 0.2, 0.31, 0, belt));
  for (const x of [0.05, 0.35]) parts.push(box(0.035, 0.37, 0.2, x, 0.185, 0, steel));
  parts.push(paint(new THREE.BoxGeometry(0.72, 0.045, 0.08).rotateZ(-0.76).translate(0.62, 0.42, 0), belt));
  return mergeGeometries(parts);
}
/**
 * All the yards of the country: lights from afar, and small yards round the plant that the reader looks at, as far as one
 * can tell them from lights.
 */
export function mixYards(at: THREE.Vector3[], tint: THREE.Color, dots: THREE.IUniform<number>) {
  const REACH = 55;
  const [grown, near, focus] = [{ value: 0 }, { value: 0 }, { value: new THREE.Vector3() }];
  const body = `float body = uNear * (1.0 - smoothstep(${(REACH * 0.7).toFixed(1)}, ${REACH.toFixed(1)}, distance(place.xz, uFocus.xz)));`;
  // Those further east follow a little later, as with every other layer.
  const come = "float k = clamp(uGrown * 1.5 - 0.5 * (east + 230.0) / 460.0, 0.0, 1.0); k *= k * (3.0 - 2.0 * k);";
  const lights = new THREE.Points(
    new THREE.BufferGeometry().setFromPoints(at.map((p) => p.clone().setY(p.y + 0.3))),
    new THREE.ShaderMaterial({
      name: "yard lights",
      transparent: true,
      depthWrite: false,
      blending: THREE.AdditiveBlending,
      uniforms: { uGrown: grown, uNear: near, uFocus: focus, uDots: dots, uTint: { value: tint } },
      vertexShader: `
uniform float uGrown, uNear, uDots; uniform vec3 uFocus; varying float vLight;
void main() {
  vec3 place = position; ${body}
  // Where the yard itself is seen, its light is only the pool that it stands in.
  vec4 eye = modelViewMatrix * vec4(position - vec3(0.0, 0.25 * body, 0.0), 1.0);
  float east = position.x; ${come}
  float wide = 1.9 * uDots / -eye.z;
  // Beside a plant the lights beyond the yards keep to a few pixels.
  gl_PointSize = mix(max(wide, 3.0), min(wide, 9.0), uNear * (1.0 - body)) * k;
  vLight = k * min(1.0, wide / 3.0) * mix(1.0, 0.16, body);
  gl_Position = projectionMatrix * eye;
}`,
      fragmentShader: `
uniform vec3 uTint; varying float vLight;
void main() {
  float d = length(gl_PointCoord * 2.0 - 1.0), a = max(0.0, 1.0 - d);
  if (vLight * a <= 0.0) discard;
  gl_FragColor = vec4((uTint * 0.5 * a * a + mix(uTint, vec3(1.0), 0.6) * 1.2 * exp(-d * d * 26.0)) * vLight, 1.0);
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}`,
    }),
  );
  const paintwork = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.6, flatShading: true, emissive: tint.clone().multiplyScalar(0.07) });
  paintwork.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, { uGrown: grown, uNear: near, uFocus: focus });
    s.vertexShader = `uniform float uGrown, uNear; uniform vec3 uFocus;\n${s.vertexShader}`.replace("#include <begin_vertex>", `#include <begin_vertex>\n{ vec3 place = instanceMatrix[3].xyz; ${body} float east = place.x; ${come} transformed *= k * body; }`);
  };
  const small = new THREE.InstancedMesh(yard(), paintwork, at.length);
  const m = new THREE.Matrix4();
  /** Gives a body to the yards round these places. */
  const fill = (round: THREE.Vector3[]) => {
    let n = 0;
    at.forEach((p, i) => {
      // Each turned its own way, by its place in the list.
      if (round.some((f) => Math.hypot(f.x - p.x, f.z - p.z) < REACH)) small.setMatrixAt(n++, m.makeRotationY(i * 2.4).scale(new THREE.Vector3().setScalar(0.85)).setPosition(p));
    });
    small.count = n;
    small.instanceMatrix.needsUpdate = true;
  };
  fill([focus.value]);
  const group = new THREE.Group().add(lights, small);
  for (const o of [lights, small]) o.frustumCulled = false;
  lights.renderOrder = 3;
  const see = () => {
    group.visible = grown.value > 0;
    small.visible = near.value > 0;
  };
  see();
  return {
    group,
    grow(t: number) {
      grown.value = t;
      see();
    },
    close(t: number) {
      near.value = t;
      see();
    },
    /** For the way to another plant: call what it gives back with how far along it the reader is, 0 to 1. */
    round(to: THREE.Vector3) {
      const from = near.value > 0 ? focus.value.clone() : to;
      fill([from, to]);
      return (t: number) => void focus.value.lerpVectors(from, to, t);
    },
  };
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
