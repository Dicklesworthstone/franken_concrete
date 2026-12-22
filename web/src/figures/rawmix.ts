/** `rawmix solve`: the cheapest blend whose chemistry works on every assay, or a proof that there isn't one. */
import base from "../../../fixtures/rawmix/finite.json";
import { along, chart, code, exact, figure, fmt, num, pct, reads, trace, usd, type Reply, type Span } from "./lib";

interface State {
  lime: number;
  corr: number;
  low: number;
}
const input = (s: State) => {
  const d = structuredClone(base) as any;
  d.lots[0].usd_per_dry_t = String(s.lime);
  d.lots[1].usd_per_dry_t = String(s.corr);
  d.windows.lsf.low = String(s.low);
  return d;
};
const X: Span = [0, 100];
const Y: Span = [60, 140];
/** Lime saturation of a blend on one assay, by the convention the fixture names, on the blended oxides. */
export function saturation(member: number, lime: number) {
  const [a, b] = (base as any).members[member].assays;
  const mix = (oxide: string) => (Number(a[oxide]) * lime + Number(b[oxide]) * (100 - lime)) / 100;
  return (100 * mix("cao")) / (2.8 * mix("sio2") + 1.18 * mix("al2o3") + 0.65 * mix("fe2o3"));
}
const steps = Array.from({ length: 201 }, (_, i) => i / 2);
const tonnes = (r: Reply, lot: string) => num(r.data.draws.find((x: any) => x.lot === lot)?.dry_tonnes ?? { numerator: "0", denominator: "1" });

export default figure<State, Reply>({
  state: { lime: 10, corr: 14, low: 80 },
  run: (ask, s) => ask(["rawmix", "solve", "--input", "rawmix.json"], { "rawmix.json": input(s) }),
  show: { lime: (v) => `$${v} a tonne`, corr: (v) => `$${v} a tonne`, low: (v) => `at least ${v}` },
  say(_, r) {
    if (r.refusal) return "<b>No blend can do it.</b> The engine proves that from the assays instead of returning a near miss.";
    return `<b>${usd(num(r.data.minimum_cost_usd), 2)} for 100 tonnes,</b> and no cheaper blend passes both assays.`;
  },
  view(s, r) {
    const lime = r.refusal ? null : tonnes(r, "limestone");
    // The blends where both assays sit inside the window at once: the only ones worth pricing.
    const good = steps.filter((x) => [0, 1].every((m) => saturation(m, x) >= s.low && saturation(m, x) <= 100));
    const [from, to] = [along(good[0] ?? 0, X), along(good.at(-1) ?? 0, X)];
    const seen: { name: string; v: number }[] = r.refusal ? [] : r.data.members.map((m: any) => ({ name: m.member, v: num(m.moduli.lsf.value) }));
    const top = 1000 - along(100, Y);
    const floor = 1000 - along(s.low, Y);
    const y = (v: number) => pct(v, Y[1], Y[0]);
    const mix =
      lime == null
        ? `<div class="blend none"><p>No tonnage puts both lines inside the band.</p></div>`
        : `<div class="blend"><div class="pile"><i class="b" style="flex:${(100 - lime).toFixed(3)}"></i><i class="a" style="flex:${lime.toFixed(3)}"></i></div><ul><li class="b"><b>${fmt(100 - lime, 1)} t</b>corrective</li><li class="a"><b>${fmt(lime, 1)} t</b>limestone</li>${seen.map((m, i) => `<li class="m${i}"><b>${fmt(m.v, 1)}</b>on assay ${m.name}</li>`).join("")}</ul></div>`;
    return `<div class="rawmix" aria-hidden="true">${chart({
      x: X,
      y: Y,
      xs: [0, 25, 50, 75, 100].map((v) => [v, `${v} t`]),
      ys: [60, 80, 100, 120, 140].map((v) => [v, `${v}`]),
      cls: "assays",
      yl: "lime saturation of the blend",
      xl: "limestone in 100 tonnes of raw mix",
      drag: { y: "low" },
      marks: `<rect class="band" x="0" y="${top}" width="1000" height="${floor - top}"/>${good.length ? `<rect class="good" x="${from}" y="0" width="${Math.max(4, to - from)}" height="1000"/>` : ""}${[0, 1]
        .map((m) => `<path class="assay m${m}" d="${trace([[0, saturation(m, 0)], [100, saturation(m, 100)]], X, Y)}"/>`)
        .join("")}${lime == null ? "" : `<path class="pick" d="M${along(lime, X)} 0V1000"/>`}`,
      over: `<b class="name m0" style="top:${y(saturation(0, 100))}">assay A</b><b class="name m1" style="top:${y(saturation(1, 100))}">assay B</b><b class="win" style="top:${y(100)}">window, ${s.low} to 100</b>${seen.map((m, i) => `<i class="dot m${i}" style="left:${pct(lime!, ...X)};top:${y(m.v)}"></i>`).join("")}`,
    })}${mix}</div>${
      r.refusal
        ? `<p class="because">${code(r.refusal.code)} Assay A needs more limestone than assay B can take. Lower the floor and a blend appears.</p>`
        : reads([
            ["Cost", `$${exact(r.data.minimum_cost_usd)}`, "for 100 dry tonnes"],
            ["Proven floor", `$${exact(r.data.certificate.dual_lower_bound_usd)}`, "no blend can cost less"],
            ["Gap", `$${exact(r.data.certificate.gap_usd)}`, "checked in exact fractions", "go"],
          ])
    }`;
  },
  shot: (s) => ({ args: ["rawmix", "solve", "--input", "rawmix.json"], files: { "rawmix.json": input(s) } }),
});
