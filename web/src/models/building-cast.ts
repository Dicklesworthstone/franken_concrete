/**
 * Cast concrete that shows how it was formed. Every face says what it was cast against, and the material draws what that
 * leaves behind: the fins between panels, tie holes, bug holes, lift lines, trowel marks and the shade of each pour.
 */
import * as THREE from "three";
import { grime, rng } from "./kit";
import { FRAME } from "./building-size";
import { bounce } from "./crane-weld";

/** What a face was cast against, or is. */
export const FACE = { plain: 0, soffit: 1, wall: 2, column: 3, top: 4, edge: 5, ply: 6 } as const;
export type Face = keyof typeof FACE;

const LINES = /* glsl */ `
#include <color_fragment>
vec3 cN = abs(normalize(vGNrm));
vec2 cU = cN.y > 0.7 ? vGPos.xz : (cN.x > cN.z ? vGPos.zy : vGPos.xy);
float cPx = max(length(fwidth(vGPos)), 1e-5);
float cNear = 1.0 - smoothstep(0.006, 0.03, cPx);
castH = 0.0;
castR = 0.0;
/* How far in from the building's edge: light off the floor fades with it. */
castIn = max(0.0, min(${(FRAME.length / 2).toFixed(1)} - abs(vGPos.x), ${(FRAME.width / 2).toFixed(1)} - abs(vGPos.z)));
vec4 cA = gTri(vGPos * 0.13, normalize(vGNrm));
vec4 cB = gTri(vGPos * 0.9 + 0.31, normalize(vGNrm));
vec4 cC = gTri(vGPos * 3.7 + 0.17, normalize(vGNrm));
float cShade = 0.86 + 0.2 * cA.r + 0.12 * (cB.g - 0.5);
int kind = int(vCast + 0.5);
if (kind == 1) {
  vec2 cell = vec2(1.5, 0.7667);
  vec2 q = cU / cell + vec2(0.0, 0.5);
  vec2 id = floor(q);
  vec2 d = min(fract(q), 1.0 - fract(q)) * cell;
  cShade *= 0.93 + 0.13 * castHash(id);
  float fin = castLine(d.x, 0.004, cPx) + castLine(d.y, 0.003, cPx);
  cShade += 0.16 * fin * (0.4 + cB.r);
  castH += 0.004 * fin;
  cShade -= 0.12 * castLine(d.x - 0.02, 0.008, cPx) * cC.r;
} else if (kind == 2) {
  // Wall panels 2.40 m wide and 3.20 m high, two ties across and three up in each.
  vec2 q = vec2(cU.x / 2.4, (cU.y - 0.8) / 3.2);
  vec2 id = floor(q);
  vec2 d = min(fract(q), 1.0 - fract(q)) * vec2(2.4, 3.2);
  cShade *= 0.9 + 0.17 * castHash(id * 1.7 + 3.0);
  float fin = castLine(d.x, 0.005, cPx);
  float lift = castLine(d.y, 0.010, cPx);
  cShade += 0.14 * fin * cB.r - 0.32 * lift;
  castH += 0.004 * fin - 0.008 * lift;
  vec2 t = vec2(fract(q.x * 2.0) - 0.5, fract((q.y) * 3.0) - 0.4) * vec2(1.2, 1.0667);
  vec2 hole = vec2(floor(q.x * 2.0), floor(q.y * 3.0));
  float r = length(t);
  float in1 = 1.0 - smoothstep(0.016, 0.016 + max(0.004, cPx), r);
  float patched = step(0.55, castHash(hole + 0.5));
  cShade = mix(cShade, mix(0.18, 1.16, patched), in1);
  cShade -= 0.10 * (1.0 - smoothstep(0.0, 0.5, abs(t.x) * 9.0)) * step(t.y, 0.0) * smoothstep(-0.7, 0.0, t.y) * cC.a;
  castH -= 0.02 * in1 * (1.0 - patched);
} else if (kind == 3) {
  float y = fract((cU.y - 0.8) / 3.2) * 3.2;
  float joint = castLine(abs(y - 1.5), 0.004, cPx);
  cShade *= 0.95 + 0.1 * castHash(vec2(floor((cU.y - 0.8) / 3.2), floor(vGPos.x / 3.0) + floor(vGPos.z / 3.0) * 7.0));
  cShade += 0.10 * joint;
  castH += 0.002 * joint;
} else if (kind == 4) {
  // Floated and walked on: broad arcs of the trowel, damp patches and dust.
  float arc = sin(length(cU + vec2(2.0 * cA.g, 3.0 * cA.r)) * 9.0 + cB.r * 5.0);
  cShade *= 0.98 + 0.03 * arc * cNear;
  float damp = smoothstep(0.56, 0.7, cA.g * 0.7 + cB.r * 0.3);
  cShade *= 1.0 - 0.28 * damp;
  castR -= 0.3 * damp;
} else if (kind == 5) {
  float b = castLine(abs(fract(vGPos.y / 0.11) - 0.5) * 0.11 - 0.055, 0.002, cPx);
  float v = castLine(min(fract(cU.x / 2.5), 1.0 - fract(cU.x / 2.5)) * 2.5, 0.004, cPx);
  cShade *= 0.94 + 0.12 * castHash(vec2(floor(cU.x / 2.5), floor(vGPos.y / 3.2)));
  cShade += 0.1 * v - 0.06 * b;
} else if (kind == 6) {
  // Film-faced ply in metal frames, oiled, with splashes left from the last pour.
  vec2 cell = vec2(1.5, 0.7667);
  vec2 q = cU / cell + vec2(0.0, 0.5);
  vec2 d = min(fract(q), 1.0 - fract(q)) * cell;
  float frame = max(castLine(d.x, 0.011, cPx), castLine(d.y, 0.011, cPx));
  float gap = max(castLine(d.x, 0.0018, cPx), castLine(d.y, 0.0018, cPx));
  float grain = gTri(vGPos * vec3(0.8, 1.0, 14.0), vec3(0.0, 1.0, 0.0)).b;
  diffuseColor.rgb *= (0.8 + 0.3 * grain) * (0.86 + 0.26 * castHash(floor(q)));
  diffuseColor.rgb = mix(diffuseColor.rgb, vec3(0.36, 0.37, 0.37), frame * 0.85);
  diffuseColor.rgb = mix(diffuseColor.rgb, vec3(0.34, 0.32, 0.28), 0.6 * smoothstep(0.64, 0.78, cB.r * 0.55 + cC.g * 0.45));
  diffuseColor.rgb *= 1.0 - 0.8 * gap;
  castR -= 0.42 * (1.0 - smoothstep(0.5, 0.66, cB.r));
  cShade = 1.0;
}
if (kind >= 1 && kind <= 3) {
  // Air trapped against the form leaves small holes, thickest towards the top of a lift.
  float pits = smoothstep(0.69, 0.73, cC.b) * smoothstep(0.42, 0.62, cB.g) * cNear;
  cShade *= 1.0 - 0.5 * pits;
  castH -= 0.003 * pits;
}
if (kind < 6) diffuseColor.rgb *= cShade;
`;

const materials = new Map<boolean, THREE.MeshStandardMaterial>();
/** The one material for every cast face in the building, and its like for what stands in the open. It needs the attributes that {@link Cast} writes. */
function castMaterial(open: boolean): THREE.MeshStandardMaterial {
  const had = materials.get(open);
  if (had) return had;
  const made = grime(new THREE.MeshStandardMaterial({ name: "cast", vertexColors: true, roughness: 0.86, metalness: 0 }), { mudAmount: 0.9, dustAmount: 0.35, scale: 0.09, variation: 0.8 });
  const dirt = made.onBeforeCompile;
  made.onBeforeCompile = (s, r) => {
    dirt.call(made, s, r);
    s.vertexShader = s.vertexShader
      .replace("#include <common>", "#include <common>\nattribute float kindOf;\nvarying float vCast;")
      .replace("#include <begin_vertex>", "#include <begin_vertex>\nvCast = kindOf;");
    s.fragmentShader = s.fragmentShader
      .replace(
        "#include <common>",
        `#include <common>
varying float vCast;
float castH;
float castR;
float castIn;
float castHash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
/* A line \`w\` metres wide at distance \`d\` that fades instead of shimmering once it is thinner than a pixel. */
float castLine(float d, float w, float px) { return (1.0 - smoothstep(w, w + px, abs(d))) * min(1.0, (w + 0.35 * px) / px); }`,
      )
      .replace("#include <color_fragment>", LINES)
      .replace("#include <lights_fragment_maps>", bounce(open ? "1.0" : "0.42 + 0.62 * exp(-castIn / 3.5)"))
      .replace("#include <roughnessmap_fragment>", "#include <roughnessmap_fragment>\nroughnessFactor = clamp(roughnessFactor + castR, 0.2, 1.0);")
      .replace(
        "#include <normal_fragment_maps>",
        `#include <normal_fragment_maps>
{
  vec3 sx = dFdx(-vViewPosition), sy = dFdy(-vViewPosition);
  vec3 r1 = cross(sy, normal), r2 = cross(normal, sx);
  float det = dot(sx, r1) * faceDirection;
  float h = castH;
  vec3 grad = sign(det) * (dFdx(h) * r1 + dFdy(h) * r2);
  normal = normalize(abs(det) * normal - grad);
}`,
      );
  };
  made.customProgramCacheKey = () => (open ? "open-cast" : "building-cast");
  materials.set(open, made);
  return made;
}

type P3 = readonly [number, number, number];
/** Gathers cast faces into one mesh. */
export class Cast {
  private readonly pos: number[] = [];
  private readonly nrm: number[] = [];
  private readonly col: number[] = [];
  private readonly wear: number[] = [];
  private readonly kind: number[] = [];
  private readonly tint = new THREE.Color();
  private mudTop = 0;

  /** Colour of what follows. */
  tone(colour: string, shade = 1): this {
    this.tint.set(colour).multiplyScalar(shade);
    return this;
  }
  /** Mud reaches up to this height on what follows. */
  mud(top: number): this {
    this.mudTop = top;
    return this;
  }
  quad(face: Face, a: P3, b: P3, c: P3, d: P3): this {
    const [u, v] = [[b[0] - a[0], b[1] - a[1], b[2] - a[2]], [d[0] - a[0], d[1] - a[1], d[2] - a[2]]] as [number[], number[]];
    const n = [u[1]! * v[2]! - u[2]! * v[1]!, u[2]! * v[0]! - u[0]! * v[2]!, u[0]! * v[1]! - u[1]! * v[0]!];
    const l = Math.hypot(n[0]!, n[1]!, n[2]!) || 1;
    for (const p of [a, b, c, a, c, d]) this.put(face, p, [n[0]! / l, n[1]! / l, n[2]! / l]);
    return this;
  }
  private put(face: Face, p: P3, n: P3) {
    this.pos.push(...p);
    this.nrm.push(...n);
    this.col.push(this.tint.r, this.tint.g, this.tint.b);
    const mud = this.mudTop > 0 ? Math.max(0, 1 - p[1] / this.mudTop) : 0;
    this.wear.push(mud, n[1] > 0.7 ? 0.8 : 0.12, n[1] < -0.7 ? 0.1 : 0);
    this.kind.push(FACE[face]);
  }
  /** A block between two corners. Give the kind of its sides, top and bottom; null leaves a face out. */
  block(x0: number, y0: number, z0: number, x1: number, y1: number, z1: number, side: Face | null, top: Face | null = null, under: Face | null = null, skip = ""): this {
    if (side) {
      if (!skip.includes("e")) this.quad(side, [x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]);
      if (!skip.includes("w")) this.quad(side, [x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]);
      if (!skip.includes("n")) this.quad(side, [x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]);
      if (!skip.includes("s")) this.quad(side, [x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]);
    }
    if (top) this.quad(top, [x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]);
    if (under) this.quad(under, [x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]);
    return this;
  }
  /** An upright column with a chamfer on each corner. */
  column(x: number, z: number, half: number, y0: number, y1: number, cut: number): this {
    const [a, b] = [half, half - cut];
    const ring: [number, number][] = [[a, -b], [a, b], [b, a], [-b, a], [-a, b], [-a, -b], [-b, -a], [b, -a]];
    ring.forEach(([p, q], i) => {
      const [r, s] = ring[(i + 1) % 8]!;
      this.quad("column", [x + r, y0, z + s], [x + p, y0, z + q], [x + p, y1, z + q], [x + r, y1, z + s]);
    });
    return this;
  }
  /** An upright round column. */
  round(x: number, z: number, radius: number, y0: number, y1: number, sides: number): this {
    const at = (i: number, y: number): [P3, P3] => {
      const [c, s] = [Math.cos((i / sides) * Math.PI * 2), Math.sin((i / sides) * Math.PI * 2)];
      return [[x + c * radius, y, z + s * radius], [c, 0, s]];
    };
    for (let i = 0; i < sides; i++) for (const [k, y] of [[i + 1, y0], [i, y0], [i, y1], [i + 1, y0], [i, y1], [i + 1, y1]] as const) this.put("column", ...at(k, y));
    return this;
  }
  /** `open` is for what doesn't stand in the building: the sky lights all of it. */
  mesh(parent: THREE.Object3D, open = false): THREE.Mesh {
    const g = new THREE.BufferGeometry();
    for (const [name, list, n] of [["position", this.pos, 3], ["normal", this.nrm, 3], ["color", this.col, 3], ["wear", this.wear, 3], ["kindOf", this.kind, 1]] as const)
      g.setAttribute(name, new THREE.Float32BufferAttribute(list, n));
    const m = new THREE.Mesh(g, castMaterial(open));
    m.name = "cast";
    m.castShadow = m.receiveShadow = true;
    parent.add(m);
    return m;
  }
}

/** The grey of each pour: cements, curing and age all differ. */
export function pours(seed: number): (n: number) => [string, number] {
  const r = rng(seed);
  const greys = ["#aaa69c", "#9f9c95", "#b2ada2", "#a5a39c", "#a9a294", "#9b9a95"];
  const shades = Array.from({ length: 48 }, (): [string, number] => [greys[Math.floor(r() * greys.length)]!, 0.9 + r() * 0.16]);
  return (n) => shades[n % shades.length]!;
}
