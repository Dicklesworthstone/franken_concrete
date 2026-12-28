/** `ledger audit`: four weeks of cement in and out of a silo, what doesn't add up, and how much of that is only rounding. */
import { args, CARRIED, count, input, month, SHORT, TON, type Data, type State } from "../scenarios/silo";
import { clamp, figure, fmt, reads } from "./lib";

/** What the silo holds when full, and how far the bars of the gaps reach, tons. */
const [FULL, REACH] = [120, 6];
/** Dollars a ton of cement. */
export const PRICE = 150;
/** What can't be told apart by counting cement alone. */
const ALIKE = { none: "", scale: "a light scale and a leak look the same", short: "a short tanker and a spill look the same", gauge: "a load booked too early looks the same" };
const sum = (list: number[]) => list.reduce((a, b) => a + b, 0);
/** Tons to a tenth, and no "-0". */
const tons = (v: number) => fmt(Math.abs(v) < 0.05 ? 0 : v, 1);

/** A silo on its legs, filled to a share of its height. The cone holds little, so the level counts from its top. */
const silo = (share: number) => {
  const top = 88 - 74 * clamp(share, 0, 1);
  return `<svg viewBox="0 0 80 128"><path class="legs" d="M16 88V126M64 88V126M16 108H64"/><path class="fill" d="M16 ${top.toFixed(1)}H64V88L46 112H34L16 88Z"/><path class="wall" d="M16 14Q40 4 64 14V88L46 112H34L16 88ZM16 38H64M16 63H64M16 88H64"/></svg>`;
};

export default figure<State, Data>({
  state: { cause: "scale", tons: 2.5, round: true },
  needs: "ledger audit",
  run: count,
  show: { tons: (v) => `${fmt(v, 1)} tons` },
  say(s, d) {
    const gone = sum(d.weeks.map((w) => w.missing));
    const most = Math.max(...d.weeks.map((w) => Math.abs(w.off)));
    const batched = sum(month(s).flatMap((w) => w.batched)) / TON;
    if (s.cause === "none")
      return s.round
        ? `<b>Nothing is missing.</b> The books are off by up to ${tons(most)} tons a week, and every pound of it comes from posting whole tons.`
        : `<b>Nothing is missing.</b> The tickets, the batches and the silo agree to the pound in all four weeks.`;
    if (s.cause === "scale") return `<b>${tons(gone)} tons of cement are gone, about $${fmt(gone * PRICE)}.</b> The same ${tons(s.tons)} tons are missing every week. A scale that reads ${fmt((100 * gone) / batched, 1)}% light is enough for that.`;
    if (s.cause === "short") return `<b>${tons(gone)} tons are missing, all of them in week ${SHORT + 1}.</b> The other weeks add up to the pound, so there are ${month(s)[SHORT]!.tickets.length} delivery tickets to look at.`;
    return `<b>Week 2 has ${tons(s.tons)} tons too many, and week 3 lacks the same.</b> The two cancel out, so over the month nothing is missing.`;
  },
  view(s, d) {
    const weeks = month(s);
    const [off, rounding, missing] = [sum(d.weeks.map((w) => w.off)), sum(d.weeks.map((w) => w.rounding)), sum(d.weeks.map((w) => w.missing))];
    const bar = (kind: string, v: number) => `<i class="${kind} ${v < 0 ? "under" : "above"}" style="height:${(50 * clamp(Math.abs(v) / REACH, 0, 1)).toFixed(1)}%"></i>`;
    const batched = sum(weeks.flatMap((w) => w.batched)) / TON;
    const flat = d.weeks.every((w) => Math.abs(w.missing) < 0.0005);
    return `<div class="monthend" aria-hidden="true"><ol>${weeks
      .map(({ tickets, batched, closing }, i) => {
        const w = d.weeks[i]!;
        const wrong = Math.abs(w.missing) >= 0.0005;
        return `<li><p class="micro">Week ${i + 1}</p>${silo(closing / TON / FULL)}<dl><div><dt>In</dt><dd>${tons(sum(tickets) / TON)}</dd></div><div><dt>Out</dt><dd>${tons(sum(batched) / TON)}</dd></div><div><dt>Left</dt><dd>${tons(closing / TON)}</dd></div></dl><div class="gap">${bar("rounded", w.rounding)}${bar("lost", w.missing)}</div><b class="${wrong ? "bad" : ""}">${wrong ? `${tons(Math.abs(w.missing))} t ${w.missing > 0 ? "missing" : "too many"}` : "Adds up"}</b></li>`;
      })
      .join("")}</ol><p class="legend"><span><i class="rounded"></i>Only rounding</span><span><i class="lost"></i>Really off</span><span>In tons. Up is missing, down is too much</span></p></div>
${reads([
  ["Really missing", `${tons(missing)} tons`, missing > 0.0005 ? `about $${fmt(missing * PRICE)} of cement` : "over the four weeks", flat ? "go" : missing > 0.0005 ? "hold" : undefined],
  ["The books show", `${tons(Math.abs(off))} tons ${off < -0.05 ? "too many" : "missing"}`, s.round ? `whole tons ${missing > 0.0005 ? "hide" : "add"} ${tons(Math.abs(rounding))} tons` : "each day posted to the pound"],
  ["Cement batched", `${fmt(batched)} tons`, `in ${CARRIED} loads`],
  ["The cause", flat ? "None to find" : "Left open", flat ? "every week adds up" : ALIKE[s.cause]],
])}`;
  },
  shot: (s) => ({ args, files: { "month.json": input(s) } }),
});
