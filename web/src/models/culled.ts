/** Models made of many copies that leave out those out of sight. The stage asks them before each picture. */
import type * as THREE from "three";

/** By the group the copies hang in. `eyes` are the camera and, over water, the one that sees the mirror picture. `sun` is left out where nothing throws a shadow. */
export const culled = new Map<THREE.Object3D, (eyes: THREE.Camera[], sun?: THREE.DirectionalLight) => void>();

/** Water that shows the scene upside down draws it once more into a picture of its own. */
export interface Mirror {
  target: THREE.WebGLRenderTarget;
  /** The camera of that picture, for one above the water. */
  eye(camera: THREE.Camera): THREE.Camera;
}
/** By the mesh that shows the picture. */
export const mirrors = new Map<THREE.Object3D, Mirror>();

/** Whether something hangs in this scene and would be drawn. */
const stands = (o: THREE.Object3D, scene: THREE.Object3D) => {
  for (let at: THREE.Object3D | null = o; at; at = at.parent) {
    if (at === scene) return true;
    if (!at.visible) return false;
  }
  return false;
};

/** Asks those that stand in this scene. */
export function cull(scene: THREE.Scene, camera: THREE.Camera, sun?: THREE.DirectionalLight) {
  let eyes: THREE.Camera[] | undefined;
  for (const [group, leaveOut] of culled) {
    if (!stands(group, scene)) continue;
    if (!eyes) {
      eyes = [camera];
      for (const [mesh, m] of mirrors) if (stands(mesh, scene)) eyes.push(m.eye(camera));
      // The shadow's own camera only follows the sun once the picture is under way.
      sun?.shadow.updateMatrices(sun);
    }
    leaveOut(eyes, sun);
  }
}
