/** Rides along with mixers through San Antonio's traffic, and looks at everybody on the road. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { BACK, type Car, LEG, PLACES, streetsOf, traffic } from "./fleet-cars";
import { daily, FAST } from "./fleet-flow";
import { gateway, meets, shortest, unpack, way } from "./fleet-net";
import { gatesOf, onwards, parked, rail, ridden } from "./fleet-rail";
import { YARDS } from "./fleet-yards";

const read = (path: string) => JSON.parse(readFileSync(join(import.meta.dir, "../../../data", path), "utf8"));
const finish = <T>(steps: Generator<void, T>): T => {
  let step = steps.next();
  while (!step.done) step = steps.next();
  return step.value;
};
const [town, counts] = [read("san-antonio.json"), read("traffic.json")];
const net = finish(unpack(town));
const joints = meets(net);
const streets = finish(streetsOf(net, joints, counts));
const STEP = 1 / 20;

/** Rides along for a while, and hands over everybody at each step. `back` is the way home, and `quick` how much faster the engine has it there than the streets would. */
function ride(plant: number, home: number, hour: number, back: boolean, quick: number, seconds: number, see: (cars: readonly Car[], m: { x: number; y: number; dx: number; dy: number; v: number; apart: boolean }, second: number, reach: number) => void) {
  const [, , x, y] = town.plants[plant];
  const { starts } = gateway(net, YARDS[plant]!.out.map(([a, b]) => [x + a, y + b] as const));
  const w = way(net, finish(shortest(net, joints, starts, streets.flow, back)), starts, town.homes[home]);
  const r = rail(w, gatesOf(net, joints, [town.homes[home]])[0]!, back);
  const time = r.took / quick;
  const made = traffic(streets, 400, 90);
  const o = parked();
  const m = { x: 0, y: 0, dx: 0, dy: 1, v: 0, apart: false, way: new Float32Array(PLACES * 2) };
  for (let s = 0; s < seconds; s += STEP) {
    ridden(r, s / time, o);
    // What the cars are told is what it does.
    if (s) expect(Math.abs(Math.hypot(o.x - m.x, o.y - m.y) / STEP - o.v * quick)).toBeLessThan(1.5);
    Object.assign(m, { v: o.v * quick, x: o.x, y: o.y, dx: o.dx, dy: o.dy, apart: o.kind % 2 === 0 });
    onwards(r, o.gone, LEG, BACK, m.way);
    made.step(STEP, hour * 3600 + s, m.x, m.y, [m]);
    see(made.cars, m, s, made.reach);
  }
}
/** Whether two boxes touch, given half their lengths and half their widths, m. */
const touch = (a: { x: number; y: number; dx: number; dy: number }, b: { x: number; y: number; dx: number; dy: number }, long: [number, number], wide: [number, number]) => {
  const [rx, ry] = [b.x - a.x, b.y - a.y];
  const turn = Math.abs(b.dx * a.dy - b.dy * a.dx);
  return Math.abs(rx * a.dx + ry * a.dy) < long[0] + long[1] * (1 - turn) + wide[1] * turn && Math.abs(rx * a.dy - ry * a.dx) < wide[0] + wide[1] * (1 - turn) + long[1] * turn;
};

const RIDES = [[5, 120, 17.4, true, 1], [1, 77, 14, false, 1], [3, 260, 12, true, 1.2], [0, 200, 7.5, false, 1], [4, 140, 7, false, 1.5]] as const;
for (const [plant, home, hour, back, quick] of RIDES)
  test(`traffic round a mixer ${back ? "back to" : "out of"} plant ${plant} at ${quick} times the speed: as many as were counted, and nobody in anybody's way`, () => {
    let [steps, met, hit, pairs, looks, sum, want, tight] = [0, 0, 0, 0, 0, 0, 0, 0];
    const known = new Set<Car>();
    ride(plant, home, hour, back, quick, 200, (cars, m, s, reach) => {
      steps++;
      sum += cars.length;
      for (const [i, car] of cars.entries()) {
        const kind = net.kind[car.street]!;
        expect(car.v, "a car's speed").toBeLessThan(FAST[kind]! * 1.6 + 8);
        // Nobody comes out of nowhere.
        if (!known.has(car) && s > 1 && Math.hypot(car.x - m.x, car.y - m.y) < reach - 90) met++;
        known.add(car);
        // Freeways cross over, so there only the same way counts.
        const level = !m.apart && kind % 2 === 1;
        if ((level || car.dx * m.dx + car.dy * m.dy > 0.9) && touch(m, car, [4.5, 2.3], [1.25, 0.9])) hit++;
        // Right ahead of it there is air to the bumper of the next one.
        const [ahead, aside] = [(car.x - m.x) * m.dx + (car.y - m.y) * m.dy, (car.x - m.x) * m.dy - (car.y - m.y) * m.dx];
        if (m.v > 2 && (kind % 2 === 0) === m.apart && car.dx * m.dx + car.dy * m.dy > 0.9 && ahead > 0 && ahead < 10 && Math.abs(aside) < 1.5) tight++;
        for (const b of cars.slice(i + 1)) {
          if (Math.abs(b.x - car.x) > 6 || Math.abs(b.y - car.y) > 6) continue;
          const other = net.kind[b.street]!;
          if (kind % 2 !== other % 2 || (kind % 2 === 0 && b.dx * car.dx + b.dy * car.dy < 0.9)) continue;
          if (touch(car, b, [2.3, 2.3], [0.9, 0.9])) pairs++;
        }
      }
      if (steps % 200 !== 1) return;
      looks++;
      for (const [id, parts] of streets.near(m.x, m.y, reach))
        for (const [from, to] of parts)
          for (let q = from; q < to; q += 10) {
            const c = streets.all[id]!;
            const i = c.street[Math.max(0, c.gone.findIndex((g) => g > q) - 1)]!;
            want += (10 * daily(streets.flow[i]!) * (streets.flow[i]! >> 6 ? 1 : 0.5) * counts.hours[Math.floor(hour)]) / 3600 / FAST[net.kind[i]!]!;
          }
    });
    expect(hit, "times a car was inside the mixer").toBe(0);
    expect(met, "cars out of nowhere").toBe(0);
    expect(tight / steps, "share of the time that a car is less than 3 m ahead of the mixer").toBeLessThan(0.005);
    // Where streets meet two may brush each other for a moment.
    expect(pairs / sum, "share of cars that touch another").toBeLessThan(0.002);
    const [mean, told] = [sum / steps, want / looks];
    expect(Math.abs(mean - told), `${mean.toFixed(1)} cars where the counts say ${told.toFixed(1)}`).toBeLessThan(3 + 0.25 * told);
  }, 60_000);
