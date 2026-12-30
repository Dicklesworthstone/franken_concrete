/** Models made of many copies that leave out those out of sight. The stage asks them before each picture. */
import * as THREE from "three";

/** By the group the copies hang in. `eyes` are the camera and, over water, the one that sees the mirror picture. `sun` is left out where the scene has none, or one of its own that the stage doesn't know. */
export const culled = new Map<THREE.Object3D, (eyes: THREE.Camera[], sun?: THREE.DirectionalLight) => void>();

/** Whether a ball touches what a camera sees. */
const inside = (f: THREE.Frustum, at: THREE.Vector3, round: number) => {
  for (const p of f.planes) if (p.distanceToPoint(at) < -round) return false;
  return true;
};
/** Who looks at a group of copies, in the group's own space, which may be another one than the scene's. */
export class Watch {
  readonly #views = [new THREE.Frustum()];
  readonly #rays = new THREE.Frustum();
  readonly #m = new THREE.Matrix4();
  /** Where the camera is. */
  readonly from = new THREE.Vector3();
  #sun = false;
  /** Before anything is asked for a picture. `sun` is left out for copies that throw no shadow. */
  aim(group: THREE.Object3D, eyes: THREE.Camera[], sun?: THREE.DirectionalLight) {
    const m = this.#m;
    while (this.#views.length < eyes.length) this.#views.push(new THREE.Frustum());
    this.#views.length = eyes.length;
    eyes.forEach((eye, i) => this.#views[i]!.setFromProjectionMatrix(m.multiplyMatrices(eye.projectionMatrix, eye.matrixWorldInverse).multiply(group.matrixWorld)));
    this.#sun = !!sun;
    if (sun) this.#rays.setFromProjectionMatrix(m.multiplyMatrices(sun.shadow.camera.projectionMatrix, sun.shadow.camera.matrixWorldInverse).multiply(group.matrixWorld));
    this.from.setFromMatrixPosition(eyes[0]!.matrixWorld).applyMatrix4(m.copy(group.matrixWorld).invert());
  }
  /** Whether an eye sees anything of a ball. */
  readonly seen = (at: THREE.Vector3, round: number): boolean => {
    for (const v of this.#views) if (inside(v, at, round)) return true;
    return false;
  };
  /** Whether the sun throws its shadow where one can be seen. */
  readonly lit = (at: THREE.Vector3, round: number): boolean => this.#sun && inside(this.#rays, at, round);
}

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
