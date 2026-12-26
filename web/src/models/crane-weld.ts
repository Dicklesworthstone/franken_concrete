/**
 * Merges the painted and bare-metal parts of one moving piece into a single mesh, so that the crane and its building
 * draw in few calls. Colour, metalness, roughness and gloss go into the points; the kit's dirt still lies over them.
 */
import * as THREE from "three";
import { mergeGeometries } from "three/addons/utils/BufferGeometryUtils.js";
import { SITE, bakingFree, grime, type Wear } from "./kit";
import { bound } from "./bound";
import { atOnce } from "./slowly";
import { still } from "./still";

const coats = new Map<string, THREE.MeshPhysicalMaterial>();
/**
 * Light that comes back up off the ground or the floor below, for faces that look down. The sky image has only dark earth
 * under its horizon, so without this the underside of a deck is black. `share` is how much of the floor is lit.
 */
export const bounce = (share: string) => `#include <lights_fragment_maps>
#if defined(USE_ENVMAP) && defined(STANDARD) && defined(ENVMAP_TYPE_CUBE_UV)
{
  vec3 up = (viewMatrix * vec4(0.0, 1.0, 0.0, 0.0)).xyz;
  iblIrradiance += max(0.0, -dot(geometryNormal, up)) * (${share}) * vec3(0.44, 0.40, 0.34) * getIBLIrradiance(up);
}
#endif`;

/** Weathered enamel that reads its finish from each point. `mud` and `dust` are the colours of what lies on it. */
export function enamel(mud: string = SITE.mud, dust: string = SITE.dust): THREE.MeshPhysicalMaterial {
  const key = mud + dust;
  const made = coats.get(key);
  if (made) return made;
  const coat = grime(new THREE.MeshPhysicalMaterial({ name: "enamel", vertexColors: true, metalness: 1, roughness: 1, clearcoat: 1, clearcoatRoughness: 0.32 }), { mud, dust, scale: 0.24, variation: 0.9 });
  const dirt = coat.onBeforeCompile;
  coat.onBeforeCompile = (s, r) => {
    dirt.call(coat, s, r);
    s.vertexShader = s.vertexShader
      .replace("#include <common>", "#include <common>\nattribute vec3 finish;\nvarying vec3 vFinish;")
      .replace("#include <begin_vertex>", "#include <begin_vertex>\nvFinish = finish;");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", "#include <common>\nvarying vec3 vFinish;")
      .replace("#include <roughnessmap_fragment>", "#include <roughnessmap_fragment>\nroughnessFactor = vFinish.y;")
      .replace("#include <metalnessmap_fragment>", "#include <metalnessmap_fragment>\nmetalnessFactor = vFinish.x;")
      .replace("#include <lights_physical_fragment>", "#include <lights_physical_fragment>\nmaterial.clearcoat *= vFinish.z;")
      .replace("#include <lights_fragment_maps>", bounce("0.5"));
  };
  coat.customProgramCacheKey = () => "crane-enamel";
  coats.set(key, coat);
  return coat;
}

export interface Weld extends Wear {
  mudColour?: string;
  dustColour?: string;
}
/** Merges and frees a tree of parts. Glass, lenses and anything with a picture on it stay meshes of their own. */
export const weld = (root: THREE.Object3D, wear?: Weld): THREE.Group => atOnce(welding(root, wear));
/** The same in short steps. */
export function* welding(root: THREE.Object3D, wear: Weld = {}): Generator<void, THREE.Group> {
  const out = yield* bakingFree(root, { mudTop: -90, mudBottom: -91, mud: 0, dust: 0.4, ...wear });
  const plain: THREE.BufferGeometry[] = [];
  for (const o of [...out.children] as THREE.Mesh[]) {
    const m = o.material as THREE.MeshPhysicalMaterial;
    if (m.map || m.normalMap || m.alphaMap || m.transparent || m.emissive.getHex() || m.vertexColors || m.side !== THREE.FrontSide || m.envMapIntensity > 2) continue;
    yield;
    const g = o.geometry;
    const n = g.getAttribute("position").count;
    const amount = (m.userData.grime as { gAmt: { value: THREE.Vector4 } } | undefined)?.gAmt.value;
    const w = g.getAttribute("wear") as THREE.BufferAttribute;
    const [c, f] = [new Float32Array(n * 3), new Float32Array(n * 3)];
    const { r, g: green, b } = m.color;
    for (let i = 0; i < n; i++) {
      [c[i * 3], c[i * 3 + 1], c[i * 3 + 2]] = [r, green, b];
      [f[i * 3], f[i * 3 + 1], f[i * 3 + 2]] = [m.metalness, m.roughness, m.clearcoat ?? 0];
      w.setXYZ(i, w.getX(i) * (amount?.x ?? 0.3), w.getY(i) * (amount?.y ?? 0.4), w.getZ(i));
    }
    g.setAttribute("color", new THREE.BufferAttribute(c, 3));
    g.setAttribute("finish", new THREE.BufferAttribute(f, 3));
    g.deleteAttribute("uv");
    if (!(g.index!.array instanceof Uint32Array)) g.setIndex(new THREE.BufferAttribute(new Uint32Array(g.index!.array), 1));
    plain.push(g);
    o.removeFromParent();
  }
  yield;
  if (plain.length) {
    const all = mergeGeometries(plain);
    bound(all);
    const mesh = new THREE.Mesh(still(all), enamel(wear.mudColour, wear.dustColour));
    for (const g of plain) g.dispose();
    mesh.castShadow = mesh.receiveShadow = true;
    out.add(mesh);
  }
  return out;
}

/** Turns the pieces of a welded or baked part into `n` copies. */
export function repeat(part: THREE.Group, places: THREE.Matrix4[], parent: THREE.Object3D): THREE.InstancedMesh[] {
  return ([...part.children] as THREE.Mesh[]).map((o) => {
    const m = new THREE.InstancedMesh(o.geometry, o.material, places.length);
    places.forEach((p, i) => m.setMatrixAt(i, p));
    m.castShadow = o.castShadow;
    m.receiveShadow = true;
    m.computeBoundingSphere();
    parent.add(m);
    return m;
  });
}
