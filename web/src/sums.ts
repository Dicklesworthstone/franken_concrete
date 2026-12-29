/**
 * What the build wrote, so that a disk that keeps something else is found out before anybody is served it. One did: a file
 * of the physics had its right length and somebody else's second half, and every link still led to it.
 *
 * The sums stand beside the folder, as `out.sums`, because everything inside it goes online.
 */
import { existsSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { join, relative } from "node:path";

export type Sums = Map<string, string>;

export const sum = (data: string | Uint8Array) => Bun.hash(data).toString(16).padStart(16, "0");
const beside = (built: string) => `${built.replace(/\/+$/, "")}.sums`;

export const keep = (built: string, sums: Sums) => writeFileSync(beside(built), [...sums].sort().map(([path, s]) => `${s}  ${path}\n`).join(""));

export function kept(built: string): Sums {
  if (!existsSync(beside(built))) throw Error(`${beside(built)} is missing: build again, so that there is something to compare the files with.`);
  return new Map(readFileSync(beside(built), "utf8").trimEnd().split("\n").map((line) => [line.slice(18), line.slice(0, 16)]));
}

const walk = (dir: string): string[] =>
  readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    return statSync(path).isDirectory() ? walk(path) : [path];
  });

/** Every file in a folder and in the folders inside it, by its path from there. */
export const inside = (folder: string) => walk(folder).map((path) => relative(folder, path));

/** What is wrong with the files in `folder`. With `more`, it may hold files that this build didn't write. */
export function unsound(folder: string, sums: Sums, more = false): string[] {
  const there = new Set(inside(folder));
  const wrong = [...sums].flatMap(([path, s]) => (!there.has(path) ? [`${path}: was built and is gone`] : sum(readFileSync(join(folder, path))) !== s ? [`${path}: not what was built`] : []));
  return more ? wrong : [...wrong, ...[...there].filter((path) => !sums.has(path)).map((path) => `${path}: nobody built it`)];
}
