/** `kiln stock`: a thousand ways the next year of a cement plant can go, with a ship of clinker and without it. */
import { args, arrives, back, CEMENT, CLINKER, days, FACTOR, from, input, month, SOLD, spoken, until, type Data, type Plan, type State } from "../scenarios/lasting";
import { along, chart, figure, fmt, pct, reads, trace } from "./lib";

const PLAYS = 1000;
/** The field of plays: filled from the left, column by column. */
const [COLS, ROWS, CELL] = [50, 20, 10];
/** The months in which cement can first run short, from today on, in the groups that the field has. */
const WHEN: [cls: string, text: string, months: string[]][] = [
  ["a", "in June", ["2027-06"]],
  ["b", "in July", ["2027-07"]],
  ["c", "in August", ["2027-08"]],
  ["d", "in the fall", ["2027-09", "2027-10", "2027-11"]],
  ["e", "in winter", ["2027-12", "2028-01", "2028-02"]],
  ["f", "next spring", ["2028-03", "2028-04", "2028-05", "2028-06"]],
];
/** How many plays first run short in each group. The last group lasts. */
export function first(p: Plan): [cls: string, text: string, plays: number][] {
  let before = 0;
  const news = p.ends.map((e) => {
    const [on, plays] = [e.on.slice(0, 7), e.gone - before];
    before = e.gone;
    return { on, plays };
  });
  return [
    ...WHEN.map(([cls, text, months]): [string, string, number] => [cls, text, news.filter((n) => months.includes(n.on)).reduce((sum, n) => sum + n.plays, 0)]),
    ["ok", "never", PLAYS - before],
  ];
}
/** The cells `a` up to `b` of the field as one path of at most three boxes. */
function cells(a: number, b: number) {
  const box = (col: number, row: number, cols: number, rows: number) => (cols > 0 && rows > 0 ? `M${col * CELL} ${row * CELL}h${cols * CELL}v${rows * CELL}h${-cols * CELL}z` : "");
  const [from, to] = [Math.floor(a / ROWS), Math.floor(b / ROWS)];
  if (from === to) return box(from, a % ROWS, 1, b - a);
  const whole = a % ROWS ? from + 1 : from;
  return (a % ROWS ? box(from, a % ROWS, 1, ROWS - (a % ROWS)) : "") + box(whole, 0, to - whole, ROWS) + box(to, 0, 1, b % ROWS);
}
const LINES = [
  `<path class="gap" d="${Array.from({ length: COLS - 1 }, (_, i) => `M${(i + 1) * CELL} 0V${ROWS * CELL}`).join("")}${Array.from({ length: ROWS - 1 }, (_, i) => `M0 ${(i + 1) * CELL}H${COLS * CELL}`).join("")}"/>`,
  `<path class="gap wide" d="${Array.from({ length: 9 }, (_, i) => `M${(i + 1) * 5 * CELL} 0V${ROWS * CELL}`).join("")}"/>`,
].join("");
function field(title: string, p: Plan) {
  let at = 0;
  const groups = first(p);
  const marks = groups.map(([cls, , plays]) => (plays ? `<path class="${cls}" d="${cells(at, (at += plays))}"/>` : "")).join("");
  return `<div class="thousand"><p><b>${title}</b><span>${p.plays ? `short in <em>${fmt(p.plays)}</em> of 1,000` : "never short"}</span></p><svg viewBox="0 0 ${COLS * CELL} ${ROWS * CELL}">${marks}${LINES}</svg></div>`;
}
/** One bar per week in which the ship can come. The slider beside it does the same for the keyboard. */
const byWeek = (weeks: number[], mine: number) =>
  `<div class="byweek"><p class="micro">Plays that run short, by the day it’s unloaded</p><div>${weeks
    .map((plays, w) => `<button type="button" tabindex="-1" data-set='${JSON.stringify({ week: w })}'${w === mine ? ' class="on"' : ""}><i style="height:${pct(plays, 0, PLAYS)}">${w === mine ? `<b>${fmt(plays)}</b>` : ""}</i></button>`)
    .join("")}</div><p><span>${spoken(arrives(0))}</span><span>${spoken(arrives(weeks.length - 1))}</span></p></div>`;
const late = (date: string | null) => (date ? spoken(date) + (date < "2028" ? "" : ", 2028") : "not in this year");

export default figure<State, Data>({
  state: { ship: 30, week: 2, late: "0", who: "plant" },
  needs: "kiln stock",
  run: days,
  show: { ship: (v) => (v ? `${v},000 tons` : "no ship"), week: (v) => spoken(arrives(v)) },
  say(s, { plan, bare, weeks }) {
    const saved = bare.plays - plan.plays;
    if (!s.ship) return `<b>Cement runs short in ${bare.plays === PLAYS ? "all 1,000" : `${fmt(bare.plays)} of 1,000`} plays.</b> ${bare.half ? `Half of the plays are short by ${late(bare.half)}, and the kiln is back on ${spoken(back(s.late))}.` : ""}`;
    const last = until(weeks);
    const turn = last === null ? "" : s.week > last ? ` Unloaded by ${spoken(arrives(last))}, it’s ${fmt(weeks[last]!)}.` : ` Unloaded on ${spoken(arrives(last + 1))}, the same ship leaves it at ${fmt(weeks[last + 1]!)}.`;
    const both = `It runs short in ${fmt(plan.plays)} with the ship and in ${fmt(bare.plays)} without it.${turn}`;
    if (saved < 100 && from(arrives(s.week)) >= from(back(s.late))) return `<b>On ${spoken(arrives(s.week))} the ship comes too late.</b> Cement runs short in ${fmt(plan.plays)} of 1,000 plays with it and in ${fmt(bare.plays)} without it.${turn}`;
    if (saved < 100) return `<b>This ship isn’t enough.</b> Cement still runs short in ${plan.plays === PLAYS ? "all 1,000" : `${fmt(plan.plays)} of 1,000`} plays, by ${fmt(plan.short)} tons on average. Without the ship it’s ${fmt(bare.plays)} plays and ${fmt(bare.short)} tons.`;
    return `<b>The ship keeps cement in stock in ${fmt(saved)} more of 1,000 plays.</b> ${both}`;
  },
  view(s, { plan, bare, weeks }) {
    const [x, y]: [[number, number], [number, number]] = [[0, 364], [0, 130_000]];
    const today = CEMENT + CLINKER / FACTOR;
    const line = (p: Plan, of: "low" | "mid" | "high"): [number, number][] => [[0, today], ...p.ends.map((e): [number, number] => [from(e.on), e[of]])];
    const runs = from(back(s.late));
    const ship = from(arrives(s.week));
    const groups = first(bare);
    const mine = first(plan);
    const key = groups
      .map(([cls, text, plays], i) => ({ cls, text, plays, mine: mine[i]![2] }))
      .filter((g) => g.plays || g.mine)
      .map((g) => `<li><i class="${g.cls}"></i>${g.text}</li>`)
      .join("");
    // The first of each second month, as the axis has them.
    const marks = plan.ends.slice(0, -1).filter((_, i) => i % 2 === 0).map((e): [number, string] => [from(e.on) + 1, month(new Date(Date.parse(e.on) + 86_400_000).toISOString()).slice(0, 3)]);
    return `<div class="lasting" aria-hidden="true"><div><p class="micro">1,000 plays, by the first shortage</p>${s.ship ? field("With the ship", plan) : ""}${field(s.ship ? "Without it" : "With no ship", bare)}<ul class="key">${key}</ul></div>
<div><p class="micro">In stock, thousand tons of cement and clinker</p>${chart({
      x,
      y,
      xs: marks,
      ys: [0, 40, 80, 120].map((v) => [v * 1000, String(v)]),
      marks: `<path class="stands" d="M0 0H${along(runs, x)}V1000H0z"/><path class="band" d="${trace([...line(plan, "high"), ...line(plan, "low").reverse()], x, y)}Z"/>${s.ship ? `<path class="ship" d="M${along(ship, x)} 0V1000"/><path class="bare" d="${trace(line(bare, "mid"), x, y)}"/>` : ""}<path class="plan" d="${trace(line(plan, "mid"), x, y)}"/>`,
      over: `<b class="until" style="left:${pct(runs, ...x)}">kiln runs from ${spoken(back(s.late))}</b>${s.ship ? `<b class="lands" style="left:${pct(ship, ...x)}">ship, ${spoken(arrives(s.week))}</b>` : ""}`,
    })}<ul class="lines"><li class="plan">${s.ship ? "With the ship" : "Half of the plays have more"}; gray: eight plays in ten</li>${s.ship ? '<li class="bare">Without it</li>' : ""}</ul>${s.ship ? byWeek(weeks, s.week) : ""}</div></div>
${reads([
  ["Cement runs short", `${fmt(plan.plays)} of 1,000`, s.ship ? `${fmt(bare.plays)} without the ship` : "plays", plan.plays * 2 <= bare.plays ? "go" : "hold"],
  ["Tons short on average", fmt(plan.short), s.ship ? `${fmt(bare.short)} without the ship` : `of ${fmt(SOLD)} sold in a year`],
  ["In one play of ten, over", `${fmt(plan.most)} tons`, s.ship ? `${fmt(bare.most)} without the ship` : "short in the year"],
  ["One in ten is short by", late(plan.tenth), s.ship ? `${late(bare.tenth)} without the ship` : "of all plays"],
])}`;
  },
  shot: (s) => ({ args, files: { "plant.json": input(s) } }),
});
