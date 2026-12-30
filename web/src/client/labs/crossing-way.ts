/**
 * The camera's way between the truck on the bridge and the far bank: back along the lane, out under the arch of the
 * gateway, and only then up and round. Straight through the air it would pass through the steel between the trusses.
 */
import * as THREE from "three";
import { clamp, type Look, mix, smooth, V } from "./stage";

/** The least it looks down, degrees. */
const LOW = Math.tan(THREE.MathUtils.degToRad(1.6));

/** Where the camera of a look stands. */
export function eyeOf({ at, distance, turn, rise }: Look): THREE.Vector3 {
  const [a, e] = [THREE.MathUtils.degToRad(turn), THREE.MathUtils.degToRad(rise)];
  return V(at.x + Math.sin(a) * Math.cos(e) * distance, at.y + Math.sin(e) * distance, at.z + Math.cos(a) * Math.cos(e) * distance);
}

/**
 * The look at a share `k` of the way out, from `near` on the bridge to `far`. `gate` is the middle of the arch, in the frame
 * of the bridge, whose x runs along it and grows away from that gateway.
 */
export function wayOut(frame: THREE.Object3D, gate: THREE.Vector3, k: number, near: Look, far: Look): Look {
  const [a, b] = [frame.worldToLocal(eyeOf(near)), frame.worldToLocal(eyeOf(far))];
  // Behind a truck that has only just come, the camera is still outside.
  const g = a.x > gate.x ? gate : a;
  const lane = a.distanceTo(g);
  const c = V(g.x - g.distanceTo(b) * 0.4, g.y, g.z);
  const rest = new THREE.CubicBezierCurve3(g, c, V(mix(c.x, b.x, 0.5), mix(g.y, b.y, 0.55), mix(g.z, b.z, 0.5)), b);
  const round = rest.getLength();
  const s = k * (lane + round);
  const eye = frame.localToWorld(s < lane ? a.clone().lerp(g, s / lane) : rest.getPointAt(clamp((s - lane) / round)));
  const at = near.at.clone().lerp(far.at, smooth(clamp((s - lane / 2) / (lane / 2 + round))));
  const [x, z] = [eye.x - at.x, eye.z - at.z];
  at.y = Math.min(at.y, eye.y - Math.hypot(x, z) * LOW);
  const distance = eye.distanceTo(at);
  const turn = THREE.MathUtils.radToDeg(Math.atan2(x, z));
  return { at, distance, turn: turn + 360 * Math.round((mix(near.turn, far.turn, k) - turn) / 360), rise: THREE.MathUtils.radToDeg(Math.asin((eye.y - at.y) / distance)) };
}
