/**
 * One cubic yard, taken apart. Each layer is as thick as the volume the engine gave that material, so the seven of them
 * always close up into the cube beside them: the same yard, poured and cut open.
 */
import * as THREE from "three";
import { RoomEnvironment } from "three/examples/jsm/environments/RoomEnvironment.js";
import { RoundedBoxGeometry } from "three/examples/jsm/geometries/RoundedBoxGeometry.js";
import { type Lab, mix, type Pin, room, V } from "./stage";

/** The side of the cube, in units. */
const SIDE = 10;
const YARD = 0.764554857984;
const LOOKS: Record<string, { name: string; color: number }> = {
  stone: { name: "Stone", color: 0x8d8f94 },
  sand: { name: "Sand", color: 0xc79a5a },
  cement: { name: "Cement", color: 0xb7bdc8 },
  slag: { name: "Slag", color: 0xf0ead8 },
  "fly-ash": { name: "Fly ash", color: 0x8a7f78 },
  water: { name: "Water", color: 0x3aa7ff },
  air: { name: "Air", color: 0xb9a2ff },
};
const order = Object.keys(LOOKS);
const random = (seed: number) => () => (seed = (seed * 16807) % 2147483647) / 2147483647;

/** A cut through concrete: gray paste, stones of every size, sand and a few bubbles. */
function cut(seed: number) {
  const c = document.createElement("canvas");
  c.width = c.height = 1024;
  const g = c.getContext("2d")!;
  const r = random(seed);
  g.fillStyle = "#8f949b";
  g.fillRect(0, 0, 1024, 1024);
  for (let i = 0; i < 24000; i++) {
    const v = 95 + r() * 120;
    g.fillStyle = `rgba(${v + 10},${v + 2},${v - 8},.55)`;
    g.fillRect(r() * 1024, r() * 1024, 1 + r() * 3, 1 + r() * 3);
  }
  const placed: [number, number, number][] = [];
  for (let i = 0; i < 2600; i++) {
    const size = 62 * (1 - i / 2600) ** 1.6 + 7;
    const [x, y] = [r() * 1024, r() * 1024];
    if (placed.some(([a, b, s]) => Math.hypot(a - x, b - y) < (s + size) * 0.93)) continue;
    placed.push([x, y, size]);
    const hue = r();
    const tone = 58 + r() * 74;
    g.fillStyle = hue < 0.16 ? `rgb(${tone + 24},${tone + 11},${tone - 2})` : hue < 0.36 ? `rgb(${tone - 7},${tone - 1},${tone + 7})` : `rgb(${tone + 6},${tone + 5},${tone + 4})`;
    const sides = 7 + Math.floor(r() * 4);
    const spin = r() * 7;
    g.beginPath();
    for (let k = 0; k < sides; k++) {
      const a = spin + (k / sides) * Math.PI * 2;
      const d = size * (0.74 + r() * 0.3);
      g.lineTo(x + Math.cos(a) * d, y + Math.sin(a) * d * 0.86);
    }
    g.closePath();
    g.fill();
    g.strokeStyle = "rgba(30,32,36,.35)";
    g.lineWidth = 2;
    g.stroke();
    g.save();
    g.clip();
    for (let k = 0; k < size; k++) {
      const v = r() > 0.5 ? 255 : 0;
      g.fillStyle = `rgba(${v},${v},${v},${r() * 0.16})`;
      g.fillRect(x + (r() - 0.5) * size * 2, y + (r() - 0.5) * size * 2, 2 + r() * 7, 2 + r() * 4);
    }
    g.restore();
  }
  for (let i = 0; i < 130; i++) {
    g.fillStyle = "rgba(28,30,34,.72)";
    g.beginPath();
    g.arc(r() * 1024, r() * 1024, 1.5 + r() * r() * 6, 0, 7);
    g.fill();
  }
  const t = new THREE.CanvasTexture(c);
  t.colorSpace = THREE.SRGBColorSpace;
  t.anisotropy = 8;
  return t;
}
function grain(base: string, spread: number, seed: number, repeat = 1) {
  const c = document.createElement("canvas");
  c.width = c.height = 256;
  const g = c.getContext("2d")!;
  const r = random(seed);
  g.fillStyle = base;
  g.fillRect(0, 0, 256, 256);
  for (let i = 0; i < 9000; i++) {
    const v = r() > 0.5 ? 255 : 0;
    g.fillStyle = `rgba(${v},${v},${v},${r() * spread})`;
    g.fillRect(r() * 256, r() * 256, 1 + r() * 2, 1 + r() * 2);
  }
  const t = new THREE.CanvasTexture(c);
  t.colorSpace = THREE.SRGBColorSpace;
  t.wrapS = t.wrapT = THREE.RepeatWrapping;
  t.repeat.set(repeat, repeat);
  return t;
}

export default async function (stage: HTMLElement): Promise<Lab> {
  const r = room(stage, { fov: 26, sway: 7, rise: [6, 60], exposure: 1.3, shadow: true, offset: (narrow) => (narrow ? [0, 0] : [0.048, 0.01]) });
  const { scene } = r;
  const pmrem = new THREE.PMREMGenerator(r.renderer);
  scene.environment = pmrem.fromScene(new RoomEnvironment(), 0.04).texture;
  scene.environmentIntensity = 0.34;
  const lamp = (color: number, power: number, from: [number, number, number], shadow = false) => {
    const l = new THREE.SpotLight(color, power, 0, 0.55, 0.7, 2);
    l.position.set(...from);
    l.target.position.set(0, 5, 0);
    if (shadow) {
      l.castShadow = true;
      l.shadow.mapSize.set(1024, 1024);
      l.shadow.bias = -0.0006;
      l.shadow.normalBias = 0.03;
    }
    scene.add(l, l.target);
  };
  lamp(0xfff3e2, 6200, [14, 36, 28], true);
  lamp(0xa58bff, 3600, [-30, 20, -24]);
  lamp(0xffe2bd, 1700, [34, 12, 8]);

  const floor = new THREE.Mesh(
    new THREE.CircleGeometry(70, 64).rotateX(-Math.PI / 2),
    new THREE.MeshStandardMaterial({ color: 0x0c0e12, roughness: 0.8, metalness: 0 }),
  );
  floor.receiveShadow = true;
  scene.add(floor);
  scene.fog = new THREE.Fog(0x07080a, 58, 110);

  /* ---------- The poured yard ---------- */
  const RIGHT = 7.6;
  const poured = new THREE.Mesh(
    new RoundedBoxGeometry(SIDE, SIDE, SIDE, 3, 0.16),
    [11, 23, 37, 41, 53, 67].map((seed) => {
      const map = cut(seed);
      return new THREE.MeshStandardMaterial({ map, bumpMap: map, bumpScale: 1.2, roughness: 0.62 });
    }),
  );
  poured.position.set(RIGHT, SIDE / 2, 0);
  poured.castShadow = poured.receiveShadow = true;
  scene.add(poured);

  /* ---------- The layers ---------- */
  const LEFT = -6.6;
  const thick: Record<string, number> = Object.fromEntries(order.map((id) => [id, 0]));
  const slab = new THREE.BoxGeometry(SIDE, 1, SIDE).translate(0, 0.5, 0);
  const layers: Record<string, THREE.Object3D> = {};
  const add = (id: string, m: THREE.Material) => {
    const mesh = new THREE.Mesh(slab, m);
    mesh.castShadow = id !== "water" && id !== "air";
    mesh.receiveShadow = true;
    layers[id] = mesh;
    scene.add(mesh);
  };
  add("sand", new THREE.MeshStandardMaterial({ map: grain("#c79a5a", 0.3, 5, 2), roughness: 0.95 }));
  add("cement", new THREE.MeshStandardMaterial({ map: grain("#b7bdc8", 0.1, 7), roughness: 0.9 }));
  add("slag", new THREE.MeshStandardMaterial({ map: grain("#f0ead8", 0.09, 9), roughness: 0.9 }));
  add("fly-ash", new THREE.MeshStandardMaterial({ map: grain("#8a7f78", 0.12, 13), roughness: 0.95 }));
  add("water", new THREE.MeshStandardMaterial({ color: 0x2f9bff, transparent: true, opacity: 0.62, roughness: 0.06, metalness: 0.1, emissive: 0x0a3a80, emissiveIntensity: 0.55 }));
  add("air", new THREE.MeshStandardMaterial({ color: 0xb9a2ff, transparent: true, opacity: 0.1, roughness: 0.2, depthWrite: false }));
  layers.stone = new THREE.Group();
  scene.add(layers.stone);

  /* Stones and bubbles keep their places in their layer, whatever its thickness. */
  const rnd = random(97);
  const STONES = 1080;
  const kinds = [1, 2, 3].map((k) => {
    const g = new THREE.IcosahedronGeometry(1, 1);
    const p = g.getAttribute("position") as THREE.BufferAttribute;
    const shift = new Map<string, number>();
    for (let i = 0; i < p.count; i++) {
      const key = [p.getX(i), p.getY(i), p.getZ(i)].map((v) => v.toFixed(3)).join();
      if (!shift.has(key)) shift.set(key, 0.74 + random(k * 991 + shift.size * 37)() * 0.4);
      const s = shift.get(key)!;
      p.setXYZ(i, p.getX(i) * s, p.getY(i) * s * 0.8, p.getZ(i) * s);
    }
    g.computeVertexNormals();
    return g;
  });
  const tones = [0x8d8f94, 0x74777d, 0xa39c92, 0x6a6e77, 0xb0aca4].map((c) => new THREE.Color(c));
  const rocks = kinds.map((g) => {
    const mesh = new THREE.InstancedMesh(g, new THREE.MeshStandardMaterial({ roughness: 0.82, flatShading: true }), Math.ceil(STONES / 3));
    mesh.castShadow = mesh.receiveShadow = true;
    mesh.frustumCulled = false;
    scene.add(mesh);
    return mesh;
  });
  const spots = Array.from({ length: STONES }, (_, i) => {
    const size = 0.32 + rnd() * 0.36;
    const edge = SIDE / 2 - size * 0.7;
    // Most lie against the faces, where they can be seen.
    const face = i % 3;
    const [a, b] = [(rnd() * 2 - 1) * edge, (rnd() * 2 - 1) * edge];
    const [x, z] = face === 0 ? [a, edge * (rnd() > 0.3 ? 1 : -1)] : face === 1 ? [edge * (rnd() > 0.5 ? 1 : -1), a] : [a, b];
    return { x, z, y: face === 2 ? 1 : rnd(), size, turn: new THREE.Euler(rnd() * 7, rnd() * 7, rnd() * 7), tone: tones[Math.floor(rnd() * tones.length)]! };
  });
  spots.forEach((s, i) => rocks[i % 3]!.setColorAt(Math.floor(i / 3), s.tone));
  const BUBBLES = 90;
  const bubbles = new THREE.InstancedMesh(new THREE.SphereGeometry(1, 14, 10), new THREE.MeshStandardMaterial({ color: 0xd8ccff, transparent: true, opacity: 0.55, roughness: 0.05, metalness: 0.2 }), BUBBLES);
  bubbles.frustumCulled = false;
  scene.add(bubbles);
  const air = Array.from({ length: BUBBLES }, () => ({ x: (rnd() - 0.5) * 9.4, z: (rnd() - 0.5) * 9.4, y: rnd(), size: 0.07 + rnd() * 0.15 }));

  const GAP = 1.15;
  let open = 0;
  const m = new THREE.Matrix4();
  const q = new THREE.Quaternion();
  let anchors: { id: string; at: THREE.Vector3 }[] = [];
  const paint = () => {
    let y = 0;
    anchors = [];
    for (const id of order) {
      const t = thick[id]!;
      const layer = layers[id]!;
      const there = t > 0.012;
      if (id !== "stone") {
        layer.visible = there;
        layer.position.set(LEFT, y, 0);
        layer.scale.set(1, Math.max(t, 0.001), 1);
      } else
        spots.forEach((s, i) => {
          const h = Math.max(0, t - s.size * 1.2);
          rocks[i % 3]!.setMatrixAt(Math.floor(i / 3), m.compose(V(LEFT + s.x, y + s.size * 0.6 + s.y * h, s.z), q.setFromEuler(s.turn), V(s.size, s.size, s.size)));
        });
      if (id === "air") {
        air.forEach((b, i) => bubbles.setMatrixAt(i, m.makeScale(b.size, b.size, b.size).setPosition(LEFT + b.x, y + b.size + b.y * Math.max(0, t - b.size * 2), b.z)));
        bubbles.instanceMatrix.needsUpdate = true;
      }
      if (there) {
        anchors.push({ id, at: V(LEFT - SIDE / 2, y + t / 2, SIDE / 2) });
        y += t + GAP * open;
      }
    }
    for (const mesh of rocks) mesh.instanceMatrix.needsUpdate = true;
  };

  let fill: [string, number][] = [];
  const pins = () => {
    const share = (id: string) => (fill.find((f) => f[0] === id)?.[1] ?? 0) / YARD;
    r.pins([
      ...anchors.map(({ id, at }): Pin => ({ at, html: `<b>${LOOKS[id]!.name}</b><i>${(share(id) * 100).toFixed(1)}%</i>`, cls: `side m-${id}` })),
      { at: V(RIGHT, SIDE + 0.6, 0), html: "<b>The same yard, poured</b>", cls: "" },
    ]);
  };
  r.go(r.narrow() ? { at: V(0.4, 6.6, 0), distance: 86, turn: 24, rise: 17 } : { at: V(-0.9, 7.1, 0), distance: 52, turn: 24, rise: 15 }, true);
  paint();
  await r.start();

  return {
    update(next: { fill: [string, number][] }) {
      const first = !fill.length;
      fill = next.fill;
      const was = { ...thick };
      const from = open;
      r.move("fill", first ? 1500 : 620, (t) => {
        const k = 1 - (1 - t) ** 3;
        for (const [id, volume] of fill) thick[id] = first ? (volume / YARD) * SIDE : mix(was[id]!, (volume / YARD) * SIDE, k);
        open = first ? k : mix(from, 1, k);
        paint();
        pins();
      });
    },
  };
}
