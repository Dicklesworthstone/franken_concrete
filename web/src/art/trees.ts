/**
 * Paints the bark and leaves of every species the site plants, and keeps them as pictures in `media/trees`. Run
 * `bun run trees` after changing how a tree is painted; the build refuses pictures that an older painting made.
 * Needs `cwebp`.
 */
import { mkdirSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { painting, sheetOf } from "../models/foliage";
import { atOnce } from "../models/slowly";
import { SPECIES, type Species } from "../models/species";
import { made, STAMP } from "./tree-stamp";

const folder = resolve(import.meta.dir, "../../media/trees");
const only = process.argv.slice(2) as Species[];
mkdirSync(folder, { recursive: true });
const all = Object.keys(SPECIES) as Species[];
if (!only.length) {
  // Four at a time, each a few species.
  const lanes = Array.from({ length: 4 }, (_, k) => all.filter((_, i) => i % 4 === k));
  const codes = await Promise.all(lanes.map((some) => Bun.spawn(["bun", import.meta.path, ...some], { stdout: "inherit", stderr: "inherit" }).exited));
  if (codes.some(Boolean)) process.exit(1);
  for (const f of readdirSync(folder)) if (f.endsWith(".webp") && !all.some((s) => f.startsWith(`${s}-`))) rmSync(join(folder, f));
  writeFileSync(join(folder, STAMP), made());
}
for (const species of only)
  for (const fine of [false, true]) {
    const { data, width, height } = sheetOf(atOnce(painting(species, fine)));
    const rgb = new Uint8Array(width * height * 3);
    for (let i = 0, k = 0; i < data.length; i += 4) for (let c = 0; c < 3; c++) rgb[k++] = data[i + c]!;
    const ppm = Buffer.concat([Buffer.from(`P6\n${width} ${height}\n255\n`), rgb]);
    const file = join(folder, `${species}-${fine ? "fine" : "small"}.webp`);
    const run = Bun.spawnSync(["cwebp", "-quiet", "-q", fine ? "74" : "80", "-m", "6", "-sharp_yuv", "-o", file, "--", "-"], { stdin: ppm, stderr: "inherit" });
    if (run.exitCode) throw Error(`cwebp stopped with ${run.exitCode}`);
    console.log(`${species} ${fine ? "fine " : "small"} ${width}x${height} ${(Bun.file(file).size / 1000).toFixed(0)} kB`);
  }
