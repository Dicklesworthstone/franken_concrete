import { expect, test } from "bun:test";
import { back, numbers } from "./client/labs/fleet-net";

type Hall = { ring: [x: number, y: number][]; tall: number; boxes: { x: number; y: number; w: number; d: number; high: number }[] };

/** The flat roofs of a plant's record, with what was measured on each, m. */
async function halls(plant: number): Promise<Hall[]> {
  const { buildings } = (await Bun.file(`${import.meta.dir}/../data/round-${plant}.json`).json()) as { buildings: string };
  const list = [...numbers(buildings)];
  const out: Hall[] = [];
  let [i, x, y, all, used] = [0, 0, 0, 0, 0];
  const spot = (): [number, number] => [(x += back(list[i++]!)) / 4, (y += back(list[i++]!)) / 4];
  while (i < list.length) {
    // Its form, and sixteen times what it is used for.
    const mark = list[i++]!;
    const kind = mark % 16;
    expect(kind).toBeLessThan(9);
    expect(mark).toBeLessThan(kind === 8 ? 9 : 64);
    if (kind !== 8) all++;
    if (mark >= 16) used++;
    if (kind === 0) {
      const many = list[i++]!;
      const tall = list[i++]! / 10;
      out.push({ ring: Array.from({ length: many }, spot), tall, boxes: [] });
    } else {
      const at = spot();
      const rest = list.slice(i, (i += kind === 8 ? 4 : 5));
      if (kind === 8) out.at(-1)!.boxes.push({ x: at[0], y: at[1], w: rest[0]! / 4, d: rest[1]! / 4, high: rest[3]! / 10 });
    }
  }
  expect(i).toBe(list.length);
  // FEMA says of most of them what they are for.
  expect(used / all, `plant ${plant}`).toBeGreaterThan(0.6);
  return out;
}

const inside = (ring: Hall["ring"], x: number, y: number) =>
  ring.reduce((hit, [bx, by], i) => {
    const [ax, ay] = ring.at(i - 1)!;
    return ay > y !== by > y && x < ((bx - ax) * (y - ay)) / (by - ay) + ax ? !hit : hit;
  }, false);

test("every box that the survey measured on a roof stands on the roof before it in the record", async () => {
  let [boxes, levels] = [0, 0];
  for (let plant = 0; plant < 7; plant++)
    for (const { ring, tall, boxes: on } of await halls(plant)) {
      if (on.length) levels++;
      for (const b of on) {
        boxes++;
        expect(inside(ring, b.x, b.y), `plant ${plant}: a box at ${b.x}, ${b.y}`).toBe(true);
        expect(b.high).toBeGreaterThan(0.3);
        expect(b.high).toBeLessThanOrEqual(5);
        expect(Math.max(b.w, b.d)).toBeLessThanOrEqual(15);
        // Nothing on a roof is higher than the building under it.
        expect(b.high, `plant ${plant}: a box at ${b.x}, ${b.y}`).toBeLessThan(tall + 1);
      }
    }
  expect(boxes).toBeGreaterThan(900);
  expect(levels).toBeGreaterThan(100);
});
