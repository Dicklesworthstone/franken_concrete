/**
 * For the studio only: the city's bridges on their own ground, at the map's scale of ten metres to a unit and with its
 * heights half as tall again. The site draws the map itself in `client/labs/bridges.ts`.
 */
import * as THREE from "three";
import { bytes, type City, points } from "../records";
import { cityBridges, POOL, UNRATED } from "./bridge";

const S = 0.1;
const LIFT = 1.5;

/**
 * `option`: a record's id to stand at, or nothing for the whole city. `day` paints the ground light. `plain` leaves
 * slender members at their true size however far off. `checks` tints every fifth bridge red and the rest blue.
 * `squeezed` samples the land over three quarters of its height, which is how the records' own grid lines up with the
 * rivers.
 */
export async function exhibit(option: string) {
  const words = option.split(/[ ,]+/).filter(Boolean);
  const has = (w: string) => words.includes(w);
  const city = (await import("../../data/pittsburgh.json")).default as unknown as City;
  const land = bytes(city.land);
  const cell = (c: number, q: number) => land[Math.max(0, Math.min(city.rows - 1, q)) * city.cols + Math.max(0, Math.min(city.cols - 1, c))]!;
  const ground = (x: number, y0: number) => {
    const y = has("squeezed") ? city.tall / 2 + (y0 - city.tall / 2) * 0.76 : y0;
    const [c, q] = [(x / city.wide) * (city.cols - 1), (1 - y / city.tall) * (city.rows - 1)];
    const [a, b] = [Math.floor(c), Math.floor(q)];
    const mix = (p: number, r: number, t: number) => p + (r - p) * t;
    return mix(mix(cell(a, b), cell(a + 1, b), c - a), mix(cell(a, b + 1), cell(a + 1, b + 1), c - a), q - b);
  };
  const records = [...city.bridges, ...UNRATED];
  const t0 = performance.now();
  const all = cityBridges(records, { ground, lift: LIFT });
  console.log(`studio: ${records.length} bridges, ${all.geometry.index!.count / 3} triangles, ${(performance.now() - t0).toFixed(0)} ms`);

  const world = new THREE.Group();
  const hills = new THREE.PlaneGeometry(city.wide, city.tall, 480, 316).rotateX(-Math.PI / 2).translate(city.wide / 2, 0, -city.tall / 2);
  const p = hills.getAttribute("position");
  for (let i = 0; i < p.count; i++) p.setY(i, ground(p.getX(i), -p.getZ(i)) * LIFT);
  hills.computeVertexNormals();
  const earth = new THREE.Mesh(hills, new THREE.MeshStandardMaterial({ color: has("day") ? "#6f7359" : "#23282f", roughness: 1 }));
  earth.receiveShadow = true;
  world.add(earth);
  const at: number[] = [];
  for (const w of city.water) {
    const ring = points(w).map(([x, y]) => new THREE.Vector2(x, -y));
    for (const f of THREE.ShapeUtils.triangulateShape(ring, [])) for (const i of f) at.push(ring[i]!.x, 0, ring[i]!.y);
  }
  const flat = new THREE.BufferGeometry();
  flat.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
  flat.computeVertexNormals();
  // The land is coarser than the banks and stands above the river in places: the water is painted over it without
  // writing depth, and the bridges after both.
  const water = new THREE.Mesh(flat, new THREE.MeshStandardMaterial({ color: has("day") ? "#4f6460" : "#0f3550", roughness: 0.25, side: THREE.DoubleSide, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -40, polygonOffsetUnits: -4000 }));
  water.renderOrder = 1;
  water.position.y = POOL * LIFT;
  water.receiveShadow = true;
  world.add(water);

  const material = all.dress(new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.7, metalness: 0.1 }), has("plain") ? 0 : 0.9);
  if (has("checks")) records.forEach((_, k) => all.mark(k, new THREE.Color(k % 5 ? 0x4fc3ff : 0xff3d22), 0.55, 0.25));
  const mesh = new THREE.Mesh(all.geometry, material);
  mesh.castShadow = mesh.receiveShadow = true;
  mesh.renderOrder = 2;
  mesh.onBeforeRender = (r) => all.resize(r.domElement.height);
  world.add(mesh);

  const k = records.findIndex((b) => has(b.id));
  const [x, y, z] = k < 0 ? [city.wide / 2, 0, -city.tall / 2] : all.tops[k]!;
  world.position.set(-x, -y, -z);
  const object = new THREE.Group();
  object.add(world);
  // One unit is a metre when standing at a bridge, and ten over the city.
  object.scale.setScalar(k < 0 ? S : 1);
  return { object, reach: k < 0 ? 420 : 260, grounded: true };
}
