/** Turns the pictures that `src/art/trees.ts` painted ahead back into bark and leaves. */
import { fromSheet, type Painted } from "../models/foliage";
import { paper } from "../models/paper";
import { slowly } from "../models/slowly";
import type { Species } from "../models/species";

/** Where each species' pictures are, by name and size. */
declare const TREES: Record<string, string>;

export async function unpack(species: Species, fine: boolean): Promise<Painted> {
  const answer = await fetch(TREES[`${species}-${fine ? "fine" : "small"}`]!);
  if (!answer.ok) throw Error(`${species}: ${answer.status}`);
  const picture = await createImageBitmap(await answer.blob());
  const { width, height } = picture;
  const g = paper(width, height).getContext("2d", { willReadFrequently: true })!;
  g.drawImage(picture, 0, 0);
  picture.close();
  return slowly(fromSheet(species, g.getImageData(0, 0, width, height).data, width, height));
}
