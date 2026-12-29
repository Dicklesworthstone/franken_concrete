import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { inside, sum, unsound } from "./sums";

test("a folder's files are found in its folders too, and a changed, lost or foreign one is named", () => {
  const at = mkdtempSync(join(tmpdir(), "fconc-sums-"));
  try {
    mkdirSync(join(at, "a/near.1f"), { recursive: true });
    writeFileSync(join(at, "a/home.js"), "home");
    writeFileSync(join(at, "a/near.1f/3-5.webp"), "tile");
    // The publisher asks the site for each of these by name, and nothing answers for a folder.
    expect(inside(join(at, "a")).sort()).toEqual(["home.js", "near.1f/3-5.webp"]);

    const sums = new Map([["a/home.js", sum("home")], ["a/near.1f/3-5.webp", sum("tile")]]);
    expect(unsound(at, sums)).toEqual([]);
    writeFileSync(join(at, "a/near.1f/3-5.webp"), "tilt");
    writeFileSync(join(at, "a/stray.js"), "stray");
    rmSync(join(at, "a/home.js"));
    expect(unsound(at, sums).sort()).toEqual(["a/home.js: was built and is gone", "a/near.1f/3-5.webp: not what was built", "a/stray.js: nobody built it"]);
    expect(unsound(at, sums, true)).toHaveLength(2);
  } finally {
    rmSync(at, { recursive: true, force: true });
  }
});
