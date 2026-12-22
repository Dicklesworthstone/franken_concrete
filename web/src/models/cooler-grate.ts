/**
 * What moves in the cooler: plate rows, every second one pushed by a frame on rollers, the clinker that rides on them, the
 * lumps that fall from the kiln's lip, the hammer crusher and the pan conveyor that takes the clinker away.
 */
import * as THREE from "three";
import { Noise3, mats, rng } from "./kit";
import { COOLER as C, grateY } from "./cooler-dims";
import { TAU, box, cyl, forged, machine, plain, settle } from "./kiln-parts";
import { isCoarse, isFar } from "./kiln-fuse";
import { hot, type Heat } from "./kiln-heat";
import { PEBBLES, TONE, nodule } from "./kiln-bed";

const plateIron = plain(new THREE.MeshStandardMaterial({ color: "#6d655d", metalness: 0.7, roughness: 0.5, name: "grate plate" }));
const W = C.width;
/** The rows' front edges, from the kiln: first the fixed inlet, then fixed and moving rows in turn. */
const ROWS = (() => {
  const fixed: number[] = [];
  const moving: number[] = [];
  for (let x = C.inlet + C.row.pitch; x <= C.from + 1e-6; x += C.row.pitch) fixed.push(x);
  let push = true;
  for (let x = C.from + C.row.pitch; x <= C.to + 1e-6; x += C.row.pitch, push = !push) (push ? moving : fixed).push(x);
  return { fixed, moving };
})();
/** Plates lie at this angle, nose up. The moving rows slide along it, so that each nose rides on the row in front. */
const TILT = C.row.tilt;

/** Axles of the rollers the moving frame rides on. */
const AXLES = Array.from({ length: 2 * C.roller.pairs }, (_, i) => {
  const x = C.roller.x + Math.floor(i / 2) * C.roller.pitch;
  return { x, y: grateY(x) - C.roller.below, z: i % 2 ? C.roller.z : -C.roller.z };
});

/** One row: its plates side by side with their noses, air slots, and the beam that carries them. Origin at the nose. */
function row(): THREE.Mesh {
  const g = new THREE.Group();
  const { plates, length, thick } = C.row;
  const w = W / plates;
  const n = isFar() ? 1 : plates;
  for (let i = 0; i < n; i++) box(g, plateIron, length, thick, W / n - 0.004, -length / 2, -thick / 2, -W / 2 + (W / n) * (i + 0.5), { r: 0 });
  if (!isFar()) for (const x of [-0.1, -0.17, -0.24]) box(g, mats.black(), 0.009, 0.002, W - w * 0.3, x, 0.0006, 0, { r: 0 });
  box(g, machine, 0.09, 0.16, W + 0.06, -0.36, -0.13, 0, { r: 0 });
  return settle(g, { mud: 0, dust: 0.3 }).children[0] as THREE.Mesh;
}

const T_END = 110;
/** Clinker's temperature: the cold front climbs through the layer as it travels, so only the top still glows further on. */
const LAYER = `
float along = vF.x - ${C.inlet.toFixed(2)}, ground = ${C.inletY.toFixed(2)} - min(along, 3.0) * ${((C.inletY - C.fromY) / (C.from - C.inlet)).toFixed(4)} - max(along - 3.0, 0.0) * ${C.slope.toFixed(4)};
float up = clamp((vF.y - ground) / ${C.bed.toFixed(2)}, 0.0, 1.1), front = -0.15 + along / 12.0;
float hotShare = smoothstep(front - 0.35, front + 0.3, up) * (1.0 - smoothstep(7.0, 17.0, along));`;

export interface Grate {
  group: THREE.Group;
  /** `stroke` in metres; `travel` of the layer in metres; `fall` counted in falls; `crusher` in radians; `belt` in metres. */
  set(o: { stroke: number; travel: number; fall: number; crusher: number; belt: number }): void;
}
export function makeGrate(heat: Heat, o: { open: boolean }): Grate {
  const light = isCoarse();
  const group = new THREE.Group();
  const [m, q, one] = [new THREE.Matrix4(), new THREE.Quaternion(), new THREE.Vector3(1, 1, 1)];
  const nose = (x: number) => new THREE.Vector3(x, grateY(x) + 0.03, 0);
  const lay = (mesh: THREE.InstancedMesh, xs: number[]) => {
    xs.forEach((x, i) => mesh.setMatrixAt(i, m.compose(nose(x), q.setFromAxisAngle(new THREE.Vector3(0, 0, 1), x <= C.from + 0.01 ? 0 : TILT), one)));
    mesh.castShadow = mesh.receiveShadow = true;
    mesh.frustumCulled = false;
  };

  /* ---------- Rows and their frame ---------- */
  const pushed = new THREE.Group();
  if (o.open) {
    const plates = row();
    const still = new THREE.InstancedMesh(plates.geometry, plates.material, ROWS.fixed.length);
    lay(still, ROWS.fixed);
    const moving = new THREE.InstancedMesh(plates.geometry, plates.material, ROWS.moving.length);
    lay(moving, ROWS.moving);
    pushed.add(moving);
    group.add(still);
    const f = new THREE.Group();
    const [a, b] = [ROWS.moving[0]! - 0.6, ROWS.moving.at(-1)!];
    const middle = (a + b) / 2;
    const lean = -Math.atan(C.slope);
    for (const s of [-1, 1]) box(f, machine, b - a, 0.3, 0.14, middle, grateY(middle) - 0.62, s * 1.25, { r: 0.01 }).rotation.z = lean;
    for (const x of light ? [] : ROWS.moving) {
      box(f, machine, 0.07, 0.26, 2.7, x - 0.36, grateY(x) - 0.34, 0, { r: 0 });
    }
    // Tracks under the beams, as steep as the plates, so that the frame stays on its rollers as it slides.
    for (const { x, y, z } of light ? [] : AXLES) {
      const lift = C.roller.r + 0.05;
      box(f, forged, 0.36, 0.1, 0.12, x - lift * Math.sin(TILT), y + lift * Math.cos(TILT), z, { r: 0, rz: TILT });
    }
    // The cylinder's rod and the bracket it pushes on.
    const pin = grateY(C.push) - 0.9;
    box(f, machine, 0.3, 0.5, 2.6, C.push, pin + 0.05, 0, { r: 0.02 });
    cyl(f, mats.chrome(), 0.055, 1.0, C.push - 0.6, pin, 0, { axis: "x", seg: 14 });
    pushed.add(settle(f, { mud: 0, dust: 0.4 }));
  }
  group.add(pushed);
  // The rollers the frame rides on.
  const spots = o.open && !light ? AXLES : [];
  const wheel = new THREE.Group();
  cyl(wheel, forged, C.roller.r, 0.16, 0, 0, 0, { axis: "z", seg: 20 });
  cyl(wheel, forged, 0.05, 0.42, 0, 0, 0, { axis: "z", seg: 10 });
  for (let i = 0; i < 4; i++) cyl(wheel, mats.black(), 0.02, 0.164, 0.085 * Math.cos((i * TAU) / 4), 0.085 * Math.sin((i * TAU) / 4), 0, { axis: "z", seg: 8 });
  const wheelMesh = settle(wheel, { mud: 0, dust: 0 }).children[0] as THREE.Mesh;
  const rollers = new THREE.InstancedMesh(wheelMesh.geometry, wheelMesh.material, Math.max(1, spots.length));
  rollers.frustumCulled = false;
  if (spots.length) group.add(rollers);

  /* ---------- The clinker layer ---------- */
  const uTravel = { value: 0 };
  const clinker = hot(new THREE.MeshStandardMaterial({ roughness: 0.95 }), heat, {
    key: "cooler layer",
    still: true,
    head: `${PEBBLES}\nuniform float uTravel;`,
    uniforms: { uTravel },
    body: `${LAYER}
vec2 q = abs(fN.y) > 0.5 ? vec2(vF.x - uTravel, vF.z) : abs(fN.x) > 0.6 ? vF.yz : vec2(vF.x - uTravel, vF.y * 1.04 + vF.x * 0.05);
vec2 big = pebbles(q * 9.0), mid = pebbles(q * 21.0 + 4.0), fine = pebbles(q * 50.0 + 9.0);
float h = big.x * 0.8, id = big.y;
if (mid.x * 0.66 > h) { h = mid.x * 0.66; id = mid.y; }
if (fine.x * 0.4 > h) { h = fine.x * 0.4; id = fine.y; }
h = min(1.0, h);
diffuseColor.rgb = ${TONE} * 1.15 * (0.6 + 0.8 * id) * (0.3 + 0.7 * h);
high = clamp(0.004 / px, 0.0, 1.0) * 0.06 * h; rough = 0.94; metal = 0.0;
warm = mix(${T_END}.0, 1330.0 - 12.0 * along, hotShare) + 60.0 * (id - 0.5); glowing = mix(1.0, 0.45, h);
shade = ${o.open} ? 0.75 : 0.2;`,
  });
  const n = new Noise3(77);
  const [z0, z1] = [-W / 2, o.open ? 1.0 : W / 2];
  const [nx, nz] = light ? [24, 3] : isFar() ? [90, 8] : [190, 16];
  const end = C.to + 0.35;
  const top = (x: number, z: number) => {
    // Heaped where it lands, on the side the kiln throws it, then level; it breaks off over the last row.
    const land = Math.exp(-(((x - 36.9) / 1.0) ** 2)) * (0.42 + 0.2 * Math.exp(-(((z + 0.9) / 0.9) ** 2)));
    const back = THREE.MathUtils.smoothstep(x, C.inlet - 0.1, C.inlet + 0.9);
    const out = 1 - THREE.MathUtils.smoothstep(x, C.to - 0.25, end) * 0.96;
    return grateY(Math.min(x, C.to)) + ((C.bed + 0.05 * n.fbm(x * 0.9, z * 1.2, 0, 3)) * (0.35 + 0.65 * back) + land * back) * out;
  };
  const [pos, idx]: [number[], number[]] = [[], []];
  const at = (i: number) => C.inlet - 0.05 + ((end - C.inlet + 0.05) * i) / nx;
  for (let i = 0; i <= nx; i++) for (let j = 0; j <= nz; j++) pos.push(at(i), top(at(i), z0 + ((z1 - z0) * j) / nz), z0 + ((z1 - z0) * j) / nz);
  for (let i = 0; i < nx; i++)
    for (let j = 0; j < nz; j++) {
      const [a, b] = [i * (nz + 1) + j, (i + 1) * (nz + 1) + j];
      idx.push(a, a + 1, b + 1, a, b + 1, b);
    }
  if (o.open) {
    // The cut face along the layer.
    const base = pos.length / 3;
    for (let i = 0; i <= nx; i++) pos.push(at(i), top(at(i), z1), z1, at(i), grateY(Math.min(at(i), C.to)) + 0.02, z1);
    for (let i = 0; i < nx; i++) idx.push(base + i * 2, base + i * 2 + 1, base + i * 2 + 3, base + i * 2, base + i * 2 + 3, base + i * 2 + 2);
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setIndex(idx);
  g.computeVertexNormals();
  const layer = new THREE.Mesh(g, clinker);
  layer.receiveShadow = true;
  if (o.open) group.add(layer);

  /* ---------- Lumps falling from the kiln ---------- */
  const r = rng(12);
  const lumps = Array.from({ length: o.open && !light ? (isFar() ? 160 : 420) : 0 }, () => ({ late: r(), z: -1.1 + 1.5 * (r() - 0.5), x: 36.02 + 0.1 * r(), v: 0.25 + 0.55 * r(), size: 0.012 + 0.03 * r() ** 2, spin: 4 + 14 * r(), tilt: r() * 6.28 }));
  const lump = hot(new THREE.MeshStandardMaterial({ roughness: 0.95 }), heat, {
    key: "falling clinker",
    still: true,
    body: `diffuseColor.rgb = ${TONE}; warm = 1290.0; glowing = 0.8; shade = 0.4;`,
  });
  const falling = new THREE.InstancedMesh(nodule(), lump, Math.max(1, lumps.length));
  falling.frustumCulled = false;
  if (lumps.length) group.add(falling);

  /* ---------- Crusher and pans ---------- */
  const K = C.crusher;
  const rotor = new THREE.Group();
  if (o.open) {
    const t = new THREE.Group();
    cyl(t, forged, 0.13, W + 1.9, 0, 0, 0, { axis: "z", seg: 20 });
    for (let i = 0; i < K.discs; i++) {
      const z = -W / 2 + 0.35 + (i * (W - 0.7)) / (K.discs - 1);
      cyl(t, machine, 0.4, 0.07, 0, 0, z, { axis: "z", seg: 24 });
      if (i === K.discs - 1 || light) continue;
      for (let k = 0; k < 6; k++) {
        const a = ((k + (i % 2) * 0.5) * TAU) / 6;
        for (const e of [0.28, 0.72]) {
          const h = new THREE.Group();
          h.position.set(0, 0, z + (e * (W - 0.7)) / (K.discs - 1));
          h.rotation.z = a;
          t.add(h);
          box(h, plateIron, 0.12, 0.34, 0.12, 0, K.r - 0.17, 0, { r: 0.012 });
        }
      }
    }
    rotor.add(settle(t, { mud: 0, dust: 0.3 }));
  }
  rotor.position.set(K.x, K.y, 0);
  group.add(rotor);

  // Pans on the conveyor, each heaped with clinker, climbing away from the pit.
  const pan = new THREE.Group();
  box(pan, machine, 0.6, 0.03, 1.3, 0, 0, 0, { r: 0 });
  for (const s of [-1, 1]) box(pan, machine, 0.6, 0.26, 0.025, 0, 0.13, s * 0.65, { r: 0 });
  box(pan, plain(new THREE.MeshStandardMaterial({ color: "#3a3d38", roughness: 0.96, name: "clinker" })), 0.6, 0.16, 1.2, 0, 0.09, 0, { r: 0.06 });
  if (!light) for (const s of [-1, 1]) cyl(pan, forged, 0.07, 0.09, 0.29, -0.09, s * 0.74, { axis: "z", seg: 12 });
  const panMesh = settle(pan, { mud: 0, dust: 0.25 }).children[0] as THREE.Mesh;
  const pans = new THREE.InstancedMesh(panMesh.geometry, panMesh.material, BELT.count);
  pans.castShadow = pans.receiveShadow = true;
  pans.frustumCulled = false;
  group.add(pans);

  const [p, s3, axis, zAxis] = [new THREE.Vector3(), new THREE.Vector3(), new THREE.Vector3(), new THREE.Vector3(0, 0, 1)];
  return {
    group,
    set({ stroke, travel, fall, crusher, belt }) {
      const d = Math.min(C.stroke, Math.max(0, stroke)) - C.stroke / 2;
      pushed.position.set(d * Math.cos(TILT), d * Math.sin(TILT), 0);
      spots.forEach(({ x, y, z }, i) => rollers.setMatrixAt(i, m.compose(p.set(x, y, z), q.setFromAxisAngle(zAxis, -d / C.roller.r), one)));
      if (spots.length) rollers.instanceMatrix.needsUpdate = true;
      uTravel.value = travel;
      lumps.forEach((l, i) => {
        // Falls from the lip under gravity: the drop goes with the square of the time.
        const t = (((fall + l.late) % 1) + 1) % 1;
        p.set(l.x + l.v * t, 10.1 - 2.75 * t * t, l.z);
        falling.setMatrixAt(i, m.compose(p, q.setFromAxisAngle(axis.set(Math.sin(l.tilt), 0.3, Math.cos(l.tilt)).normalize(), l.spin * t), s3.setScalar(l.size)));
      });
      if (lumps.length) falling.instanceMatrix.needsUpdate = true;
      rotor.rotation.z = -crusher;
      const shift = ((belt % BELT.pitch) + BELT.pitch) % BELT.pitch;
      for (let i = 0; i < BELT.count; i++) pans.setMatrixAt(i, m.compose(beltAt(i * BELT.pitch + shift, p), q.setFromAxisAngle(zAxis, beltLean(i * BELT.pitch + shift)), one));
      pans.instanceMatrix.needsUpdate = true;
    },
  };
}

/** The pan conveyor: level under the crusher, then up a slope. */
export const BELT = { x: 67.6, y: 1.05, flat: 4.2, bend: 2.6, rise: 0.42, pitch: 0.62, count: 36 } as const;
const lean = (s: number) => BELT.rise * THREE.MathUtils.clamp((s - BELT.flat) / BELT.bend, 0, 1);
export const beltLean = (s: number) => lean(s);
export function beltAt(s: number, to: THREE.Vector3): THREE.Vector3 {
  const { flat, bend, rise } = BELT;
  const k = THREE.MathUtils.clamp(s - flat, 0, bend);
  const r = bend / rise;
  const a = k / r;
  const over = Math.max(0, s - flat - bend);
  return to.set(BELT.x + Math.min(s, flat) + r * Math.sin(a) + over * Math.cos(rise), BELT.y + r * (1 - Math.cos(a)) + over * Math.sin(rise), 0);
}
