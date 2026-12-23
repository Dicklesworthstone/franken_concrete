/**
 * Falling concrete. Every piece leaves an outlet with the speed it has there and falls freely; the stream narrows as it
 * speeds up, and lumps break off it. Where it lands is given. Metres and seconds.
 */
import * as THREE from "three";
import { wetConcrete } from "../../models/crane-load";
import { Noise3, rng, v3, type V3 } from "../../models/kit";

const G = 9.80665;
const noise = new Noise3(29);
const [RINGS, SIDES, LUMPS] = [16, 14, 34];

/** A grid of points closed round one way, with normals worked out afresh for every shape. */
function skin(rows: number, across: number, round: boolean) {
  const g = new THREE.BufferGeometry();
  const wide = across + (round ? 1 : 0);
  g.setAttribute("position", new THREE.BufferAttribute(new Float32Array(rows * wide * 3), 3).setUsage(THREE.DynamicDrawUsage));
  g.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(rows * wide * 3), 3));
  g.setAttribute("uv", new THREE.BufferAttribute(new Float32Array(rows * wide * 2), 2));
  const index: number[] = [];
  for (let i = 0; i + 1 < rows; i++)
    for (let j = 0; j + 1 < wide; j++) {
      const o = i * wide + j;
      index.push(o, o + 1, o + wide, o + 1, o + wide + 1, o + wide);
    }
  g.setIndex(index);
  const mesh = new THREE.Mesh(g, wetConcrete());
  mesh.frustumCulled = false;
  mesh.receiveShadow = true;
  return { mesh, at: g.getAttribute("position") as THREE.BufferAttribute, done: () => ((g.getAttribute("position").needsUpdate = true), g.computeVertexNormals()) };
}

export interface Fall {
  from: V3;
  /** Speed at the outlet, m/s, and the outlet's radius. */
  speed: V3;
  radius: number;
  /** Height at which it lands. */
  floor: number;
}
export interface Stream {
  group: THREE.Group;
  /** `t` runs on while concrete does. Nothing falls without a `fall`. */
  set(t: number, fall?: Fall): void;
}
export function makeStream(heap: boolean): Stream {
  const group = new THREE.Group();
  const rope = skin(RINGS, SIDES, true);
  const r = rng(47);
  const stone = new THREE.IcosahedronGeometry(1, 1);
  const p = stone.getAttribute("position");
  for (let i = 0; i < p.count; i++) {
    const k = 0.72 + 0.5 * noise.fbm(p.getX(i) * 1.7, p.getY(i) * 1.7, p.getZ(i) * 1.7, 2);
    p.setXYZ(i, p.getX(i) * k, p.getY(i) * k * 0.85, p.getZ(i) * k);
  }
  stone.computeVertexNormals();
  stone.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(p.count * 3), 3));
  const lumps = new THREE.InstancedMesh(stone, wetConcrete(), LUMPS);
  lumps.frustumCulled = false;
  rope.mesh.castShadow = true;
  const each = Array.from({ length: LUMPS }, () => ({ late: r(), size: 0.012 + 0.03 * r() ** 2, way: r() * Math.PI * 2, out: 0.25 + r() * 0.95, spin: r() * 9 }));
  group.add(rope.mesh, lumps);
  const pile = heap ? skin(9, 22, true) : undefined;
  if (pile) group.add(pile.mesh);
  const [m, q, s, axis, c] = [new THREE.Matrix4(), new THREE.Quaternion(), v3(), v3(0.6, 0.64, 0.48), v3()];
  return {
    group,
    set(t, fall) {
      group.visible = !!fall;
      if (!fall) return;
      const { from, speed, radius, floor } = fall;
      const drop = Math.max(0.05, from.y - floor);
      const time = (speed.y + Math.sqrt(speed.y ** 2 + 2 * G * drop)) / G;
      const start = Math.max(0.6, speed.length());
      const at = (k: number) => c.copy(from).addScaledVector(speed, k).setY(from.y + speed.y * k - (G * k * k) / 2);
      for (let i = 0; i < RINGS; i++) {
        const k = (time * i) / (RINGS - 1);
        at(k);
        const narrow = Math.sqrt(start / Math.hypot(speed.x, speed.y - G * k, speed.z, 0.3));
        // What left the outlet together stays together, so the roughness falls with it.
        const born = (t - k) * 5;
        const rough = 0.16 + 0.5 * (i / RINGS);
        for (let j = 0; j <= SIDES; j++) {
          const a = ((j % SIDES) / SIDES) * Math.PI * 2;
          const w = radius * Math.min(1.02, narrow) * (1 + rough * 1.5 * noise.fbm(Math.cos(a) * 1.3, born, Math.sin(a) * 1.3, 2)) * (i === RINGS - 1 ? 1.5 : 1);
          rope.at.setXYZ(i * (SIDES + 1) + j, c.x + Math.cos(a) * w, c.y, c.z + Math.sin(a) * w);
        }
      }
      rope.done();
      each.forEach((l, i) => {
        const k = ((t / time + l.late) % 1) * time;
        at(k);
        const side = radius * (0.7 + l.out * (k / time));
        m.compose(c.add(v3(Math.cos(l.way) * side, 0, Math.sin(l.way) * side)), q.setFromAxisAngle(axis, l.spin + k * 7), s.setScalar(l.size));
        lumps.setMatrixAt(i, m);
      });
      lumps.instanceMatrix.needsUpdate = true;
      if (!pile) return;
      const foot = at(time);
      for (let i = 0; i < 9; i++)
        for (let j = 0; j <= 22; j++) {
          const [k, a] = [i / 8, ((j % 22) / 22) * Math.PI * 2];
          const wide = 0.62 * k * (1 + 0.5 * noise.fbm(Math.cos(a) * 1.4 + foot.x, t * 0.25, Math.sin(a) * 1.4 + foot.z, 2));
          const high = 0.17 * (1 - k * k) ** 1.4 * (1 + 0.8 * noise.fbm(k * 3 + foot.x, t * 0.6, a * 2, 2)) - (k === 1 ? 0.05 : 0);
          pile.at.setXYZ(i * 23 + j, foot.x + Math.cos(a) * wide, floor + high, foot.z + Math.sin(a) * wide);
        }
      pile.done();
    },
  };
}

/** Concrete sliding down a chute that ends at `mouth` and points `along`: `long` metres of it, `half` wide and `deep`. */
export function makeSlide(long: number, half: number, deep: number) {
  const [rows, across] = [26, 9];
  const sheet = skin(rows, across, false);
  const [side, up, c] = [v3(), v3(), v3()];
  return {
    mesh: sheet.mesh,
    set(t: number, speed: number, mouth: V3, along: V3) {
      side.crossVectors(v3(0, 1, 0), along).normalize();
      up.crossVectors(along, side);
      for (let i = 0; i < rows; i++) {
        const s = (long * i) / (rows - 1);
        for (let j = 0; j < across; j++) {
          const u = (j / (across - 1)) * 2 - 1;
          const w = half * (1 + 0.35 * (s / long));
          const lump = noise.fbm(u * 2.2, (s + t * speed) * 4.5, 1.7, 3);
          const y = 0.012 + deep * (0.72 + 0.28 * (1 - u * u)) + 0.05 * lump * (1 - u ** 6);
          c.copy(mouth).addScaledVector(along, -s).addScaledVector(side, u * w).addScaledVector(up, y);
          sheet.at.setXYZ(i * across + j, c.x, c.y, c.z);
        }
      }
      sheet.done();
    },
  };
}
