import { expect, test } from "bun:test";
import * as THREE from "three";
import { back, numbers } from "./client/labs/fleet-net";
import type { CarKind } from "./models/cars";
import { carsStanding } from "./models/cars-far";

const SIZES: Record<CarKind, [long: number, wide: number, high: number]> = { sedan: [4.9, 1.84, 1.445], wagon: [4.7, 1.86, 1.67], pickup: [5.9, 2.0, 1.95], van: [6.0, 2.04, 2.53] };

test("a parked car has the size of the same car on the road, on its wheels, in a tenth of its triangles", () => {
  for (const [kind, [long, wide, high]] of Object.entries(SIZES) as [CarKind, [number, number, number]][]) {
    const group = carsStanding([{ kind, x: 0, y: 0, z: 0, yaw: 0, color: new THREE.Color("red") }]);
    const { min, max } = new THREE.Box3().setFromObject(group);
    expect(Math.abs(max.z - min.z - long), kind).toBeLessThan(0.05);
    expect(Math.abs(max.x - min.x - wide), kind).toBeLessThan(0.05);
    expect(Math.abs(max.y - high), kind).toBeLessThan(0.05);
    expect(Math.abs(min.y), kind).toBeLessThan(0.05);
    const meshes = group.children as THREE.InstancedMesh[];
    expect(meshes.length, kind).toBe(2);
    expect(meshes.reduce((sum, m) => sum + m.geometry.getAttribute("position").count / 3, 0), kind).toBeLessThan(260);
    for (const m of meshes) for (const v of m.geometry.getAttribute("position").array) expect(Number.isFinite(v)).toBe(true);
  }
});

test("the cars round San Antonio's plants stand in the photograph's square, and none in another", async () => {
  const found: number[] = [];
  for (let plant = 0; plant < 7; plant++) {
    const { cars } = (await Bun.file(`${import.meta.dir}/../data/round-${plant}.json`).json()) as { cars: string };
    const list = [...numbers(cars)];
    expect(list.length % 4).toBe(0);
    const at: [x: number, y: number, turn: number][] = [];
    let [x, y] = [0, 0];
    for (let i = 0; i < list.length; i += 4) {
      x += back(list[i]!);
      y += back(list[i + 1]!);
      at.push([x / 4, y / 4, (list[i + 2]! / 128) * Math.PI]);
      expect(list[i + 2]!).toBeLessThan(128);
      expect(list[i + 3]!).toBeLessThan(4096);
    }
    for (const [i, [a, b, t]] of at.entries()) {
      expect(Math.min(a, b, 1600 - a, 1600 - b), `plant ${plant}, car ${i}`).toBeGreaterThan(5);
      // Side by side they are a stall apart, and nose to tail a car's length, by the way the first of them faces.
      for (const [c, d] of at.slice(i + 1)) {
        const [along, across] = [(c - a) * Math.cos(t) + (d - b) * Math.sin(t), (d - b) * Math.cos(t) - (c - a) * Math.sin(t)];
        if (Math.abs(along) < 3) expect(Math.abs(across), `plant ${plant}: ${a},${b} and ${c},${d}`).toBeGreaterThan(1.2);
      }
    }
    found.push(at.length);
  }
  // Lots are at five of the seven. The other two lie between fields and a freeway.
  expect(found.map((n) => n > 0)).toEqual([true, true, true, true, true, false, false]);
  expect(found.reduce((a, b) => a + b)).toBeGreaterThan(1500);
});
