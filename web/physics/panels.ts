/**
 * Opens every panel with a machine in Chrome and tells whether its simulations run, keep up with the clock and leave the
 * drawing alone: `bun physics/panels.ts <folder>` after `bun run physics`.
 *
 *   --only mixer,kiln   just these panels       --phone   a phone's screen and coarser machines
 *   --slow 4            a slower processor      --dwell 5 seconds to watch each view
 *   --built             the panels already lie in <folder>, one folder each, built with ONLY=<panel>
 *
 * For each view it prints what the drawing worker's frames took, and for each simulation how many reports came a second,
 * the longest wait for one, and how fast it ran against the clock. It keeps a picture of each view in <folder>. It ends
 * with 1 if a simulation is missing, stopped, or slower than nine tenths of the clock.
 */
import { join, resolve } from "node:path";
import { chromium } from "playwright-core";

/** Views to look at, with the simulations that must run in each. */
const PANELS: Record<string, Record<string, string[]>> = {
  mixer: { work: ["drum"], drum: ["drum"], road: ["truck"] },
  crossing: { bridge: ["bridge", "truck"], truss: ["bridge", "truck"], truck: ["bridge", "truck"], walk: ["bridge", "truck"] },
  pour: { site: ["boom", "crane", "drum"], deck: ["boom"], pump: ["boom", "drum"], crane: ["crane"] },
  kiln: { fire: ["grains"], nodules: ["grains"] },
};
/** Between asking for a view and watching it, s. */
const SETTLE = 3;
/** Panels whose trees sway. */
const TREES = ["mixer", "crossing", "pour"];

const argv = process.argv.slice(2);
const has = (name: string) => argv.includes(`--${name}`);
const value = (name: string, or: string) => (has(name) ? argv[argv.indexOf(`--${name}`) + 1]! : or);
const folder = resolve(argv[0] ?? "");
if (!argv[0] || argv[0].startsWith("--")) throw Error("usage: bun physics/panels.ts <folder> [--only a,b] [--phone] [--slow n] [--dwell s] [--built]");
const phone = has("phone");
const dwell = Number(value("dwell", "5"));

/** One simulation, as the thread that draws sees it. Clock times in ms. */
interface World {
  name: string;
  made: number;
  /** It was handed the module that the page compiled, not its address. */
  shared?: boolean;
  came: number[];
  at: number[];
  errors: string[];
  over: boolean;
}
interface Drawer {
  worlds: World[];
  frames: [at: number, took: number][];
}

/** Runs in the drawing worker before a stage opens there: counts its frames and listens to the workers it starts. */
function listen() {
  const here = self as unknown as Drawer & { Worker: typeof Worker; requestAnimationFrame(f: (now: number) => void): void };
  here.worlds = [];
  here.frames = [];
  // The page ends this worker at its first error, so the words have to be out before that.
  self.addEventListener("error", (e) => console.error(e.error?.stack ?? e.message));
  let last = 0;
  const tick = (now: number) => {
    if (last) here.frames.push([now, now - last]);
    last = now;
    here.requestAnimationFrame(tick);
  };
  here.requestAnimationFrame(tick);
  here.Worker = class extends here.Worker {
    readonly world: World;
    constructor(url: string | URL, options?: WorkerOptions) {
      super(url, options);
      const world: World = { name: options?.name?.replace("fconc-", "") ?? "trees", made: performance.now(), came: [], at: [], errors: [], over: false };
      here.worlds.push((this.world = world));
      this.addEventListener("message", ({ data }) => {
        if (data.error) return void world.errors.push(String(data.error));
        world.came.push(performance.now());
        world.at.push(data.at ?? 0);
      });
      this.addEventListener("error", (e) => void world.errors.push(e.message));
    }
    override postMessage(message: any, more?: any) {
      if (message.wasm) this.world.shared = message.wasm instanceof WebAssembly.Module;
      super.postMessage(message, more);
    }
    override terminate() {
      this.world.over = true;
      super.terminate();
    }
  };
}

const faults: string[] = [];
const fault = (what: string) => {
  faults.push(what);
  console.log(`  FAULT ${what}`);
};
const spread = (all: number[]) => {
  const d = [...all].sort((a, b) => a - b);
  const under = (share: number) => d[Math.min(d.length - 1, Math.floor(share * d.length))]!.toFixed(1);
  return d.length ? `usual ${under(0.5)} ms, 95 % under ${under(0.95)}, slowest ${under(1)}` : "none";
};

const serve = (root: string) =>
  Bun.serve({
    port: 0,
    hostname: "localhost",
    async fetch(request) {
      const path = decodeURIComponent(new URL(request.url).pathname);
      const file = Bun.file(join(root, path.endsWith("/") ? `${path}index.html` : path));
      return (await file.exists()) ? new Response(file) : new Response("", { status: 404 });
    },
  });
const browser = await chromium.launch({ channel: "chrome", args: ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"] });

async function visit(panel: string) {
  const out = join(folder, panel);
  if (!has("built")) {
    const built = Bun.spawnSync(["bun", join(import.meta.dir, "../src/build.ts")], { env: { ...process.env, ONLY: panel, OUT_DIR: out, ART: "1" }, stdout: "ignore", stderr: "inherit" });
    if (built.exitCode) return fault(`${panel}: the page did not build`);
  }
  const server = serve(out);
  let leaving = false;
  const [width, height] = phone ? [390, 844] : [1440, 900];
  const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: 2, hasTouch: phone, isMobile: phone });
  try {
    page.on("pageerror", (e) => fault(`${panel}: ${e.message}`));
    page.on("console", (m) => /error|warning/.test(m.type()) && !m.text().includes("404") && fault(`${panel}: ${m.text().slice(0, 300)}`));
    const drawing = page.waitForEvent("worker", { predicate: (w) => /drawer/.test(w.url()), timeout: 30_000 }).then(async (w) => (await w.evaluate(listen), w));
    if (has("slow")) await (await page.context().newCDPSession(page)).send("Emulation.setCPUThrottlingRate", { rate: Number(value("slow", "1")) });
    await page.goto(`http://localhost:${server.port}/?detail=${phone ? "light" : "full"}`, { waitUntil: "load" });
    const root = `#fig-${panel}`;
    await page.locator(root).scrollIntoViewIfNeeded();
    const drawer = await drawing;
    drawer.on("close", () => leaving || fault(panel + ": the worker that draws has ended"));
    await page.waitForSelector(`${root}[data-staged]`, { timeout: 90_000 });
    for (const [view, needs] of Object.entries(PANELS[panel]!)) {
      await page.evaluate(
        ([at, set]) => {
          const el = document.querySelector<HTMLElement>(at)!;
          el.scrollIntoView({ block: "start", behavior: "instant" });
          const press = Object.assign(document.createElement("i"), { hidden: true });
          press.dataset.set = set;
          el.append(press);
          press.click();
          press.remove();
        },
        [root, JSON.stringify({ view })] as const,
      );
      // Flying over to the view and starting its simulation take a moment.
      await page.waitForTimeout(SETTLE * 1000);
      const from = await drawer.evaluate(() => performance.now());
      await page.waitForTimeout(dwell * 1000);
      const seen = await drawer.evaluate((start) => {
        const { worlds, frames } = self as unknown as Drawer;
        return { worlds, frames: frames.filter(([at]) => at >= start) };
      }, from);
      const long = seen.frames.filter(([, ms]) => ms > 50).map(([at, ms]) => ` (${ms.toFixed(0)} ms, ${((at - from) / 1000 + SETTLE).toFixed(1)} s after the view was asked for)`);
      console.log(`${panel}, ${view}: ${(seen.frames.length / dwell).toFixed(0)} frames a second, ${spread(seen.frames.map(([, ms]) => ms))}; ${long.length} over 50 ms${long.slice(0, 3).join()}`);
      await page.screenshot({ path: join(folder, `${panel}-${view}${phone ? "-phone" : ""}.png`) });
      const alive = seen.worlds.filter((w) => !w.over);
      for (const need of new Set([...needs, ...(TREES.includes(panel) ? ["trees"] : [])])) if (!alive.some((w) => w.name === need)) fault(`${panel}, ${view}: no ${need}`);
      for (const w of alive) {
        for (const e of w.errors.splice(0)) fault(`${panel}, ${view}: the ${w.name} stopped: ${e}`);
        const first = w.came.length ? `first report after ${(w.came[0]! - w.made).toFixed(0)} ms` : "no report yet";
        const own = w.shared ? "" : ", loaded a module of its own";
        const i = w.came.findIndex((t) => t >= from);
        if (w.name === "trees") {
          console.log(`  trees: ${first}, ${w.came.length} stretches so far${own}`);
          if (!w.came.length) fault(`${panel}, ${view}: the trees stand still`);
          continue;
        }
        const came = i < 0 ? [] : w.came.slice(i);
        const pace = came.length > 1 ? (w.at.at(-1)! - w.at[i]!) / ((came.at(-1)! - came[0]!) / 1000) : 0;
        const waits = came.slice(1).map((t, k) => t - came[k]!);
        if (came.length > 1) console.log(`  ${w.name}: ${first}, ${(came.length / dwell).toFixed(1)} reports a second, waits ${spread(waits)}; ${pace.toFixed(2)} times the clock${own}`);
        else console.log(`  ${w.name}: ${first}, at rest in this view${own}`);
        if (needs.includes(w.name) && pace < 0.9) fault(`${panel}, ${view}: the ${w.name} runs at ${pace.toFixed(2)} times the clock`);
      }
    }
  } catch (error) {
    fault(`${panel}: ${error instanceof Error ? error.message.split("\n")[0] : error}`);
  } finally {
    leaving = true;
    await Promise.race([page.close(), Bun.sleep(3000)]);
    void server.stop(true);
  }
}

for (const panel of value("only", Object.keys(PANELS).join()).split(",")) {
  if (PANELS[panel]) await visit(panel);
  else fault(`there is no panel ${panel}`);
}
console.log(faults.length ? `${faults.length} faults` : "every simulation runs and keeps up");
// Chrome can take a minute to put a heavy scene away. Leaving ends it too.
await Promise.race([browser.close(), Bun.sleep(3000)]);
process.exit(faults.length ? 1 : 0);
