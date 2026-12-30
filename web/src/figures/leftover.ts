/**
 * `recon margin`: what three loads leave over once concrete and truck are paid. Each is an area, as wide as its yards or
 * its truck's hours and as tall as what each of them left, so the areas compare the money both ways.
 */
import { args, FAR, files, FULL, type Load, SMALL, type State } from "../scenarios/leftover";
import { figure, fmt, usd } from "./lib";

export interface Data {
  loads: Load[];
}
const NAMES: Record<string, string> = { [FULL]: "Full load", [FAR]: "Far load", [SMALL]: "Small load" };
const time = (minutes: number) => `${Math.floor(minutes / 60)} h ${String(Math.round(minutes % 60)).padStart(2, "0")} min`;
const size = (l: Load) => `${fmt(l.yards, l.yards % 1 ? 1 : 0)} yd³`;
const most = (loads: Load[], by: "hour" | "yard") => loads.reduce((a, b) => (b[by] > a[by] ? b : a));
const least = (loads: Load[], by: "hour" | "yard") => loads.reduce((a, b) => (b[by] < a[by] ? b : a));
/** The table's lines. The last two are what the fields beside it can show. */
const LINES: [name: string, value: (l: Load) => number, by?: "hour" | "yard"][] = [
  ["On the bill", (l) => l.billed],
  ["Concrete", (l) => -l.materials],
  ["Truck and driver", (l) => -l.truck],
  ["Left over", (l) => l.left],
  ["For a cubic yard", (l) => l.yard, "yard"],
  ["For an hour of the truck", (l) => l.hour, "hour"],
];

export default figure<State, Data>({
  state: { by: "yard", short: 25, stays: 75 },
  needs: "recon margin",
  show: { short: (v) => (v ? `$${v}` : "nothing"), stays: (v) => `${v} minutes` },
  async run(ask, s) {
    const { orders } = (await ask(args, files(s))).data;
    return {
      loads: [FULL, FAR, SMALL].map((id) => {
        const o = orders.find((o: { order_id: string }) => o.order_id === id);
        return {
          id,
          yards: Number(o.delivered_yd3),
          billed: Number(o.charged_usd),
          materials: Number(o.other_usd),
          truck: Number(o.truck_usd),
          left: Number(o.left_usd),
          minutes: Number(o.truck_min),
          hour: Number(o.left_usd_per_truck_hour),
          yard: Number(o.left_usd_per_yd3),
        };
      }),
    };
  },
  say(_, { loads }) {
    const [full, far, small] = loads as [Load, Load, Load];
    const low = least(loads, "hour") === small;
    if (low && most(loads, "yard") === small) return `<b>The small load is the best by the yard and the worst by the hour.</b> It leaves ${usd(small.yard)} a yard, and ${usd(small.hour)} for an hour of its truck. The full load leaves ${usd(full.hour)} an hour, and on a busy day a plant runs out of trucks first.`;
    if (low) return `<b>The small load leaves the least for an hour of its truck.</b> That is ${usd(small.hour)}, against ${usd(far.hour)} for the far load and ${usd(full.hour)} for the full one.`;
    return `<b>The small load earns its truck now.</b> It leaves ${usd(small.hour)} for an hour of it, and the far load ${usd(far.hour)} with ${fmt(far.yards)} yards in the drum.`;
  },
  view(s, { loads }) {
    const wide = (l: Load) => (s.by === "hour" ? l.minutes : l.yards);
    const [all, high] = [loads.reduce((sum, l) => sum + wide(l), 0), most(loads, s.by)[s.by]];
    const best = most(loads, s.by);
    const fields = loads.map((l) => {
      const place = `--w:${((wide(l) / all) * 100).toFixed(2)}%;--h:${Math.max(0, l[s.by] / high).toFixed(4)}`;
      return `<li class="${l === best ? "best" : ""}" style="${place}"><p><b>${usd(l[s.by])}</b><i>${usd(l.left)} left</i></p><span><strong>${NAMES[l.id]}</strong>${s.by === "hour" ? time(l.minutes) : size(l)}</span></li>`;
    });
    const rows = LINES.map(([name, value, by]) => {
      const cells = loads.map((l) => `<td>${usd(value(l))}</td>`).join("");
      return `<tr class="${by === s.by ? "now" : ""}"><th scope="row">${name}</th>${cells}</tr>`;
    });
    const heads = loads.map((l) => `<th scope="col">${NAMES[l.id]}</th>`);
    return `<div class="leftover"><div><p class="micro">Left over for ${s.by === "hour" ? "each hour of the truck" : "each cubic yard"}</p>
<ol class="fields" aria-hidden="true">${fields.join("")}</ol></div>
<table><thead><tr><td></td>${heads.join("")}</tr></thead><tbody>${rows.join("")}</tbody></table></div>`;
  },
  shot: (s) => ({ args, files: files(s) }),
});
