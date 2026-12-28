/** Pictures of the ground from the air and from space, which only the scenes that show them ask for. */
import * as THREE from "three";

/** Where the photographs in `media/air` are, by name. */
declare const AIR: Record<string, string>;
/** One of them, with the north in its first row. */
export async function photo(name: string): Promise<THREE.Texture> {
  const answer = await fetch(AIR[name]!);
  if (!answer.ok) throw Error(`${name}: ${answer.status}`);
  const t = new THREE.Texture(await createImageBitmap(await answer.blob()));
  t.flipY = false;
  t.colorSpace = THREE.SRGBColorSpace;
  t.minFilter = THREE.LinearMipmapLinearFilter;
  t.generateMipmaps = true;
  t.anisotropy = 8;
  t.needsUpdate = true;
  return t;
}
/** The country from space, and all that lies round it. */
export const landscape = (light: boolean) => Promise.all([photo(light ? "country-small" : "country"), photo(light ? "country-around-small" : "country-around")]);
