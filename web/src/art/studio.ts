/**
 * The pictures, rendered once in Chrome and shipped as files: one for each chapter, the truck with six rules on it,
 * and the scenes behind the share cards. They use the same trucks, plant and lamps as the live scene.
 */
import * as THREE from "three";
import { RoomEnvironment } from "three/examples/jsm/environments/RoomEnvironment.js";
import { RoundedBoxGeometry } from "three/examples/jsm/geometries/RoundedBoxGeometry.js";
import { EffectComposer } from "three/examples/jsm/postprocessing/EffectComposer.js";
import { OutputPass } from "three/examples/jsm/postprocessing/OutputPass.js";
import { RenderPass } from "three/examples/jsm/postprocessing/RenderPass.js";
import { UnrealBloomPass } from "three/examples/jsm/postprocessing/UnrealBloomPass.js";
import type { Trip } from "../scenarios/day";
import { HOLD, INK, Kit, materials, mixers, PAINT, V, halo, world } from "../client/world";

type Pin = [x: number, y: number];
interface Shot {
  scene: THREE.Scene;
  camera: THREE.PerspectiveCamera;
  /** How far the subject sits right of center, as a share of the width. */
  shift: number;
  lift?: number;
  bloom?: [strength: number, radius: number, threshold: number];
  exposure?: number;
  pins?: Record<string, THREE.Vector3>;
}

const renderer = new THREE.WebGLRenderer({ antialias: true, preserveDrawingBuffer: true });
renderer.toneMapping = THREE.ACESFilmicToneMapping;
renderer.shadowMap.enabled = true;
renderer.shadowMap.type = THREE.PCFShadowMap;
const pmrem = new THREE.PMREMGenerator(renderer);
const room = pmrem.fromScene(new RoomEnvironment(), 0.04).texture;

/* ---------- Shared pieces ---------- */
const random = (seed: number) => () => {
  seed = (seed * 16807) % 2147483647;
  return seed / 2147483647;
};
/** Cast concrete: a bumpy skin with pinholes. */
function castSkin(repeat = 1) {
  const c = document.createElement("canvas");
  c.width = c.height = 512;
  const g = c.getContext("2d")!;
  g.fillStyle = "#a0a0a0";
  g.fillRect(0, 0, 512, 512);
  const r = random(7);
  for (let i = 0; i < 9000; i++) {
    const v = 120 + r() * 90;
    g.fillStyle = `rgba(${v},${v},${v},.35)`;
    g.beginPath();
    g.arc(r() * 512, r() * 512, 1 + r() * 9, 0, 7);
    g.fill();
  }
  for (let i = 0; i < 420; i++) {
    g.fillStyle = `rgba(20,20,20,${0.25 + r() * 0.5})`;
    g.beginPath();
    g.arc(r() * 512, r() * 512, 0.6 + r() * r() * 4, 0, 7);
    g.fill();
  }
  const t = new THREE.CanvasTexture(c);
  t.wrapS = t.wrapT = THREE.RepeatWrapping;
  t.repeat.set(repeat, repeat);
  return t;
}
const stage = (env = 0.25) => {
  const scene = new THREE.Scene();
  scene.background = new THREE.Color(INK);
  scene.environment = room;
  scene.environmentIntensity = env;
  return scene;
};
function lamp(scene: THREE.Scene, color: number, power: number, from: [number, number, number], to: [number, number, number], angle = 0.6, shadow = false) {
  const s = new THREE.SpotLight(color, power * 0.13, 0, angle, 0.7, 1.6);
  s.position.set(...from);
  s.target.position.set(...to);
  if (shadow) {
    s.castShadow = true;
    s.shadow.mapSize.set(2048, 2048);
    s.shadow.bias = -0.0003;
    s.shadow.normalBias = 0.03;
    s.shadow.radius = 6;
  }
  scene.add(s, s.target);
  return s;
}
/** A wet floor: the subject again, upside down, under a dark sheet that lets a little of it through. */
function wet(scene: THREE.Scene, subject: THREE.Object3D, opacity = 0.86, y = 0) {
  const under = subject.clone(true);
  under.scale.y *= -1;
  under.position.y = 2 * y - under.position.y;
  under.traverse((o) => (o.castShadow = false));
  const floor = new THREE.Mesh(new THREE.PlaneGeometry(600, 600), new THREE.MeshStandardMaterial({ color: 0x07090c, roughness: 0.96, metalness: 0, envMapIntensity: 0, transparent: true, opacity }));
  floor.rotation.x = -Math.PI / 2;
  floor.position.y = y;
  floor.receiveShadow = true;
  scene.add(under, floor);
}
const eye = (fov: number, from: [number, number, number], to: [number, number, number]) => {
  const c = new THREE.PerspectiveCamera(fov, 1, 0.5, 600);
  c.position.set(...from);
  c.lookAt(...to);
  return c;
};
const glow = (color: number, power: number) => new THREE.MeshStandardMaterial({ color: 0x000000, emissive: color, emissiveIntensity: power });

/* ---------- The plant at work ---------- */
async function plantAt(minute: number, from: [number, number, number], to: [number, number, number], fov: number, shift: number, lift = 0): Promise<Shot> {
  const html = new DOMParser().parseFromString(await (await fetch("/")).text(), "text/html");
  const trips: Trip[] = JSON.parse(html.getElementById("morning-data")!.textContent!).trips;
  const w = await world();
  w.load(trips, 0);
  w.to(minute);
  w.scene.environment = room;
  w.scene.environmentIntensity = 0.05;
  w.scene.fog = new THREE.Fog(INK, 60, 190);
  return { scene: w.scene, camera: eye(fov, from, to), shift, lift, bloom: [0.32, 0.75, 1.5], exposure: 0.98 };
}

/* ---------- The truck ---------- */
function truck(side: boolean): Shot {
  const scene = stage(0.2);
  const mats = materials();
  const make = mixers(mats)();
  make.drum(0.6, "live");
  const S = 1.12;
  // The scale: a steel deck with a lit edge, and a mark under every axle.
  const deck = new Kit(mats);
  deck.box("dark", 17, 0.5, 5, -0.2, -0.27, 0, 0.05).box("steel", 17.1, 0.08, 5.1, -0.2, -0.02, 0, 0.02);
  for (let i = 0; i < 9; i++) deck.box("steel", 0.06, 0.03, 4.9, -8 + i * 1.95, 0.03, 0, 0);
  const rig = new THREE.Group();
  rig.add(make.group, deck.mesh());
  const blue = glow(0x4fc2ff, 3.4);
  const bar = (w: number, h: number, x: number, y: number, z = -2.56) => {
    const m = new THREE.Mesh(new THREE.BoxGeometry(w, h, 0.05), blue);
    m.position.set(x, y, z);
    rig.add(m);
  };
  const axles = [3.5, -0.75, -2.1, -3.45].map((x) => x * S);
  bar(axles[0]! - axles[3]!, 0.045, (axles[0]! + axles[3]!) / 2, -0.28);
  for (const x of axles) {
    bar(0.05, 0.42, x, -0.28);
    const l = halo(0x4fc2ff, 1.9, 0.7);
    l.position.set(x, -0.28, -2.7);
    rig.add(l);
  }
  rig.position.y = 0.52;
  make.lights[0]!.position.y = 0.02;
  scene.add(rig);
  wet(scene, rig, 0.8);
  lamp(scene, 0xdcecff, 620, [6, 16, -14], [0, 2, 0], 0.5, true);
  lamp(scene, 0x3fb4ff, 3600, [-16, 9, 13], [0, 3, 0], 0.6);
  lamp(scene, 0x5aa9ff, 2400, [15, 8, 12], [2, 3, 0], 0.6);
  lamp(scene, 0xffd9a0, 260, [-9, 5, -12], [-2, 2, 0], 0.7);
  scene.fog = new THREE.Fog(INK, 40, 90);
  const at = (x: number, y: number, z = -1.3) => V(x * S, y * S + 0.57, z * S);
  return side
    ? {
        scene,
        camera: eye(17, [0.2, 3.3, -39], [-0.35, 2.86, 0]),
        shift: 0,
        bloom: [0.3, 0.6, 1.15],
        exposure: 1.15,
        pins: { ticket: at(-4.35, 5.1, 0), axles: at(-2.1, 0.62), permit: at(4.75, 1.86), driver: at(3.6, 3.1), water: at(2.28, 2.05, -0.9), drum: at(-1, 3.35, -1.5) },
      }
    : { scene, camera: eye(24, [13.5, 3.2, -22], [0.2, 2.9, 0]), shift: 0.17, bloom: [0.34, 0.7, 1.15], exposure: 1.15 };
}

/* ---------- Thirty cylinders ---------- */
function cylinders(): Shot {
  const scene = stage(0.12);
  const skin = castSkin();
  const body = new THREE.MeshStandardMaterial({ color: 0xaeb2ba, roughness: 0.86, bumpMap: skin, bumpScale: 2.2 });
  const low = new THREE.MeshStandardMaterial({ color: 0xff5a3a, roughness: 0.7, bumpMap: skin, bumpScale: 2.2, emissive: HOLD, emissiveIntensity: 0.5 });
  const [r, h, e] = [1, 2.6, 0.07];
  const shape = new THREE.LatheGeometry([[0, 0], [r - e, 0], [r, e], [r, h - e], [r - e, h], [0, h]].map(([x, y]) => new THREE.Vector2(x, y)), 72);
  const group = new THREE.Group();
  // One, two, three, four, five and back again: thirty tests in a bell, three of them under the line.
  const turn = random(11);
  [1, 2, 3, 4, 5, 5, 4, 3, 2, 1].forEach((n, i) => {
    for (let k = 0; k < n; k++) {
      const m = new THREE.Mesh(shape, i < 2 ? low : body);
      m.position.set((i - 4.5) * 2.32 + (turn() - 0.5) * 0.07, k * (h + 0.02), (turn() - 0.5) * 0.09);
      m.rotation.y = turn() * 7;
      m.castShadow = m.receiveShadow = true;
      group.add(m);
    }
  });
  const x = -3 * 2.32;
  const line = new THREE.Mesh(new THREE.BoxGeometry(0.05, 13.6, 0.05), glow(0xff5a3a, 5));
  line.position.set(x, 6.8, 1.15);
  const mark = new THREE.Mesh(new THREE.BoxGeometry(0.05, 0.04, 9), glow(0xff5a3a, 5));
  mark.position.set(x, 0.03, 4.4);
  group.add(line, mark);
  scene.add(group);
  wet(scene, group, 0.84);
  lamp(scene, 0xe9e0ff, 1500, [9, 20, 17], [0, 5, 0], 0.55, true);
  lamp(scene, 0x7d50ff, 9000, [-20, 13, -13], [-1, 6, 0], 0.7);
  lamp(scene, 0xa07cff, 7600, [20, 9, -11], [2, 5, 0], 0.7);
  lamp(scene, 0xff4a2e, 420, [-13, 3, 8], [-9, 2, 0], 0.7);
  scene.fog = new THREE.Fog(INK, 40, 90);
  return { scene, camera: eye(29, [-10.5, 7.2, 34], [0.6, 5.7, 0]), shift: 0.18, bloom: [0.34, 0.7, 1.1], exposure: 1.15 };
}

/* ---------- The kiln ---------- */
function kiln(): Shot {
  const scene = stage(0.16);
  const mats = materials();
  const c = document.createElement("canvas");
  c.width = 1024;
  c.height = 256;
  const g = c.getContext("2d")!;
  const heat = g.createLinearGradient(0, 0, 1024, 0);
  for (const [at, color] of [[0, "#ffb347"], [0.1, "#ff7a1c"], [0.24, "#d8400c"], [0.42, "#6d1804"], [0.62, "#1c0500"], [1, "#000"]] as const) heat.addColorStop(at, color);
  g.fillStyle = heat;
  g.fillRect(0, 0, 1024, 256);
  const r = random(5);
  // The lining shows through the shell as slightly cooler courses of brick.
  for (let i = 0; i < 1024; i += 12) for (let j = 0; j < 256; j += 8) {
    g.fillStyle = `rgba(0,0,0,${r() * 0.24})`;
    g.fillRect(i, j, 11, 7);
  }
  const map = new THREE.CanvasTexture(c);
  map.colorSpace = THREE.SRGBColorSpace;
  map.center.set(0.5, 0.5);
  const L = 46;
  const R = 2.5;
  const tube = new THREE.CylinderGeometry(R, R, L, 96, 1, true);
  // Around the tube is u and along it is v; the heat runs along it.
  const uv = tube.getAttribute("uv");
  for (let i = 0; i < uv.count; i++) uv.setXY(i, uv.getY(i), uv.getX(i));
  const shell = new THREE.Mesh(tube, new THREE.MeshStandardMaterial({ color: 0x4c4a4a, roughness: 0.62, metalness: 0.5, emissive: 0xffffff, emissiveMap: map, emissiveIntensity: 1.25 }));
  const inside = new THREE.Mesh(new THREE.CylinderGeometry(R - 0.3, R - 0.3, L, 64, 1, true), new THREE.MeshBasicMaterial({ color: new THREE.Color(5.2, 2.2, 0.5), side: THREE.BackSide }));
  const lip = new THREE.Mesh(new THREE.TorusGeometry(R - 0.12, 0.2, 16, 80), mats.steel);
  lip.rotation.x = Math.PI / 2;
  lip.position.y = -L / 2;
  const axis = new THREE.Group();
  axis.add(shell, inside, lip);
  for (const y of [-15.5, -3, 9.5, 19]) {
    const ring = new THREE.Mesh(new THREE.CylinderGeometry(R + 0.42, R + 0.42, 1.2, 96), mats.steel);
    ring.position.y = y;
    ring.castShadow = true;
    axis.add(ring);
  }
  const gear = new Kit(mats);
  for (let i = 0; i < 40; i++) {
    const a = (i / 40) * Math.PI * 2;
    gear.box("steel", 0.28, 0.9, 0.34, Math.cos(a) * (R + 0.85), 4.2, Math.sin(a) * (R + 0.85), 0.03, -a);
  }
  gear.add("steel", new THREE.CylinderGeometry(R + 0.75, R + 0.75, 0.7, 80), 0, 4.2, 0);
  axis.add(gear.mesh());
  axis.traverse((o) => ((o as THREE.Mesh).castShadow = true));
  // The hot end faces the camera and sits lower, as it does at a plant: gravity walks the clinker out.
  axis.rotation.z = Math.PI / 2 + 0.045;
  axis.position.y = 9;
  const all = new THREE.Group();
  all.add(axis);
  const base = new Kit(mats);
  for (const x of [15.5, 3, -9.5, -19]) {
    base.box("concrete", 3, 5.6, 7.4, x, 2.8, 0, 0.12);
    for (const z of [-1.9, 1.9]) base.add("steel", new THREE.CylinderGeometry(0.85, 0.85, 1.5, 32), x, 6.35, z, 0, 0, Math.PI / 2);
  }
  // The preheater tower: cyclones on open floors, with lamps under each.
  for (let f = 0; f < 7; f++) {
    base.box("steel", 11, 0.35, 10, -31, 4 + f * 5, 0, 0.05).box("window", 3, 0.12, 0.2, -31, 3.7 + f * 5, 4.6, 0);
    if (f < 6) for (const x of [-34, -28.5]) base.add("pale", new THREE.CylinderGeometry(1.7, 1.7, 2, 28), x, 7.6 + f * 5, 0.6).add("pale", new THREE.CylinderGeometry(1.7, 0.4, 1.9, 28), x, 5.7 + f * 5, 0.6);
  }
  for (const x of [-36.2, -25.8]) for (const z of [-4.7, 4.7]) base.box("steel", 0.5, 35, 0.5, x, 17.5, z, 0);
  all.add(base.mesh());
  scene.add(all);
  wet(scene, all, 0.82);
  const mouth = V(L / 2 + 0.4, 9 - (L / 2) * 0.045, 0);
  for (const [size, power, color] of [[13, 0.7, 0xff8a30], [30, 0.36, 0xff5a14], [6, 0.8, 0xffc070]] as const) {
    const h = halo(color, size, power);
    h.position.copy(mouth);
    scene.add(h);
  }
  const fire = new THREE.PointLight(0xff7a24, 420, 0, 1.7);
  fire.position.copy(mouth).add(V(3.5, 0, 0));
  const under = new THREE.PointLight(0xff5a18, 150, 0, 1.7);
  under.position.set(10, 4.5, 6);
  scene.add(fire, under);
  lamp(scene, 0x7f9cff, 4200, [-20, 40, 34], [-10, 8, 0], 0.6);
  lamp(scene, 0xffb070, 1600, [26, 26, 22], [5, 6, 0], 0.5, true);
  scene.fog = new THREE.Fog(INK, 50, 130);
  return { scene, camera: eye(30, [50, 10.5, 34], [6.5, 9.6, 0]), shift: 0.1, bloom: [0.42, 0.8, 1.15], exposure: 0.95 };
}

/* ---------- One column for each filed forecast ---------- */
function market(): Shot {
  const scene = stage(0.18);
  const skin = castSkin(0.6);
  const body = new THREE.MeshStandardMaterial({ color: 0x9aa1a8, roughness: 0.88, bumpMap: skin, bumpScale: 1.6 });
  const lit = new THREE.MeshStandardMaterial({ color: 0x38e0c4, roughness: 0.5, emissive: 0x0fd8b4, emissiveIntensity: 0.95 });
  const [nx, nz] = [28, 14];
  const box = new RoundedBoxGeometry(1, 1, 1, 3, 0.035);
  const field = new THREE.InstancedMesh(box, body, nx * nz - 2);
  const r = random(21);
  const m = new THREE.Matrix4();
  const group = new THREE.Group();
  const at = (i: number, j: number) => {
    const swell = 2.6 + 1.9 * Math.sin(i * 0.36 + 0.4) + 1.5 * Math.cos(j * 0.55 + i * 0.11) + 1.1 * Math.sin((i + j) * 0.7);
    return Math.max(0.5, swell + r() * 1.7);
  };
  const chosen = new Map([["17,9", 9.4], ["11,6", 7.2]]);
  let n = 0;
  for (let i = 0; i < nx; i++)
    for (let j = 0; j < nz; j++) {
      const tall = chosen.get(`${i},${j}`);
      const h = tall ?? at(i, j);
      const p = V((i - nx / 2) * 1.16, h / 2, (j - nz / 2) * 1.16);
      if (tall) {
        const t = new THREE.Mesh(box, lit);
        t.scale.set(1, h, 1);
        t.position.copy(p);
        const l = new THREE.PointLight(0x2ff0cc, 34, 0, 1.8);
        l.position.set(p.x, h + 1, p.z);
        const o = halo(0x38e0c4, 9, 0.55);
        o.position.set(p.x, h, p.z);
        group.add(t);
        scene.add(l, o);
      } else field.setMatrixAt(n++, m.compose(p, new THREE.Quaternion(), V(1, h, 1)));
    }
  field.castShadow = field.receiveShadow = true;
  group.add(field);
  scene.add(group);
  wet(scene, group, 0.86);
  lamp(scene, 0xe6fff9, 2300, [-16, 30, 18], [0, 0, 0], 0.6, true);
  lamp(scene, 0x19c9aa, 5200, [24, 15, -20], [0, 2, 0], 0.7);
  lamp(scene, 0x2b8cff, 2600, [-28, 11, -16], [0, 2, 0], 0.7);
  scene.fog = new THREE.Fog(INK, 34, 74);
  return { scene, camera: eye(28, [-17, 17, 30], [0, 2.6, 0]), shift: 0.18, bloom: [0.4, 0.75, 1.15], exposure: 1.15 };
}

/* ---------- One tile for each refusal ---------- */
function tiles(): Shot {
  const scene = stage(0.16);
  const skin = castSkin(0.7);
  const [nx, ny] = [30, 14];
  const body = new THREE.MeshStandardMaterial({ color: 0x8d969b, roughness: 0.84, bumpMap: skin, bumpScale: 1.8 });
  const box = new RoundedBoxGeometry(1, 1, 0.7, 4, 0.06);
  // Thirty by fourteen is one more than there are refusals, so one place in the wall is open.
  const wall = new THREE.InstancedMesh(box, body, nx * ny - 2);
  const r = random(33);
  const m = new THREE.Matrix4();
  const group = new THREE.Group();
  const [red, gap] = ["17,6", "21,9"];
  let n = 0;
  for (let i = 0; i < nx; i++)
    for (let j = 0; j < ny; j++) {
      const p = V((i - nx / 2 + 0.5) * 1.13, (j + 0.5) * 1.13, (r() - 0.5) * 0.34);
      if (`${i},${j}` === gap) continue;
      if (`${i},${j}` === red) {
        const t = new THREE.Mesh(box, new THREE.MeshStandardMaterial({ color: HOLD, roughness: 0.5, emissive: HOLD, emissiveIntensity: 1.6 }));
        t.position.set(p.x, p.y, 2.1);
        t.rotation.set(0.12, -0.2, 0.09);
        t.castShadow = true;
        const l = new THREE.PointLight(0xff4a2e, 40, 0, 1.8);
        l.position.set(p.x, p.y, 1.1);
        const o = halo(0xff4a2e, 7, 0.6);
        o.position.copy(t.position);
        group.add(t);
        scene.add(l, o);
      } else wall.setMatrixAt(n++, m.compose(p, new THREE.Quaternion(), V(1, 1, 1)));
    }
  wall.castShadow = wall.receiveShadow = true;
  // The light behind the wall comes out through the joints.
  const back = new THREE.Mesh(new THREE.PlaneGeometry(nx * 1.13, ny * 1.13), new THREE.MeshBasicMaterial({ color: new THREE.Color(0.03, 0.95, 0.16) }));
  back.position.set(0, (ny * 1.13) / 2, -0.42);
  group.add(wall, back);
  scene.add(group);
  wet(scene, group, 0.82);
  lamp(scene, 0xe6f4ff, 1300, [-12, 21, 22], [0, 7, 0], 0.62, true);
  lamp(scene, 0x3fe070, 2000, [24, 6, 14], [6, 6, 0], 0.7);
  scene.fog = new THREE.Fog(INK, 26, 62);
  return { scene, camera: eye(30, [-15.5, 8.2, 25], [2.6, 7.2, 0]), shift: 0.13, bloom: [0.36, 0.65, 1.15], exposure: 1.15 };
}

const SHOTS: Record<string, () => Shot | Promise<Shot>> = {
  home: () => plantAt(46, [20, 15, 66], [5, 8, -2], 31, 0.13, -0.03),
  dispatch: () => plantAt(8.2, [9, 3.5, 2.2], [-18, 6.7, -5.4], 36, 0.1),
  load: () => truck(false),
  truck: () => truck(true),
  strength: cylinders,
  kiln,
  market,
  proof: tiles,
};

/** Draws a picture at twice its size and hands it back reduced, with the places of any pins in percent. */
async function shoot(name: string, width: number, height: number, shift?: number, zoom = 1): Promise<{ png: string; pins?: Record<string, Pin> }> {
  const s = await SHOTS[name]!();
  const scale = 2;
  renderer.setPixelRatio(1);
  renderer.setSize(width * scale, height * scale, false);
  renderer.toneMappingExposure = s.exposure ?? 1;
  const { camera } = s;
  camera.aspect = width / height;
  camera.zoom = zoom;
  camera.setViewOffset(width, height, -(shift ?? s.shift) * width, (s.lift ?? 0) * height, width, height);
  camera.updateProjectionMatrix();
  const target = new THREE.WebGLRenderTarget(width * scale, height * scale, { type: THREE.HalfFloatType, samples: 4 });
  const composer = new EffectComposer(renderer, target);
  composer.addPass(new RenderPass(s.scene, camera));
  composer.addPass(new UnrealBloomPass(new THREE.Vector2(width, height), ...(s.bloom ?? [0.3, 0.6, 0.85])));
  composer.addPass(new OutputPass());
  await renderer.compileAsync(s.scene, camera);
  composer.render();
  const flat = document.createElement("canvas");
  flat.width = width;
  flat.height = height;
  const g = flat.getContext("2d")!;
  g.imageSmoothingQuality = "high";
  g.drawImage(renderer.domElement, 0, 0, width, height);
  const pins =
    s.pins &&
    Object.fromEntries(
      Object.entries(s.pins).map(([k, v]) => {
        const p = v.clone().project(camera);
        return [k, [+((p.x * 0.5 + 0.5) * 100).toFixed(1), +((-p.y * 0.5 + 0.5) * 100).toFixed(1)] as Pin];
      }),
    );
  composer.dispose();
  target.dispose();
  return { png: flat.toDataURL("image/png").slice(22), pins };
}

Object.assign(window, { shoot, PAINT });
