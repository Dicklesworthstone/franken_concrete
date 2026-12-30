/**
 * A field of hay on the evening it was baled: stubble in the swaths of a mower, two rounds along the edge and then to and
 * fro, bales where the baler dropped them, and wood posts along the fence. Grass grows tall where no mower gets to.
 *
 * Bales are 5 ft wide and 5 ft across, about half a ton each. At 2 tons of hay an acre, which a good first cut brings,
 * they lie some 32 m apart both ways. The mower takes 3 m, and a windrow gathers three of its swaths. Posts are 4 in
 * thick, 4 1/2 ft high and 14 ft apart. Their wire is an eighth of an inch thick, too thin to see from any place a reader
 * gets to, so there is none. Where this field lies and which way it was cut is ours.
 */
import * as THREE from "three";
import { rng } from "../../models/kit";
import { clamp01, Noise3 } from "../../models/maths";
import { tracks, type Tracks } from "../../models/scenery";
import { sifted } from "../../models/sieve";
import { awayFrom } from "./hinterland";

type XZ = readonly [x: number, z: number];
export const [ACROSS, WIDE] = [1.52, 1.52];
export const SWATH = 3;
/** Swaths to a windrow, and metres that the baler goes for a bale. */
export const [ROWS, EVERY] = [3, 118];
const POST = { high: 1.37, thick: 0.1, apart: 4.27 };
/** Between the fence and the first swath, m. */
const MARGIN = 2.6;

export interface Hayfield {
  /** Red where it is mown, green in every other swath, blue where something keeps the sky from the ground. */
  picture: Tracks;
  group: THREE.Group;
  bales: XZ[];
}

function inside(outline: readonly XZ[], x: number, z: number): boolean {
  let odd = false;
  for (let i = 0, j = outline.length - 1; i < outline.length; j = i++) {
    const [[ax, az], [bx, bz]] = [outline[i]!, outline[j]!];
    if (az > z !== bz > z && x < ((bx - ax) * (z - az)) / (bz - az) + ax) odd = !odd;
  }
  return odd;
}

/** How far a place lies outside a field, m. Below zero, how far inside. */
export function beyond(outline: readonly XZ[], x: number, z: number): number {
  const off = awayFrom([...outline, outline[0]!], x, z);
  return inside(outline, x, z) ? -off : off;
}

/** A bale on its side, its axis along x and the ground at y = 0. The ends show the turns it was rolled in. */
export function bale(fine: boolean): THREE.BufferGeometry {
  const [r, half] = [ACROSS / 2, WIDE / 2];
  const rings = fine ? [0, 0.2, 0.38, 0.56, 0.74, 0.9, 1] : [0, 0.5, 1];
  // Out over one end, along the side, and in over the other. The rim is worn round.
  const line: [x: number, r: number, shade: number][] = [
    ...rings.map((k, i): [number, number, number] => [half - 0.05 * k ** 6, r * k * (k === 1 ? 0.97 : 1), i % 2 ? 0.8 : 1.04]),
    [half * 0.9, r, 0.96],
    [0, r * 1.012, 1.03],
    [-half * 0.9, r, 0.96],
    ...rings.map((k, i): [number, number, number] => [-half + 0.05 * k ** 6, r * k * (k === 1 ? 0.97 : 1), i % 2 ? 0.8 : 1.04]).reverse(),
  ];
  const [n, round] = [line.length, fine ? 22 : 12];
  const [at, colors, index]: [number[], number[], number[]] = [[], [], []];
  const [hay, dry, c] = [new THREE.Color("#b8ae74"), new THREE.Color("#d8c88e"), new THREE.Color()];
  const noise = new Noise3(9);
  for (let j = 0; j <= round; j++) {
    const a = (j / round) * Math.PI * 2;
    for (const [x, q, shade] of line) {
      const y = q * Math.cos(a);
      // Half a ton sinks into its own foot.
      at.push(x, Math.max(y + r, 0) * 0.97, q * Math.sin(a));
      c.copy(hay).lerp(dry, clamp01(0.5 + 1.4 * noise.noise(x * 3, y * 4, q * Math.sin(a) * 4)) * 0.7 + 0.3 * clamp01(y / r));
      // Its foot is where the least sky gets to, and what light there is comes off the stubble.
      const lit = clamp01((y + r) / (1.3 * r));
      c.multiplyScalar(shade * (0.36 + 0.64 * lit));
      c.setRGB(c.r, c.g * (0.88 + 0.12 * lit), c.b * (0.55 + 0.45 * lit));
      colors.push(c.r, c.g, c.b);
    }
  }
  for (let j = 0; j < round; j++)
    for (let i = 0; i < n - 1; i++) {
      const [p, q] = [j * n + i, (j + 1) * n + i];
      index.push(p, q, p + 1, q, q + 1, p + 1);
    }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
  g.setAttribute("color", new THREE.Float32BufferAttribute(colors, 3));
  g.setIndex(index);
  g.computeVertexNormals();
  return g;
}

/**
 * `outline` is the fence round the field, corner by corner; `way` the bearing of the swaths in radians, from +x towards +z;
 * `fenced` the part of the outline whose posts are drawn, as the numbers of its first and last corner.
 */
export function* hayfield(o: { outline: readonly XZ[]; way: number; height(x: number, z: number): number; fenced: [number, number]; seed: number; light: boolean }): Generator<void, Hayfield> {
  const { outline, way, light } = o;
  const r = rng(o.seed);
  const closed = [...outline, outline[0]!];
  const [xs, zs] = [outline.map((p) => p[0]), outline.map((p) => p[1])];
  const [x0, x1, z0, z1] = [Math.min(...xs), Math.max(...xs), Math.min(...zs), Math.max(...zs)];
  const mid: XZ = [(x0 + x1) / 2, (z0 + z1) / 2];
  const side = Math.max(x1 - x0, z1 - z0) + 8;
  const [ux, uz] = [Math.cos(way), Math.sin(way)];
  /** Metres along the swaths and across them, from the middle of the field. */
  const place = (along: number, across: number): XZ => [mid[0] + along * ux - across * uz, mid[1] + along * uz + across * ux];
  const reach = Math.hypot(x1 - x0, z1 - z0) / 2;
  const edge = (x: number, z: number) => (inside(outline, x, z) ? awayFrom(closed, x, z) : -1);

  /* ---------- Where the baler dropped them ---------- */
  const bales: { at: XZ; turn: number }[] = [];
  const row = SWATH * ROWS;
  let gone = EVERY * r();
  for (let across = -reach; across < reach; across += row) {
    yield;
    for (let along = -reach; along < reach; along += 2) {
      const [x, z] = place(along, across);
      if (edge(x, z) < MARGIN + 2 * SWATH + 3) continue;
      if ((gone += 2) < EVERY) continue;
      gone -= EVERY * (0.93 + 0.14 * r());
      // It rolls a little as it leaves the chamber, and comes to lie across the swath.
      bales.push({ at: [x + r() - 0.5, z + r() - 0.5], turn: -way + Math.PI / 2 + (r() - 0.5) * 0.5 });
    }
  }
  yield;

  const picture = tracks(mid, side, light ? 512 : 1536, (c) => {
    const path = () => {
      c.beginPath();
      for (const [x, z] of outline) c.lineTo(x, z);
      c.closePath();
    };
    c.save();
    path();
    c.clip();
    c.fillStyle = "rgb(255 0 0)";
    c.fillRect(x0, z0, x1 - x0, z1 - z0);
    // To and fro. A mower lays the stubble its own way, so that every other swath looks darker.
    c.strokeStyle = "rgb(0 200 0)";
    c.lineCap = "butt";
    c.lineWidth = SWATH;
    for (let across = -reach; across < reach; across += 2 * SWATH) {
      c.beginPath();
      c.lineTo(...place(-reach, across));
      c.lineTo(...place(reach, across));
      c.stroke();
    }
    // The first rounds along the edge cut across them all.
    const round = (width: number, color: string) => {
      path();
      c.lineWidth = 2 * width;
      c.strokeStyle = color;
      c.stroke();
    };
    c.globalCompositeOperation = "source-over";
    round(MARGIN + 2 * SWATH, "rgb(255 200 0)");
    round(MARGIN + SWATH, "rgb(255 0 0)");
    round(MARGIN, "#000");
    c.restore();
    // Shade round the foot of every bale, softer farther out.
    c.globalCompositeOperation = "lighter";
    c.fillStyle = "rgb(0 0 255 / 0.3)";
    for (const { at, turn } of bales) for (const more of [0.05, 0.35, 0.8]) {
      c.beginPath();
      c.ellipse(at[0], at[1], WIDE / 2 + more, 0.45 + more, -turn, 0, Math.PI * 2);
      c.fill();
    }
  });

  /* ---------- Bales and posts ---------- */
  yield;
  const group = new THREE.Group();
  group.name = "hayfield";
  const m = new THREE.Matrix4();
  const tint = new THREE.Color();
  const stand = (geometry: THREE.BufferGeometry, material: THREE.Material, places: { at: XZ; turn: number; tall?: number }[], name: string) => {
    const mesh = new THREE.InstancedMesh(geometry, material, places.length);
    places.forEach(({ at: [x, z], turn, tall = 1 }, i) => {
      mesh.setMatrixAt(i, m.makeRotationY(turn).scale(new THREE.Vector3(1, tall, 1)).setPosition(x, o.height(x, z), z));
      mesh.setColorAt(i, tint.setScalar(0.9 + 0.2 * r()));
    });
    mesh.name = name;
    group.add(sifted(mesh));
  };
  stand(bale(!light), new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.95 }), bales, "bales");
  if (!light) {
    const posts: { at: XZ; turn: number; tall: number }[] = [];
    let over = 0;
    for (let i = o.fenced[0]; i < o.fenced[1]; i++) {
      const [[ax, az], [bx, bz]] = [outline[i]!, outline[i + 1]!];
      const long = Math.hypot(bx - ax, bz - az);
      for (; over < long; over += POST.apart) posts.push({ at: [ax + ((bx - ax) * over) / long, az + ((bz - az) * over) / long], turn: r() * 6, tall: 0.94 + 0.12 * r() });
      over -= long;
    }
    const post = new THREE.CylinderGeometry(POST.thick * 0.46, POST.thick / 2, POST.high, 7).translate(0, POST.high / 2, 0);
    stand(post, new THREE.MeshStandardMaterial({ color: "#b9b0a0", roughness: 0.95 }), posts, "fence posts");
  }
  return { picture, group, bales: bales.map((b) => b.at) };
}
