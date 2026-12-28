import { expect, test } from "bun:test";
import * as THREE from "three";
import { block, blocksOf, hidden, open, openInSteps } from "./hidden";
import { atOnce } from "./slowly";

const UP = [0, 1, 0] as const;
/** The view factor of a rectangle a by b, straight over one of its corners at height h, from any book on heat transfer. */
const overCorner = (a: number, b: number, h: number) => {
  const [x, y] = [a / h, b / h];
  const [p, q] = [Math.sqrt(1 + x * x), Math.sqrt(1 + y * y)];
  return ((x / p) * Math.atan(y / p) + (y / q) * Math.atan(x / q)) / (2 * Math.PI);
};

test("a board overhead hides what the book says", () => {
  for (const [a, b, h] of [[1, 1, 1], [0.5, 2, 0.3], [0.3, 0.2, 0.9]] as const) {
    // The point is a hair above the ground.
    const board = block(0, h + 0.05, 0, 2 * a, 0.1, 2 * b);
    expect(hidden(board, 0, 0, 0, ...UP, 0)).toBeCloseTo(4 * overCorner(a, b, h - 0.002), 6);
  }
});
test("a long high wall beside a point hides half of its light, and one far off nothing", () => {
  // Its reach ends at a few meters, so a wall this long has to be seen from its middle.
  expect(hidden({ ...block(0.51, 0, 0, 1, 4000, 4000), reach: 1e9 }, 0, 0, 0, ...UP, 0)).toBeCloseTo(0.5, 2);
  expect(hidden(block(30, 0.5, 0, 1, 1, 1), 0, 0, 0, ...UP, 0)).toBe(0);
});
test("what lies below the horizon hides nothing, and half of what stands across it counts", () => {
  expect(hidden(block(1, -0.51, 0, 1, 1, 1), 0, 0, 0, ...UP, 0)).toBe(0);
  const whole = hidden(block(1, 0.252, 0, 0.5, 0.5, 0.5), 0, 0, 0, ...UP, 0);
  const across = hidden(block(1, 0.002, 0, 0.5, 1, 0.5), 0, 0, 0, ...UP, 0);
  expect(whole).toBeGreaterThan(0.01);
  expect(across).toBeCloseTo(whole, 6);
});
test("a box counts the same however the room is turned", () => {
  const straight = hidden(block(0.6, 0.3, 0, 0.4, 0.6, 0.8), 0, 0, 0, ...UP, 0);
  const turned = hidden(block(0.6 * Math.cos(0.7), 0.3, -0.6 * Math.sin(0.7), 0.4, 0.6, 0.8, 0.7), 0, 0, 0, ...UP, 0);
  expect(turned).toBeCloseTo(straight, 9);
});
test("the sum along the edges agrees with counting rays", () => {
  const b = block(0.35, 0.3, 0.2, 0.3, 0.5, 0.6, 0.4);
  let hits = 0;
  const many = 200;
  const [ray, box, hit] = [new THREE.Ray(), new THREE.Box3(new THREE.Vector3(-0.15, -0.25, -0.3), new THREE.Vector3(0.15, 0.25, 0.3)), new THREE.Vector3()];
  const back = new THREE.Matrix4().makeRotationY(0.4).setPosition(0.35, 0.3, 0.2).invert();
  for (let i = 0; i < many; i++)
    for (let k = 0; k < many; k++) {
      // Evenly over the disk below the sky, which is how light counts on level ground.
      const [r, a] = [Math.sqrt((i + 0.5) / many), ((k + 0.5) / many) * 2 * Math.PI];
      ray.origin.set(0, 0.002, 0);
      ray.direction.set(r * Math.cos(a), Math.sqrt(1 - r * r), r * Math.sin(a));
      if (ray.applyMatrix4(back).intersectBox(box, hit)) hits++;
    }
  expect(hidden(b, 0, 0, 0, ...UP, 0)).toBeCloseTo(hits / many ** 2, 2);
});
test("the parts of a machine are found where they are", () => {
  const root = new THREE.Group();
  const arm = new THREE.Group();
  arm.position.set(1, 0, 0);
  arm.rotation.y = Math.PI / 2;
  const [plate, pipe, screw] = [new THREE.Mesh(new THREE.BoxGeometry(1, 0.1, 0.5)), new THREE.Mesh(new THREE.CylinderGeometry(0.1, 0.1, 1)), new THREE.Mesh(new THREE.BoxGeometry(0.01, 0.01, 0.2))];
  plate.position.set(0, 0.5, 2);
  arm.add(plate, pipe, screw);
  root.add(arm);
  const [a, b, ...rest] = blocksOf(root);
  expect(rest).toHaveLength(0);
  a!.at.forEach((v, i) => expect(v).toBeCloseTo([3, 0.5, 0][i]!, 9));
  // A round pipe counts with its own cross-section.
  expect(4 * b!.half[0] * b!.half[2]).toBeCloseTo(Math.PI * 0.01, 3);
  // Under the plate it is dark, and in it nothing is left.
  expect(open([a!], 3, 0.44, 0, ...UP, 1)).toBeLessThan(0.3);
  expect(open([a!], 3, 0.5, 0, ...UP, 1)).toBeCloseTo(0.2, 6);
});
test("a picture of the ground agrees with every point of it", () => {
  const all = [block(0.4, 0.3, -0.3, 0.5, 0.6, 0.4), block(-1.6, 0.4, 0.9, 0.1, 0.8, 1.2, 0.5), block(1.5, 1.2, 1, 1.2, 0.05, 0.6)];
  const picture = atOnce(openInSteps([{ from: [-3, 0, 2], along: [6, 0, 0], up: [0, 0, -4], faces: [0, 1, 0] }], all, 120, 80)).image as { data: Uint8Array };
  let most = 0;
  let own = 0;
  for (let j = 0; j < 80; j++)
    for (let i = 0; i < 120; i++) {
      const light = open(all, -3 + (i + 0.5) / 20, 0, 2 - (j + 0.5) / 20, 0, 1, 0, 1);
      most = Math.max(most, Math.abs(light - picture.data[j * 120 + i]! / 255));
      if (light < 0.9) own++;
    }
  expect(own).toBeGreaterThan(1000);
  expect(most).toBeLessThan(0.02);
});
