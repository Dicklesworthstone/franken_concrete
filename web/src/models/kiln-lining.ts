/**
 * The lining: rings of ISO 5417 wedge bricks (47 of shape B222 and 154 of B622 close a ring in this bore), and the crust of
 * clinker that coats them in the sintering zone. Both turn with the kiln. In the cutaway each layer is sawn back further than
 * the one inside it, and the sawn faces show the bricks that are passing through them.
 */
import * as THREE from "three";
import { Noise3, clamp01 } from "./kit";
import { SKYLIGHT, hot, hotShadow, opening, type Heat, type Hot } from "./kiln-heat";
import { KILN, coating, insideRadius } from "./kiln-dims";
import { isFar } from "./kiln-fuse";
import { TAU, add, revolve } from "./kiln-parts";

const R = KILN.bore / 2;
const FACE = R - KILN.brick.height;
const RINGS = KILN.brick.length + KILN.brick.joint;
const COUNT = KILN.brick.count.B222 + KILN.brick.count.B622;
export const BRICK_INSET = 0.32;
export const COAT_INSET = 0.64;
/** The part of the kiln whose crust is held in a texture, so that sawn faces and the surface agree. */
const [MAP0, MAP1, DEEP] = [42, 72, 0.4] as const;

const noise = new Noise3(7);
/** Thickness of the crust at `x` and at the angle `a` round the turning kiln: lumpy, and ridged across the kiln's axis. */
export function crust(x: number, a: number): number {
  const mean = coating(x);
  const [c, s] = [Math.cos(a), Math.sin(a)];
  const lump = noise.fbm(x * 0.55, 1.9 * c + 5, 1.9 * s, 3);
  const fine = noise.fbm(x * 2.6, 6.5 * c, 6.5 * s + 3, 3);
  return Math.max(0.002, mean * (1 + 0.75 * lump) + 0.045 * fine * clamp01(mean / 0.1));
}

const HEAD = `
${SKYLIGHT}
float hash1(float n) { return fract(sin(n) * 43758.5453); }
float turnOf(vec3 p) { float a = atan(p.z, p.y) / 6.2831853; float b = fract(a); return fwidth(a) <= fwidth(b) + 1e-5 ? a : b; }`;
const zoneColour = `
vec3 zone = vec3(0.46, 0.36, 0.25);
zone = mix(zone, vec3(0.5, 0.37, 0.235), step(${KILN.zones[0]!.to.toFixed(1)}, vR.x));
zone = mix(zone, vec3(0.26, 0.19, 0.14), step(${KILN.zones[1]!.to.toFixed(1)}, vR.x));
zone = mix(zone, vec3(0.2, 0.135, 0.095), step(${KILN.zones[2]!.to.toFixed(1)}, vR.x));
zone = mix(zone, vec3(0.5, 0.42, 0.32), step(${KILN.zones[3]!.to.toFixed(1)}, vR.x));
zone = mix(zone, vec3(0.55, 0.5, 0.42), step(${KILN.zones[4]!.to.toFixed(1)}, vR.x));`;
const brickLook = (open: boolean) => `
float rho0 = length(vR.yz), t = turnOf(vR);
float ring = floor(vR.x / ${RINGS.toFixed(3)} + 1e-4), j = t * ${COUNT.toFixed(1)} + floor(hash1(ring * 12.99) * 97.0) * 0.5 + 0.13;
float id = mod(floor(j), ${COUNT.toFixed(1)});
vec2 cell = vec2(fract(vR.x / ${RINGS.toFixed(3)} + 1e-4), fract(j));
float ds = min(cell.x, 1.0 - cell.x) * ${RINGS.toFixed(3)}, dt = min(cell.y, 1.0 - cell.y) * rho0 * ${(TAU / COUNT).toFixed(6)};
float endOn = abs(rN.x), sideOn = abs(dot(rN, vec3(0.0, -vR.z, vR.y) / rho0));
float gap = 1.0;
if (endOn < 0.6) gap = min(gap, ds);
if (sideOn < 0.6) gap = min(gap, dt);
float seam = (1.0 - smoothstep(0.0014, 0.0026 + px, gap)) * clamp(0.0075 / px, 0.0, 1.0);
bool monolith = vR.x > ${KILN.zones[4]!.to.toFixed(1)} || vR.x < ${KILN.zones[0]!.to.toFixed(1)};
if (monolith) seam = 0.0;
float v = monolith ? 0.5 : hash1(ring * 7.13 + id * 3.31);
bool steep = mod(id * 47.0, 201.0) < 47.0;
vec2 g2 = sideOn > 0.6 ? vR.xy : endOn > 0.6 ? vR.yz : vec2(vR.x, t * 14.0);
float grain = texture2D(uNoise, g2 * 3.1).b, blot = texture2D(uNoise, g2 * 0.7).r;
${zoneColour}
if (steep && !monolith) zone *= vec3(1.16, 1.1, 1.02);
diffuseColor.rgb = mix(zone * (0.72 + 0.5 * v) * (0.72 + 0.32 * grain + 0.28 * blot), vec3(0.018, 0.014, 0.012), seam * 0.9);
high = -0.0035 * seam + 0.0012 * grain + (sideOn < 0.6 && endOn < 0.6 ? 0.0022 * (v - 0.5) : 0.0);
rough = 0.92; metal = 0.0;
float coat = coatOf(vR.x), in_ = clamp((rho0 - ${FACE.toFixed(3)}) / ${KILN.brick.height.toFixed(3)}, 0.0, 1.0);
warm = mix(bedC(vR.x) * (1.0 - 1.35 * coat) + 40.0 * (v - 0.5), 300.0, pow(in_, 0.8));
shade = rho0 > ${(FACE + 0.002).toFixed(3)} ? 0.85 : skylight(vF, ${open});`;
const crustLook = (open: boolean, capped: boolean) => `
float rho0 = length(vR.yz), t = turnOf(vR);
vec2 g2 = ${capped ? "vec2(vR.x, rho0 * 1.7 + t * 3.0)" : "vec2(vR.x, t * 14.0)"};
float a1 = texture2D(uNoise, g2 * 0.33).r, a2 = texture2D(uNoise, g2 * 1.3 + 0.2).g, a3 = texture2D(uNoise, g2 * 3.7).b;
diffuseColor.rgb = mix(vec3(0.05, 0.047, 0.04), vec3(0.17, 0.135, 0.1), a2 * 0.7 + a3 * 0.4 - 0.1);
high = 0.02 * a2 + ${capped ? "0.003" : "0.009"} * a3; rough = 0.95; metal = 0.0;
float depth_ = clamp((rho0 - ${FACE.toFixed(3)} + coatOf(vR.x)) / max(0.03, coatOf(vR.x)), 0.0, 1.0);
bool back = rho0 > ${(FACE - 0.004).toFixed(4)};
warm = mix(bedC(vR.x) - 30.0 + 130.0 * (a1 - 0.5) + 90.0 * (0.5 - a3), bedC(vR.x) * 0.7, ${capped ? "depth_" : "(back ? 1.0 : 0.0)"});
glowing = ${capped ? "0.75" : "mix(0.95, 0.5, a2) * mix(1.1, 0.75, a3)"};
shade = back || ${capped} ? 0.85 : skylight(vF, ${open});`;

export interface Lining {
  /** Turns with the kiln. */
  turning: THREE.Group;
  /** Sawn faces along the opening, which stand still. */
  still: THREE.Group;
}
export function makeLining(heat: Heat, o: { open: boolean; from: number; light: boolean }): Lining {
  const [turning, still] = [new THREE.Group(), new THREE.Group()];
  const x0 = Math.max(o.from, 28);
  const L = KILN.length;
  const seg = o.light ? 36 : 96;

  // The crust as a map: x across, turning up.
  const [nx, na] = [512, 256];
  const data = new Uint8Array(nx * na);
  const [gx, ga] = [Math.round((MAP1 - MAP0) / (o.light ? 1.2 : isFar() ? 0.36 : o.from > 0 ? 0.2 : 0.28)), o.light ? 24 : isFar() ? 60 : o.from > 0 ? 96 : 84];
  const coarse = new Float32Array((gx + 1) * ga);
  for (let i = 0; i <= gx; i++) for (let j = 0; j < ga; j++) coarse[i * ga + j] = crust(MAP0 + ((MAP1 - MAP0) * i) / gx, (j / ga) * TAU);
  const sample = (u: number, v: number) => {
    const [p, q] = [Math.min(gx - 1e-6, Math.max(0, u * gx)), (((v % 1) + 1) % 1) * ga];
    const [i, j] = [Math.floor(p), Math.floor(q) % ga];
    const [fp, fq] = [p - i, q - Math.floor(q)];
    const at = (a: number, b: number) => coarse[a * ga + (b % ga)]!;
    return (at(i, j) * (1 - fq) + at(i, j + 1) * fq) * (1 - fp) + (at(i + 1, j) * (1 - fq) + at(i + 1, j + 1) * fq) * fp;
  };
  for (let j = 0; j < na; j++) for (let i = 0; i < nx; i++) data[j * nx + i] = Math.round((clamp01(sample((i + 0.5) / nx, (j + 0.5) / na) / DEEP)) * 255);
  const map = new THREE.DataTexture(data, nx, na, THREE.RedFormat);
  map.wrapT = THREE.RepeatWrapping;
  map.minFilter = map.magFilter = THREE.LinearFilter;
  map.needsUpdate = true;
  const uniforms = { uCrust: { value: map } };
  const mask = `{ float a = atan(vR.z, vR.y) / 6.2831853; if (length(vR.yz) < ${FACE.toFixed(3)} - ${DEEP.toFixed(2)} * texture2D(uCrust, vec2((vR.x - ${MAP0}.0) / ${(MAP1 - MAP0).toFixed(1)}, a)).r) discard; }`;
  const crustHead = `${HEAD}\nuniform sampler2D uCrust;`;

  const std = () => new THREE.MeshStandardMaterial({ roughness: 0.93, metalness: 0 });
  const tag = o.open ? " open" : "";
  const brickOpt: Hot = { key: `brick${tag}`, window: o.open ? BRICK_INSET : undefined, head: HEAD, body: brickLook(o.open) };
  const coatOpt: Hot = { key: `coating${tag}`, window: o.open ? COAT_INSET : undefined, head: HEAD, body: crustLook(o.open, false) };
  const brick = hot(std(), heat, brickOpt);
  const coat = hot(std(), heat, coatOpt);
  const coatEnd = hot(std(), heat, { key: `coating end${tag}`, head: crustHead, uniforms, mask, body: crustLook(o.open, true) });

  // Bricks: hot face, cold face, and the ring faces where the kiln or the opening is sawn across.
  const faces: THREE.BufferGeometry[] = [revolve([[FACE, L], [FACE, x0]], seg)];
  if (o.open) {
    const w = opening(BRICK_INSET);
    faces.push(revolve([[R - 0.001, w.from - 1], [R - 0.001, L - 0.35]], seg), revolve([[R, w.from], [FACE, w.from]], seg));
  }
  if (o.from > 0) faces.push(revolve([[FACE, o.from], [R, o.from]], seg));
  for (const f of faces) {
    const m = add(turning, brick, f);
    if (o.open) hotShadow(m, heat, brickOpt);
  }

  // The crust, from where it starts to the nose.
  const start = Math.max(MAP0, o.from);
  const i0 = Math.ceil(((start - MAP0) / (MAP1 - MAP0)) * gx);
  const pos: number[] = [];
  const idx: number[] = [];
  const columns = gx - i0 + 1;
  for (let i = i0; i <= gx; i++)
    for (let j = 0; j <= ga; j++) {
      const a = (j / ga) * TAU;
      const r = FACE - coarse[i * ga + (j % ga)]!;
      pos.push(MAP0 + ((MAP1 - MAP0) * i) / gx, r * Math.cos(a), r * Math.sin(a));
    }
  for (let i = 0; i + 1 < columns; i++)
    for (let j = 0; j < ga; j++) {
      const [p, q] = [i * (ga + 1) + j, (i + 1) * (ga + 1) + j];
      idx.push(p, q + 1, p + 1, p, q, q + 1);
    }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setIndex(idx);
  g.computeVertexNormals();
  // The seam's two edges are one place on the crust.
  const n = g.getAttribute("normal");
  for (let i = 0; i < columns; i++) {
    const [p, q] = [i * (ga + 1), i * (ga + 1) + ga];
    const m = new THREE.Vector3(n.getX(p) + n.getX(q), n.getY(p) + n.getY(q), n.getZ(p) + n.getZ(q)).normalize();
    for (const k of [p, q]) n.setXYZ(k, m.x, m.y, m.z);
  }
  const inner = add(turning, coat, g);
  if (o.open) hotShadow(inner, heat, coatOpt);
  const thick = FACE - DEEP;
  if (o.open) {
    const w = opening(COAT_INSET);
    const outer = add(turning, coat, revolve([[FACE - 0.001, w.from - 0.5], [FACE - 0.001, L - 0.05]], seg));
    hotShadow(outer, heat, coatOpt);
    add(turning, coatEnd, revolve([[FACE, w.from], [thick, w.from]], seg));
  }
  if (o.from > MAP0) add(turning, coatEnd, revolve([[thick, o.from], [FACE, o.from]], seg));
  if (o.from > 0) {
    // Where the kiln is cut off: the dim glow of the part that is not drawn, seen from inside only.
    const dim = hot(std(), heat, {
      key: "far end",
      still: true,
      body: "diffuseColor.rgb = vec3(0.03, 0.02, 0.014); warm = bedC(vF.x) - 60.0 - 170.0 * (1.0 - length(vF.yz) / 2.2); glowing = 0.55; shade = 0.02;",
    });
    add(still, dim, revolve([[insideRadius(o.from) + 0.1, o.from + 0.01], [0.001, o.from + 0.01]], 48));
  }

  if (o.open) {
    const brickCut = hot(std(), heat, { key: "sawn brick", still: true, head: HEAD, body: brickLook(true) });
    const coatCut = hot(std(), heat, { key: "sawn coating", still: true, head: crustHead, uniforms, mask, body: crustLook(true, true) });
    const strip = (inset: number, mat: THREE.Material, r0: number, r1: number, end: number) => {
      const w = opening(inset);
      for (const [a, facing] of [[w.a0, 1], [w.a1, -1]] as const) {
        const m = new THREE.PlaneGeometry(end - w.from, r1 - r0).translate((end + w.from) / 2, (r0 + r1) / 2, 0);
        if (facing < 0) m.rotateX(Math.PI).translate(0, r0 + r1, 0);
        // Bake the turn into the points: the shader reads them in the kiln frame.
        m.rotateX(a);
        add(still, mat, m);
      }
    };
    strip(BRICK_INSET, brickCut, FACE, R, L - 0.02);
    strip(COAT_INSET, coatCut, thick, FACE, L - 0.02);
  }
  for (const m of [...turning.children, ...still.children] as THREE.Mesh[]) m.castShadow = m.receiveShadow = true;
  return { turning, still };
}
