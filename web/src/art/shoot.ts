/**
 * Renders every picture the site ships, and the share cards made from them. Needs Google Chrome and ImageMagick.
 *
 *   bun run art             everything
 *   bun run art kiln load   only these
 *
 * Names: any chapter, `truck`, `stills` for the picture behind the headline, `labs` for the 3D figures before they open,
 * `cards`, or one card as `card:load`. The site has to be built
 * first, because the pictures of the plant come from the morning on its front page. Build it again afterwards.
 */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { chromium, type Page } from "playwright-core";
import { CARDS, type Card } from "../cards";
import { mark } from "../layout";
import { escape, title } from "../parts";
import { serve } from "../serve";

const media = resolve(import.meta.dir, "../../media");
for (const dir of ["art", "lab", "share"]) mkdirSync(join(media, dir), { recursive: true });
const only = process.argv.slice(2);
const wants = (name: string) => !only.length || only.includes(name);

const built = await Bun.build({ entrypoints: [join(import.meta.dir, "studio.ts")], target: "browser", format: "esm", minify: true });
if (!built.success) throw new AggregateError(built.logs, "The studio did not bundle");
const studio = await built.outputs[0]!.text();
const server = serve(0);
const base = `http://localhost:${server.port}`;
const browser = await chromium.launch({ channel: "chrome", args: ["--use-angle=metal"] });

interface Drawn {
  png: string;
  pins?: Record<string, [number, number]>;
}
async function draw(name: string, width: number, height: number, shift?: number, zoom?: number): Promise<{ png: Buffer; pins?: Drawn["pins"] }> {
  const page = await browser.newPage();
  page.on("pageerror", (e) => console.error(name, e.message));
  // Any address on the server will do, as long as the front page can be fetched from it.
  await page.goto(`${base}/robots.txt`);
  await page.addScriptTag({ content: studio, type: "module" });
  await page.waitForFunction(() => "shoot" in window);
  const r = await page.evaluate(([n, w, h, s, z]) => (window as unknown as { shoot(...a: unknown[]): Promise<Drawn> }).shoot(n, w, h, s ?? undefined, z ?? undefined), [name, width, height, shift ?? null, zoom ?? null] as const);
  await page.close();
  return { png: Buffer.from(r.png, "base64"), pins: r.pins };
}
async function webp(png: Uint8Array, path: string, quality = 84) {
  const p = Bun.spawn(["magick", "png:-", "-quality", String(quality), "-define", "webp:method=6", join(media, path)], { stdin: png });
  if (await p.exited) throw Error(`magick could not write ${path}`);
}

/* ---------- Chapters and the truck ---------- */
async function chapterArt(name: string) {
  await webp((await draw(name, 1600, 1000)).png, `art/${name}.webp`);
}
async function truckArt() {
  const { png, pins } = await draw("truck", 1800, 780);
  await webp(png, "art/truck.webp");
  writeFileSync(join(import.meta.dir, "pins.json"), `${JSON.stringify(pins, null, 2)}\n`);
}

/* ---------- The picture behind the headline ---------- */
async function still(name: string, width: number, height: number, scale: number) {
  const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: scale, reducedMotion: "reduce" });
  await page.goto(base, { waitUntil: "load" });
  await page.waitForSelector(".stage.live", { timeout: 30_000 });
  await page.addStyleTag({ content: ".top,.hero-copy,.tags,.console-wrap{visibility:hidden!important}.stage::after,body::after{display:none!important}" });
  await page.waitForTimeout(400);
  await webp(await page.locator(".stage").screenshot(), name, 80);
  await page.close();
}

/* ---------- The labs ---------- */
const LABS = ["bridges", "cubic", "country"];
/** One lab's stage with nothing over it. `frame` moves the scene over to leave room for words: right, down, zoom. */
async function lab(name: string, width: number, height: number, scale: number, o: { frame?: string; pins?: string } = {}) {
  const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: scale, reducedMotion: "reduce" });
  page.on("pageerror", (e) => console.error(name, e.message));
  await page.goto(base, { waitUntil: "load" });
  const at = `#fig-${name}`;
  if (o.frame)
    await page.addStyleTag({
      content: `${at}{position:fixed!important;inset:0;z-index:99;margin:0!important;border:0!important;border-radius:0!important;transform:none!important;width:auto!important;max-width:none!important}${at} :is(.desk,.view,footer){display:none!important}${at} .stage3{position:absolute;inset:0;width:100%;height:100%!important;border-radius:0}.pin{font-size:19px!important;padding:7px 13px!important;border-radius:11px!important}.pin i{font-size:17px!important}`,
    });
  await page.evaluate(([s, frame]) => {
    const stage = document.querySelector<HTMLElement>(`${s} .stage3`)!;
    if (frame) stage.dataset.frame = frame;
    stage.scrollIntoView({ block: "start", behavior: "instant" });
  }, [at, o.frame ?? ""] as const);
  await page.waitForSelector(`${at}[data-staged]`, { timeout: 60_000 });
  await page.addStyleTag({ content: `.top,${at} :is(.desk,.view,.nudge),body::after{visibility:hidden!important}${o.pins ? "" : ".pins{visibility:hidden!important}"}.reveal{opacity:1!important;transform:none!important}` });
  await page.evaluate((s) => document.querySelector(`${s} .stage3`)!.scrollIntoView({ block: "start", behavior: "instant" }), at);
  await page.waitForTimeout(900);
  // Only the labels a card asks for, and none under its headline.
  if (o.pins)
    await page.evaluate(([s, keep]) => {
      for (const p of document.querySelectorAll<HTMLElement>(`${s} .pin`)) if (!new RegExp(keep).test(p.textContent!) || p.getBoundingClientRect().left < innerWidth * 0.52) p.style.display = "none";
    }, [at, o.pins] as const);
  const png = await page.locator(`${at} .stage3`).screenshot();
  await page.close();
  return png;
}
async function poster(name: string) {
  await webp(await lab(name, 1600, 1000, 1), `lab/${name}.webp`, 80);
  await webp(await lab(name, 390, 844, 2), `lab/${name}-narrow.webp`, 78);
}
/** The rescue has no stage of its own: its picture is the wall of mornings, each colored by what it lost. */
async function wall(width: number, height: number) {
  const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: 2 });
  await page.goto(base, { waitUntil: "load" });
  const tiles = await page.evaluate(() => [...document.querySelectorAll<HTMLElement>("#fig-rescue .tiles button")].map((b) => ({ f: b.style.getPropertyValue("--f"), best: b.classList.contains("best"), out: b.classList.contains("out"), text: b.title.match(/\$[\d,]+/)?.[0] ?? "" })));
  await page.setContent(`<style>${fonts}*{box-sizing:border-box;margin:0}body{width:${width}px;height:${height}px;overflow:hidden;background:radial-gradient(900px 620px at 72% 48%,#2a230a,#07080a 72%);perspective:1500px}
.w{position:absolute;left:${width * 0.415}px;top:${height * 0.5 - 500}px;display:grid;grid-template-columns:repeat(8,112px);gap:11px;transform:rotateX(28deg) rotateY(-26deg) rotateZ(7deg);transform-style:preserve-3d}
i{position:relative;display:grid;place-items:center;height:96px;border-radius:13px;font:600 21px/1 Mono;font-style:normal;letter-spacing:-.05em;color:rgb(0 0 0/.55);background:color-mix(in oklab,#3ee08a,#d93c22 calc(var(--f)*125%));box-shadow:inset 0 2px 0 rgb(255 255 255/.28),inset 0 -7px 0 rgb(0 0 0/.24),0 16px 26px rgb(0 0 0/.55)}
i.best{z-index:2;transform:translateZ(120px) scale(1.5);color:#04150b;font-weight:800;font-size:31px;background:#6dffae;box-shadow:inset 0 2px 0 #fff,0 0 0 5px #07080a,0 0 0 9px #7dffb6,0 0 120px 36px rgb(62 224 138/.75)}</style><div class="w">${order(tiles)
    .map((t) => `<i class="${t.best ? "best" : ""}" style="--f:${t.f}">${t.text}</i>`)
    .join("")}</div>`);
  await page.evaluate(() => document.fonts.ready);
  const png = await page.screenshot();
  await page.close();
  return png;
}
/** Puts the best morning where the card has room to show it. */
function order<T extends { best: boolean }>(tiles: T[]) {
  const list = tiles.filter((t) => !t.best);
  list.splice(36, 0,tiles.find((t) => t.best)!);
  return list;
}

/* ---------- Share cards ---------- */
const COLORS: Record<string, [string, string]> = {
  dispatch: ["#ffd21f", "#ff9a3c"],
  load: ["#62c9ff", "#8fb4ff"],
  strength: ["#c4b0ff", "#9a7dff"],
  kiln: ["#ffb14d", "#ff6a2c"],
  market: ["#5df0d6", "#22c6e0"],
  proof: ["#a5f5a0", "#4fdc8c"],
};
const font = (pkg: string, file: string) => `data:font/woff2;base64,${readFileSync(join(import.meta.dir, `../../node_modules/@fontsource-variable/${pkg}/files/${file}.woff2`)).toString("base64")}`;
const fonts = `@font-face{font-family:Inter;src:url(${font("inter", "inter-latin-wght-normal")});font-weight:100 900}@font-face{font-family:Mono;src:url(${font("jetbrains-mono", "jetbrains-mono-latin-wght-normal")});font-weight:100 800}`;

function cardHtml(c: Card, art: string, width: number, height: number, extra = "") {
  const [a, b] = COLORS[c.chapter]!;
  // A phrase in color may run over two lines, so each line closes and reopens it.
  let open = false;
  const lines = c.head.map((line) => {
    const starts = open;
    for (const _ of line.matchAll(/\*/g)) open = !open;
    return title(`${starts ? "*" : ""}${line}${open ? "*" : ""}`);
  });
  return `<!doctype html><meta charset="utf-8"><style>${fonts}
*{box-sizing:border-box;margin:0;padding:0}
body{position:relative;width:${width}px;height:${height}px;overflow:hidden;background:#07080a;color:#fff;font-family:Inter;-webkit-font-smoothing:antialiased}
.art{position:absolute;inset:0;width:100%;height:100%;object-fit:cover}
.shade{position:absolute;inset:0;background:linear-gradient(90deg,#07080a 4%,rgb(7 8 10/.86) 32%,rgb(7 8 10/.12) 62%,transparent),linear-gradient(0deg,rgb(7 8 10/.92),transparent 30%),linear-gradient(180deg,rgb(7 8 10/.78),transparent 24%)}
.tint{position:absolute;inset:0;background:radial-gradient(720px 420px at -4% 108%,color-mix(in srgb,${a} 24%,transparent),transparent 72%)}
.cast{position:absolute;right:62px;bottom:-22px;font-weight:800;font-size:236px;line-height:.8;letter-spacing:-.07em;color:#0a0b0e;paint-order:stroke fill;-webkit-text-stroke:5px color-mix(in srgb,${a} 72%,#07080a);opacity:.92}
header,main,footer{position:absolute;left:60px;right:60px;z-index:2}
header{top:46px;display:flex;justify-content:space-between;align-items:center}
.brand{display:flex;align-items:center;gap:14px;font-weight:800;font-size:27px;letter-spacing:-.035em}
.mark{width:44px;height:44px;fill:none}.slab{fill:#eef0f3}.crack{stroke:#07080a;stroke-width:2.6;stroke-linejoin:bevel}.staple{stroke:#f0b400;stroke-width:2.8;stroke-linecap:square}
.site{padding:9px 18px;border:1.5px solid rgb(255 255 255/.24);border-radius:99px;background:rgb(7 8 10/.62);font:600 18px/1.2 Mono;color:#eef1f5}
main{top:${height === 630 ? 150 : 138}px}
.kick{display:flex;align-items:center;gap:13px;margin-bottom:20px;font:600 18px/1.2 Mono;letter-spacing:.11em;text-transform:uppercase;color:${a}}
.kick i{position:relative;width:17px;height:17px;border:2.5px solid ${a};border-radius:50%;box-shadow:0 0 20px ${a}}.kick i::after{content:"";position:absolute;inset:2.5px;border-radius:50%;background:${a}}
h1{font-weight:800;font-size:92px;line-height:.955;letter-spacing:-.055em;text-shadow:0 4px 50px rgb(7 8 10/.75)}
h1 span{display:block;width:max-content;padding-bottom:.08em;margin-bottom:-.08em}
h1 em{font-style:normal;padding:.02em .06em .12em 0;margin-bottom:-.12em;text-shadow:none;background:linear-gradient(98deg,${a},${b});-webkit-background-clip:text;background-clip:text;color:transparent;filter:drop-shadow(0 4px 26px rgb(7 8 10/.6))}
footer{bottom:42px;display:flex;gap:12px}
footer b{padding:11px 17px;border:1.5px solid rgb(255 255 255/.2);border-radius:13px;background:rgb(10 12 15/.76);font:600 19px/1.2 Mono;letter-spacing:-.02em;color:#eef1f5}
footer b:first-child{border-color:${a};color:${a}}
.line{position:absolute;z-index:3;inset:auto 0 0;height:7px;background:linear-gradient(90deg,#ffd21f,#62c9ff,#b9a2ff,#ff8d3f,#38e0c4,#7fe787)}
.tick{position:absolute;width:26px;height:26px;border:2.5px solid ${a};opacity:.85}
.tick:nth-of-type(1){left:22px;top:22px;border-width:2.5px 0 0 2.5px}.tick:nth-of-type(2){right:22px;top:22px;border-width:2.5px 2.5px 0 0}
.tick:nth-of-type(3){left:22px;bottom:26px;border-width:0 0 2.5px 2.5px}.tick:nth-of-type(4){right:22px;bottom:26px;border-width:0 2.5px 2.5px 0}
.win{position:absolute;z-index:1;top:96px;left:590px;width:760px;height:640px;overflow:hidden;border:1.5px solid rgb(255 255 255/.22);border-radius:20px;background:#0a0c0f;transform:perspective(1500px) rotateY(-15deg) rotateX(4deg);box-shadow:0 50px 130px rgb(255 210 31/.22),0 0 0 9px rgb(255 255 255/.03)}
.win img{display:block;width:100%}
</style><body>${art ? `<img class="art" src="data:image/png;base64,${art}">` : ""}${extra}<div class="shade"></div><div class="tint"></div>${c.cast ? `<div class="cast">${c.cast}</div>` : ""}
<header><div class="brand">${mark}FrankenConcrete</div><div class="site">franken-concrete.com</div></header>
<main><p class="kick"><i></i>${escape(c.kick)}</p><h1>${lines.map((l) => `<span>${l}</span>`).join("")}</h1></main>
<footer>${c.facts.map((f) => `<b>${escape(f)}</b>`).join("")}</footer>
<s class="tick"></s><s class="tick"></s><s class="tick"></s><s class="tick"></s><div class="line"></div></body>`;
}
/** The terminal's card shows a real answer, read off the running page. */
async function answer() {
  const page = await browser.newPage({ viewport: { width: 1180, height: 1000 }, deviceScaleFactor: 2 });
  await page.goto(`${base}/terminal/`);
  await page.waitForSelector('.status-line[data-exit="0"]', { timeout: 30_000 });
  await page.addStyleTag({ content: ".variants,.about{display:none}.term{border-radius:0!important;border:0!important}" });
  const png = (await page.locator(".term").screenshot()).toString("base64");
  await page.close();
  return `<div class="win"><img src="data:image/png;base64,${png}" alt=""></div>`;
}
async function photograph(page: Page, file: string) {
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(150);
  await page.screenshot({ path: join(media, "share", file), type: "jpeg", quality: 90 });
}
/** The cards that show a lab, and how each one is framed. */
const SHOWS: Partial<Record<keyof typeof CARDS, (width: number, height: number) => Promise<Uint8Array>>> = {
  dispatch: wall,
  load: (w, h) => lab("bridges", w, h, 2, { frame: "0.2 0 0.72", pins: "Liberty|Fort|Smithfield|West End" }),
  strength: (w, h) => lab("cubic", w, h, 2, { frame: "0.262 0.03 0.86" }),
  market: (w, h) => lab("country", w, h, 2, { frame: "0.235 0.05 0.98", pins: "Bloomsdale|Florida" }),
};
async function card(name: keyof typeof CARDS) {
  const c = CARDS[name];
  const extra = name === "terminal" ? await answer() : "";
  // The 2:1 cut is laid out again, not cropped, so nothing falls off its edges.
  for (const [height, suffix] of [[630, ""], [600, "-wide"]] as const) {
    const art = name === "terminal" ? "" : Buffer.from(SHOWS[name] ? await SHOWS[name]!(1200, height) : (await draw(name, 1200, height)).png).toString("base64");
    const page = await browser.newPage({ viewport: { width: 1200, height } });
    await page.setContent(cardHtml(c, art, 1200, height, extra));
    await photograph(page, `${name}${suffix}.jpg`);
    await page.close();
  }
}

const jobs: (() => Promise<void>)[] = [];
for (const name of ["dispatch", "load", "strength", "kiln", "market", "proof"]) if (wants(name)) jobs.push(() => chapterArt(name));
if (wants("truck")) jobs.push(truckArt);
for (const name of LABS) if (wants("labs") || only.includes(`lab:${name}`)) jobs.push(() => poster(name));
if (wants("labs")) jobs.push(async () => webp(await wall(1600, 900), "lab/rescue.webp", 80));
if (wants("stills")) jobs.push(() => still("morning-wide.webp", 1440, 900, 1.5), () => still("morning-narrow.webp", 390, 844, 2.5));
for (const name of Object.keys(CARDS) as (keyof typeof CARDS)[]) if (wants("cards") || only.includes(`card:${name}`)) jobs.push(() => card(name));
const count = jobs.length;
// Three at a time: each one holds a graphics context of its own.
await Promise.all([1, 2, 3].map(async () => { for (let job; (job = jobs.shift()); ) await job(); }));
await browser.close();
await server.stop(true);
console.log(`Drew ${count} pictures.`);
