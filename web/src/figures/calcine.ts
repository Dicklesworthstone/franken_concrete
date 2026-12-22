/** `kiln calcine`: limestone in, lime and carbon dioxide out, with nothing lost on the way. */
import { exact, figure, fmt, num, reads, type Frac } from "./lib";

interface State {
  kg: number;
  extent: number;
  capture: number;
}
const args = (s: State) => ["kiln", "calcine", "--calcite-kg", String(s.kg), "--magnesite-kg", "0", "--calcite-extent", String(s.extent / 100), "--magnesite-extent", "0", "--capture-fraction", String(s.capture / 100)];

/** The sum of exact fractions, as an exact fraction. */
function sum(...parts: Frac[]): Frac {
  let n = 0n;
  let d = 1n;
  for (const p of parts) {
    const [a, b] = [BigInt(p.numerator), BigInt(p.denominator)];
    n = n * b + a * d;
    d *= b;
  }
  const gcd = (a: bigint, b: bigint): bigint => (b ? gcd(b, a % b) : a);
  const g = gcd(n < 0n ? -n : n, d) || 1n;
  return { numerator: String(n / g), denominator: String(d / g) };
}

export default figure<State, any>({
  state: { kg: 100, extent: 100, capture: 50 },
  run: (ask, s) => ask(args(s)).then((r) => r.data),
  show: { kg: (v) => `${v} kg`, extent: (v) => `${v}%`, capture: (v) => `${v}%` },
  say: (_, d) => `<b>${fmt(num(d.co2.gross), 1)} kg of CO<sub>2</sub></b> comes out of the rock itself, before any fuel is counted.`,
  view(s, d) {
    const parts = [
      { text: "CO<sub>2</sub> up the stack", v: d.co2.stack, cls: "stack" },
      { text: "CO<sub>2</sub> stored", v: d.co2.stored, cls: "stored" },
      { text: "Lime (CaO)", v: d.solids.cao, cls: "lime" },
      { text: "Limestone left over", v: d.solids.unreacted_calcite, cls: "rock" },
    ];
    const out = sum(...parts.map((p) => p.v));
    // Ribbons run from the rock on the left to each product on the right, and their heights are kilograms.
    const H = 300;
    const gap = 14;
    const scale = 262 / 200;
    const some = parts.filter((p) => num(p.v));
    let left = (H - s.kg * scale) / 2;
    let right = (H - s.kg * scale - gap * (some.length - 1)) / 2;
    const at = new Map<string, number>();
    const flows = parts
      .map((p) => {
        const h = num(p.v) * scale;
        const [l, r] = [left, right];
        left += h;
        right += h ? h + gap : 0;
        at.set(p.cls, r + h / 2);
        return `<path class="flow ${p.cls}" d="M24 ${l.toFixed(2)}C200 ${l.toFixed(2)} 240 ${r.toFixed(2)} 440 ${r.toFixed(2)}V${(r + h).toFixed(2)}C240 ${(r + h).toFixed(2)} 200 ${(l + h).toFixed(2)} 24 ${(l + h).toFixed(2)}Z"/>`;
      })
      .join("");
    // Each label sits at the end of its ribbon, moved down when the one above needs the room.
    let floor = -Infinity;
    const tops = some.map((p) => (floor = Math.max(at.get(p.cls)!, floor + 46)));
    const over = Math.max(0, (tops.at(-1) ?? 0) - (H - 22));
    const top = (cls: string) => `${((((tops[some.findIndex((p) => p.cls === cls)] ?? at.get(cls)!) - over) / H) * 100).toFixed(2)}%`;
    return `<div class="calcine" aria-hidden="true"><p class="in"><b>${fmt(s.kg)} kg</b>limestone</p><svg viewBox="0 0 440 ${H}" preserveAspectRatio="none"><rect class="feed" x="0" y="${((H - s.kg * scale) / 2).toFixed(2)}" width="24" height="${(s.kg * scale).toFixed(2)}"/>${flows}</svg>
<ul>${parts.map((p) => `<li class="${p.cls}${num(p.v) ? "" : " none"}" style="top:${top(p.cls)}"><b>${fmt(num(p.v), 2)} kg</b>${p.text}</li>`).join("")}</ul></div>${reads([
      ["Rock in", `${fmt(s.kg)} kg`],
      ["Everything out", `${exact(out)} kg`, "lime, leftover rock and gas"],
      ["Missing", `${exact(sum(out, { numerator: String(-s.kg), denominator: "1" }))} kg`, "summed as exact fractions", "go"],
    ])}`;
  },
  shot: (s) => ({ args: args(s) }),
});
