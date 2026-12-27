/**
 * The jobsite's own earth: trodden clay under and beside the building, crushed stone under the crane and in the yard,
 * the tracks of the trucks that back in to the bucket, and the mud their tires carry out into the street. Metres, in the
 * same place as the city of pour-city.ts.
 */
import * as THREE from "three";
import { FEEDER } from "../../models/jobsite";
import { gravelNormal, grime, noiseTexture } from "../../models/kit";
import { lerp, Noise3, smoothstep } from "../../models/maths";
import { STONES } from "../../models/scenery";

/** Trucks leave the bucket straight ahead, and turn into the street on a curve of this radius once they are past `from`. */
const TURN = { r: 9.6, from: 7 } as const;
/** Half the way between the middles of the wheels on both sides, and half the width of a pair of tires. */
const WHEELS = { apart: 0.95, wide: 0.3 } as const;

/** What the ground is made of, seen from above at `eAt`. Four trucks have left their tracks, some gone over by the next. */
const SOIL = /* glsl */ `
{
  vec2 eAt = vGPos.xz;
  vec4 eFar = texture2D(gNoise, mat2(0.91, -0.41, 0.41, 0.91) * eAt * 0.037);
  vec4 eMid = texture2D(gNoise, mat2(0.41, 0.91, -0.91, 0.41) * eAt * 0.17);
  vec4 eNear = texture2D(gNoise, mat2(0.62, 0.78, -0.78, 0.62) * eAt * 1.13);
  float eYard = max(smoothstep(10.5, 15.5, eAt.x), smoothstep(-9.5, -12.5, eAt.y));
  float eStony = smoothstep(0.34, 0.6, eYard + (eMid.r - 0.5) * 1.1 + (eNear.g - 0.5) * 0.6 - 0.08 - 0.75 * smoothstep(0.5, 0.68, 0.6 * eFar.b + 0.4 * eMid.b));
  float eRut = 0.0;
  for (int i = 0; i < 4; i++) {
    float k = float(i);
    float past = clamp(eAt.y - EFROM - 0.5 * k, 0.0, ER * 0.95);
    float off = (k - 1.5) * 0.42 * smoothstep(-2.0, 12.0, eAt.y) + 0.18 * sin(eAt.y * 0.31 + k * 2.3) + (k < 2.5 ? ER - sqrt(ER * ER - past * past) : 0.0);
    float side = abs(abs(eAt.x - EGATE - off) - EAPART);
    float pressed = smoothstep(0.3, 0.62, texture2D(gNoise, vec2(eAt.x * 0.21 + k * 0.37, eAt.y * 0.052)).g + 0.12);
    eRut = max(eRut, smoothstep(EWIDE + 0.07, EWIDE - 0.09, side + (eNear.b - 0.5) * 0.16) * pressed * (1.0 - 0.17 * k));
  }
  eRut *= smoothstep(-6.5, -1.5, eAt.y);
  // The lugs of a drive tire stand 10 cm apart. They can only be told apart from near by.
  float eLugs = smoothstep(-0.2, 0.5, sin(eAt.y * 62.0 + abs(eAt.x - EGATE) * 30.0)) * (1.0 - smoothstep(0.02, 0.05, fwidth(eAt.y)));
  float eLoose;
  vec3 eStone = eGravel * rolled(eAt) * stones(eAt, eAt + 1.7 * (gA.gr - 0.5), texture2D(normalMap, vNormalMapUv).z, eLoose);
  vec3 eClay = mix(eEarth, eDry, smoothstep(0.36, 0.66, 0.55 * eFar.g + 0.45 * eMid.b)) * (0.7 + 0.32 * eNear.b + 0.22 * eMid.a);
  diffuseColor.rgb *= mix(eClay, eStone, eStony);
  diffuseColor.rgb = mix(diffuseColor.rgb, eMud * (0.72 + 0.5 * eNear.r) * (1.0 - 0.3 * eLugs), 0.78 * eRut);
  float eLow = 0.5 * eFar.r + 0.3 * eMid.g + 0.2 * eNear.a + 0.09 * eRut;
  diffuseColor.rgb *= 1.0 - 0.36 * smoothstep(0.545, 0.6, eLow);
  eWet = smoothstep(0.625, 0.64, eLow);
  diffuseColor.rgb *= 1.0 - 0.45 * eWet;
}`;

/** The mud thins out along the street, `vMud.y` metres from where it begins. */
const CARRIED = /* glsl */ `
{
  float side = abs(abs(vMud.x) - EAPART);
  float grain = 0.5 * texture2D(cNoise, vMud * vec2(0.9, 0.31)).g + 0.5 * texture2D(cNoise, vMud * vec2(2.7, 2.1) + 0.4).b;
  float along = exp(-vMud.y / 9.0);
  float tire = smoothstep(EWIDE + 0.12, EWIDE - 0.1, side) * smoothstep(0.62 - 0.4 * along, 0.78 - 0.34 * along, grain + 0.12);
  float crumbs = smoothstep(0.66, 0.76, grain) * smoothstep(1.75, 0.6, abs(vMud.x)) * along;
  diffuseColor.a *= 0.85 * along * clamp(tire + 0.7 * crumbs, 0.0, 1.0) * smoothstep(0.0, 0.25, vMud.y + 0.2);
}`;
const f = (n: number) => n.toFixed(3);
const SIZES = `#define EGATE ${f(FEEDER.x)}\n#define EAPART ${f(WHEELS.apart)}\n#define EWIDE ${f(WHEELS.wide)}\n#define ER ${f(TURN.r)}\n#define EFROM ${f(TURN.from)}\n`;

function soil() {
  const m = grime(new THREE.MeshStandardMaterial({ name: "dirt", roughness: 0.97, normalMap: gravelNormal(), normalScale: new THREE.Vector2(0.9, 0.9) }), { scale: 0.12, variation: 0.7, mudAmount: 0, dustAmount: 0 });
  const grimy = m.onBeforeCompile;
  m.onBeforeCompile = (s, r) => {
    grimy.call(m, s, r);
    for (const [name, color] of [["eEarth", "#7d6a52"], ["eDry", "#9a8567"], ["eGravel", "#8f887b"], ["eMud", "#5b4b39"]] as const) s.uniforms[name] = { value: new THREE.Color(color) };
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", `#include <common>\n${SIZES}uniform vec3 eEarth, eDry, eGravel, eMud;\nfloat eWet = 0.0;`)
      .replace("void main() {", `${STONES}\nvoid main() {`)
      .replace("float gDirt = max(gMud, gDust);", `float gDirt = max(gMud, gDust);\n${SOIL}`)
      .replace("#include <normal_fragment_maps>", THREE.ShaderChunk.normal_fragment_maps.replace("mapN.xy *= normalScale;", "mapN.xy *= normalScale * (1.0 - eWet);"))
      .replace("roughnessFactor = mix(roughnessFactor, 0.96, gDirt);", "roughnessFactor = mix(mix(roughnessFactor, 0.96, gDirt), 0.07, eWet);");
    if (!s.fragmentShader.includes("eWet);") || !s.fragmentShader.includes("float eRut")) throw Error("The grime of the jobsite has changed");
  };
  m.customProgramCacheKey = () => "jobsite soil";
  return m;
}

/** The mud on the street: a strip along the way out, from the kerb round the bend and on. */
function carried(kerb: number): THREE.Mesh {
  const [at, uv, index]: [number[], number[], number[]] = [[], [], []];
  const begin = Math.asin((kerb - TURN.from) / TURN.r);
  const [bend, on, n] = [TURN.r * (Math.PI / 2 - begin), 20, 40];
  for (let i = 0; i <= n; i++) {
    const s = ((bend + on) * i) / n;
    const a = begin + Math.min(s, bend) / TURN.r;
    const [x, z] = [FEEDER.x + TURN.r * (1 - Math.cos(a)) + Math.max(0, s - bend), TURN.from + TURN.r * Math.sin(a)];
    for (const d of [-1.8, 1.8]) {
      // Nothing of it reaches back over the kerb.
      at.push(x + d * Math.cos(a), 0.006, Math.max(kerb, z - d * Math.sin(a)));
      uv.push(d, s);
    }
    if (i < n) index.push(i * 2, i * 2 + 2, i * 2 + 1, i * 2 + 1, i * 2 + 2, i * 2 + 3);
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute(at.map((_, i) => (i % 3 === 1 ? 1 : 0)), 3));
  g.setAttribute("mud", new THREE.Float32BufferAttribute(uv, 2));
  g.setIndex(index);
  const m = new THREE.MeshStandardMaterial({ name: "carried mud", color: "#8a7a63", roughness: 0.96, transparent: true, depthWrite: false, side: THREE.DoubleSide, polygonOffset: true, polygonOffsetFactor: -3, polygonOffsetUnits: -3 });
  m.onBeforeCompile = (s) => {
    s.uniforms.cNoise = { value: noiseTexture() };
    s.vertexShader = s.vertexShader.replace("#include <common>", "#include <common>\nattribute vec2 mud;\nvarying vec2 vMud;").replace("#include <begin_vertex>", "#include <begin_vertex>\nvMud = mud;");
    s.fragmentShader = s.fragmentShader.replace("#include <common>", `#include <common>\n${SIZES}varying vec2 vMud;\nuniform sampler2D cNoise;`).replace("#include <color_fragment>", `#include <color_fragment>\n${CARRIED}`);
  };
  m.customProgramCacheKey = () => "carried mud";
  const mesh = new THREE.Mesh(g, m);
  mesh.receiveShadow = true;
  return mesh;
}

/** The ground between the neighbors, and the mud in the street before it, which begins at `kerb`. */
export function jobsiteEarth(lot: { x0: number; x1: number; z0: number; z1: number }, kerb: number, fine: boolean): THREE.Mesh[] {
  const [nx, nz] = fine ? [120, 84] : [40, 28];
  const g = new THREE.PlaneGeometry(lot.x1 - lot.x0, lot.z1 - lot.z0, nx, nz).rotateX(-Math.PI / 2).translate((lot.x0 + lot.x1) / 2, 0, (lot.z0 + lot.z1) / 2);
  const [p, uv, noise] = [g.getAttribute("position"), g.getAttribute("uv"), new Noise3(23)];
  const cell = (lot.x1 - lot.x0) / nx;
  for (let i = 0; i < p.count; i++) {
    const [x, z] = [p.getX(i), p.getZ(i)];
    const track = Math.max(...[-WHEELS.apart, WHEELS.apart].map((d) => Math.exp(-(((x - FEEDER.x - d) / 0.32) ** 2)))) * smoothstep(-6, -1, z);
    // It runs in under the edge of the building's slab, which reaches 12.3 and 9.3 m out. The street's asphalt lies at 0
    // under all of it, so that a rut any deeper would show asphalt.
    const under = Math.abs(x) < 12.3 - cell && Math.abs(z) < 9.3 - cell;
    p.setY(i, under ? -0.05 : Math.max(0.01, lerp(0.05 + 0.05 * noise.fbm(x * 0.22, 0, z * 0.22, 3), 0.022, track)));
    // The picture shows some twenty stones from side to side, and crushed rock is about 4 cm.
    uv.setXY(i, x * 1.25, z * 1.25);
  }
  g.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(p.count * 3), 3));
  g.computeVertexNormals();
  const earth = new THREE.Mesh(g, soil());
  earth.receiveShadow = true;
  return [earth, carried(kerb)];
}
