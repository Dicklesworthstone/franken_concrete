/**
 * Watches a page the way an impatient reader does, and tells what stutters, jumps or flashes.
 *
 *   bun src/jank.ts https://franken-concrete.com/ [--phone | --tablet] [--slow 4] [--dwell 6] [--speed 1400] [--resize]
 *   bun src/jank.ts out            a folder built by src/build.ts, served from here
 *   bun src/jank.ts out --at /load/   another page of it than the front one
 *
 * It rests on the opening, scrolls to the end, and scrolls back up. For every frame it notes how long the last one took
 * and what each canvas on screen was showing when that frame reached the reader. It reports:
 *   frames   the usual, the slow and the slowest frame, and how many took over 50 ms
 *   stops    what ran in the longest ones, by script and function
 *   shifts   parts of the page that moved by themselves
 *   blanks   a canvas that had a picture and then showed none
 *   3D       how long each picture that a 3D stage asked for took to come, which the page's own frames say nothing about
 *   jumps    a canvas whose brightness changed at once by more than motion explains, while the page stood still
 * `--slow` slows the processor down as many times. `--resize` also changes the window's size, or turns the tablet, which is where canvases blink.
 * `--own` takes the drawing worker away, and `--webkit` watches in the engine of Safari and `--firefox` in Firefox, where long stops are not told.
 * `--window` opens a real window. Firefox puts a page together on the processor when it has none, which no reader's does.
 * `--look --keep <folder>` keeps the pictures on both sides of a jump.
 */
import { existsSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { chromium, firefox, webkit, type Worker } from "playwright-core";

const args = process.argv.slice(2);
const has = (k: string) => args.includes(`--${k}`);
const num = (k: string, or: number) => (has(k) ? Number(args[args.indexOf(`--${k}`) + 1]) : or);
const where = args[0];
if (!where) throw Error("usage: bun src/jank.ts <address or folder> [--phone | --tablet] [--slow n] [--dwell s] [--speed px/s] [--resize]");
const phone = has("phone");
const tablet = has("tablet");
const touch = phone || tablet;
const [width, height] = phone ? [390, 844] : tablet ? [820, 1180] : [1440, 900];

let address = where;
let close = () => {};
if (!/^https?:/.test(where)) {
  if (!existsSync(resolve(where, "index.html"))) throw Error(`${where} has no index.html`);
  process.env.OUT_DIR = resolve(where);
  const server = (await import("./serve")).serve(0);
  address = new URL(has("at") ? args[args.indexOf("--at") + 1]! : "/", server.url).href;
  close = () => void server.stop(true);
}

const browser = has("webkit") ? await webkit.launch() : has("firefox") ? await firefox.launch({ headless: !has("window") }) : await chromium.launch({ channel: "chrome", args: ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"] });
try {
  const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: phone ? 3 : 2, hasTouch: touch, isMobile: touch && !has("firefox") });
  page.on("pageerror", (e) => console.log("error:", e.message));
  page.on("console", (m) => /error|warning/.test(m.type()) && console.log(`${m.type()}:`, m.text().slice(0, 300)));
  // As in a browser that has no drawing in workers: the page then draws for itself.
  if (has("own")) await page.addInitScript(() => delete (HTMLCanvasElement.prototype as any).transferControlToOffscreen);
  const drawers: Worker[] = [];
  page.on("worker", (w) => {
    if (!/drawer/.test(w.url())) return;
    drawers.push(w);
    void w
      .evaluate(() => {
        const here = self as any;
        here.gaps = [] as [number, number][];
        // Only what a scene asked for can come late. While nothing on screen moves, no picture is missed.
        const real = here.requestAnimationFrame.bind(here);
        let [frame, start, since, drawing] = [0, 0, 0, false];
        here.requestAnimationFrame = (draw: (now: number) => void) => {
          since ||= drawing ? start : performance.now();
          return real((now: number) => {
            if (now !== frame) {
              const at = performance.now();
              here.gaps.push([performance.timeOrigin + at, at - since]);
              [frame, start, since] = [now, at, 0];
            }
            drawing = true;
            draw(now);
            drawing = false;
          });
        };
      })
      .catch(() => {});
  });
  if (has("slow")) await (await page.context().newCDPSession(page)).send("Emulation.setCPUThrottlingRate", { rate: num("slow", 1) });
  await page.addInitScript(() => {
    const w = window as any;
    const log = (w.jank = { phase: "load", frames: [] as [string, number, number][], stops: [] as any[], shifts: [] as any[], blanks: [] as any[], jumps: [] as any[], contexts: 0, stalls: 0, live: [] as any[], starts: [] as [string, number][], pairs: [] as OffscreenCanvas[] });
    const P = HTMLCanvasElement.prototype as any;
    const real = P.getContext;
    const mine = new WeakSet();
    P.getContext = function (kind: string, ...a: any[]) {
      if (/webgl/.test(kind) && !mine.has(this)) {
        log.contexts++;
        mine.add(this);
      }
      return real.call(this, kind, ...a);
    };
    // Reading pixels back makes the page wait for the graphics card.
    const read = WebGL2RenderingContext.prototype.readPixels as any;
    WebGL2RenderingContext.prototype.readPixels = function (...a: any[]) {
      log.stalls++;
      return read.apply(this, a);
    };
    const watch = (type: string, f: (e: any) => void) => {
      try {
        new PerformanceObserver((l) => l.getEntries().forEach(f)).observe({ type, buffered: true });
      } catch {}
    };
    watch("long-animation-frame", (e) =>
      log.stops.push({ phase: log.phase, at: Math.round(e.startTime), ms: Math.round(e.duration), blocked: Math.round(e.blockingDuration), by: (e.scripts ?? []).map((s: any) => `${Math.round(s.duration)} ms ${s.invoker} ${s.sourceFunctionName || ""} ${(s.sourceURL || "").split("/").pop()}:${s.sourceCharPosition}`) }),
    );
    watch("layout-shift", (e) => e.hadRecentInput || log.shifts.push({ phase: log.phase, at: Math.round(e.startTime), by: +e.value.toFixed(4), what: (e.sources ?? []).slice(0, 3).map((s: any) => (s.node?.nodeType === 1 ? `${s.node.tagName.toLowerCase()}.${s.node.className?.baseVal ?? s.node.className}#${s.node.id}` : s.node?.nodeName)) }));
    const probe = document.createElement("canvas");
    [probe.width, probe.height] = [12, 8];
    const ink = probe.getContext("2d", { willReadFrequently: true })!;
    // Every dot of the canvas counts. The plain way looks at a few, and an edge that moves over one of them seems a flash.
    ink.imageSmoothingQuality = "high";
    const seen = new Map<Element, { mean: number; at: number; y: number; w: number; name: string }>();
    let [last, n] = [0, 0];
    let [before, after]: (OffscreenCanvas | undefined)[] = [];
    const tick = (now: number) => {
      requestAnimationFrame(tick);
      if (last) log.frames.push([log.phase, now, now - last]);
      last = now;
      if (!w.lookAtCanvases || ++n % w.lookAtCanvases) return;
      for (const c of document.querySelectorAll("canvas")) {
        const box = c.getBoundingClientRect();
        if (box.bottom < 80 || box.top > innerHeight - 80 || !c.width || getComputedStyle(c).opacity === "0") {
          seen.delete(c);
          continue;
        }
        ink.fillStyle = "#000";
        ink.fillRect(0, 0, 12, 8);
        try {
          ink.drawImage(c, 0, 0, 12, 8);
        } catch {
          continue;
        }
        const px = ink.getImageData(0, 0, 12, 8).data;
        let sum = 0;
        for (let i = 0; i < px.length; i += 4) sum += px[i]! * 0.3 + px[i + 1]! * 0.59 + px[i + 2]! * 0.11;
        const mean = sum / 96;
        const was = seen.get(c);
        const name = c.closest("[id]")?.id ?? c.className;
        // With `--keep`, the picture before a jump and the one after it are kept, half the size.
        if (w.keepJumps) {
          const kept = new OffscreenCanvas(c.width >> 1, c.height >> 1);
          kept.getContext("2d")!.drawImage(c, 0, 0, kept.width, kept.height);
          [before, after] = [after, kept];
        }
        if (was && was.mean > 6 && mean < 1.5) log.blanks.push({ phase: log.phase, at: Math.round(now), name });
        else if (was && Math.abs(was.y - box.y) < 1 && was.w === box.width && Math.abs(mean - was.mean) > Math.max(5, was.mean * 0.12)) {
          log.jumps.push({ phase: log.phase, at: Math.round(now), name: `${name} ${document.querySelector("[data-clock]")?.textContent ?? ""}`, from: +was.mean.toFixed(1), to: +mean.toFixed(1) });
          if (before && after && log.pairs.length < 6) log.pairs.push(before, after);
        }
        seen.set(c, { mean, at: now, y: box.y, w: box.width, name });
      }
    };
    requestAnimationFrame(tick);
  });

  let sent = 0;
  let files = 0;
  page.on("requestfinished", async (r) => {
    const s = await r.sizes().catch(() => undefined);
    files++;
    sent += s?.responseBodySize ?? 0;
  });
  const phase = (name: string) =>
    page.evaluate((n) => {
      const log = (window as any).jank;
      log.phase = n;
      log.starts.push([n, performance.timeOrigin + performance.now()]);
    }, name);
  /** Scrolls at a steady speed, as a finger on a wheel does. */
  const travel = (to: "end" | "top", speed: number) =>
    page.evaluate(
      ([to, speed]) =>
        new Promise<void>((done) => {
          document.documentElement.style.scrollBehavior = "auto";
          let was = performance.now();
          const go = (now: number) => {
            const dy = ((now - was) / 1000) * (speed as number) * (to === "end" ? 1 : -1);
            was = now;
            const y = scrollY;
            scrollTo(0, y + dy);
            if (to === "end" ? y + innerHeight >= document.documentElement.scrollHeight - 2 : y <= 1) return done();
            requestAnimationFrame(go);
          };
          requestAnimationFrame(go);
        }),
      [to, speed] as const,
    );

  // Half of the visits are timed, and half look at the canvases, since looking takes time of its own.
  const looking = has("look");
  if (looking) await page.addInitScript((keep) => void Object.assign(window, { lookAtCanvases: 1, keepJumps: keep }), has("keep"));
  await page.goto(address, { waitUntil: "load", timeout: 60_000 });
  // Only the front page begins with a scene.
  if (await page.locator("[data-stage]").count()) await page.waitForSelector("[data-stage].live", { timeout: 30_000 }).catch(() => console.log("the opening's scene did not come alive"));
  const liveAt = await page.evaluate(() => Math.round(performance.now()));
  const loaded = sent;
  await phase("opening");
  await page.waitForTimeout(num("dwell", 6) * 1000);
  await phase("down");
  await travel("end", num("speed", 1400));
  await phase("up");
  await travel("top", num("speed", 1400) * 1.6);
  if (has("resize")) {
    await phase("resize");
    for (const [dw, dh] of phone ? [[0, -90], [0, 0], [0, -90], [0, 0]] : tablet ? [[360, -360], [0, 0], [360, -360], [0, 0]] : [[-60, 0], [-160, -40], [-300, 0], [0, 0]]) {
      await page.setViewportSize({ width: width + dw!, height: height + dh! });
      await page.waitForTimeout(350);
    }
  }

  const gaps = (await Promise.all(drawers.map((w) => w.evaluate(() => (self as any).gaps as [number, number][]).catch(() => [])))).flat();
  if (has("keep")) {
    const folder = args[args.indexOf("--keep") + 1]!;
    const files: string[] = await page.evaluate(() =>
      Promise.all(
        ((window as any).jank.pairs as OffscreenCanvas[]).map(async (c) => {
          const url = new FileReader();
          url.readAsDataURL(await c.convertToBlob({ type: "image/jpeg", quality: 0.9 }));
          await new Promise((done) => (url.onload = done));
          return (url.result as string).split(",")[1]!;
        }),
      ),
    );
    files.forEach((f, i) => writeFileSync(resolve(folder, `jump-${(i >> 1) + 1}-${i % 2 ? "after" : "before"}.jpg`), Buffer.from(f, "base64")));
  }
  const log = await page.evaluate(() => ({ ...(window as any).jank, pairs: 0, origin: performance.timeOrigin, height: document.documentElement.scrollHeight, canvases: document.querySelectorAll("canvas").length, nodes: document.querySelectorAll("*").length }));
  console.log(`${address} ${phone ? "phone" : tablet ? "tablet" : "desktop"}${has("slow") ? `, processor ${num("slow", 1)}x slower` : ""}`);
  console.log(`  opening alive after ${liveAt} ms with ${(loaded / 1e6).toFixed(2)} MB; ${(sent / 1e6).toFixed(2)} MB in ${files} files at the end; page ${log.height} px, ${log.nodes} elements, ${log.canvases} canvases, ${log.contexts} WebGL contexts, ${log.stalls} waits for the graphics card`);
  for (const p of ["load", "opening", "down", "up", "resize"]) {
    const d = log.frames.filter((f: any) => f[0] === p).map((f: any) => f[2]).sort((a: number, b: number) => a - b);
    if (!d.length) continue;
    const q = (s: number) => d[Math.min(d.length - 1, Math.floor(d.length * s))].toFixed(0);
    console.log(`  ${p.padEnd(8)} ${String(d.length).padStart(5)} frames: usual ${q(0.5)} ms, 95% under ${q(0.95)}, 99% under ${q(0.99)}, slowest ${d.at(-1).toFixed(0)}; ${d.filter((x: number) => x > 50).length} over 50 ms`);
  }
  if (gaps.length) {
    const starts = log.starts as [string, number][];
    starts.forEach(([p, from], i) => {
      const d = gaps.filter(([t]) => t >= from && t < (starts[i + 1]?.[1] ?? Infinity)).map((g) => g[1]).sort((a, b) => a - b);
      if (!d.length) return;
      const q = (s: number) => d[Math.min(d.length - 1, Math.floor(d.length * s))]!.toFixed(0);
      const slow = gaps.filter(([t, ms]) => ms > 50 && t >= from && t < (starts[i + 1]?.[1] ?? Infinity)).map(([t, ms]) => `${ms.toFixed(0)} at ${Math.round(t - log.origin)}`);
      console.log(`  3D ${p.padEnd(8)} ${String(d.length).padStart(5)} frames: usual ${q(0.5)} ms, 95% under ${q(0.95)}, 99% under ${q(0.99)}, slowest ${d.at(-1)!.toFixed(0)}; ${slow.length} over 50 ms${slow.length ? ` (${slow.slice(0, 20).join(", ")})` : ""}`);
    });
  }
  const top = log.stops.sort((a: any, b: any) => b.ms - a.ms).slice(0, num("stops", 10));
  for (const s of top) console.log(`  stop ${s.ms} ms while ${s.phase} at ${s.at}: ${s.by.slice(0, 3).join(" | ") || "no script: layout, paint or graphics"}`);
  const total = log.shifts.reduce((a: number, s: any) => a + s.by, 0);
  console.log(`  layout shifts: ${total.toFixed(3)} in ${log.shifts.length}`);
  for (const s of log.shifts.sort((a: any, b: any) => b.by - a.by).slice(0, 6)) console.log(`    ${s.by} while ${s.phase}: ${s.what.join(", ")}`);
  if (looking) {
    for (const kind of ["blanks", "jumps"] as const) {
      const by = new Map<string, any[]>();
      for (const b of log[kind]) by.set(`${b.phase} ${b.name}`, [...(by.get(`${b.phase} ${b.name}`) ?? []), b]);
      console.log(`  ${kind}: ${log[kind].length}`);
      for (const [k, v] of by) console.log(`    ${k}: ${v.length} (${v.slice(0, 5).map((x) => (kind === "jumps" ? `${x.from}>${x.to} at ${x.at}` : `at ${x.at}`)).join(", ")})`);
    }
  }
} finally {
  // Chrome can take a minute to put a heavy scene away. Leaving ends it too.
  await Promise.race([browser.close(), new Promise((done) => setTimeout(done, 3000))]);
  close();
  process.exit();
}
