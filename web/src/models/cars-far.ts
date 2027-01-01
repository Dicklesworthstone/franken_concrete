/**
 * Cars that stand still and are only seen from a few hundred metres: the sizes of those in `cars.ts` in about two hundred
 * triangles, with two draw calls for all of a kind. A car park of five hundred costs as much as forty of the others.
 */
import * as THREE from "three";
import { toCreasedNormals } from "three/addons/utils/BufferGeometryUtils.js";
import { type CarKind, type Curve, shapeOf } from "./cars";

export interface Standing {
  kind: CarKind;
  x: number;
  y: number;
  z: number;
  /** Turn about y: 0 faces +z. */
  yaw: number;
  color: THREE.Color;
}
type P = readonly [number, number, number];

const read = (c: Curve, x: number) => {
  if (x <= c[0]![0]) return c[0]![1];
  for (let i = 1; i < c.length; i++) {
    const [[a, v], [b, w]] = [c[i - 1]!, c[i]!];
    if (x <= b) return v + ((w - v) * (x - a)) / (b - a);
  }
  return c.at(-1)![1];
};
const GLASS = new THREE.Color("#12191c");
const RUBBER = new THREE.Color("#17181a");
const RIM = new THREE.Color("#8d9296");
const BED = new THREE.Color("#26282a");
const LAMP = new THREE.Color("#cfd4d6");
const REAR = new THREE.Color("#7c1216");

/** Faces that are added up, each with a colour of its own if it isn't lacquer. */
class Faces {
  private pos: number[] = [];
  private tint: number[] = [];
  /** Corners against the clock as seen from outside. */
  add(color: THREE.Color | undefined, ...p: P[]) {
    for (let i = 2; i < p.length; i++)
      for (const q of [p[0]!, p[i - 1]!, p[i]!]) {
        this.pos.push(...q);
        if (color) this.tint.push(color.r, color.g, color.b);
      }
  }
  /** The same on the other side of the car as well. */
  both(color: THREE.Color | undefined, ...p: P[]) {
    this.add(color, ...p);
    this.add(color, ...p.map(([x, y, z]) => [-x, y, z] as const).reverse());
  }
  done() {
    const g = new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(this.pos, 3));
    if (this.tint.length) g.setAttribute("color", new THREE.Float32BufferAttribute(this.tint, 3));
    return toCreasedNormals(g, 0.55);
  }
}

function build(kind: CarKind): [coat: THREE.BufferGeometry, rest: THREE.BufferGeometry] {
  const s = shapeOf(kind);
  const [coat, rest] = [new Faces(), new Faces()];
  const end = s.long / 2;
  /* The body: outlines across the car from its nose to its tail. */
  const stops = [end, end - 0.22, end - 0.7, s.axles[1], s.front.foot, 0, ...(s.bed ? [s.bed[1]] : [s.back.foot]), -end + 0.5, -end].filter((z, i, all) => !i || z < all[i - 1]! - 0.08);
  const rings = stops.map((z) => {
    const in_ = Math.max(0, 1 - (end - Math.abs(z)) / 0.6) ** 2;
    const w = s.half * (1 - 0.17 * in_);
    const belt = read(s.belt, z);
    const sill = s.sill + 0.12 * in_;
    const mid = sill + 0.55 * (belt - sill);
    return [[w * 0.95, sill, z], [w, mid, z], [w - s.shoulder * 1.4, belt, z], [0, belt + s.crown * (z > s.front.foot ? 1 : 0.4), z]] as P[];
  });
  rings.forEach((a, i) => {
    const b = rings[i + 1];
    if (!b) return;
    const open = s.bed && stops[i]! <= s.bed[1] + 0.01;
    for (let k = 0; k < (open ? 2 : 3); k++) coat.both(undefined, a[k]!, b[k]!, b[k + 1]!, a[k + 1]!);
  });
  const [nose, tail] = [rings[0]!, rings.at(-1)!];
  coat.both(undefined, nose[0]!, nose[1]!, nose[2]!, nose[3]!, [0, nose[0]![1], nose[0]![2]]);
  coat.both(undefined, [0, tail[0]![1], tail[0]![2]], tail[3]!, tail[2]!, tail[1]!, tail[0]!);
  if (s.bed) {
    const [back, front] = s.bed;
    const [w, top, floor] = [s.half - 0.2, read(s.belt, back), s.sill + 0.42];
    const rim = s.half - s.shoulder * 1.4;
    coat.both(undefined, [rim, top, front], [rim, top, -end], [w, top, -end], [w, top, front]);
    coat.both(undefined, [0, top, -end], [0, top, back], [w, top, back], [w, top, -end]);
    rest.add(BED, [-w, floor, front], [w, floor, front], [w, floor, back], [-w, floor, back]);
    rest.both(BED, [w, top, front], [w, top, back], [w, floor, back], [w, floor, front]);
    rest.add(BED, [-w, floor, back], [w, floor, back], [w, top, back], [-w, top, back]);
    rest.add(BED, [w, floor, front], [-w, floor, front], [-w, top, front], [w, top, front]);
  }

  /* The glasshouse. */
  const [f, h] = [s.houseFoot, s.houseHead];
  const low = (z: number) => read(s.belt, z) - 0.01;
  const [a, b, c, d] = [s.front.foot, s.front.head, s.back.head, s.back.foot];
  const roof = s.roof - 0.05;
  const side = (z: number, top: number, t: number): P => [f + (h - f) * t, low(z) + (top - low(z)) * t, z];
  coat.add(undefined, [-h, roof, b], [h, roof, b], [h * 0.94, s.roof, b - 0.35], [-h * 0.94, s.roof, b - 0.35]);
  coat.add(undefined, [-h * 0.94, s.roof, b - 0.35], [h * 0.94, s.roof, b - 0.35], [h * 0.94, s.roof, c + 0.3], [-h * 0.94, s.roof, c + 0.3]);
  coat.add(undefined, [-h * 0.94, s.roof, c + 0.3], [h * 0.94, s.roof, c + 0.3], [h, roof, c], [-h, roof, c]);
  coat.both(undefined, [h, roof, b], [h, roof, c], [h * 0.94, s.roof, c + 0.3], [h * 0.94, s.roof, b - 0.35]);
  rest.add(GLASS, [-f, low(a), a], [f, low(a), a], [h, roof, b], [-h, roof, b]);
  (s.back.of === "glass" ? rest : coat).add(s.back.of === "glass" ? GLASS : undefined, [f, low(d), d], [-f, low(d), d], [-h, roof, c], [h, roof, c]);
  // Its sides are glass as far back as the last window, and sheet metal behind it. Posts of lacquer stand at the corners.
  const bays = s.bays.filter((v) => v.of === "glass");
  const [last, first] = [bays.at(-1)!, bays[0]!];
  rest.both(GLASS, [f, low(first.foot[0]), first.foot[0]], [f, low(last.foot[1]), last.foot[1]], [h, roof, last.head[1]], [h, roof, first.head[0]]);
  coat.both(undefined, side(a, roof, 0), [f, low(first.foot[0]), first.foot[0]], [h, roof, first.head[0]], [h, roof, b]);
  coat.both(undefined, [f, low(last.foot[1]), last.foot[1]], side(d, roof, 0), [h, roof, c], [h, roof, last.head[1]]);

  /* Wheels, as far as they show beside the body, and lamps. */
  const { r } = s.tyre;
  const SIDES = 9;
  for (const z of s.axles) {
    const out = s.half + 0.012;
    const at = (k: number, of: number, x: number): P => [x, r + Math.sin((k / SIDES) * 2 * Math.PI) * of, z + Math.cos((k / SIDES) * 2 * Math.PI) * of];
    for (let k = 0; k < SIDES; k++) {
      rest.both(RUBBER, at(k, r, out), at(k, r * 0.62, out), at(k + 1, r * 0.62, out), at(k + 1, r, out));
      if (k > 1 && k < SIDES) rest.both(RIM, at(0, r * 0.62, out - 0.02), at(k, r * 0.62, out - 0.02), at(k - 1, r * 0.62, out - 0.02));
    }
  }
  const lamp = (z: number, y: number, color: THREE.Color) => {
    const [x0, x1] = [s.half * 0.42, s.half * 0.8];
    const q: P[] = [[x0, y, z], [x1, y, z], [x1, y + 0.14, z], [x0, y + 0.14, z]];
    rest.both(color, ...(z > 0 ? q : q.reverse()));
  };
  lamp(end + 0.012, read(s.belt, end) - 0.24, LAMP);
  lamp(-end - 0.012, read(s.belt, -end) - 0.3, REAR);
  return [coat.done(), rest.done()];
}

/** All of them, in two draw calls for each kind. Their lacquer and glass are named so that `shining` finds them. */
export function carsStanding(list: readonly Standing[]): THREE.Group {
  const group = new THREE.Group();
  const lacquer = new THREE.MeshStandardMaterial({ name: "lacquer", roughness: 0.36, metalness: 0.1 });
  const rest = new THREE.MeshStandardMaterial({ name: "car glass", roughness: 0.3, metalness: 0, vertexColors: true });
  const [at, turn] = [new THREE.Matrix4(), new THREE.Quaternion()];
  const up = new THREE.Vector3(0, 1, 0);
  for (const kind of ["sedan", "wagon", "pickup", "van"] as const) {
    const mine = list.filter((c) => c.kind === kind);
    if (!mine.length) continue;
    build(kind).forEach((g, which) => {
      const m = new THREE.InstancedMesh(g, which ? rest : lacquer, mine.length);
      mine.forEach((c, i) => {
        m.setMatrixAt(i, at.compose(new THREE.Vector3(c.x, c.y, c.z), turn.setFromAxisAngle(up, c.yaw), new THREE.Vector3(1, 1, 1)));
        if (!which) m.setColorAt(i, c.color);
      });
      m.name = `standing ${kind}`;
      m.castShadow = !which;
      m.receiveShadow = true;
      m.computeBoundingSphere();
      group.add(m);
    });
  }
  return group;
}
