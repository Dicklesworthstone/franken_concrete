/**
 * What stands round a kiln line: the rest of the works, a quarry in the hill behind, woods, roads with their lamps, and the
 * tankers that take the cement away. All at the size such things usually have.
 * The line's own frame: metres, y up, clinker moving to +x, the viewer on the +z side.
 */
import * as THREE from "three";
import { smoothstep, v3, type V3 } from "../../models/kit";
import { carsInSteps, type Parked } from "../../models/cars";
import { COOLER } from "../../models/cooler-dims";
import { coarse, fromAfar, settling } from "../../models/kiln-parts";
import { railLamps } from "../../models/kiln-support";
import { towerLamps } from "../../models/preheater-tower";
import { litRooms } from "../../models/lit-rooms";
import { lowSunInSteps } from "../../models/low-sun";
import { Noise3 } from "../../models/maths";
import { landInSteps, road, roadInSteps, sunless, tracks } from "../../models/scenery";
import { slowly } from "../../models/slowly";
import { shadeOf } from "../../models/under";
import { MADE } from "../../models/under-works";
import { deckLamp, DEPARTMENTS, LOADING, MASTS, pole, WEAR } from "../../models/works";
import type { Lit } from "../../models/works-parts";
import { makeConvoy } from "../../models/works-tanker";
import { hayfield } from "./hayfield";
import { awayFrom, hinterland, type Kinds, orderWoods } from "./hinterland";
import { HAUL, hauled, outside, quarried, quarryInSteps, under } from "./quarry";
import { haulage } from "./quarry-trucks";

const TREES: Kinds = { edge: ["whiteoak", "redoak", "shagbark", "redcedar", "sweetgum"], deep: ["whiteoak", "redoak", "shagbark"], brush: ["sweetgum", "whiteoak"] };

/** To be called first of all: see `orderWoods`. */
export const orderTrees = (light: boolean) => void orderWoods(light, TREES, true);

const noise = new Noise3(11);
/** Level where the plant stands, then hills. The highest one holds the quarry, and the haul road from there is cut into its foot. */
export function hill(x: number, z: number): number {
  const rise = smoothstep(230, 900, Math.hypot(x * 0.8, z)) * (z < 40 ? 1 : 0.35);
  const ridge = 48 * Math.exp(-(((x + 340) / 330) ** 2) - ((z + 760) / 230) ** 2);
  const y = rise * (46 + 40 * noise.fbm(x / 420, 3, z / 420, 4)) + ridge;
  return THREE.MathUtils.lerp(hauled(z), y, smoothstep(9, 80, awayFrom(HAUL, x, z))) - 0.05;
}
const height = quarried(hill);

/* ---------- Roads and what drives on them ---------- */

type Way = [x: number, z: number][];
/** The road past the works, the concrete one round them, and the lanes under the cement silos. */
const MAIN: Way = [[-420, 96], [-200, 62], [-60, 46], [80, 44], [240, 66], [460, 150]];
const LOOP: Way = [[-128, 53.5], [-152, 36], [-158, -4], [-152, -52], [-118, -78], [-40, -79], [60, -80], [134, -79], [173.5, -34], [158, 20], [84, 44.5]];
const LANES: Way = [[-8, -79.5], [14, -97.3], [66, -97.3], [94, -80]];
/** The fence round the hayfield across the road, which keeps 14 m from the middle of it. */
const FIELD: Way = [[-262, 88], [-196, 76], [-58, 60], [80, 58], [236, 79.5], [318, 109], [372, 330], [-250, 330]];
/** Tankers on the road past the works: their way along it, where they are to begin with, and their pace in m/s. */
const DRIVING = [{ to: 1, from: 0.375, pace: 9.5 }, { to: -1, from: 0.6, pace: 10.5 }] as const;
/** How far along the road its lamps stand, as shares of its length. */
const LAMPS = [0.2, 0.27, 0.34, 0.41, 0.48, 0.55, 0.62, 0.69, 0.76];

/**
 * What a lamp throws down the wall it hangs on: brightest under the lamp, and less with the square of the distance. The
 * plane it is drawn on hangs from the lamp and is as wide and as tall as its instance says.
 */
const washing = () =>
  new THREE.ShaderMaterial({
    name: "lamplight on walls",
    transparent: true,
    depthWrite: false,
    blending: THREE.AdditiveBlending,
    vertexShader: `varying vec3 vAt; void main() {
  vec2 size = vec2(length(instanceMatrix[0].xyz), length(instanceMatrix[1].xyz));
  vAt = vec3(position.xy * size, position.x * 2.0);
  gl_Position = projectionMatrix * viewMatrix * instanceMatrix * vec4(position, 1.0);
}`,
    fragmentShader: `varying vec3 vAt; void main() {
  float near = 1.0 / (1.0 + dot(vAt.xy, vAt.xy) / 2.0);
  float edge = (1.0 - vAt.z * vAt.z) * smoothstep(0.0, -0.5, vAt.y);
  gl_FragColor = vec4(vec3(1.0, 0.68, 0.34) * 0.85 * near * edge, 1.0);
}`,
  });

export interface Works {
  group: THREE.Group;
  /** Where lamps hang. */
  lamps: V3[];
  /** Red lamps on what stands tallest. */
  beacons: V3[];
  /** Lamps near the ground, and how far their light reaches there. */
  low: [at: V3, reach: number][];
  /** Moves the tankers on the road to where they are `seconds` in. */
  drive(seconds: number): void;
}
/** Builds a step at a time, for the sun where it stands now. Wait between them, and the page goes on breathing. */
export async function makeWorks(light: boolean, sunward: V3, breathe: () => Promise<void>): Promise<Works> {
  const group = new THREE.Group();
  const lit: Lit = { lamps: [], beacons: [], walls: [], windows: [] };
  const low: Works["low"] = [];
  const g = new THREE.Group();
  const small = (make: () => void) => coarse(light, () => fromAfar(make));
  for (const department of DEPARTMENTS) {
    small(() => department(g, lit, height));
    await breathe();
  }
  const main = new THREE.CatmullRomCurve3(MAIN.map(([x, z]) => v3(x, 0, z)), false, "centripetal");
  small(() => {
    // On the side of the works, with the lamp over the edge of the road.
    for (const t of LAMPS) {
      const [p, d] = [main.getPointAt(t), main.getTangentAt(t)];
      p.add(v3(d.z, 0, -d.x).multiplyScalar(6));
      low.push([pole(g, p.x, height(p.x, p.z), p.z, Math.atan2(-d.z, d.x)), 19]);
    }
    for (const [x, z, ry] of [[-10, -73.5, Math.PI], [-70, -73, Math.PI], [104, -73.5, Math.PI], [-148, 6, -1.6], [30, -20, 0.6], [112, 20, -0.4]] as const) low.push([pole(g, x, 0, z, ry), 17]);
    // Over the decks of the kiln's piers and its drive, and along the far side of the floor that the burner stands on.
    for (const p of railLamps()) lit.lamps.push(deckLamp(g, p.x, p.y, p.z, Math.PI));
    for (const x of [44.5, 50.5, 56.5]) lit.lamps.push(deckLamp(g, x, COOLER.floor.y, COOLER.floor.z0 + 0.07));
  });
  await breathe();
  group.add(await slowly(settling(g, WEAR)));
  await breathe();
  for (const w of lit.walls) if (w.drop < 9) low.push([v3(Math.sin(w.ry), 0, Math.cos(w.ry)).multiplyScalar(1.6).add(w.at), 8]);

  /* ---------- Lit windows, and the light of lamps on walls ---------- */
  const m = new THREE.Matrix4();
  const lay = (mesh: THREE.InstancedMesh, i: number, at: V3, ry: number, w: number, h: number) => mesh.setMatrixAt(i, m.makeRotationY(ry).scale(v3(w, h, 1)).setPosition(at));
  const washed = new THREE.InstancedMesh(new THREE.PlaneGeometry(1, 1).translate(0, -0.5, 0), washing(), lit.walls.length);
  lit.walls.forEach((w, i) => lay(washed, i, w.at, w.ry, 13, Math.min(w.drop, 16)));
  washed.renderOrder = 5;
  washed.frustumCulled = false;
  group.add(litRooms(lit.windows, "#ffb95c", 1.15), washed);

  /* ---------- Ground and roads ---------- */
  // Gravel where the plant stands and on the haul road, thinning out towards the grass.
  const gravel = tracks([-40, -170], 720, light ? 512 : 1536, (c) => {
    // It ends at the road's far shoulder. Beyond that is a verge of grass, and then a fence.
    c.beginPath();
    c.lineTo(-420, -540);
    for (const p of main.getSpacedPoints(60)) c.lineTo(p.x, p.z + 5.4);
    c.lineTo(460, -540);
    c.clip();
    c.strokeStyle = c.fillStyle = "rgb(0 255 0 / 0.2)";
    for (let i = 0; i < 8; i++) {
      const [a, b] = [190 + i * 4, 88 + i * 3];
      c.beginPath();
      c.roundRect(-5 - a, -25 - b, 2 * a, 2 * b, 46);
      c.fill();
      c.lineWidth = 13 + i * 1.5;
      c.beginPath();
      for (const [x, z] of HAUL) c.lineTo(x, z);
      c.stroke();
    }
  });
  await breathe();
  const country = hinterland({
    seed: 11,
    level: 0,
    flat: 230,
    height,
    way: MAIN,
    // None in front, where the reader stands, until far beyond.
    off: (x, z) => Math.max(Math.min(Math.max(Math.abs(x + 5) - 222, Math.abs(z + 25) - 104), 30 + Math.abs(x) * 0.25 - z), Math.hypot(x, z) - 780),
    closed: (x, z) => 330 - Math.hypot(x + 310, z + 600),
    // The pit, its road, and the cutting under the power line.
    keep: (x, z) => Math.min(outside(hill, x, z) - 4, awayFrom(HAUL, x, z) - 14, awayFrom(MASTS, x, z) - 19),
    afar: true,
    // Where kiln.ts puts the camera for the whole line on a phone.
    eye: [274, 75, 350],
  });
  // With the sun five degrees up, a wood of 20 m on the hill to the west shades all of it.
  const field = await slowly(hayfield({ outline: FIELD, way: 0.12, height, fenced: [0, 5], seed: 4, light }));
  group.add(sunless(await slowly(landInSteps({ kind: "grass", dry: true, radius: 2600, height: under(hill), worn: { kind: "wood", at: country.litter }, tracks: gravel, hay: field.picture }))), sunless(field.group));
  await breathe();
  // It stands behind the hills, so the slopes on this side lie in the shade, and only the tops along the ridges catch it.
  const sun = await slowly(lowSunInSteps(sunward, (x, z) => height(x, z) + (country.inWoods(x, z) > 2 ? 19 : 0), 1700, 20));
  await breathe();
  const quarrying = haulage(hill);
  group.add(sun.cast(await slowly(quarryInSteps(hill, light, quarrying.muck, quarrying.legs.map((l) => l.at)))));
  await breathe();
  group.add(sunless(await slowly(roadInSteps(MAIN, { lanes: 2, height, lift: 0.016 }))));
  await breathe();
  group.add(sunless(road(LOOP, { lanes: 1, width: 7, marks: false, concrete: true, height, lift: 0.01 })));
  await breathe();
  group.add(sunless(road(LANES, { lanes: 1, width: 12, marks: false, concrete: true, height, lift: 0.04, fall: 0.01 })));
  await breathe();

  // The sky doesn't reach under the line and between the buildings. The roads lie highest there, 4 cm up.
  for (const name of ["line", "buildings"] as const) {
    const shade = shadeOf(MADE[name], name);
    shade.position.y = 0.045;
    group.add(shade);
    await breathe();
  }

  /* ---------- Trucks and cars ---------- */
  const convoy = makeConvoy(DRIVING.length + LOADING.length);
  LOADING.forEach((t, i) => convoy.place(DRIVING.length + i, t.spout + 5.2 * t.to, 0.32, t.z, (t.to * Math.PI) / 2));
  const long = main.getLength();
  const [at, ahead] = [v3(), v3()];
  const drive = (seconds: number) => {
    quarrying.drive(seconds);
    DRIVING.forEach((t, i) => {
      const along = THREE.MathUtils.euclideanModulo(t.from + (t.to * t.pace * seconds) / long, 1);
      main.getPointAt(along, at);
      main.getTangentAt(along, ahead).multiplyScalar(t.to);
      convoy.place(i, at.x - ahead.z * 1.85, height(at.x, at.z) + 0.063, at.z + ahead.x * 1.85, Math.atan2(ahead.x, ahead.z));
    });
  };
  drive(0);
  const kinds = ["pickup", "sedan", "wagon", "pickup", "van", "pickup", "sedan", "pickup"] as const;
  const parked: Parked[] = kinds.map((kind, i) => ({ kind, x: 1 + i * 3 + (i > 3 ? 1.6 : 0), z: -25 + (i % 3) * 0.2, yaw: i % 4 === 1 ? 0 : Math.PI }));
  group.add(convoy.group, sunless(quarrying.group), (await slowly(carsInSteps(parked, "far"))).group);
  group.traverse((o) => void (o.name === "shade under it" && sunless(o)));
  await breathe();

  /* ---------- Woods ---------- */
  group.add(sun.cast(await country.grow(light, TREES)));

  /* ---------- Where lamps hang ---------- */
  const { lamps, beacons } = lit;
  lamps.push(...towerLamps());
  // Those on walls and decks are among `lit.lamps` already.
  for (const [p, reach] of low) if (reach > 10) lamps.push(p);
  return { group, lamps, beacons, low, drive };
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
export function pools(lamps: Works["low"]): THREE.InstancedMesh {
  const m = new THREE.ShaderMaterial({
    name: "lamplight",
    transparent: true,
    depthWrite: false,
    blending: THREE.AdditiveBlending,
    vertexShader: "varying vec2 vAt; void main() { vAt = position.xz; gl_Position = projectionMatrix * viewMatrix * instanceMatrix * vec4(position, 1.0); }",
    fragmentShader: "varying vec2 vAt; void main() { float d = length(vAt); gl_FragColor = vec4(vec3(1.0, 0.72, 0.4) * 0.42 * pow(max(0.0, 1.0 - d), 2.0), 1.0); }",
  });
  const mesh = new THREE.InstancedMesh(new THREE.CircleGeometry(1, 40).rotateX(-Math.PI / 2), m, lamps.length);
  lamps.forEach(([p, reach], i) => mesh.setMatrixAt(i, new THREE.Matrix4().makeScale(reach, 1, reach).setPosition(p.x, 0.22, p.z)));
  mesh.frustumCulled = false;
  return mesh;
}
