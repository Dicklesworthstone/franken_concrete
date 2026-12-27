/** Words and marks painted on things: each stroke is a flat strip, so that lettering is sharp however close one stands. */
import * as THREE from "three";
import { node, v3, type V3 } from "./kit";

// Strokes on a 4 by 6 grid, corners cut the way a stencil's are.
const GLYPHS: Record<string, [number, number][][]> = {
  A: [[[0, 0], [0, 5], [1, 6], [3, 6], [4, 5], [4, 0]], [[0, 2.7], [4, 2.7]]],
  B: [[[0, 0], [0, 6], [3, 6], [4, 5], [4, 4], [3, 3.1], [4, 2.3], [4, 1], [3, 0], [0, 0]], [[0, 3.1], [3, 3.1]]],
  C: [[[4, 5], [3, 6], [1, 6], [0, 5], [0, 1], [1, 0], [3, 0], [4, 1]]],
  D: [[[0, 0], [0, 6], [3, 6], [4, 5], [4, 1], [3, 0], [0, 0]]],
  E: [[[4, 6], [0, 6], [0, 0], [4, 0]], [[0, 3], [3, 3]]],
  F: [[[4, 6], [0, 6], [0, 0]], [[0, 3], [3, 3]]],
  G: [[[4, 5], [3, 6], [1, 6], [0, 5], [0, 1], [1, 0], [4, 0], [4, 2.8], [2.3, 2.8]]],
  H: [[[0, 0], [0, 6]], [[4, 0], [4, 6]], [[0, 3], [4, 3]]],
  I: [[[2, 0], [2, 6]]],
  K: [[[0, 0], [0, 6]], [[4, 6], [0, 2.6]], [[1.4, 3.6], [4, 0]]],
  L: [[[0, 6], [0, 0], [4, 0]]],
  M: [[[0, 0], [0, 6], [2, 3], [4, 6], [4, 0]]],
  N: [[[0, 0], [0, 6], [4, 0], [4, 6]]],
  O: [[[1, 0], [0, 1], [0, 5], [1, 6], [3, 6], [4, 5], [4, 1], [3, 0], [1, 0]]],
  P: [[[0, 0], [0, 6], [3, 6], [4, 5], [4, 4], [3, 3], [0, 3]]],
  R: [[[0, 0], [0, 6], [3, 6], [4, 5], [4, 4], [3, 3], [0, 3]], [[2, 3], [4, 0]]],
  S: [[[4, 5], [3, 6], [1, 6], [0, 5], [0, 4], [1, 3.1], [3, 2.9], [4, 2], [4, 1], [3, 0], [1, 0], [0, 1]]],
  T: [[[0, 6], [4, 6]], [[2, 6], [2, 0]]],
  U: [[[0, 6], [0, 1], [1, 0], [3, 0], [4, 1], [4, 6]]],
  W: [[[0, 6], [1, 0], [2, 4], [3, 0], [4, 6]]],
  X: [[[0, 0], [4, 6]], [[0, 6], [4, 0]]],
  Y: [[[0, 6], [2, 3], [4, 6]], [[2, 3], [2, 0]]],
  "1": [[[1, 5], [2, 6], [2, 0]]],
  "2": [[[0, 5], [1, 6], [3, 6], [4, 5], [4, 4], [0, 0], [4, 0]]],
  "3": [[[0, 5], [1, 6], [3, 6], [4, 5], [4, 4], [3, 3.1], [4, 2.2], [4, 1], [3, 0], [1, 0], [0, 1]], [[1.4, 3.1], [3, 3.1]]],
  "4": [[[3, 0], [3, 6], [0, 2], [4, 2]]],
  "5": [[[4, 6], [0, 6], [0, 3.4], [3, 3.4], [4, 2.5], [4, 1], [3, 0], [1, 0], [0, 1]]],
  "6": [[[4, 5], [3, 6], [1, 6], [0, 5], [0, 1], [1, 0], [3, 0], [4, 1], [4, 2.4], [3, 3.3], [0, 3.3]]],
  "7": [[[0, 6], [4, 6], [1.5, 0]]],
  "8": [[[1, 0], [0, 1], [0, 2.3], [1, 3.1], [0, 4], [0, 5], [1, 6], [3, 6], [4, 5], [4, 4], [3, 3.1], [4, 2.3], [4, 1], [3, 0], [1, 0]], [[1, 3.1], [3, 3.1]]],
  "9": [[[0, 1], [1, 0], [3, 0], [4, 1], [4, 5], [3, 6], [1, 6], [0, 5], [0, 3.6], [1, 2.7], [4, 2.7]]],
  "0": [[[1, 0], [0, 1], [0, 5], [1, 6], [3, 6], [4, 5], [4, 1], [3, 0], [1, 0]]],
  "-": [[[0.8, 3], [3.2, 3]]],
};
/** Words stencilled on the plane z = 0 of a frame at `at` turned by `ry`, centred, `h` tall. `r` wraps them round a drum. */
export function words(parent: THREE.Object3D, mat: THREE.Material, text: string, h: number, at: V3, ry = 0, r = 0) {
  const n = node(parent, at.x, at.y, at.z, { ry });
  const u = h / 6;
  const pitch = 5.7 * u;
  const wide = text.length * pitch - 1.7 * u;
  const pos: number[] = [];
  const nrm: number[] = [];
  const w = u * 0.46;
  const put = (x: number, y: number) => {
    const a = r ? x / r : 0;
    pos.push(r ? Math.sin(a) * (r + 0.004) : x, y, r ? Math.cos(a) * (r + 0.004) - r : 0.003);
    nrm.push(Math.sin(a), 0, Math.cos(a));
  };
  [...text].forEach((c, i) => {
    const x0 = i * pitch - wide / 2;
    for (const line of GLYPHS[c] ?? [])
      for (let k = 0; k + 1 < line.length; k++) {
        const [p, q] = [line[k]!, line[k + 1]!];
        const l = Math.hypot(q[0] - p[0], q[1] - p[1]);
        const [dx, dy] = [((q[0] - p[0]) / l) * w, ((q[1] - p[1]) / l) * w];
        const [ax1, ay1, bx, by] = [x0 + p[0] * u - dx, p[1] * u - dy - h / 2, x0 + q[0] * u + dx, q[1] * u + dy - h / 2];
        // On a drum a stroke is cut up so that it follows the curve.
        const cuts = r ? Math.max(1, Math.ceil(Math.abs(bx - ax1) / 0.05)) : 1;
        for (let i = 0; i < cuts; i++) {
          const at = (t: number) => [ax1 + (bx - ax1) * t, ay1 + (by - ay1) * t] as const;
          const [[xa, ya], [xb, yb]] = [at(i / cuts), at((i + 1) / cuts)];
          const c4: [number, number][] = [[xa + dy, ya - dx], [xb + dy, yb - dx], [xb - dy, yb + dx], [xa - dy, ya + dx]];
          for (const e of [0, 1, 2, 0, 2, 3]) put(...c4[e]!);
        }
      }
  });
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute(nrm, 3));
  const m = new THREE.Mesh(g, mat);
  m.userData.noShadow = true;
  n.add(m);
  return n;
}

type Line = [x: number, y: number][];
/** A line with a width, mitred at its corners, as the outline of a flat shape. */
function stroke(line: Line, w: number): THREE.Shape {
  const side = (s: number) =>
    line.map(([x, y], i) => {
      const [a, b] = [line[Math.max(0, i - 1)]!, line[Math.min(line.length - 1, i + 1)]!];
      const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
      const l = Math.hypot(dx, dy);
      return new THREE.Vector2(x - (s * w * dy) / l / 2, y + (s * w * dx) / l / 2);
    });
  return new THREE.Shape([...side(1), ...side(-1).reverse()]);
}
/** The project's mark, a cracked slab stitched with steel staples, `h` tall on the plane z = 0 of a frame at `at`. */
export function badge(parent: THREE.Object3D, paints: { slab: THREE.Material; crack: THREE.Material; staple: THREE.Material }, h: number, at: V3, ry = 0) {
  // The coordinates of `mark` in layout.ts, with y up.
  const from = (points: Line): Line => points.map(([x, y]) => [((x - 16) * h) / 28, ((16 - y) * h) / 28]);
  const n = node(parent, at.x, at.y, at.z, { ry });
  const lay = (shape: THREE.Shape, mat: THREE.Material, z: number) => {
    const m = new THREE.Mesh(new THREE.ShapeGeometry(shape, 5), mat);
    m.position.z = z;
    m.userData.noShadow = true;
    n.add(m);
  };
  const [e, r] = [h / 2, (h * 6) / 28];
  const slab = new THREE.Shape();
  slab.moveTo(-e + r, -e).lineTo(e - r, -e).absarc(e - r, -e + r, r, -Math.PI / 2, 0, false);
  slab.lineTo(e, e - r).absarc(e - r, e - r, r, 0, Math.PI / 2, false);
  slab.lineTo(-e + r, e).absarc(-e + r, e - r, r, Math.PI / 2, Math.PI, false);
  slab.lineTo(-e, -e + r).absarc(-e + r, -e + r, r, Math.PI, 1.5 * Math.PI, false);
  lay(slab, paints.slab, 0.002);
  lay(stroke(from([[19, 2], [14, 10], [19, 16], [13, 23], [15, 30]]), (h * 2.6) / 28), paints.crack, 0.0035);
  for (const line of [[[9.2, 8.1], [20.8, 11.9]], [[9.1, 17.8], [21.9, 15.2]], [[7.7, 23.1], [19.3, 26.9]]] as Line[]) lay(stroke(from(line), (h * 2.8) / 28), paints.staple, 0.005);
}
