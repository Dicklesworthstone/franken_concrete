import { expect, test } from "bun:test";
import * as THREE from "three";
import { silhouette, understudy } from "./models/gather";
import { mixerParts } from "./models/mixer";
import { atOnce } from "./models/slowly";

test("a plain body takes over a truck's shadow, and gives it back", () => {
  const plain = atOnce(silhouette(atOnce(mixerParts({ detail: "light" })).group));
  const truck = atOnce(mixerParts({ detail: "near" })).group;
  const casting = () => {
    const all: THREE.Mesh[] = [];
    truck.traverseVisible((o) => void (o instanceof THREE.Mesh && o.castShadow && all.push(o)));
    return all;
  };
  const own = casting();
  expect(own.length).toBeGreaterThan(10);
  // Its shadow falls in the same place.
  const [a, b] = [new THREE.Box3(), new THREE.Box3().setFromBufferAttribute(plain.getAttribute("position") as THREE.BufferAttribute)];
  truck.updateMatrixWorld(true);
  for (const o of own) a.union(new THREE.Box3().setFromObject(o, true));
  for (const end of ["min", "max"] as const) expect(a[end].distanceTo(b[end])).toBeLessThan(0.15);
  const by = understudy(truck, plain);
  expect(casting().map((o) => o.uuid)).toEqual(own.map((o) => o.uuid));
  by("plain");
  expect(casting().map((o) => o.geometry.uuid)).toEqual([plain.uuid]);
  by("none");
  expect(casting().length).toBe(0);
  by("own");
  expect(casting().map((o) => o.uuid)).toEqual(own.map((o) => o.uuid));
}, 30_000);
