/** `driver clocks`: the federal property-carrier limits, checked against a shift before it is driven. */
import base from "../../../fixtures/hos/driver_clocks_ordinary.json";
import { chart, clamp, code, figure, fmt, key, ring, trace } from "./lib";

interface State {
  prior: number;
  first: number;
  rest: boolean;
  second: number;
}
const HOUR = 3_600_000_000;
const us = (h: number) => String(Math.round(h * HOUR));
const plan = (s: State) => {
  let t = 0;
  return [
    ["yard", s.prior, "OnDuty"],
    ["first-run", s.first, "Driving"],
    ["break", s.rest ? 0.5 : 0, "OffDuty"],
    ["second-run", s.second, "Driving"],
  ]
    .filter(([, h]) => h)
    .map(([id, h, kind]) => ({ id: id as string, from: t, to: (t += h as number), kind: kind as string }));
};
const input = (s: State) => {
  const segments = plan(s);
  return {
    ...base,
    as_of_us: "0",
    coverage: { ...base.coverage, end_us: us(segments.at(-1)!.to) },
    segments: [
      base.segments[0],
      ...segments.map((p) => ({ id: p.id, start_us: us(p.from), end_us: us(p.to), duty: { kind: p.kind }, max_air_miles: null, evidence: `sim/shift/${p.id}` })),
    ],
  };
};
const WORDS: Record<string, string> = {
  BreakRequired: "more than 8 hours of driving without a 30-minute break",
  DrivingLimit: "more than 11 hours of driving",
  WindowLimit: "driving past the 14th hour since the shift began",
  CycleLimit: "more than 60 on-duty hours in 7 days",
};
const span = (h: number) => `${Math.floor(h + 1e-9)}h ${String(Math.round((h % 1) * 60)).padStart(2, "0")}`;

export default figure<State, any>({
  state: { prior: 3, first: 6, rest: false, second: 3 },
  run: (ask, s) => ask(["driver", "clocks", "--input", "shift.json"], { "shift.json": input(s) }).then((r) => r.data),
  show: { prior: (v) => `${v} h`, first: (v) => `${v} h`, second: (v) => `${v} h` },
  say(_, d) {
    if (d.admissible) return `<b>The shift holds.</b> ${span(Number(d.at_end.driving_left_us) / HOUR)} of driving left at the end.`;
    const kinds = [...new Set<string>(d.findings.map((f: any) => f.kind))];
    return `<b>This shift doesn’t fit.</b> The plan has ${kinds.map((k) => WORDS[k] ?? k).join(", and ")}.`;
  },
  view(s, d) {
    // The daily log every driver knows: a line that steps between the duty rows as the hours go by.
    const segments = plan(s);
    const row: Record<string, number> = { OffDuty: 3, Driving: 2, OnDuty: 1 };
    const [x, y]: [[number, number], [number, number]] = [[0, 18], [0.5, 3.5]];
    const line = segments.flatMap((p): [number, number][] => [
      [p.from, row[p.kind]!],
      [p.to, row[p.kind]!],
    ]);
    const last = segments.at(-1)!.to;
    const past = d.findings.map((f: any) => {
      const to = Number(f.until_us) / HOUR;
      return [to - (Number(f.observed_us) - Number(f.limit_us)) / HOUR, to] as const;
    });
    const log = chart({
      x,
      y,
      xs: [0, 2, 4, 6, 8, 10, 12, 14, 16, 18].map((h) => [h, `${h}`]),
      ys: [[3, "Off duty"], [2, "Driving"], [1, "On duty"]],
      cls: "log",
      xl: "hours since the shift began",
      marks: `<path class="window" d="M${(14 / 18) * 1000} 0V1000"/>${segments.map((p) => `<rect class="duty ${p.kind}" x="${(p.from / 18) * 1000}" y="${((3.5 - row[p.kind]! - 0.5) / 3) * 1000}" width="${((p.to - p.from) / 18) * 1000}" height="333"/>`).join("")}${past
        .map(([from, to]: readonly [number, number]) => `<rect class="past" x="${(from / 18) * 1000}" y="333" width="${((to - from) / 18) * 1000}" height="333"/>`)
        .join("")}<path class="step" d="${trace([[0, 3], [0, line[0]![1]], ...line, [last, 3], [18, 3]], x, y)}"/>`,
      over: `<b class="flag" style="left:${(14 / 18) * 100}%">14th hour</b>`,
    });
    const end = d.at_end;
    const window = clamp(segments.at(-1)!.to, 0, 24);
    const breaks = d.findings.filter((f: any) => f.kind === "BreakRequired").map((f: any) => Number(f.observed_us) / HOUR);
    const since = Math.max(...breaks, s.rest ? Math.max(s.first, s.second) : s.first + s.second);
    const dial = (label: string, value: number, limit: number) => ring(label, span(value), `of ${limit} h`, value / limit);
    return `<div class="logbook">${log}<div class="rings">${dial("Driving", Number(end.driving_us) / HOUR, 11)}${dial("Shift window", window, 14)}${dial("Without a break", since, 8)}</div></div>${key([
      ["Driving", "Driving"],
      ["OnDuty", "Yard work"],
      ["past", "Past a limit"],
    ])}${
      d.admissible ? "" : `<p class="because">${code(d.admission_refusal)} ${fmt(d.findings.length)} ${d.findings.length === 1 ? "breach found, with" : "breaches found, each with"} the minute it begins.</p>`
    }`;
  },
  shot: (s) => ({ args: ["driver", "clocks", "--input", "shift.json"], files: { "shift.json": input(s) } }),
});
