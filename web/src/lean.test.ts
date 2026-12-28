/**
 * What the page's own thread loads. The scenes are drawn by a worker that has Three.js already. The kiln's figure once
 * took one number from a file that builds vectors, and every reader of that chapter fetched the library a second time.
 */
import { expect, test } from "bun:test";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";

/** The files and packages a file imports as it loads. Types leave nothing behind in a script. */
const imports = (file: string) =>
  [...readFileSync(file, "utf8").matchAll(/^(?:import|export)\s+(?!type\b)([^;"]*?)\s*(?:from\s*)?"([^"]+)";/gm)].flatMap(([, names, from]) => {
    const listed = /^\{([^}]*)\}$/.exec(names!.trim())?.[1];
    return listed?.split(",").every((n) => !n.trim() || n.trim().startsWith("type ")) ? [] : [from!];
  });

/** The way from a file to Three.js, if there is one. */
function toThree(file: string, seen = new Set<string>()): string[] | undefined {
  if (seen.has(file)) return;
  seen.add(file);
  for (const from of imports(file)) {
    if (from === "three" || from.startsWith("three/")) return [file, from];
    const next = from.startsWith(".") ? [join(dirname(file), `${from}.ts`), join(dirname(file), from)].find(existsSync) : undefined;
    const rest = next?.endsWith(".ts") ? toThree(next, seen) : undefined;
    if (rest) return [file, ...rest];
  }
}

test("no figure and no machine's panel loads the 3D library", () => {
  const files = ["figures", "machines"].flatMap((f) => readdirSync(join(import.meta.dir, f)).map((n) => join(import.meta.dir, f, n)));
  expect(files.length).toBeGreaterThan(30);
  for (const file of files) expect(toThree(file)?.map((f) => relative(import.meta.dir, f)) ?? [], relative(import.meta.dir, file)).toEqual([]);
  // The way is found where there is one.
  expect(toThree(join(import.meta.dir, "client/labs/kiln.ts"))?.at(-1)).toBe("three");
});
