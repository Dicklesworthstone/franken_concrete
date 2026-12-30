/**
 * Photographs one lab or machine as a reader sees it, on a page of its own, without building the rest of the site.
 *
 *   bun src/look.ts mixer out.png '{"view":"cut"}' '{"view":"gears"}' --after 5 --size 1440x900
 *
 * Each JSON object sets the panel's controls and gives one picture: out.png, out-2.png and so on. `--phone` takes a
 * phone instead, `--bare` hides the panels, `--drag "dx dy"` turns the scene by that many pixels, `--zoom 0.5` comes
 * closer, and `--detail light` builds the coarse machines. It also says what a frame costs and what went wrong. The page
 * goes to a folder of its own beside the picture, or to `OUT_DIR`. `--soft` draws on the processor, for when something
 * else holds the graphics card.
 *
 * `opening` is the scene behind the headline. Its states are like {"minute":44} and {"break":"outage","minute":20}, and
 * {"play":10} lets the clock run on for that many seconds.
 */
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { chromium } from "playwright-core";

const argv = process.argv.slice(2);
const flag = (name: string, fallback = "") => {
  const i = argv.indexOf(`--${name}`);
  return i < 0 ? fallback : argv.splice(i, 2)[1]!;
};
const has = (name: string) => {
  const i = argv.indexOf(`--${name}`);
  if (i >= 0) argv.splice(i, 1);
  return i >= 0;
};
const [phone, bare, soft] = [has("phone"), has("bare"), has("soft")];
const after = Number(flag("after", "4"));
const drag = flag("drag");
const zoom = Number(flag("zoom", "1"));
const detail = flag("detail", phone ? "light" : "full");
const [width, height] = flag("size", phone ? "390x844" : "1440x900").split("x").map(Number) as [number, number];
const [name, out, ...states] = argv;
if (!name || !out) throw Error("usage: bun src/look.ts <lab> <out.png> [state as JSON ...] [--after s] [--phone] [--bare] [--drag 'dx dy'] [--zoom k] [--detail full|light] [--size WxH] [--soft]");

const folder = process.env.OUT_DIR ? resolve(process.env.OUT_DIR) : resolve(process.env.LOOK_DIR ?? dirname(resolve(out)), `look-${name}`);
// A look clears its folder first, and once took the whole site from under a test that was reading it.
if (existsSync(join(folder, "404.html"))) throw Error(`${folder} holds a whole site. Give the look a folder of its own.`);
const built = Bun.spawnSync(["bun", resolve(import.meta.dir, "build.ts")], { env: { ...process.env, ONLY: name, OUT_DIR: folder, ART: "1" }, stdout: "pipe", stderr: "inherit" });
if (built.exitCode) process.exit(built.exitCode);
process.env.OUT_DIR = folder;
const { serve } = await import("./serve");
const server = serve(0);
const browser = await chromium.launch({ channel: "chrome", args: soft ? ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"] : ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"] });
try {
  const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: phone ? 2 : 1, hasTouch: phone, isMobile: phone });
  page.on("pageerror", (e) => console.log("error:", e.message));
  page.on("console", (m) => (m.type() === "error" || m.type() === "warning") && !m.text().includes("404") && console.log(`${m.type()}:`, m.text().slice(0, 1200)));
  await page.goto(`${server.url}?detail=${detail}`, { waitUntil: "load" });
  const opening = name === "opening";
  const root = opening ? "#top" : `#fig-${name}`;
  await page.locator(root).scrollIntoViewIfNeeded();
  await page.waitForSelector(opening ? "[data-stage].live" : `${root}[data-staged]`, { timeout: 90_000 }).catch(() => console.log("The stage did not open."));
  await page.addStyleTag({ content: `.top,body::after{display:none!important}.reveal{opacity:1!important;transform:none!important}${bare ? ".desk,.view,.nudge,.lab>footer,.hero-copy,.console-wrap{visibility:hidden!important}.hero .stage::after{display:none}" : ""}` });
  mkdirSync(dirname(resolve(out)), { recursive: true });
  for (const [i, state] of (states.length ? states : ["{}"]).entries()) {
    if (opening) {
      const { minute, play, break: key } = JSON.parse(state) as { minute?: number; play?: number; break?: string };
      if (key) {
        await page.click(`[data-key="${key}"]`);
        await page.waitForFunction(() => !document.querySelector(".hero.busy"));
      }
      if (minute !== undefined)
        await page.evaluate((m) => {
          const bar = document.querySelector<HTMLInputElement>("[data-scrub]")!;
          bar.value = String(m);
          bar.dispatchEvent(new Event("input"));
        }, minute);
      if (play) {
        await page.click('[data-play][aria-label="Play"]').catch(() => {});
        await page.waitForTimeout(play * 1000);
      }
    } else await page.evaluate(
      ([at, set]) => {
        const el = document.querySelector<HTMLElement>(at)!;
        el.scrollIntoView({ block: "start", behavior: "instant" });
        const press = document.createElement("i");
        press.hidden = true;
        press.dataset.set = set;
        el.append(press);
        press.click();
        press.remove();
      },
      [root, state] as const,
    );
    const box = (await page.locator(`${root} canvas`).boundingBox())!;
    const [x, y] = [box.x + box.width / 2, box.y + Math.min(box.height, height) / 2];
    if (!i && drag) {
      const [dx, dy] = drag.split(" ").map(Number) as [number, number];
      await page.mouse.move(x, y);
      await page.mouse.down();
      await page.mouse.move(x + dx, y + dy, { steps: 6 });
      await page.mouse.up();
    }
    if (!i && zoom !== 1)
      await page.evaluate(([at, k]) => document.querySelector(`${at} canvas`)!.dispatchEvent(new WheelEvent("wheel", { deltaY: Math.log(k) * 100, ctrlKey: true, bubbles: true, cancelable: true })), [root, zoom] as const);
    await page.waitForTimeout(after * 1000);
    const cost = (await page.locator(opening ? "[data-stage]" : `${root} [data-stage3]`).getAttribute("data-cost"))?.split(" ").map(Number);
    const file = i ? out.replace(/(\.\w+)$/, `-${i + 1}$1`) : out;
    writeFileSync(file, await page.screenshot({ type: file.endsWith(".jpg") ? "jpeg" : "png" }));
    console.log(`${file} ${state}: ${cost ? `${cost[0]} draw calls and ${cost[1]!.toLocaleString("en-US")} triangles a frame with shadows, ${cost[2]!.toFixed(0)} frames a second` : "nothing moved"}`);
  }
} catch (e) {
  console.log("failed:", e instanceof Error ? e.message : e);
  process.exitCode = 1;
} finally {
  // Chrome can take a minute to put a heavy scene away. Leaving ends it too.
  await Promise.race([browser.close(), new Promise((done) => setTimeout(done, 3000))]);
  void server.stop(true);
  process.exit(process.exitCode);
}
