/**
 * The bay the tests are done in: painted block walls, a sawn concrete floor, a deck roof with light strips, a bench, and a
 * roll-up door open to the yard. Metres; the floor is y = 0, the back wall lies to the north at z = -3, the door in the
 * east wall at x = 4.5. Walls are seen from inside only, so a camera can stand back beyond them.
 */
import * as THREE from "three";
import { type Block, blocksOf, openInSteps } from "../../models/hidden";
import { bakingFree, bar, bottle, box, cyl, mats, noiseTexture, paint, rng, tube, v3 } from "../../models/kit";
import { paper } from "../../models/paper";
import { turn } from "../../models/running";
import { blockWall } from "./masonry";

export const BAY = { w: 4.5, back: -3, front: 4, high: 3.7, door: { z0: -2, z1: 1.2, high: 3 } } as const;
/** Where things stand on the floor. */
export const PLACES = { press: [0, -1.85], slump: [2.15, -0.35], curing: [-3.25, -2.45], screen: [1.42, 1.86], poster: [2.62, 1.72] } as const;

const FONT = "Helvetica, Arial, sans-serif";
type Brush = CanvasRenderingContext2D;
function painted(w: number, h: number, draw: (g: Brush) => void, wrap = false): THREE.CanvasTexture {
  const canvas = paper(w, h);
  draw(canvas.getContext("2d")!);
  const t = new THREE.CanvasTexture(canvas);
  t.colorSpace = THREE.SRGBColorSpace;
  t.anisotropy = 8;
  if (wrap) t.wrapS = t.wrapT = THREE.RepeatWrapping;
  return t;
}
/** The whole floor, 9 by 7 m: cloudy, sawn into panels, whitened where tests are done and dark by the tank. */
function floorPicture(): THREE.CanvasTexture {
  return painted(1152, 896, (g) => {
    const r = rng(9);
    const at = (x: number, z: number) => [(x + BAY.w) * 128, (z - BAY.back) * 128] as const;
    // Browsers dither soft colors in a fixed pattern, and hundreds of layers add up to a grid. Painted small and enlarged, it blurs away.
    const small = paper(144, 112);
    const soft = small.getContext("2d")!;
    const cloud = (x: number, z: number, size: number, color: string, alpha: number) => {
      const [u, v] = at(x, z).map((q) => q / 8) as [number, number];
      const s = soft.createRadialGradient(u, v, 0, u, v, size * 16);
      s.addColorStop(0, `rgb(${color} / ${alpha})`);
      s.addColorStop(1, `rgb(${color} / 0)`);
      soft.fillStyle = s;
      soft.fillRect(u - size * 16, v - size * 16, size * 32, size * 32);
    };
    soft.fillStyle = "#8b8883";
    soft.fillRect(0, 0, 144, 112);
    for (let i = 0; i < 150; i++) cloud(-4.5 + r() * 9, -3 + r() * 7, 0.25 + r() * 0.8, r() > 0.5 ? "168 164 156" : "104 101 97", 0.16);
    const [px, pz] = PLACES.press;
    const [sx, sz] = PLACES.slump;
    // Dust that a broom has left.
    for (let i = 0; i < 90; i++) cloud(px + (r() - 0.5) * 2.2, pz + 0.2 + r() * 1.2, 0.1 + r() * 0.5, "188 184 176", 0.05);
    for (let i = 0; i < 60; i++) cloud(sx + (r() - 0.5) * 2.4, sz + (r() - 0.5) * 2, 0.1 + r() * 0.45, "176 172 164", 0.05);
    for (let i = 0; i < 40; i++) cloud(PLACES.curing[0] + (r() - 0.4) * 1.8, -2.1 + r() * 0.5, 0.15 + r() * 0.45, "70 68 64", 0.07);
    g.imageSmoothingQuality = "high";
    g.drawImage(small, 0, 0, 1152, 896);
    // Splashes of cement.
    for (const [x, z, many] of [[px, pz + 0.7, 500], [sx, sz, 700]] as const)
      for (let i = 0; i < many; i++) {
        const [u, v] = at(x + (r() + r() + r() - 1.5) * 1.1, z + (r() + r() + r() - 1.5) * 0.9);
        g.fillStyle = `rgb(200 196 188 / ${0.15 + r() * 0.35})`;
        g.beginPath();
        g.arc(u, v, 0.3 + r() ** 4 * 1.1, 0, 7);
        g.fill();
      }
    // Saw cuts.
    g.strokeStyle = "rgb(44 42 40 / 0.85)";
    g.lineWidth = 1.2;
    for (const x of [-1.5, 1.5]) g.strokeRect(at(x, 0)[0], -5, 0.01, 906);
    for (const z of [-0.65, 1.7]) g.strokeRect(-5, at(0, z)[1], 1162, 0.01);
  });
}
/** Troweled concrete from close by, 0.8 m to a side: pores, sand and the sweep of the blades. It tells height and tone. */
function troweled(): THREE.CanvasTexture {
  const t = painted(512, 512, (g) => {
    const r = rng(15);
    g.fillStyle = "#b4b4b4";
    g.fillRect(0, 0, 512, 512);
    // Everything near an edge is drawn on the far side too, so that the picture runs on into itself.
    const all = (x: number, y: number, reach: number, f: (x: number, y: number) => void) => {
      for (const dx of [-512, 0, 512]) for (const dy of [-512, 0, 512]) if (Math.abs(x + dx - 256) < 256 + reach && Math.abs(y + dy - 256) < 256 + reach) f(x + dx, y + dy);
    };
    g.lineWidth = 0.8;
    for (let i = 0; i < 150; i++) {
      const [size, from, tone] = [60 + r() * 160, r() * 6.3, 150 + Math.round(r() * 70)];
      g.strokeStyle = `rgb(${tone} ${tone} ${tone} / 0.22)`;
      all(r() * 512, r() * 512, size, (x, y) => {
        g.beginPath();
        g.arc(x, y, size, from, from + 0.7);
        g.stroke();
      });
    }
    for (let i = 0; i < 9000; i++) {
      const tone = 120 + Math.round(r() * 125);
      g.fillStyle = `rgb(${tone} ${tone} ${tone} / 0.3)`;
      g.fillRect(r() * 512, r() * 512, 0.6 + r(), 0.6 + r());
    }
    for (let i = 0; i < 190; i++) {
      const size = 0.5 + r() ** 3 * 2.2;
      g.fillStyle = `rgb(60 60 60 / ${0.25 + r() * 0.4})`;
      all(r() * 512, r() * 512, 3, (x, y) => {
        g.beginPath();
        g.arc(x, y, size, 0, 7);
        g.fill();
      });
    }
  }, true);
  t.colorSpace = THREE.NoColorSpace;
  t.repeat.set((2 * BAY.w) / 0.8, (BAY.front - BAY.back) / 0.8);
  return t;
}
/** The six ways a cylinder breaks, as ASTM C39 has them numbered. */
function chartOfTypes(): THREE.CanvasTexture {
  return painted(768, 1000, (g) => {
    g.fillStyle = "#f3f1ea";
    g.fillRect(0, 0, 768, 1000);
    g.fillStyle = "#23262b";
    g.textAlign = "center";
    g.font = `700 54px ${FONT}`;
    g.fillText("HOW DID IT BREAK?", 384, 84);
    g.strokeStyle = "#23262b";
    g.lineJoin = "round";
    // Lines inside a cylinder 1 wide and 2 high.
    const lines: number[][][] = [
      [[0.1, 0, 0.5, 1], [0.9, 0, 0.5, 1], [0.5, 1, 0.1, 2], [0.5, 1, 0.9, 2]],
      [[0.1, 2, 0.5, 1.1], [0.9, 2, 0.5, 1.1], [0.5, 1.1, 0.48, 0], [0.3, 1.5, 0.24, 0], [0.7, 1.5, 0.76, 0]],
      [[0.22, 0, 0.2, 2], [0.42, 0, 0.45, 2], [0.62, 0, 0.6, 2], [0.8, 0, 0.82, 2]],
      [[0.98, 0.24, 0.02, 1.8]],
      [[0.7, 0, 1, 0.75], [0.3, 0, 0, 0.6]],
      [[0.5, -0.18, 0.02, 0.8], [0.5, -0.18, 0.98, 0.8]],
    ];
    lines.forEach((list, i) => {
      const [x, y] = [92 + (i % 3) * 222, 160 + Math.floor(i / 3) * 412];
      g.lineWidth = 5;
      if (i === 5) {
        g.beginPath();
        g.moveTo(x, y + 0.8 * 140);
        g.lineTo(x, y + 280);
        g.lineTo(x + 140, y + 280);
        g.lineTo(x + 140, y + 0.8 * 140);
        g.stroke();
      } else g.strokeRect(x, y, 140, 280);
      g.lineWidth = 4;
      for (const [a, b, c, d] of list) {
        g.beginPath();
        g.moveTo(x + a! * 140, y + b! * 140);
        g.lineTo(x + ((a! + c!) / 2 + 0.03) * 140, y + ((b! + d!) / 2) * 140);
        g.lineTo(x + c! * 140, y + d! * 140);
        g.stroke();
      }
      g.font = `600 38px ${FONT}`;
      g.fillText(`Type ${i + 1}`, x + 70, y + 334);
    });
  });
}

export interface Bay {
  group: THREE.Group;
  /** What a point in the middle of the room sees around it, much simplified, for the light that comes from everywhere. */
  glow: THREE.Scene;
  /** A picture 1024 by 576 on the back wall. Draw on it, and it shows. */
  screen(draw: (g: Brush) => void): void;
  /** Darkens the floor and the walls where `things` take the light from them. */
  shade(things: readonly Block[]): Generator<void, void>;
}

export function* bayInSteps(light: boolean): Generator<void, Bay> {
  const { w, back, front, high, door } = BAY;
  const group = new THREE.Group();
  const whole = new THREE.DataTexture(new Uint8Array([255]), 1, 1, THREE.RedFormat);
  whole.needsUpdate = true;
  /** How open the floor is to the light, and the two walls. */
  const [ground, sides] = [{ value: whole }, { value: whole }];
  const wallOf = (color: string) => blockWall(color, { half: w, high, dusty: PLACES.press, light, open: sides, back });
  const [white, grey] = [wallOf("#e6e4da"), wallOf("#62788a")];
  /** A flat piece of wall between two corners, seen from the side its normal points to. The blocks run on from piece to piece. */
  const wall = (from: [x: number, z: number], to: [x: number, z: number], y0: number, y1: number, mat: THREE.Material) => {
    const long = Math.hypot(to[0] - from[0], to[1] - from[1]);
    const g = new THREE.PlaneGeometry(long, y1 - y0);
    const uv = g.getAttribute("uv");
    const start = from[0] + from[1];
    for (let i = 0; i < uv.count; i++) uv.setXY(i, start + uv.getX(i) * long, y0 + uv.getY(i) * (y1 - y0));
    const m = new THREE.Mesh(g, mat);
    m.position.set((from[0] + to[0]) / 2, (y0 + y1) / 2, (from[1] + to[1]) / 2);
    m.rotation.y = -Math.atan2(to[1] - from[1], to[0] - from[0]);
    m.castShadow = m.receiveShadow = true;
    group.add(m);
  };
  const DADO = 1.2192;
  const both = (from: [number, number], to: [number, number]) => {
    wall(from, to, 0, DADO, grey);
    wall(from, to, DADO, high, white);
  };
  both([-w, back], [w, back]);
  both([-w, front], [-w, back]);
  both([w, front], [-w, front]);
  both([w, back], [w, door.z0]);
  both([w, door.z1], [w, front]);
  wall([w, door.z0], [w, door.z1], door.high, high, white);

  const near = troweled();
  yield;
  const screed = new THREE.MeshStandardMaterial({ name: "floor", map: floorPicture(), bumpMap: near, bumpScale: 0.5, roughness: 0.62 });
  screed.onBeforeCompile = (s) => {
    s.uniforms.uNoise = { value: noiseTexture() };
    s.uniforms.uOpen = ground;
    s.vertexShader = s.vertexShader
      .replace("#include <common>", "#include <common>\nvarying vec2 vFloor;")
      .replace("#include <begin_vertex>", "#include <begin_vertex>\nvFloor = (modelMatrix * vec4(position, 1.0)).xz;");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", "#include <common>\nvarying vec2 vFloor;\nuniform sampler2D uNoise, uOpen;")
      .replace("#include <map_fragment>", `#include <map_fragment>
float grain = texture2D(bumpMap, vBumpMapUv).g;
diffuseColor.rgb *= 0.5 + 0.72 * grain;
// The blades burnish a floor dark where it has set first, and what was spilled has left its rim.
vec4 far = texture2D(uNoise, vFloor * 0.13), close = texture2D(uNoise, vFloor.yx * 0.61 + 0.3);
vec4 turned = texture2D(uNoise, mat2(0.8, 0.6, -0.6, 0.8) * vFloor * 0.29 + 0.1 * far.rg);
float burnt = smoothstep(0.4, 0.82, 0.55 * turned.r + 0.3 * close.g + 0.15 * close.b);
float spill = 0.55 * turned.g + 0.3 * far.b + 0.15 * close.r;
float rim = smoothstep(0.016, 0.004, abs(spill - 0.665)), pool = smoothstep(0.65, 0.68, spill);
diffuseColor.rgb *= mix(1.08, 0.76, burnt) * (0.88 + 0.24 * far.g) * (1.0 - 0.1 * rim - 0.07 * pool);
// Carts go from the door to the press and the bench, on two wheels.
float bend = vFloor.y + 0.95 + 0.16 * sin(1.1 * vFloor.x) + 0.22 * vFloor.x / (1.0 + abs(vFloor.x)) + 0.05 * (far.r - 0.5);
float wheels = smoothstep(0.03, 0.012, abs(abs(bend) - 0.3)) * smoothstep(0.35, 0.7, close.b + 0.3 * turned.b) * smoothstep(-0.6, 0.4, vFloor.x);
diffuseColor.rgb *= (1.0 - 0.3 * wheels) * texture2D(uOpen, vMapUv).r;`)
      .replace("#include <roughnessmap_fragment>", `#include <roughnessmap_fragment>
roughnessFactor *= (1.35 - 0.6 * grain) * mix(1.1, 0.62, burnt) * (1.0 - 0.15 * pool);`);
  };
  const floor = new THREE.Mesh(new THREE.PlaneGeometry(2 * w, front - back).rotateX(-Math.PI / 2), screed);
  floor.position.z = (front + back) / 2;
  floor.receiveShadow = true;
  group.add(floor);
  yield;

  const parts = new THREE.Group();
  const steel = mats.galv();
  const [frame, dark, timber, brass] = [paint("#3c4650", { rough: 0.5 }), mats.black(), new THREE.MeshStandardMaterial({ name: "maple", color: "#b98d59", roughness: 0.55 }), new THREE.MeshStandardMaterial({ name: "brass", color: "#c39a4b", metalness: 0.95, roughness: 0.32 })];
  const [yellow, trim] = [paint("#dda013", { rough: 0.5 }), new THREE.MeshStandardMaterial({ name: "trim", color: "#d8d9d6", roughness: 0.5 })];
  // Roof: steel deck on joists, and two rows of light strips under it.
  const deck = new THREE.Mesh(new THREE.PlaneGeometry(2 * w, front - back).rotateX(Math.PI / 2), new THREE.MeshStandardMaterial({ name: "deck", color: "#c9ccca", roughness: 0.7 }));
  deck.position.set(0, high, (front + back) / 2);
  deck.castShadow = true;
  group.add(deck);
  if (!light) for (let x = -w + 0.15; x < w; x += 0.3) box(parts, trim, 0.11, 0.035, front - back, x, high - 0.018, (front + back) / 2, { r: 0 });
  for (const z of [-2.1, -0.4, 1.3, 3]) {
    box(parts, frame, 2 * w, 0.012, 0.1, 0, high - 0.05, z, { r: 0 });
    box(parts, frame, 2 * w, 0.2, 0.008, 0, high - 0.15, z, { r: 0 });
    box(parts, frame, 2 * w, 0.012, 0.1, 0, high - 0.25, z, { r: 0 });
  }
  const lamp = new THREE.MeshBasicMaterial({ name: "lamp", color: new THREE.Color("#fff6e8").multiplyScalar(3.4) });
  for (const x of [-2.7, 0, 2.7])
    for (const z of [-1.2, 1.9]) {
      box(parts, trim, 1.24, 0.05, 0.16, x, high - 0.31, z, { r: 0.004 });
      const strip = box(parts, lamp, 1.2, 0.012, 0.12, x, high - 0.34, z, { r: 0 });
      strip.userData.noShadow = true;
    }
  yield;

  // The door: guides, the coil over it, a chain, and two posts that keep trucks off the jambs.
  for (const z of [door.z0, door.z1]) {
    box(parts, frame, 0.09, door.high, 0.07, w - 0.045, door.high / 2, z, { r: 0.004 });
    const out = z === door.z0 ? -0.16 : 0.16;
    cyl(parts, yellow, 0.057, 1.05, w - 0.3, 0.525, z + out, { seg: light ? 10 : 24 });
    cyl(parts, dark, 0.09, 0.012, w - 0.3, 0.006, z + out, { seg: light ? 10 : 24 });
  }
  const long = door.z1 - door.z0;
  const middle = (door.z0 + door.z1) / 2;
  cyl(parts, steel, 0.19, long + 0.1, w - 0.22, door.high + 0.2, middle, { axis: "z", seg: light ? 14 : 40 });
  for (let i = 0; i < 4; i++) box(parts, steel, 0.02, 0.074, long - 0.06, w - 0.05, door.high - 0.04 - i * 0.078, middle, { r: 0.004 });
  box(parts, dark, 0.035, 0.05, long - 0.06, w - 0.05, door.high - 0.34, middle, { r: 0.004 });
  if (!light) for (const z of [0.03, -0.03]) tube(parts, steel, [v3(w - 0.1, door.high + 0.1, door.z1 + 0.14 + z), v3(w - 0.09, 1.2, door.z1 + 0.14 + z * 0.8)], 0.004, { seg: 2, radial: 5 });
  // Skirting, and a pipe run along the wall.
  box(parts, dark, 2 * w, 0.1, 0.012, 0, 0.05, back + 0.006, { r: 0 });
  box(parts, dark, 0.012, 0.1, front - back, -w + 0.006, 0.05, (front + back) / 2, { r: 0 });
  for (const [y, r] of [[2.86, 0.03], [2.77, 0.0165]] as const) bar(parts, steel, v3(-w, y, back + 0.07), v3(w, y, back + 0.07), r, light ? 6 : 14);
  yield;

  // The bench: a maple top on steel legs, with sieves, a scale, moulds and papers.
  const [bx, bz, bw, bd, by] = [3.05, back + 0.36, 2.2, 0.66, 0.91];
  box(parts, timber, bw, 0.045, bd, bx, by - 0.022, bz, { r: 0.004 });
  for (const x of [bx - bw / 2 + 0.06, bx, bx + bw / 2 - 0.06]) for (const z of [bz - 0.26, bz + 0.26]) box(parts, frame, 0.05, by - 0.045, 0.05, x, (by - 0.045) / 2, z, { r: 0.003 });
  box(parts, frame, bw - 0.1, 0.02, bd - 0.1, bx, 0.28, bz, { r: 0.003 });
  box(parts, frame, bw - 0.1, 0.06, 0.02, bx, by - 0.08, bz + 0.26, { r: 0.003 });
  const seg = light ? 18 : 56;
  let y = by;
  for (let i = 0; i < 7; i++) {
    const tall = i === 0 ? 0.045 : i === 6 ? 0.018 : 0.062;
    turn(parts, brass, [[0.1, 0], [0.1, tall * 0.2], [0.1035, tall * 0.24], [0.1035, tall * 0.9], [0.107, tall], [0.1, tall], [i === 6 ? 0 : 0.098, tall]], 2.24, y, bz - 0.02, { seg });
    y += tall * 0.86;
  }
  box(parts, trim, 0.3, 0.07, 0.34, 2.72, by + 0.045, bz + 0.02, { r: 0.012, seg: 2 });
  box(parts, steel, 0.26, 0.008, 0.24, 2.72, by + 0.09, bz - 0.02, { r: 0.002 });
  box(parts, dark, 0.13, 0.028, 0.004, 2.72, by + 0.045, bz + 0.193, { r: 0 });
  const cup: [number, number][] = [[0, 0], [0.049, 0], [0.0525, 0.003], [0.0532, 0.195], [0.0566, 0.196], [0.0566, 0.204], [0.0522, 0.204], [0.0515, 0.01], [0, 0.006]];
  const plastic = new THREE.MeshStandardMaterial({ name: "white plastic", color: "#dfe1de", roughness: 0.46, side: THREE.DoubleSide, vertexColors: true });
  for (const [x, z, k] of [[3.12, 0.1, 0], [3.12, 0.1, 1], [3.12, 0.1, 2], [3.27, 0.04, 0], [3.25, -0.13, 0]] as const) turn(parts, plastic, cup, x, by + k * 0.014, bz + z, { seg });
  box(parts, plastic, 0.23, 0.012, 0.31, 3.62, by + 0.006, bz + 0.06, { r: 0.002, ry: 0.25 });
  box(parts, steel, 0.08, 0.012, 0.03, 3.65, by + 0.016, bz - 0.07, { r: 0.002, ry: 0.25 });
  // Under it: two buckets and a sample tray.
  for (const x of [2.35, 2.72]) {
    turn(parts, plastic, [[0, 0], [0.13, 0], [0.133, 0.004], [0.15, 0.35], [0.156, 0.35], [0.156, 0.37], [0.149, 0.37], [0.13, 0.01], [0, 0.008]], x, 0.29, bz, { seg });
  }
  box(parts, steel, 0.72, 0.09, 0.42, 3.5, 0.335, bz, { r: 0.01 });
  yield;
  // The screen, the poster in its frame, a clock, and a fire extinguisher by the door.
  const [cx, cy] = PLACES.screen;
  box(parts, dark, 1.12, 0.645, 0.045, cx, cy, back + 0.05, { r: 0.006, seg: 2 });
  const [ox, oy] = PLACES.poster;
  box(parts, dark, 0.65, 0.84, 0.018, ox, oy, back + 0.012, { r: 0.003 });
  turn(parts, dark, [[0.15, 0], [0.15, 0.03], [0.138, 0.034], [0.136, 0.02]], 0.12, 2.42, back + 0.004, { axis: "z", seg });
  bottle(parts, mats.red(), steel, 4.32, 0.5, door.z0 - 0.42, 0.5, 0.07);
  // The roof is lit as well as the walls are, so its joists take no light away, and the skirting is too thin to.
  const own = blocksOf(parts).filter((b) => b.at[1] < 3.3 && b.at[1] > 0.051);
  group.add(yield* bakingFree(parts, { mud: 0, dust: 0.25, near: own }));
  const flat = (tw: number, th: number, x: number, y: number, z: number, mat: THREE.Material) => {
    const m = new THREE.Mesh(new THREE.PlaneGeometry(tw, th), mat);
    m.position.set(x, y, z);
    m.receiveShadow = true;
    group.add(m);
  };
  flat(0.615, 0.8, ox, oy, back + 0.0225, new THREE.MeshStandardMaterial({ map: chartOfTypes(), roughness: 0.8 }));
  yield;
  const dial = new THREE.MeshStandardMaterial({
    roughness: 0.6,
    map: painted(256, 256, (g) => {
      g.fillStyle = "#f4f3ee";
      g.fillRect(0, 0, 256, 256);
      g.translate(128, 128);
      g.strokeStyle = "#1b1d20";
      g.lineCap = "round";
      const hand = (turns: number, from: number, to: number, width: number) => {
        g.lineWidth = width;
        g.beginPath();
        g.moveTo(Math.sin(turns * 2 * Math.PI) * from, -Math.cos(turns * 2 * Math.PI) * from);
        g.lineTo(Math.sin(turns * 2 * Math.PI) * to, -Math.cos(turns * 2 * Math.PI) * to);
        g.stroke();
      };
      for (let i = 0; i < 60; i++) hand(i / 60, i % 5 ? 112 : 100, 118, i % 5 ? 2 : 5);
      hand((9 + 20 / 60) / 12, -12, 62, 9);
      hand(20 / 60, -16, 94, 6);
    }),
  });
  const face = new THREE.Mesh(new THREE.CircleGeometry(0.138, light ? 24 : 48), dial);
  face.position.set(0.12, 2.42, back + 0.026);
  group.add(face);
  const board = painted(1024, 576, () => {});
  flat(1.06, 0.596, cx, cy, back + 0.0735, new THREE.MeshBasicMaterial({ map: board, toneMapped: false }));

  // For the light from all around: each side of the room as one flat color, and the lamps and the door as bright ones.
  const glow = new THREE.Scene();
  const side = (color: string, k: number, gw: number, gh: number, x: number, y: number, z: number, rx: number, ry: number) => {
    const m = new THREE.Mesh(new THREE.PlaneGeometry(gw, gh), new THREE.MeshBasicMaterial({ color: new THREE.Color(color).multiplyScalar(k), side: THREE.DoubleSide }));
    m.position.set(x, y, z);
    m.rotation.set(rx, ry, 0);
    glow.add(m);
  };
  const flatUp = -Math.PI / 2;
  side("#8d8a84", 0.62, 9, 7, 0, 0, 0.5, flatUp, 0);
  side("#ffe9cc", 2.4, 3.4, 2.6, 2.9, 0.01, -0.4, flatUp, 0);
  side("#d6d8d4", 0.5, 9, 7, 0, 3.7, 0.5, flatUp, 0);
  side("#dcdad0", 0.62, 9, 3.7, 0, 1.85, -3, 0, 0);
  side("#dcdad0", 0.5, 9, 3.7, 0, 1.85, 4, 0, 0);
  side("#dcdad0", 0.66, 7, 3.7, -4.5, 1.85, 0.5, 0, Math.PI / 2);
  side("#dcdad0", 0.42, 7, 3.7, 4.5, 1.85, 0.5, 0, Math.PI / 2);
  side("#62788a", 0.5, 9, 1.2, 0, 0.6, -2.99, 0, 0);
  side("#62788a", 0.55, 7, 1.2, -4.49, 0.6, 0.5, 0, Math.PI / 2);
  side("#dfeaf5", 5.2, 3.2, 3, 4.47, 1.5, -0.4, 0, Math.PI / 2);
  for (const x of [-2.7, 0, 2.7]) for (const z of [-1.2, 1.9]) side("#fff6e8", 16, 1.2, 0.14, x, 3.35, z, flatUp, 0);

  return {
    group, glow,
    screen(draw) {
      draw((board.image as unknown as HTMLCanvasElement).getContext("2d")!);
      board.needsUpdate = true;
    },
    *shade(things) {
      const all = [...own, ...things];
      // Five centimeters to a dot, and ten where the picture is small.
      const wide = light ? 90 : 180;
      ground.value = yield* openInSteps([{ from: [-w, 0, front], along: [2 * w, 0, 0], up: [0, 0, back - front], faces: [0, 1, 0] }], all, wide, light ? 70 : 140);
      sides.value = yield* openInSteps(
        [
          { from: [-w, 0, back], along: [2 * w, 0, 0], up: [0, high, 0], faces: [0, 0, 1] },
          { from: [-w, 0, back], along: [0, 0, 2 * w], up: [0, high, 0], faces: [1, 0, 0] },
        ],
        all, wide, light ? 37 : 74,
      );
    },
  };
}
