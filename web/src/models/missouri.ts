/**
 * The Missouri and its flood plain round the pit of `mass-footing.ts`: grass that turns with the season, a bare building
 * site, banks held with rock, brown water that mirrors the piers in it, cottonwoods along both sides, and a new bridge
 * coming over from the far bank. The bridge crosses at a slant, and its piers stand square to the current.
 *
 * Metres, y = 0 the plain. The river runs along x, the near bank at about z = −104, and the way over it leads from the
 * footing's column to −z and a little to +x. The plain leaves the pit's own ground (`PATCH`) open.
 */
import * as THREE from "three";
import { bound } from "./bound";
import { river } from "./bridge-mesh";
import { patchy } from "./building-earth";
import { paint } from "./kit";
import { BLOCK, FOOT, PATCH, piersInSteps } from "./mass-footing";
import { clamp01, Noise3, rng, smoothstep } from "./maths";
import { land, tracks, wood, DISTANT } from "./scenery";
import { makeForest, prepareTrees, type Forest, type Placement, type Species } from "./trees";

const BANK = { near: 104, far: 318, level: -5.4 } as const;
/** How far the bridge is out of square with the river. */
const SKEW = THREE.MathUtils.degToRad(24);
/** Metres along the bridge from the footing to each pier: two on the plain, three in the water, two beyond it. */
const [PIERS, REACHED] = [[48, 92, 150, 212, 274, 336, 398], 212] as const;
export const HIGH = 9.5;
export const onBridge = (s: number) => ({ x: Math.sin(SKEW) * s, z: BLOCK.column - Math.cos(SKEW) * s });
/** How far a place is off the middle of the bridge, along the piers. */
const offBridge = (x: number, z: number) => Math.abs(x - (BLOCK.column - z) * Math.tan(SKEW));

const wander = (x: number) => 5 * Math.sin(x * 0.013) + 1.6 * Math.sin(x * 0.047 + 1);
/** Metres toward the river from the footing, in lines that follow its banks. */
const toward = (x: number, z: number) => -z - wander(x);
export function plainAt(x: number, z: number): number {
  const swell = 0.45 * Math.sin(x * 0.021 + 1) * Math.sin(z * 0.017) * smoothstep(48, 110, Math.hypot(x, z));
  const u = toward(x, z);
  const wet = smoothstep(BANK.near - 1, BANK.near + 14, u) * smoothstep(BANK.far + 1, BANK.far - 17, u);
  // The bluffs of windblown silt along the valley.
  const bluff = 58 * smoothstep(1500, 1920, u) * (0.72 + 0.28 * Math.sin(x * 0.0061) * Math.sin(x * 0.0023 + 1));
  return swell + bluff - 9 * wet;
}

/** The leaves and the grass by the temperature of the air, °F. */
export type Season = "summer" | "autumn" | "winter";
export const seasonAt = (air: number): Season => (air >= 62 ? "summer" : air >= 40 ? "autumn" : "winter");
const GRASS: Record<Season, [string, string]> = { summer: ["#56663a", "#7d7f41"], autumn: ["#6f6c3f", "#9a8852"], winter: ["#8b7a52", "#a08d63"] };
const LEAVES: Record<Season, THREE.Color | null> = { summer: new THREE.Color(1, 1, 1), autumn: new THREE.Color(2.5, 1.42, 0.5), winter: null };
/** What grows on the Missouri's bottoms. */
const BOTTOMS: Species[] = ["cottonwood", "greenash", "hackberry", "sycamore"];

const spread = (from: number, to: number, step: number) => {
  const n = Math.max(1, Math.round((to - from) / step));
  return Array.from({ length: n }, (_, i) => from + ((to - from) * i) / n);
};
/** Places from `from` out to `to`, each step longer than the one before. */
const growing = (from: number, to: number, step: number, by: number) => {
  const out: number[] = [];
  for (let [v, d] = [from, step]; v < to; [v, d] = [v + d, d * by]) out.push(v);
  return [...out, to];
};

export interface Valley {
  group: THREE.Group;
  /** Lets the water run on by so many metres. */
  flow(metres: number): void;
  dress(season: Season): void;
}
/** `sun` is where it stands, degrees over the horizon and clockwise from −z. */
export async function valley(detail: "full" | "light", sun: { elevation: number; azimuth: number }, slowly: <T>(job: Generator<void, T>) => Promise<T>): Promise<Valley> {
  const light = detail === "light";
  const group = new THREE.Group();

  const a = THREE.MathUtils.degToRad(sun.azimuth);
  const long = 1 / Math.tan(THREE.MathUtils.degToRad(sun.elevation));
  /** Where the shadow of something a metre high ends. */
  const cast = new THREE.Vector2(-Math.sin(a) * long, Math.cos(a) * long);

  /* ---------- The plain ---------- */
  const places = growth(light);
  const { ground, tint } = await slowly(plain(light, places, cast));
  group.add(ground);

  /* ---------- The bridge ---------- */
  const piers = PIERS.map((s) => {
    const { x, z } = onBridge(s);
    return { x, z, ground: Math.max(plainAt(x, z) - 0.2, BANK.level - 4), high: HIGH };
  });
  group.add(await slowly(piersInSteps(piers, !light)));
  group.add(await slowly(girders()));

  /* ---------- The water ---------- */
  const middle = (BANK.near + BANK.far) / 2;
  const [half, up, cap] = [BLOCK.across / 2, HIGH - BANK.level, 5.75 * FOOT];
  const wading = piers.filter((p) => plainAt(p.x, p.z) < BANK.level).flatMap(({ x, z }) => {
    // The water's own x points away from us and its z along +x.
    const [a, b] = [-z - middle, x];
    return [{ low: [a - half, -6, b - half], high: [a + half, up, b + half] }, { low: [a - half, up, b - 5.7], high: [a + half, up + cap, b + 5.7] }] as const;
  });
  const { material, flow } = river(wading.map((b) => ({ low: [...b.low], high: [...b.high], colour: "#9a958a" })), "#54503c");
  const water = new THREE.Mesh(new THREE.PlaneGeometry(BANK.far - BANK.near + 50, 5200, 1, 40).rotateX(-Math.PI / 2), material);
  water.rotation.y = Math.PI / 2;
  water.position.set(0, BANK.level, -middle);
  group.add(water);

  /* ---------- Trees ---------- */
  const far = { ...DISTANT, seed: 6 };
  await prepareTrees(BOTTOMS, far);
  const forests: Forest[] = [makeForest(places, far)];
  for (const f of forests) group.add(f.group);

  return {
    group,
    flow: (metres) => void (flow.value += metres),
    dress(season) {
      tint(season);
      for (const f of forests) f.leaves(LEAVES[season]);
    },
  };
}

/** The trees: a belt along both banks with a gap for the bridge, and groves to the sides of the site. */
function growth(light: boolean): Placement[] {
  const thick = new Noise3(31);
  const grove = (x: number, z: number) => thick.noise(x * 0.018, 3, z * 0.018) > -0.12;
  return [
    ...wood({
      apart: light ? 17 : 11.5,
      reach: light ? 260 : 380,
      mix: BOTTOMS,
      seed: 9,
      height: plainAt,
      where: (x, z) => {
        const u = toward(x, z);
        if (u > 99 || offBridge(x, z) < 19) return false;
        return u > 76 ? grove(x, z) || u > 90 : u > -60 && Math.abs(x - 12) > 92 && grove(x, z);
      },
    }),
    ...wood({ apart: light ? 24 : 15, reach: light ? 470 : 640, mix: BOTTOMS, seed: 4, height: plainAt, where: (x, z) => toward(x, z) > 324 && toward(x, z) < (light ? 380 : 430) && offBridge(x, z) > 17 && Math.abs(x - 140) < 420 }),
  ];
}

/** The plain, its banks and the bluffs beyond, in lines that follow the river, with the pit's own ground left open. */
function* plain(light: boolean, trees: Placement[], cast: THREE.Vector2): Generator<void, { ground: THREE.Mesh; tint(season: Season): void }> {
  const out = growing(PATCH.x, 2900, light ? 4.5 : 2.8, light ? 1.17 : 1.09);
  const xs = [...out.map((v) => -v).reverse(), ...spread(-PATCH.x, PATCH.x, light ? 8 : 3.9).slice(1), ...out];
  const us = [
    ...growing(PATCH.near, 1500, light ? 8 : 4, 1.2).map((v) => -v).reverse().slice(0, -1),
    ...spread(-PATCH.near, -PATCH.back, light ? 8 : 4),
    ...spread(-PATCH.back, 98, light ? 5 : 3.2),
    ...spread(98, 122, light ? 2.4 : 1.2),
    ...spread(122, 298, 44),
    ...spread(298, 324, light ? 3.2 : 1.7),
    ...growing(324, 2900, 5, 1.16),
  ];
  const [nx, nu] = [xs.length, us.length];
  const [at, uv] = [new Float32Array(nx * nu * 3), new Float32Array(nx * nu * 2)];
  const [near, wide, bare, shade] = [new Float32Array(nx * nu), new Float32Array(nx * nu), new Float32Array(nx * nu), new Float32Array(nx * nu)];
  const index: number[] = [];
  const noise = new Noise3(5);
  for (let j = 0; j < nu; j++) {
    if (j % 8 === 7) yield;
    for (let i = 0; i < nx; i++) {
      const [k, x, u] = [j * nx + i, xs[i]!, us[j]!];
      const z = -u - wander(x) * smoothstep(-PATCH.back, 90, u);
      const y = plainAt(x, z);
      at.set([x, y, z], k * 3);
      uv.set([x * 0.5, z * 0.5], k * 2);
      wide[k] = smoothstep(-0.3, 0.6, noise.noise(x / 70, 0, z / 70));
      near[k] = noise.fbm(x / 19, 4, z / 19, 2);
      // Rock on the banks, dark where the water wets it.
      bare[k] = smoothstep(-0.5 + 0.5 * near[k]!, -1.6, y) * (1 + smoothstep(BANK.level + 1, BANK.level + 0.3, y));
      const inside = Math.abs((xs[i]! + (xs[i + 1] ?? 1e9)) / 2) < PATCH.x && -(u + (us[j + 1] ?? 1e9)) / 2 > PATCH.back && -(u + (us[j + 1] ?? 1e9)) / 2 < PATCH.near;
      if (i + 1 < nx && j + 1 < nu && !inside) index.push(k, k + 1, k + nx, k + 1, k + nx + 1, k + nx);
    }
  }
  yield;
  // The crowns' shade: each an oval, as long as the sun is low.
  const long = cast.length();
  const [sx, sz] = [cast.x / long, cast.y / long];
  const crowns = trees.filter((t) => t.z > -130 && Math.abs(t.x) < 260).map((t) => ({ x: t.x + cast.x * 0.6 * t.height!, z: t.z + cast.y * 0.6 * t.height!, wide: 0.27 * t.height!, far: 0.27 * t.height! + 0.33 * t.height! * long }));
  for (let k = 0; k < shade.length; k++) {
    if (k % 3000 === 2999) yield;
    const [x, z] = [at[k * 3]!, at[k * 3 + 2]!];
    if (z < -130 || z > 60 || Math.abs(x) > 300) continue;
    let open = 1;
    for (const c of crowns) {
      const [dx, dz] = [x - c.x, z - c.z];
      const d = Math.hypot((dx * sx + dz * sz) / c.far, (dx * sz - dz * sx) / c.wide);
      if (d < 1.15) open *= 1 - 0.8 * smoothstep(1.15, 0.6, d);
    }
    shade[k] = 1 - open;
  }
  yield;
  const g = new THREE.BufferGeometry();
  const color = new THREE.BufferAttribute(new Float32Array(at.length), 3);
  g.setAttribute("position", new THREE.BufferAttribute(at, 3));
  g.setAttribute("uv", new THREE.BufferAttribute(uv, 2));
  g.setAttribute("color", color);
  g.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(at.length), 3));
  g.setIndex(index);
  g.computeVertexNormals();
  bound(g);
  yield;
  const ground = land({ kind: "grass", radius: 1, tracks: trodden(light) });
  ground.geometry.dispose();
  ground.geometry = g;
  const m = ground.material as THREE.MeshStandardMaterial;
  m.normalScale.setScalar(0.75);
  const worked = m.onBeforeCompile;
  m.onBeforeCompile = (s, r) => {
    worked.call(m, s, r);
    const dry = onshore();
    s.uniforms.pAt = { value: dry };
    s.uniforms.pCast = { value: cast };
    s.fragmentShader = s.fragmentShader.replace("#include <common>", `#include <common>
uniform vec2 pAt[${dry.length}];
uniform vec2 pCast;
/* How much of the sun a round column and the cap on it keep from a place. */
float pShade(vec2 p) {
  float kept = 0.0;
  vec2 way = normalize(pCast);
  for (int i = 0; i < ${dry.length}; i++) {
    vec2 d = p - pAt[i];
    float t = dot(d, way), off = abs(dot(d, vec2(-way.y, way.x))), soft = 0.03 + 0.0045 * max(t, 0.0) + 0.5 * length(fwidth(p));
    float post = step(0.0, t) * (1.0 - smoothstep(${(BLOCK.across / 2).toFixed(3)} - soft, ${(BLOCK.across / 2).toFixed(3)} + soft, off)) * step(t, ${HIGH.toFixed(1)} * length(pCast));
    // The cap is a box carried along the light, from its underside to its top.
    vec2 e = (vec2(5.7, ${(BLOCK.across / 2).toFixed(3)}) + sign(pCast) * d) / abs(pCast), f = (sign(pCast) * d - vec2(5.7, ${(BLOCK.across / 2).toFixed(3)})) / abs(pCast);
    float lap = min(min(e.x, e.y), ${(HIGH + 5.75 * FOOT).toFixed(3)}) - max(max(f.x, f.y), ${HIGH.toFixed(1)});
    kept = max(kept, max(post, smoothstep(-0.1, 0.1, lap)));
  }
  return kept;
}`);
    // Rank grass stands in patches, some of it dry, as nobody mows here.
    s.fragmentShader = s.fragmentShader.replace(
      "float gDirt = max(gMud, gDust);",
      `float gDirt = max(gMud, gDust);
{
  vec4 rA = texture2D(gNoise, vGPos.xz * 0.027), rB = texture2D(gNoise, vGPos.xz * 0.14 + 0.3), rC = texture2D(gNoise, vGPos.xz * 0.61 + 0.7);
  float tuft = 0.45 * rB.r + 0.35 * rC.g + 0.2 * rA.b;
  diffuseColor.rgb *= 0.52 + 0.98 * tuft;
  diffuseColor.rgb = mix(diffuseColor.rgb, diffuseColor.rgb * vec3(1.42, 1.2, 0.92), smoothstep(0.5, 0.66, 0.6 * rA.g + 0.4 * rB.b));
}`,
    );
    // Seen from this high, one tile of grain after the other would show as a weave. Two that are turned against each other don't.
    s.fragmentShader = s.fragmentShader
      .replace("vec4 tFine = texture2D(gNoise, vGPos.xz * 1.9);", "vec4 tFine = 0.5 * (texture2D(gNoise, mat2(0.83, 0.56, -0.56, 0.83) * vGPos.xz * 1.37) + texture2D(gNoise, mat2(0.31, -0.95, 0.95, 0.31) * vGPos.xz * 0.71));")
      .replace("tBump = max(tBump, max(tDirt, tStone));", `diffuseColor.rgb *= mix(1.0, ${patchy("gNoise", "vGPos.xz")}, max(tDirt, tStone));
  tBump = max(tBump, 0.75 * max(tDirt, tStone));`);
    s.fragmentShader = s.fragmentShader.replace("#include <roughnessmap_fragment>", "diffuseColor.rgb *= mix(vec3(1.0), vec3(0.4, 0.44, 0.52), pShade(vGPos.xz));\n#include <roughnessmap_fragment>");
  };
  m.customProgramCacheKey = () => "missouri";
  const [a, b, rock, c] = [new THREE.Color(), new THREE.Color(), new THREE.Color("#8f887a"), new THREE.Color()];
  const tint = (season: Season) => {
    [a, b].forEach((t, i) => t.set(GRASS[season][i]!));
    for (let k = 0; k < bare.length; k++) {
      const stone = Math.min(1, bare[k]!);
      c.copy(a).lerp(b, clamp01(wide[k]! * 0.75 + near[k]! * 0.5)).lerp(rock, stone).multiplyScalar((1 - 0.5 * (bare[k]! - stone)) * (1 - (season === "winter" ? 0.22 : 0.58) * shade[k]!));
      color.setXYZ(k, c.r, c.g, c.b);
    }
    color.needsUpdate = true;
  };
  tint("autumn");
  return { ground, tint };
}

/** Where the piers stand that throw their shade on land. */
const onshore = () => PIERS.map(onBridge).filter((p) => plainAt(p.x, p.z) > -2).map((p) => new THREE.Vector2(p.x, p.z));
/** What the building has done to the grass: a bare site round the pit, the way along the new piers, and a stone road in. */
function trodden(light: boolean) {
  const r = rng(12);
  return tracks([12, -44], 210, light ? 768 : 1536, (c) => {
    const disc = (x: number, z: number, size: number) => {
      c.beginPath();
      c.arc(x, z, size, 0, 7);
      c.fill();
    };
    c.globalCompositeOperation = "source-over";
    c.fillStyle = "rgb(255 0 0)";
    c.fillRect(-39, -39, 78, 80);
    for (let k = 0; k < 150; k++) {
      const a = r() * 6.283;
      const far = 41 + 9 * r() + 5 * Math.sin(a * 3 + 1);
      disc(Math.sin(a) * far, -1 + Math.cos(a) * far, 3 + r() * 5);
    }
    for (let s = 20; s < 100; s += 2) {
      const { x, z } = onBridge(s);
      disc(x + (r() - 0.5) * 9, z, 6 + r() * 4);
    }
    for (const s of PIERS.slice(0, 2)) disc(onBridge(s).x, onBridge(s).z, 13);
    c.lineWidth = 7.5;
    c.strokeStyle = "rgb(60 255 0)";
    const road = new Path2D("M 125 -8 C 90 -20 66 -24 44 -22 C 30 -20 22 -26 16 -30");
    c.stroke(road);
    // Wheels and tracks keep to the same lines.
    c.globalCompositeOperation = "lighter";
    const rut = (path: Path2D, gauge: number, deep: number) => {
      c.save();
      for (const side of [-1, 1]) {
        c.translate(0, side * gauge * 0.5);
        c.strokeStyle = `rgb(0 0 ${deep})`;
        c.lineWidth = 0.55;
        c.stroke(path);
        c.translate(0, -side * gauge * 0.5);
      }
      c.restore();
    };
    rut(road, 2.1, 150);
    const { x, z } = onBridge(84);
    rut(new Path2D(`M 13 -30 C 14 -40 20 -50 27 -58 S ${x - 6} ${z + 10} ${x - 7} ${z}`), 2.4, 190);
    rut(new Path2D("M 2 32 C 1 44 -6 52 -20 56"), 2.4, 170);
  });
}

/** Weathering steel, four girders side by side, pushed out from the far bank to the pier they have reached. */
function* girders(): Generator<void, THREE.InstancedMesh> {
  const [deep, flange, web, thin] = [2.1, 0.5, 0.05, 0.05];
  const [h, w, t] = [deep / 2, flange / 2, web / 2];
  const outline = [[-w, -h], [w, -h], [w, -h + thin], [t, -h + thin], [t, h - thin], [w, h - thin], [w, h], [-w, h], [-w, h - thin], [-t, h - thin], [-t, -h + thin], [-w, -h + thin]] as const;
  const shape = new THREE.Shape(outline.map(([x, y]) => new THREE.Vector2(x, y)));
  const from = REACHED - 1.2;
  const long = PIERS.at(-1)! + 60 - from;
  const g = new THREE.ExtrudeGeometry(shape, { depth: long, bevelEnabled: false });
  g.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(g.getAttribute("position").count * 3), 3));
  yield;
  const mesh = new THREE.InstancedMesh(g, paint("#6a4632", { rough: 0.85, dustAmount: 0.2 }), 4);
  const turn = new THREE.Matrix4().makeRotationY(Math.PI - SKEW);
  const { x, z } = onBridge(from);
  for (let k = 0; k < 4; k++) mesh.setMatrixAt(k, new THREE.Matrix4().makeTranslation(x - 4.2 + k * 2.8, HIGH + 5.75 * FOOT + 0.16 + h, z).multiply(turn));
  mesh.castShadow = mesh.receiveShadow = true;
  mesh.computeBoundingSphere();
  return mesh;
}
