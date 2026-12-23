/** Tells whether the painted trees in `media/trees` are what the code would paint today. */
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

export const STAMP = "made-from.txt";
/** A fingerprint of everything that decides how a tree is painted. */
export const made = () => {
  const h = createHash("sha256");
  for (const f of ["foliage.ts", "species.ts", "maths.ts"]) h.update(readFileSync(resolve(import.meta.dir, "../models", f)));
  return h.digest("hex").slice(0, 16);
};
