import { expect, test } from "bun:test";
import { free } from "./opening";

/** The headline, the words below it and the console, as they stood in windows of these sizes: left, right, top and bottom. */
const SEEN = [
  { width: 1920, height: 937, covers: [[288, 992, 157, 408], [288, 864, 426, 518], [288, 1632, 668, 852]] },
  { width: 2560, height: 1300, covers: [[384, 1323, 211, 559], [384, 1152, 583, 706], [384, 2176, 943, 1187]] },
  { width: 3440, height: 1300, covers: [[779, 1765, 219, 567], [779, 1586, 592, 721], [779, 2661, 926, 1181]] },
] as const;

for (const { width, height, covers } of SEEN) {
  test(`at ${width} × ${height} the scene moves right for the headline and up for the console, as its picture does`, () => {
    const [x, y] = free({ width, height, dots: 1, covers: [{ left: 0, right: width, top: 0, bottom: 68, side: "above" }, ...covers.map(([left, right, top, bottom], i) => ({ left, right, top, bottom, side: i === 2 ? "below" : "" }))] });
    expect(x).toBeCloseTo(Math.min(0.23, covers[0][1] / width / 2), 4);
    expect(y).toBeCloseTo(-Math.min(0.14, (height - covers[2][2] - 64) / height / 2), 4);
    expect(y).toBeLessThan(-0.08);
  });
}
