/**
 * `mix change`: what fly ash in place of cement does to the strength of a tested mix, and how many pounds of the two bring
 * the strength back. The mixes from reports have a twin with ash, so its cylinders stand beside what the engine says.
 */
import { testedOf } from "../scenarios/swap";
import { chart, clamp, figure, fmt, pct, reads, trace, type Ask, type Span } from "./lib";

interface State {
  mix: string;
  /** Percent of the cement that becomes ash. */
  ash: number;
  /** Pounds of water more or less than in the tested mix. */
  water: number;
  need: number;
}
interface Pounds {
  all: number;
  cement: number;
  ash: number;
  /** Fewer were never tested, so it may take less. */
  most: boolean;
}
interface Data {
  expected: number;
  range: [low: number, high: number];
  percent: number;
  /** What the rule says that counts a pound of ash as a pound of cement. */
  asCement: number;
  /** For the strength needed, with cement alone and with the ash. */
  alone: Pounds | null;
  both: Pounds | null;
  curve: [ash: number, expected: number, low: number, high: number][];
}

const ashIn = (s: State, ash = s.ash) => Math.round((testedOf(s.mix).cement * ash) / 100);
function args(s: State, ash = s.ash, need: number | null = s.need) {
  const m = testedOf(s.mix);
  const pounds = ashIn(s, ash);
  return [
    ...["mix", "change", "--cement", String(m.cement), "--water", String(m.water), "--psi", String(m.psi)],
    ...(pounds ? ["--new-cement", String(m.cement - pounds), "--new-ash", String(pounds), "--ash-class", "F"] : []),
    ...(s.water || !pounds ? ["--new-water", String(m.water + s.water)] : []),
    ...(need ? ["--need-psi", String(need)] : []),
  ];
}
const pounds = (n: any): Pounds | null => n && { all: Number(n.cementitious_lb), cement: Number(n.cement_lb), ash: Number(n.ash_lb), most: n.is_fewest_tried };
const told = async (ask: Ask, a: string[]) => (await ask(a)).data.told;

/** The curve holds for one mix and its water, whatever the two other sliders say. */
const curves = new Map<string, Promise<Data["curve"]>>();
const SHARES = [11, 15, 20, 25, 30];
function curve(ask: Ask, s: State) {
  const key = `${s.mix} ${s.water}`;
  if (!curves.has(key))
    curves.set(
      key,
      (async () => {
        const points: Data["curve"] = [];
        for (const ash of SHARES) {
          const t = await told(ask, args(s, ash, null));
          points.push([ash, Number(t.expected_psi), ...(t.eight_of_ten_psi.map(Number) as [number, number])]);
        }
        return points;
      })().catch((e) => (curves.delete(key), Promise.reject(e))),
    );
  return curves.get(key)!;
}

const X: Span = [0, 32];
const Y: Span = [2000, 9000];
const lb = (p: Pounds) => `${p.most ? "at most " : ""}${fmt(p.cement)} lb`;

/** The pounds of cement and ash in a yard, for the strength that is needed. */
function yard(s: State, d: Data) {
  const most = Math.max(d.alone?.all ?? 0, d.both?.all ?? 0, testedOf(s.mix).cement);
  const row = (name: string, p: Pounds | null, now = false) =>
    `<li${now ? ' class="now"' : ""}><span>${name}</span>${
      p
        ? `<div><i class="cement" style="width:${pct(p.cement, 0, most)}"><b>${fmt(p.cement)}</b></i>${p.ash ? `<i class="ash" style="width:${pct(p.ash, 0, most)}"><b>${fmt(p.ash)}</b></i>` : ""}</div>`
        : "<div><em>More than was ever tested</em></div>"
    }</li>`;
  const m = testedOf(s.mix);
  return `<div class="yard-of"><p><span>To average ${fmt(s.need)} psi</span><span>lb in a cubic yard</span></p><ol>${row("Cement alone", d.alone)}${row(`With ${s.ash}% ash`, d.both, true)}</ol><p><span>The tested mix</span></p><ol>${row(`${fmt(m.psi)} psi`, { all: m.cement, cement: m.cement, ash: 0, most: false })}</ol></div>`;
}

export default figure<State, Data>({
  state: { mix: "louisiana", ash: 20, water: 0, need: 5000 },
  needs: "mix change",
  async run(ask, s) {
    const t = await told(ask, args(s));
    const alone = await told(ask, args(s, 0));
    return {
      expected: Number(t.expected_psi),
      range: t.eight_of_ten_psi.map(Number) as [number, number],
      percent: Number(t.change_percent),
      asCement: Number(t.aci_table_psi),
      alone: pounds(alone.need.least_for_expected),
      both: pounds(t.need.least_for_expected),
      curve: await curve(ask, s),
    };
  },
  show: { ash: (v) => `${v}%`, water: (v) => (v ? `${fmt(Math.abs(v))} lb ${v < 0 ? "less" : "more"}` : "as tested"), need: (v) => `${fmt(v)} psi` },
  say(s, d) {
    const m = testedOf(s.mix);
    const water = s.water ? `, with ${fmt(Math.abs(s.water))} lb ${s.water < 0 ? "less" : "more"} water,` : "";
    const straight = `Swapped pound for pound${water} this mix should come out near ${fmt(d.expected)} psi, where the tested one had ${fmt(m.psi)}.`;
    if (!d.both) return `<b>${fmt(s.need)} psi is out of reach with ${s.ash}% ash and this much water.</b> It would take more cement and ash than any mix behind the rule had. Take out some water. ${straight}`;
    if (d.both.most) return `<b>With ${s.ash}% fly ash, ${fmt(d.both.cement)} lb of cement are enough for ${fmt(s.need)} psi.</b> It may take even less, but no leaner mix with ash was tested. ${straight}`;
    if (!d.alone) return `<b>With ${s.ash}% fly ash, ${fmt(d.both.cement)} lb of cement reach ${fmt(s.need)} psi.</b> ${straight}`;
    return `<b>With ${s.ash}% fly ash, ${fmt(d.both.cement)} lb of cement do the work of ${fmt(d.alone.cement)}.</b> A yard takes ${fmt(d.both.ash)} lb of ash with them to average ${fmt(s.need)} psi. ${straight}`;
  },
  view(s, d) {
    const m = testedOf(s.mix);
    const line = (i: 1 | 2 | 3) => d.curve.map((p): [number, number] => [p[0], clamp(p[i], ...Y)]);
    const dot = (cls: string, x: number, psi: number, text = "") => `<b class="${cls}" style="left:${pct(x, ...X)};top:${pct(clamp(psi, ...Y), Y[1], Y[0])}">${text && `<span>${text}</span>`}</b>`;
    const broken = s.water ? undefined : m.broken;
    const saved = d.alone && d.both && !d.both.most ? d.alone.cement - d.both.cement : 0;
    return `<div class="swap">${chart({
      cls: "ashes",
      x: X,
      y: Y,
      xs: [[0, "0"], [10, "10%"], [20, "20%"], [30, "30%"]],
      ys: [[3000, "3,000"], [5000, "5,000"], [7000, "7,000"], [9000, "9,000"]],
      yl: "psi at 28 days",
      xl: "of the cement swapped for fly ash",
      drag: { x: "ash", y: "need" },
      marks: `<path class="room" d="${trace(line(3), X, Y)}${trace(line(2).reverse(), X, Y).replace("M", "L")}z"/><path class="is" d="${trace(line(1), X, Y)}"/><path class="need" d="M0 ${1000 - ((s.need - Y[0]) / (Y[1] - Y[0])) * 1000}H1000"/>`,
      over: `${dot("tested", 0, m.psi)}${broken ? dot("broken", broken.ash, broken.psi) : ""}${dot("told", s.ash, d.expected, fmt(d.expected))}`,
    })}${yard(s, d)}</div><ul class="key swap-key" aria-hidden="true"><li><i class="tested"></i>The tested mix</li><li><i class="is"></i>Expected with ash</li><li><i class="room"></i>Eight mixes in ten</li>${broken ? `<li><i class="broken"></i>Broken in the laboratory with ${broken.ash}% ash</li>` : ""}<li><i class="need"></i>What your tests must average</li><li><i class="cement"></i>Cement</li><li><i class="ash"></i>Fly ash</li></ul>${reads([
      ["Swapped pound for pound", `${fmt(d.expected)} psi`, `${d.percent < 0 ? `${fmt(-d.percent)}% less` : `${fmt(d.percent)}% more`} than the tested mix`],
      ["Eight mixes in ten", `${fmt(d.range[0])} to ${fmt(d.range[1])}`, "psi; a trial batch settles it"],
      saved > 0
        ? ["Cement saved", `${fmt(saved)} lb a yard`, `${fmt((100 * saved) / d.alone!.cement)}% less for the same ${fmt(s.need)} psi`, "go"]
        : ["Cement in the yard", d.both ? lb(d.both) : "not told", `for ${fmt(s.need)} psi`],
      ["If ash counted as cement", `${fmt(d.asCement)} psi`, "what ACI’s table by water ratio says"],
    ])}`;
  },
  shot: (s) => ({ args: args(s) }),
});
