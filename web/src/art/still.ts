/**
 * Photographs the first moment of each scene, for the picture that stands there until the scene does.
 *
 *   bun src/art/still.ts                    all of them
 *   bun src/art/still.ts opening bridges    only these
 *   bun src/art/still.ts kiln-upright       only that picture of the kiln
 *   bun src/art/still.ts cubic --soft       drawn on the processor, for when something else holds the graphics card
 *
 * The page it photographs goes to `OUT_DIR`, or to a temporary folder that it removes afterwards.
 *
 * A scene fades in over its picture, so both have to show the same thing in the same place at every window size. Every
 * camera has a fixed height of view, so a picture as high as its stage, and at least as wide, fits by itself. A phone's
 * is square, one for tablets that stand upright (`-upright`) is wider, and the one for larger windows is twice as wide
 * as it is high.
 *
 * Behind the headline it takes more. The camera there moves its subject aside for the words and up for the console, by
 * amounts that `2-hero.css` repeats, so that picture also shows more than a window needs on every side, and most to
 * the left. On a phone that stage always has the same shape, and the picture is simply what the scene shows there.
 */
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { chromium, type Page } from "playwright-core";

/** Repeated in `2-hero.css` as the height of the picture. */
const MORE = 1.28;
/** For a stage 900 pixels high: what a window needs on the right of the subject, up to 2.2 times as wide as high, and up to 3.9 times. */
const [HIGH, WIDE, ULTRA] = [900, 560, 1000];
/** Repeated there too: how far across the picture the subject stands. */
const ACROSS = 13 / 18;

const soft = process.argv.includes("--soft");
const asked = process.argv.slice(2).filter((n) => n !== "--soft");
const sceneOf = (picture: string) => picture.replace(/-(narrow|upright)$/, "");
const names = [...new Set(asked.map(sceneOf))];
const wanted = (picture: string) => !asked.length || asked.includes(picture) || asked.includes(sceneOf(picture));
const root = resolve(import.meta.dir, "../..");
const given = process.env.OUT_DIR;
const spare = given ? "" : mkdtempSync(join(tmpdir(), "fconc-still-"));
const folder = given ? resolve(given) : join(spare, "site");
const built = Bun.spawnSync(["bun", join(root, "src/build.ts")], { env: { ...process.env, ...(names.length ? { ONLY: names.join() } : {}), OUT_DIR: folder, ART: "1" }, stdout: "ignore", stderr: "inherit" });
if (built.exitCode) process.exit(built.exitCode);
process.env.OUT_DIR = folder;
const { serve } = await import("../serve");
const server = serve(0);
const browser = await chromium.launch({ channel: "chrome", args: soft ? ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"] : ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"] });

interface Shot {
  width: number;
  height: number;
  dots: number;
  detail: string;
  css: string;
  /** The page it is on, when that isn't the front one. */
  on?: string;
  /** The stage, what says that it is running, and how to bring it to its first moment. */
  stage: string;
  running: string;
  ready?: ((page: Page) => Promise<void>) | undefined;
}
const faults: string[] = [];
async function still(name: string, o: Shot) {
  const page = await browser.newPage({ viewport: { width: o.width, height: o.height }, deviceScaleFactor: o.dots, reducedMotion: "reduce" });
  page.on("pageerror", (e) => faults.push(`${name}: ${e.message}`));
  // A shader that does not compile leaves its things out of the picture and says so only here.
  page.on("console", (m) => void (m.type() === "error" && faults.push(`${name}: ${m.text().slice(0, 600)}`)));
  await page.goto(new URL(`${o.on ?? "/"}?detail=${o.detail}`, server.url).href, { waitUntil: "load" });
  await page.addStyleTag({ content: `.top,.hero-copy,.console-wrap,.pins,.nudge{visibility:hidden!important}.stage::after,body::after{display:none!important}${o.css}` });
  await page.waitForSelector(o.running, { timeout: soft ? 240_000 : 90_000 });
  await o.ready?.(page);
  // The fade, and the finer trees.
  await page.waitForTimeout(soft ? 35_000 : 5000);
  const png = await page.locator(o.stage).screenshot();
  const p = Bun.spawn(["magick", "png:-", "-quality", "64", "-define", "webp:method=6", join(root, "media", name)], { stdin: png });
  if (await p.exited) throw Error(`magick could not write ${name}`);
  await page.close();
}

/* ---------- Behind the headline ---------- */
const seven = (frame?: string) => (page: Page) =>
  page.evaluate((frame) => {
    if (frame) document.querySelector<HTMLElement>("[data-stage]")!.dataset.frame = frame;
    const scrub = document.querySelector<HTMLInputElement>("[data-scrub]")!;
    scrub.value = "0";
    scrub.dispatchEvent(new Event("input", { bubbles: true }));
  }, frame);
const hero = { stage: "[data-stage]", running: "[data-stage].live" };
const behind = (name: string, right: number) => () =>
  still(name, {
    ...hero,
    width: Math.round(right / (1 - ACROSS)),
    height: Math.round(HIGH * MORE),
    dots: 1.35,
    detail: "full",
    css: "[data-stage]{position:fixed!important;inset:0;z-index:99}",
    ready: seven(`${ACROSS - 0.5} 0 1 ${MORE}`),
  });
const jobs = [
  behind("morning-wide.webp", WIDE),
  behind("morning-ultra.webp", ULTRA),
  () => still("morning-narrow.webp", { ...hero, width: 430, height: 932, dots: 2.5, detail: "light", css: "", ready: seven() }),
];
if (names.length && !names.includes("opening")) jobs.length = 0;

/* ---------- The figures ---------- */
/** Each scene once, with the first page that has it. */
const scenes = new Map<string, string>();
for (const file of new Bun.Glob("**/index.html").scanSync(folder)) {
  const html = await Bun.file(join(folder, file)).text();
  for (const [, name] of html.matchAll(/<figure class="fig lab[^"]*" id="fig-([a-z]+)"[^>]*>\s*(?:<div class="place">)?<div class="stage3"/g)) if (!scenes.has(name!)) scenes.set(name!, `/${file.replace(/index\.html$/, "")}`);
}
/** Scenes whose still shows more than the stage does, for every width of the window (4-labs.css). */
const FRAMES: Record<string, string | undefined> = { country: "0 0 1 1.6", haul: "0 0 1 1.6" };
const framed = (at: string, frame: string) => async (page: Page) => void (await page.evaluate(([at, frame]) => (document.querySelector<HTMLElement>(`${at} .stage3`)!.dataset.frame = frame), [at, frame] as const));
const unknown = names.filter((n) => n !== "opening" && !scenes.has(n));
if (unknown.length || (!scenes.size && names.join() !== "opening")) throw Error(`No scene on the built pages is called ${unknown.join(" or ") || "anything"}.`);
for (const [name, on] of scenes) {
  if (names.length && !names.includes(name)) continue;
  const at = `#fig-${name}`;
  const figure = {
    on,
    stage: `${at} .stage3`,
    // Before that, the last picture of it stands there, and that is what would be photographed.
    running: `${at} .stage3.live`,
    css: `${at}{position:fixed!important;inset:0;z-index:99;margin:0!important;border:0!important;border-radius:0!important;opacity:1!important;transform:none!important;width:auto!important;max-width:none!important}${at} :is(.desk,.view,footer){display:none!important}${at} .stage3{position:absolute;inset:0;width:100%;height:100%!important;border-radius:0}${at} .stage3 :is(img,canvas,.pins){animation:none!important;translate:none!important}`,
  };
  const wide = FRAMES[name];
  if (wanted(name)) jobs.push(() => still(`lab/${name}.webp`, { ...figure, width: wide ? 2000 : 1800, height: wide ? 1000 : 900, dots: 1.2, detail: "full", ready: wide ? framed(at, wide) : undefined }));
  if (wanted(`${name}-narrow`)) jobs.push(() => still(`lab/${name}-narrow.webp`, { ...figure, width: 640, height: 640, dots: 2, detail: "light" }));
  // Under 820 pixels the cameras stand as on a phone. The maps take their framing from the width, so the square one fits there too.
  if (!wide && wanted(`${name}-upright`)) jobs.push(() => still(`lab/${name}-upright.webp`, { ...figure, width: 810, height: 576, dots: 1.6, detail: "light" }));
}

const count = jobs.length;
// Two at a time: each one holds a graphics context of its own.
await Promise.all([1, 2].map(async () => { for (let job; (job = jobs.shift()); ) await job(); }));
if (spare) rmSync(spare, { recursive: true });
console.log(`Drew ${count} stills.`);
for (const f of faults) console.error(f);
process.exit(faults.length ? 1 : 0);
