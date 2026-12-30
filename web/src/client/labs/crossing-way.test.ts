import { expect, test } from "bun:test";
import * as THREE from "three";
import { roadAt, SPAN, TIP } from "../../models/bridge-smithfield";
import { eyeOf, wayOut } from "./crossing-way";
import type { Look } from "./stage";

/** The bridge doesn't run along any axis of the scene. */
const frame = new THREE.Object3D();
frame.rotation.y = 1.1;
frame.updateMatrixWorld(true);
const bearing = 90 + THREE.MathUtils.radToDeg(frame.rotation.y);
/** The middle of the upstream roadway, m. */
const LANE = 3.91;
/** The lamps over it hang 1.5 m under the struts that tie the trusses together, and nothing hangs lower. */
const LAMP = TIP - 1.5;
/** The arch of the gateway springs this high over the road, m, and is as high as its crown for most of its width. */
const SPRING = 4.9;
const gate = new THREE.Vector3(-SPAN - 2, roadAt(-SPAN) + 4.7, LANE);
const seen = (x: number, y: number, z: number, distance: number, degrees: number, rise: number): Look => ({ at: frame.localToWorld(new THREE.Vector3(x, y, z)), distance, turn: bearing - degrees, rise });

test("the camera leaves the bridge under the arch, and touches no steel on its way", () => {
  for (const [behind, far] of [[27, seen(8, 21, 0, 290, 139, 4.6)], [38, seen(20, 42, 0, 420, 160, 3.4)]] as const) {
    for (let x = -SPAN - 30; x <= SPAN; x += 5) {
      const near = seen(x, roadAt(x) + 2.4, LANE, behind, 180, 4.5);
      let was = eyeOf(near);
      let longest = 0;
      for (let i = 0; i <= 400; i++) {
        const look = wayOut(frame, gate, i / 400, near, far);
        const eye = eyeOf(look);
        longest = Math.max(longest, eye.distanceTo(was));
        was = eye.clone();
        const { x: along, y, z } = frame.worldToLocal(eye);
        if (along > -SPAN - 1 && along < SPAN) {
          // Between the trusses and under what ties them together, and in the plane of the gateway under its arch.
          expect(y).toBeLessThan(LAMP - 0.5);
          expect(y - roadAt(along)).toBeGreaterThan(2);
          if (Math.abs(along + SPAN) < 1) expect(y - roadAt(along)).toBeLessThan(SPRING + 1);
          expect(Math.abs(z - LANE)).toBeLessThan(1.5);
        }
      }
      // It starts and ends where the two views are, and nowhere leaps.
      expect(eyeOf(wayOut(frame, gate, 0, near, far)).distanceTo(eyeOf(near))).toBeLessThan(0.01);
      expect(eyeOf(wayOut(frame, gate, 1, near, far)).distanceTo(eyeOf(far))).toBeLessThan(0.01);
      expect(longest).toBeLessThan(2.5);
    }
  }
});
