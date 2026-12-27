/** Measures the sculpted heads the way the survey measured its people, and holds them to its means. */
import { expect, test } from "bun:test";
import { safetyGlasses, sculptFace } from "./models/face";

/** Table 8 of the NIOSH head-and-face survey of US respirator users, 2004: means, mm. */
const SURVEY = {
  man: { breadth: 153.0, length: 197.3, cheeks: 143.5, jaw: 120.4, face: 122.7, noseLong: 52.0, tip: 21.1 },
  woman: { breadth: 146.8, length: 187.5, cheeks: 135.1, jaw: 110.1, face: 113.4, noseLong: 48.2, tip: 19.8 },
};
type P = [x: number, y: number, z: number];
/** Height of the nose's root over the middle of the head, as face.ts has it. */
const ROOT = 20;

function measure(woman: boolean) {
  const head = sculptFace({ skin: "#a8714c", ...(woman ? { woman } : {}) }, true)[0]!.getAttribute("position");
  const all: P[] = Array.from({ length: head.count }, (_, i) => [head.getX(i) * 1000, head.getY(i) * 1000, head.getZ(i) * 1000]);
  const between = (a: number, b: number) => all.filter(([, y]) => y >= a && y <= b);
  const wide = (list: P[]) => 2 * Math.max(...list.map(([x]) => Math.abs(x)));
  const middle = all.filter(([x, , z]) => Math.abs(x) < 2.5 && z > 55);
  const chin = Math.min(...middle.map(([, y]) => y));
  const tip = middle.filter(([, y]) => y < 10 && y > -45).reduce((a, b) => (b[2] > a[2] ? b : a));
  // The nose ends where its underside meets the lip: the highest place under the tip that is about as far back as the lip.
  const below = middle.filter(([, y]) => y < tip[1] && y > tip[1] - 18);
  const lip = Math.min(...below.map(([, , z]) => z));
  const under = below.filter(([, , z]) => z < lip + 3).reduce((a, b) => (b[1] > a[1] ? b : a));
  return {
    breadth: wide(between(40, 90)),
    length: Math.max(...between(26, 60).map(([, , z]) => z)) - Math.min(...all.map(([, , z]) => z)),
    // In front of the ears, where no hair is.
    cheeks: wide(between(-14, 0).filter(([, , z]) => z > 12)),
    face: ROOT - chin,
    noseLong: ROOT - under[1],
    tip: tip[2] - under[2],
  };
}

for (const [who, woman] of [["man", false], ["woman", true]] as const)
  test(`a ${who}'s head has the survey's mean sizes`, () => {
    const [got, mean] = [measure(woman), SURVEY[who]];
    // Hair and the roundness of the grid cost a few millimeters. The survey's own spread is 6 to 7 mm for these.
    for (const k of ["breadth", "length", "cheeks", "face", "noseLong"] as const) expect(Math.abs(got[k] - mean[k]), `${k}: ${got[k].toFixed(1)} against ${mean[k]}`).toBeLessThan(5);
    expect(Math.abs(got.tip - mean.tip), `nose: ${got.tip.toFixed(1)} against ${mean.tip}`).toBeLessThan(4);
  });

test("the head is one closed skin that faces out, and the glasses stand off it", () => {
  const head = sculptFace({ skin: "#a8714c" }, true)[0]!;
  const [p, index] = [head.getAttribute("position"), head.index!];
  let volume = 0;
  const edges = new Map<string, number>();
  for (let i = 0; i < index.count; i += 3) {
    const [a, b, c] = [index.getX(i), index.getX(i + 1), index.getX(i + 2)];
    const at = (k: number): P => [p.getX(k), p.getY(k), p.getZ(k)];
    const [A, B, C] = [at(a), at(b), at(c)];
    volume += (A[0] * (B[1] * C[2] - B[2] * C[1]) - A[1] * (B[0] * C[2] - B[2] * C[0]) + A[2] * (B[0] * C[1] - B[1] * C[0])) / 6;
    for (const [m, n] of [[a, b], [b, c], [c, a]] as const) {
      const key = `${Math.min(m, n)} ${Math.max(m, n)}`;
      edges.set(key, (edges.get(key) ?? 0) + (m < n ? 1 : -1));
    }
  }
  // An adult's head holds four to five liters.
  expect(volume * 1000).toBeGreaterThan(3.4);
  expect(volume * 1000).toBeLessThan(5.2);
  expect([...edges.values()].every((n) => n === 0)).toBe(true);

  const lens = safetyGlasses(true).lens.getAttribute("position");
  for (let i = 0; i < lens.count; i++) {
    const [x, y, z] = [lens.getX(i), lens.getY(i), lens.getZ(i)];
    if (Math.abs(x) > 0.05) continue;
    let skin = -1;
    for (let k = 0; k < p.count; k++) if (p.getZ(k) > 0 && Math.hypot(p.getX(k) - x, p.getY(k) - y) < 0.0035) skin = Math.max(skin, p.getZ(k));
    expect(z, `lens at ${(x * 1000).toFixed(0)}, ${(y * 1000).toFixed(0)}`).toBeGreaterThan(skin - 0.0015);
  }
});
