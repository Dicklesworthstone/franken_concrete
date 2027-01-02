/**
 * Uses the site the way a visitor would, in Chrome, WebKit and Firefox: works every control of every figure to both ends,
 * breaks the morning, runs every command in the terminal, and looks for sideways scrolling, accessibility faults, idle
 * animation and anything sent to another host.
 *
 *   bun run smoke                     the build in out/
 *   bun run smoke https://…           a site that is already up
 *   PART="WebKit figures" bun run smoke   only the jobs whose names begin so, to run parts side by side
 *   TELL=1 bun run smoke              names each part as it starts and ends
 */
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { chromium, firefox, webkit, type Browser, type BrowserContext, type BrowserContextOptions, type Locator, type Page } from "playwright-core";
import { fixtures } from "./data";
import { serve } from "./serve";

const given = process.argv[2];
const server = given ? undefined : serve(0);
const base = given?.replace(/\/$/, "") ?? server!.url.origin;
const axe = readFileSync(join(import.meta.dir, "../node_modules/axe-core/axe.min.js"), "utf8");
const faults: string[] = [];
const notes: string[] = [];
const expect = (ok: unknown, what: string) => void (ok || faults.push(what));

const PHONE: BrowserContextOptions = { viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, hasTouch: true };
const DESK: BrowserContextOptions = { viewport: { width: 1440, height: 900 } };

/** Runs in the page: a scene's label is made in the corner and told its place later, and until then nobody may see it. */
const watchLabels = () =>
  new MutationObserver((all) => {
    for (const { target, addedNodes } of all)
      if ((target as Element).matches?.("[data-pins]"))
        for (const el of addedNodes) if (el instanceof HTMLElement && !el.style.transform && +getComputedStyle(el).opacity > 0.02) console.error(`the label “${el.textContent}” can be seen before it has a place`);
  }).observe(document, { childList: true, subtree: true });

async function visit(browser: Browser, name: string, path: string, options: BrowserContextOptions, ...first: (() => void)[]) {
  const context = await browser.newContext(options);
  for (const f of [watchLabels, ...first]) await context.addInitScript(f);
  const page = await context.newPage();
  page.setDefaultTimeout(30_000);
  const asked: string[] = [];
  // From the moment a reader leaves until the next page is there, WebKit refuses the old one whatever it asks for: a script, a
  // fetch (it speaks of access control) or a worker (which fails without a word). Tried: only then. On a page that stays it is a fault.
  const cutOff: Promise<unknown>[] = [];
  const refused = (text: string) =>
    name.startsWith("WebKit") && (text === "Importing a module script failed." || (text.includes(` ${base}/`) && /due to access control checks\.$/.test(text)) || /^The \w+ stopped\. undefined$/.test(text));
  const unlessLeft = (fault: string) => {
    const from = page.url().split("#")[0];
    const left = page.waitForEvent("framenavigated", { predicate: (f) => f === page.mainFrame() && f.url().split("#")[0] !== from, timeout: 10_000 });
    cutOff.push(left.catch((e: Error) => /has been closed/.test(e.message) || faults.push(fault)));
  };
  page.on("pageerror", (e) => {
    // Playwright takes a refusal for an error with a name, and cuts it at its first colon. The stack has all of it.
    const whole = e.stack?.split("\n")[0] ?? "";
    const fault = `${name} ${page.url().slice(base.length)}: ${e.message}${whole ? ` (${whole.slice(0, 200)})` : ""}`;
    if (refused(e.message) || refused(whole)) unlessLeft(fault);
    else faults.push(fault);
  });
  page.on("crash", () => faults.push(`${name} ${path}: the page crashed`));
  // WebKit fetches pages ahead only over HTTPS, which the site has and this server hasn't.
  // Playwright puts a script of its own into every worker in Firefox, and it complains when the reader leaves while that loads.
  const cut = (text: string) => /^\[JavaScript Error: "NS_BINDING_ABORTED: " \{file: "chrome:\/\/juggler\//.test(text) || (base.startsWith("http:") && text === "Prefetch request denied: URL must be secure (HTTPS)");
  // A machine whose engine gives up says so in a warning. So does a browser of a shader that doesn't compile, and what it should draw is missing.
  page.on("console", (m) => {
    const text = m.text();
    if (cut(text) || (m.type() !== "error" && !/^The \w+ stopped\.|^The fine ground|program not valid|no valid shader program/.test(text))) return;
    const fault = `${name}: console: ${text.slice(0, 200)}`;
    if (refused(text)) unlessLeft(fault);
    else faults.push(fault);
  });
  page.on("request", (r) => {
    asked.push(r.url());
    // Cloudflare adds its own visit counter to the live site. The build has none.
    if (given && r.url().startsWith("https://static.cloudflareinsights.com/")) return;
    if (!r.url().startsWith(base) && !/^(blob|data):/.test(r.url())) faults.push(`${name}: asked another host for ${r.url()}`);
  });
  await page.goto(base + path, { waitUntil: "load" });
  return { page, asked, done: () => Promise.all(cutOff).then(() => context.close()) };
}

/** Works each control of a figure to both ends and checks what the figure says each time. */
async function work(page: Page, name: string, id: string) {
  const fig = page.locator(`#fig-${id}`);
  // What stands below a figure stays where it is when the figure comes alive in front of the reader.
  const tall = () => fig.evaluate((el) => el.getBoundingClientRect().height);
  await page.waitForFunction((i) => !document.querySelector(`#fig-${i}`)!.closest(".sec:not(.laid)"), id);
  const drawn = await tall();
  await fig.scrollIntoViewIfNeeded();
  await listens(page, id);
  // The kiln's simulation is that of its nodules, and runs only while they are looked at.
  if (MACHINES.includes(id) && id !== "kiln") {
    const asked = performance.now();
    const came = await page.waitForSelector(`#fig-${id} [data-chip].on`, { timeout: 60_000 }).then(() => true, () => false);
    const s = (performance.now() - asked) / 1000;
    if (process.env.TELL) console.log(`  ${name} ${id}: reported after ${s.toFixed(1)} s`);
    if (!came || s > 20) notes.push(`${name} ${id}: the scene reported ${came ? `only after ${s.toFixed(0)} s` : "nothing within a minute"}`);
  }
  const alive = await tall();
  expect(Math.abs(alive - drawn) < 1, `${name} ${id}: grows from ${Math.round(drawn)} to ${Math.round(alive)} px when it comes alive`);
  // A scene may be alive before the first measure. So the chip says once more what it said before.
  const jump = await fig.evaluate((el) => {
    const chip = el.querySelector<HTMLElement>("[data-chip].on");
    if (!chip) return 0;
    const [text, high] = [chip.textContent, el.getBoundingClientRect().height];
    chip.classList.remove("on");
    chip.textContent = "Real dimensions";
    const was = el.getBoundingClientRect().height;
    chip.classList.add("on");
    chip.textContent = text;
    return high - was;
  });
  expect(Math.abs(jump) < 1, `${name} ${id}: its chip moves the page by ${jump.toFixed(0)} px when the scene comes alive`);
  // On one column the scene stays in sight and its controls and answer pass under it.
  const above = await fig.evaluate((el) => {
    const stage = el.querySelector<HTMLElement>("[data-stage3]");
    if (!stage || getComputedStyle(stage).position !== "sticky") return [];
    const place = stage.closest(".place")!;
    const [found, from, { top, bottom }] = [new Set<string>(), scrollY, place.getBoundingClientRect()];
    for (let y = top + from; y < bottom + from; y += 60) {
      scrollTo({ top: y, behavior: "instant" });
      const box = stage.getBoundingClientRect();
      for (let i = 1; i < 8; i++)
        for (let k = 1; k < 24; k++) {
          const hit = document.elementFromPoint(box.left + (box.width * i) / 8, box.top + (box.height * k) / 24);
          if (hit && place.contains(hit) && !stage.contains(hit)) found.add(hit.textContent!.trim().slice(0, 30) || hit.outerHTML.slice(0, 60));
        }
    }
    scrollTo({ top: from, behavior: "instant" });
    return [...found];
  });
  expect(!above.length, `${name} ${id}: passes over its scene: ${above.slice(0, 4).join(", ")}`);
  const settle = async (what: string) => {
    // The class goes on in the same turn as the control's event, so its absence means the answer is in.
    await page.waitForFunction((i) => !document.querySelector(`#fig-${i}`)!.classList.contains("busy"), id);
    // Measured on what the frame holds: the ticks drawn at the frame's own corners stand outside it on purpose.
    const seen = await fig.evaluate((el) => ({
      failed: el.classList.contains("failed"),
      text: el.textContent ?? "",
      // A scene cuts off what is outside it, and hides any label that would cross its edge.
      wide: Math.max(...[...el.children].map((c) => Math.max(c.matches(".stage3") ? 0 : c.scrollWidth - c.clientWidth, c.getBoundingClientRect().right - el.getBoundingClientRect().right))),
      cut: [...el.querySelectorAll<HTMLElement>(".pin")]
        .filter((p) => {
          const [own, box] = [p.getBoundingClientRect(), p.closest(".stage3")!.getBoundingClientRect()];
          return p.style.opacity === "1" && (own.left < box.left - 1 || own.right > box.right + 1 || own.top < box.top - 1);
        })
        .map((p) => p.textContent),
      // A label placed by percent lands beside its drawing when the drawing has lost its width.
      out: [...el.querySelectorAll<HTMLElement>(".view")].flatMap((view) => {
        const box = view.getBoundingClientRect();
        return [...view.querySelectorAll("*")]
          .filter((e) => [...e.childNodes].some((n) => n.nodeType === 3 && n.textContent!.trim()) && e.checkVisibility({ opacityProperty: true }))
          .filter((e) => e.getBoundingClientRect().left < box.left - 2 || e.getBoundingClientRect().right > box.right + 2)
          .map((e) => e.textContent!.trim().slice(0, 40));
      }),
      over: [...el.querySelectorAll<HTMLElement>(".view")].flatMap((view) => {
        // Where the labels come to rest, and not where they are on their way.
        for (const a of view.getAnimations({ subtree: true })) if (a instanceof CSSTransition) a.finish();
        const words: { text: string; of: Element; at: DOMRect }[] = [];
        const all = document.createTreeWalker(view, NodeFilter.SHOW_TEXT);
        for (let n = all.nextNode(); n; n = all.nextNode()) {
          const of = n.parentElement!;
          // The headings of a table that reads as cards are there for a screen reader only.
          if (!n.textContent!.trim() || of.closest("thead, caption") || !of.checkVisibility({ opacityProperty: true })) continue;
          const range = document.createRange();
          range.selectNodeContents(n);
          for (const at of range.getClientRects()) words.push({ text: n.textContent!.trim().slice(0, 24), of, at });
        }
        return words.flatMap((a, i) =>
          words
            .slice(i + 1)
            .filter((b) => {
              const wide = Math.min(a.at.right, b.at.right) - Math.max(a.at.left, b.at.left);
              const high = Math.min(a.at.bottom, b.at.bottom) - Math.max(a.at.top, b.at.top);
              return a.of !== b.of && wide > 1.5 && high > 0.35 * Math.min(a.at.height, b.at.height);
            })
            .map((b) => `“${a.text}” and “${b.text}”`),
        );
      }),
    }));
    expect(!seen.failed, `${name} ${id}: failed after ${what}`);
    expect(!/undefined|NaN|\[object|Infinity/.test(seen.text), `${name} ${id}: a broken value after ${what}`);
    expect(seen.wide <= 1, `${name} ${id}: ${seen.wide}px too wide after ${what}`);
    expect(!seen.out.length, `${name} ${id}: outside its panel after ${what}: ${seen.out.slice(0, 3).join(", ")}`);
    expect(!seen.over.length, `${name} ${id}: words over each other after ${what}: ${seen.over.slice(0, 2).join(", ")}`);
    expect(!seen.cut.length, `${name} ${id}: labels cut off after ${what}: ${seen.cut.join(", ")}`);
  };
  /** Where a control stands in its figure, for one beside the answer and not in it, and where everything above and round it does. */
  const place = (control: Locator) =>
    control.evaluate((el) => {
      if (!el.closest(".controls") || !el.checkVisibility()) return undefined;
      const fig = el.closest(".fig")!;
      const from = fig.getBoundingClientRect().top;
      const at = (e: Element) => {
        const r = e.getBoundingClientRect();
        return `${e.tagName.toLowerCase()}.${e.className} at ${(r.top - from).toFixed(0)}, ${r.height.toFixed(0)} high`;
      };
      return { top: el.getBoundingClientRect().top - from, parts: [...fig.querySelectorAll("header, header > *, .side, .desk, .say, .controls, .controls > *")].map(at) };
    });
  /** An answer must not move the control away from under the finger that is on it. */
  const stands = async (control: Locator, was: Awaited<ReturnType<typeof place>>, what: string) => {
    const now = await place(control);
    if (!was || !now) return;
    const first = was.parts.findIndex((p, i) => p !== now.parts[i]);
    expect(Math.abs(now.top - was.top) < 1.5, `${name} ${id}: ${what} moves by ${(now.top - was.top).toFixed(0)} px from under the finger (${first < 0 ? "and nothing else does" : `${was.parts[first]}, then ${now.parts[first]}`})`);
  };
  const slide = async (range: Locator, key: string) => {
    const was = await range.inputValue();
    const stood = await place(range);
    await range.focus();
    for (const end of ["Home", "End"]) {
      await range.press(end);
      await settle(`${key} ${end}`);
      await stands(range, stood, `${key} at its ${end === "Home" ? "least" : "most"}`);
    }
    await range.evaluate((el, v) => (((el as HTMLInputElement).value = v), el.dispatchEvent(new Event("input", { bubbles: true }))), was);
    await settle(`${key} back`);
  };
  const press = async (button: Locator) => {
    const stood = await place(button);
    await button.click();
    const what = `${await button.textContent()}`;
    await settle(what);
    await stands(button, stood, `the button “${what}”`);
  };
  const pick = async (select: Locator) => {
    for (const option of await select.locator("option").evaluateAll((all) => all.map((o) => (o as HTMLOptionElement).value))) {
      await select.selectOption(option);
      await settle(`choosing ${option}`);
    }
  };
  // Many controls show only in some views, so each is worked once, as soon as it shows. Sliders go first and the views last.
  const worked = new Set<string>();
  const controls = () =>
    fig.evaluate((el) =>
      ["input[type=range]", "button:not([data-key=view], [data-key=look])", "select", "button:is([data-key=view], [data-key=look])"].flatMap((kind) =>
        [...el.querySelectorAll<HTMLElement>(kind)]
          .filter((c) => c.dataset.key)
          .map((c) => ({ kind, key: c.dataset.key!, at: `${kind}[data-key="${c.dataset.key}"]${c.dataset.value === undefined ? "" : `[data-value="${c.dataset.value}"]`}`, shows: c.checkVisibility() }))
          // Two views may each have a button for the same thing.
          .map((c, i, all) => ({ ...c, at: `${c.at} >> nth=${all.slice(0, i).filter((o) => o.at === c.at).length}` })),
      ),
    );
  const waiting = async () => (await controls()).filter((c) => !worked.has(c.at));
  // A choice worked early may have hidden what stood beside it, so the choices are gone through again until some of it shows.
  const again = async () => {
    if (!(await waiting()).length) return;
    for (const c of (await controls()).filter((c) => c.shows && c.at.includes("[data-value="))) {
      const button = fig.locator(c.at);
      if (!(await button.isVisible())) continue;
      await press(button);
      const back = (await waiting()).find((w) => w.shows);
      if (back) return back;
    }
  };
  for (;;) {
    const next = (await waiting()).find((c) => c.shows) ?? (await again());
    if (!next) break;
    worked.add(next.at);
    const control = fig.locator(next.at);
    if (next.kind === "select") await pick(control);
    else if (next.kind.startsWith("button")) await press(control);
    else await slide(control, next.key);
  }
  const never = await waiting();
  expect(!never.length, `${name} ${id}: controls that no view shows: ${never.map((c) => c.at).join(", ")}`);
  // A simulation that cannot go on needs some seconds to find out: a truck once took fifteen to reach the corner that tipped it.
  if (moving.includes(id)) {
    const { view, ...sliders } = HARDEST[id]!;
    await fig.locator(`button[data-key=view][data-value=${view}]`).click();
    for (const [key, end] of Object.entries(sliders))
      await fig.locator(`input[data-key=${key}]`).evaluate((el, at) => {
        const range = el as HTMLInputElement;
        range.value = at === "max" ? range.max : range.min;
        range.dispatchEvent(new Event("input", { bubbles: true }));
      }, end);
    await page.waitForTimeout(20_000);
    await settle("its hardest work");
  }
  // A warmer pour is solved in the page, and the hottest hour is known when the solver is through with the five days.
  if (id === "column" && (await fig.locator("input[data-key=placed]").count())) {
    await fig.locator("button[data-key=view][data-value=cut]").click();
    await fig.locator("button[data-key=tint][data-value=heat]").click();
    const hottest = async (placed: number, was = 0) => {
      await fig.locator("input[data-key=placed]").evaluate((el, at) => (((el as HTMLInputElement).value = `${at}`), el.dispatchEvent(new Event("input", { bubbles: true }))), placed);
      const says = () => Number(/Hottest it gets\s*(\d+)/.exec(document.querySelector("#fig-column .view")!.textContent!)?.[1] ?? 0);
      await page.waitForFunction((was) => ![0, was].includes(Number(/Hottest it gets\s*(\d+)/.exec(document.querySelector("#fig-column .view")!.textContent!)?.[1] ?? 0)), was, { timeout: 60_000 }).catch(() => {});
      await settle(`a pour at ${placed} °F`);
      return page.evaluate(says);
    };
    const cool = await hottest(50);
    const warm = await hottest(95, cool);
    expect(cool > 100 && cool < 130 && warm > 160 && warm < 175, `${name} column: poured at 50 °F it gets ${cool} °F hot, and at 95 °F ${warm}`);
    await fig.locator(".view [data-set]").click();
    await settle("the way back to 2010");
    expect(/The middle reached 152 °F/.test((await fig.locator("[data-say]").textContent()) ?? ""), `${name} column: there is no way back to the pour of 2010`);
  }
  // A machine draws by itself and asks the engine from its stage.
  if (MACHINES.includes(id)) return;
  const told = (await fig.locator("[data-exit]").textContent()) ?? "";
  // The tariff's answers come with the site, and its panel says so.
  if (id === "tariff") return expect(/worked out ahead/.test(told), `${name} ${id}: the panel doesn’t say that its answers are stored`);
  expect(/ran here in/.test(told), `${name} ${id}: the engine never ran in the page`);
}

/** The front page and the chapters' own, by address. A figure is tried where its chapter is, and the front page has some of them too. */
const CHAPTERS = ["/dispatch/", "/load/", "/strength/", "/kiln/", "/market/", "/proof/"];
const html = Object.fromEntries(await Promise.all(["/", ...CHAPTERS].map(async (path) => [path, await fetch(base + path).then((r) => r.text())] as const)));
const pageOf = (id: string) => CHAPTERS.find((path) => html[path]!.includes(`id="fig-${id}"`));
/** Goes to the page that a figure is on, unless it is the one that is open. */
async function turn(page: Page, path: string) {
  if (new URL(page.url()).pathname !== path) await page.goto(base + path, { waitUntil: "load" });
}
async function reach(page: Page, id: string) {
  await turn(page, pageOf(id)!);
  // WebKit goes nowhere when a script sends it to something in a section that has no height of its own yet, and on a busy
  // computer this one was sooner than the page. A reader who follows a link gets there: the page sees to that itself.
  await page.waitForFunction((i) => !document.querySelector(`#fig-${i}`)!.closest(".sec:not(.laid)"), id);
  await page.locator(`#fig-${id}`).scrollIntoViewIfNeeded();
}
/** The words of a label that the scene's edge or the bar cuts through. One of those fades, which takes a moment. */
async function sliced(page: Page, id: string) {
  const find = (id: string) => {
    const stage = document.querySelector(`#${id} .stage3`)!.getBoundingClientRect();
    const top = Math.max(stage.top, document.querySelector("header.top")!.getBoundingClientRect().bottom);
    const cut = [...document.querySelectorAll<HTMLElement>(`#${id} .pins > *`)].find((l) => {
      const r = l.getBoundingClientRect();
      return +getComputedStyle(l).opacity > 0.5 && ((r.bottom > stage.bottom + 1.5 && r.top < stage.bottom) || (r.top < top - 1.5 && r.bottom > top));
    });
    return cut?.textContent ?? "";
  };
  for (let tries = 0; tries < 10; tries++) {
    if (!(await page.evaluate(find, id))) return "";
    await page.waitForTimeout(150);
  }
  return page.evaluate(find, id);
}
/** Until a figure answers its controls. One that never does says where it was all that time. */
async function listens(page: Page, id: string) {
  await page.waitForSelector(`#fig-${id}[data-ready]`).catch(async (error) => {
    const how = await page.evaluate((id) => {
      const el = document.querySelector<HTMLElement>(`#fig-${id}`);
      const box = el?.getBoundingClientRect();
      return `${location.pathname}, ${document.visibilityState}, ${box ? `${Math.round(box.width)} by ${Math.round(box.height)} px at ${Math.round(box.top)} of ${innerHeight}` : "not on the page"}, ready ${el?.dataset.ready !== undefined}, ${document.querySelectorAll(":is(.sec, section.band:not(#why)):not(.laid)").length} sections not laid out`;
    }, id);
    throw Error(`${id} doesn’t listen (${how}): ${String(error).split("\n")[0]}`);
  });
}
/** Those that wait for the compiled engine to know their command. */
const LATER = ["fleet", "ownday", "trucks", "bills", "joules", "haul", "shock", "rerun", "fuel", "price", "stock", "closings", "stops", "bids", "drying", "swap", "heat", "setting", "wait", "aim", "early", "salt", "owners", "docks", "overhaul", "lasting", "grind", "tariff", "leftover", "dollar", "co2", "binds"].filter(pageOf);
const FIGURES = ["rescue", "bridges", "cubic", "country", ...LATER, "tape", "repair", "replan", "day", "bridge", "hose", "bare", "cores", "hours", "margin", "dependence", "season", "rawmix", "calcine", "slagfeed", "reserve", "tamper", "silo", "evidence"];
/** The scenes that need the physics module, which a build without it leaves out, and what asks the most of each. */
const HARDEST: Record<string, { view: string; [slider: string]: string }> = {
  crossing: { view: "bridge", yards: "max", mph: "max" },
  mixer: { view: "drum", yards: "max", slump: "min", rpm: "max" },
  plant: { view: "truck", yards: "max", moisture: "max" },
  pour: { view: "deck", strokes: "max", poured: "min", slump: "min", wind: "max" },
  kiln: { view: "nodules", rpm: "max", fill: "max" },
};
const MOVING = Object.keys(HARDEST);
const moving = MOVING.filter(pageOf);
if (moving.length < MOVING.length) notes.push(`Not on this site, for want of the physics module: ${MOVING.filter((id) => !moving.includes(id)).join(", ")}`);
expect(!moving.length || moving.length === MOVING.length, `the site has only some of the moving scenes: ${moving.join(", ")}`);
const MACHINES = ["breaks", "column", ...moving];
/** The ones with a scene to drag around in. */
const LABS = ["bridges", "bridge", "cubic", "country", "fleet", "haul", "heat", ...MACHINES];
const lostOnes = [...FIGURES, ...MACHINES].filter((id) => !pageOf(id));
expect(!lostOnes.length, `on no chapter's page: ${lostOnes.join(", ")}`);
const figures = (path: string, size: BrowserContextOptions) => async (browser: Browser, name: string) => {
  const v = await visit(browser, name, path, size);
  for (const id of [...FIGURES, ...MACHINES]) if (pageOf(id) === path) await work(v.page, name, id);
  await v.done();
};

async function morning(browser: Browser, name: string) {
  const v = await visit(browser, name, "/", DESK);
  const { page } = v;
  await page.waitForSelector(".stage.live", { timeout: 20_000 }).catch(() => notes.push(`${name}: the scene did not start within 20 s, so only its picture was tried`));
  // The physics module may come early: the first scenes run on it, in workers of their own.
  const engine = () => v.asked.some((u) => /\/fconc\.[^/]*wasm$/.test(u));
  expect(!engine(), `${name}: the engine was fetched before anybody touched anything`);
  // The picture that stands there first has to reach every edge of the window.
  for (const [width, height] of [[1920, 937], [2560, 1300], [3440, 1300], [5120, 1440], [961, 760], [844, 390], [820, 1180], [1440, 900]] as const) {
    await page.setViewportSize({ width, height });
    const bare = await page.evaluate(async () => {
      const img = document.querySelector<HTMLImageElement>(".hero .stage img")!;
      await new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)));
      await img.decode().catch(() => {});
      const [a, b] = [img, img.closest(".stage")!].map((e) => e!.getBoundingClientRect()) as [DOMRect, DOMRect];
      return a.left > b.left + 1 || a.right < b.right - 1 || a.top > b.top + 1 || a.bottom < b.bottom - 1 ? [a, b].map((r) => [r.left, r.right, r.top, r.bottom].map(Math.round).join(" ")).join(" in ") : "";
    });
    expect(!bare, `${name}: at ${width} × ${height} the picture behind the headline leaves an edge bare (${bare})`);
  }
  const say = page.locator(".hero [data-say]");
  const toggle = async (key: string) => {
    await page.locator(`.hero button[data-key=${key}]`).click();
    await page.waitForFunction(() => !document.querySelector(".hero")!.classList.contains("busy"));
    // The sentence gives the yards and the tally above it gives the money.
    return (await page.locator("[data-outcome]").textContent()) ?? "";
  };
  expect(/All 45 yards placed/.test((await say.textContent()) ?? ""), `${name}: the calm morning isn’t calm`);
  for (const [key, placed, cost] of [["outage", 29, "2,520"], ["posted", 30, "2,220"], ["permit", 29, "2,280"], ["driver", 31, "1,800"]] as const) {
    const said = await toggle(key);
    expect(said.includes(`${placed} of 45`) && said.includes(`$${cost}`), `${name}: ${key} says “${said}”`);
    await toggle(key);
  }
  expect(engine(), `${name}: the mornings were answered without the engine`);
  const range = page.locator("[data-scrub]");
  await range.focus();
  await range.press("End");
  expect((await page.locator("[data-clock]").textContent()) === "09:10", `${name}: the clock reads ${await page.locator("[data-clock]").textContent()} at the end`);
  // The recorded session steps through with the arrow keys.
  await page.locator("[data-session] [aria-selected=true]").focus();
  await page.keyboard.press("ArrowDown");
  expect(await page.locator("#turn-3-out").isVisible(), `${name}: the session doesn’t step on`);
  // Refusal search, by number, by word, and with nothing to find.
  await turn(page, "/proof/");
  const search = page.locator("[data-refusal-search]");
  const count = page.locator("[data-refusal-count]");
  // The mouse still lies where the last switch was, and scrolling can bring a square of the atlas under it.
  await page.mouse.move(2, 450);
  await search.fill("105");
  await page.waitForFunction(() => /of \d+/.test(document.querySelector("[data-refusal-count]")!.textContent!));
  expect(/FCONC-REF-105/.test((await page.locator("[data-refusal-list]").textContent()) ?? ""), `${name}: searching 105 misses it`);
  await search.fill("zzzz");
  await page.waitForFunction(() => /Nothing/.test(document.querySelector("[data-refusal-count]")!.textContent!));
  await search.fill("");
  await page.waitForFunction(() => /Six/.test(document.querySelector("[data-refusal-count]")!.textContent!));
  expect(await count.isVisible(), `${name}: the refusal count went away`);
  // The panel slides up by a square's height as it comes into view, which on a busy computer can still be going on.
  await page.waitForFunction(() => {
    const panel = document.querySelector("[data-atlas]")!.closest(".reveal")!;
    return panel.classList.contains("seen") && !panel.getAnimations().length;
  });
  // Pointing at a square shows its refusal for as long as the mouse is on it.
  await page.locator("[data-atlas] [data-ref='105']").hover();
  await page.waitForFunction(() => /pointing at/.test(document.querySelector("[data-refusal-count]")!.textContent!) && /FCONC-REF-105/.test(document.querySelector("[data-refusal-list]")!.textContent!)).catch(async () => {
    const seen = await page.evaluate(() => {
      const under = [...document.querySelectorAll<HTMLElement>("[data-ref]:hover")].map((e) => e.dataset.ref).join();
      return `“${document.querySelector("[data-refusal-count]")!.textContent}” over ${/FCONC-REF-\d+/.exec(document.querySelector("[data-refusal-list]")!.textContent!)?.[0]}, with the mouse on ${under || "no square"}`;
    });
    faults.push(`${name}: the mouse was put on square 105, and the page says ${seen}`);
  });
  await page.mouse.move(2, 450);
  await page.waitForFunction(() => /Six/.test(document.querySelector("[data-refusal-count]")!.textContent!));
  // A square of the atlas shows its refusal.
  await page.locator("[data-atlas] [data-ref='104']").click();
  await page.waitForFunction(() => /FCONC-REF-104/.test(document.querySelector("[data-refusal-list]")!.textContent!));
  // A square of the heat map sets the outage and the slow batches together.
  await reach(page, "day");
  await listens(page, "day");
  await page.locator("#fig-day [data-set]").first().click();
  await page.waitForFunction(() => /All 45 yards placed/.test(document.querySelector("#fig-day [data-say]")!.textContent!));
  // Dragging across a chart moves the control it stands for.
  for (const [id, key] of [["bridge", "pusher"], ["reserve", "p"]] as const) {
    await reach(page, id);
    const plot = page.locator(`#fig-${id} [data-drag]`);
    await plot.scrollIntoViewIfNeeded();
    await listens(page, id);
    const range = page.locator(`#fig-${id} [data-key=${key}]`);
    const was = await range.inputValue();
    const box = (await plot.boundingBox())!;
    await page.mouse.move(box.x + box.width * 0.4, box.y + box.height / 2);
    await page.mouse.down();
    await page.mouse.move(box.x + box.width * 0.9, box.y + box.height / 2, { steps: 4 });
    await page.mouse.up();
    expect(Number(await range.inputValue()) > Number(was), `${name}: dragging across ${id} leaves ${key} at ${was}`);
  }
  // Saving a figure's input gives a file the command accepts.
  await reach(page, "margin");
  await listens(page, "margin");
  const [file] = await Promise.all([page.waitForEvent("download"), page.locator("#fig-margin [data-do=save]").click()]);
  expect(JSON.parse(readFileSync((await file.path())!, "utf8")), `${name}: the saved input isn’t JSON`);
  await v.done();
}

/** The flagship figures: the numbers they open with, a scene that draws, and a press that changes the answer. */
async function labs(browser: Browser, name: string) {
  const v = await visit(browser, name, "/", DESK);
  const { page } = v;
  const said = async (id: string) => (await page.locator(`#fig-${id} [data-say]`).textContent()) ?? "";
  const opens: [string, RegExp][] = [
    ["rescue", /From \$2,220 lost to \$24/],
    ["bridges", /51 of 204 bridges/],
    ["bridge", /^Clear to load\..*All 16 checks pass/],
    ["hose", /^The ticket says 0\.442, and the drum is at 0\.465\. The sand brought 15\.6 gallons that nobody wrote down/],
    ["replan", /^Four loads to call about, and all 107 yards still get poured\. The north plant is down for an hour and six loads are already out or poured\. The morning ends 34 minutes later\./],
    ["bare", /^The last 4\.5 feet stay bare\. The four trucks brought 31\.6 of 32 yards, and low ground took 1\.0 more than planned\./],
    ["cores", /^The case stays open until the repair is done\. The cores average 3,433 psi, which is enough, but the weakest has 2,900 and needs 3,000\./],
    ["cubic", /\$54\.76 is the least/],
    ["slagfeed", /^37 kg less CO₂ for every tonne of clinker\. 100 kg of steel slag bring 37 kg of lime that has no carbon left, and the stone gives off 494 kg in place of 531\./],
    ["silo", /^10\.0 tons of cement are gone, about \$1,500\. The same 2\.5 tons are missing every week\. A scale that reads 0\.7% light is enough for that\./],
    ["country", /Bloomsdale, MO made 3\.57 to 3\.95/],
    ["breaks", /700 psi of margin over 4,000/],
    ["column", /^The middle reached 152 °F while a corner stood at 73\. FrankenSim solves the whole cross-section\./],
    ...([["binds", /^Buy America for cement and wet concrete does not apply on December 28, 2026\. It says: “wet concrete should not be considered a manufactured product/], ["co2", /^777 kg of CO₂ for a tonne of cement\. More than half of the plants that measured their stacks in 2019 gave off less\./], ["leftover", /^The small load is the best by the yard and the worst by the hour\. It leaves \$67 a yard, and \$124 for an hour of its truck\./], ["dollar", /^Plants took in \$112\.28 for each yard in 2022, and \$17\.85 of it was left over\./], ["docks", /^A cement ship lay at this dock for 59% of 2023\. Glacier Northwest in Seattle had 18 of them, and half stayed 12\.9 days or longer\./], ["lasting", /^The ship keeps cement in stock in 583 more of 1,000 plays\. It runs short in 326 with the ship and in 909 without it\./], ["tariff", /^The cheapest rule saves \$799,656 a year on one mill\. The year costs \$4,661,192\. Running until the silo is full costs \$5,460,848\./], ["grind", /^The power for 21 hours of grinding costs less than nothing\. The market pays \$738 for taking it, and 2 starts cost \$400\. Running until the silo is full would cost \$2,533\./], ["overhaul", /^Begin on January 8, and 48,868 more tons a year are there when they’re needed\. From April 9 the stock comes 78,042 tons short, and from January 8 only 29,174\./], ["ownday", /^With 15 trucks, crews wait 1\.4 hours a day in all\. The pour that suffers most is “mat, pier 4”: it stops for too long on 4 days in 100\. First come, first served, it would be 2\.5 hours\./], ["early", /^Expect about 4,300 psi on day 28\. Eight samples in ten end between 3,700 and 4,880\. About 31 in 100 end below the 4,000 specified\. The usual 70% rule would say 4,870, 570 psi more\./], ["owners", /^On December \d+, 2026, 22 owners had the country’s 96 cement plants\. CRH had 11 of them, in \d+ states\./], ["salt", /^After 10 years in the sea the salt is 0\.9 inches into the slag mix and more than 2 inches into yours\. It gets about 41% as deep, somewhere from 29 to 58%\./], ["aim", /^Aim at 4,298 psi, and 24 of 100 jobs see a low average of three\. At the rule’s 3,898 psi it’s 51\. When a low test costs \$10,000, 4,028 psi is the cheapest aim\./], ["setting", /^Mixed at 1 pm and 50 °F, this mix starts to set at about 9:15 pm and is hard at about 4 am the next day\./], ["joules", /^A tonne of clinker takes 3\.11 GJ of coal\. That’s 56 MJ less than the line as it was built\. In a year with a million tonnes of clinker that comes to about 5,000 tonnes less CO₂\./], ["bills", /^\$914\.00 was left off the bills\. That’s \$29\.97 for every cubic yard/], ["swap", /^With 20% fly ash, 4\d\d lb of cement do the work of 4\d\d\./], ["rerun", /^Told only what 55 areas wanted from January 2008 on, the run has US kilns ship 7\d\.\d million tonnes that year\. USGS counted 83\.2\./], ["fuel", /^Let natural gas give 50% of the heat that coal gave in 2023, and US cement gives off 2\.3 million tonnes less CO₂\. Whatever burns, 59 to 62% of it all comes out of the stone\./], ["price", /^In 2023 a tonne of cement sold for \$111 at the mill in Kansas and \$187 in Colorado and Wyoming\. The country’s mean was \$151\./], ["stock", /^Stop 1 of the 8 kilns in California from April to June, and the stock gets as low as 9 days, at the end of October\. At no month’s end since 2005 was it lower than 13 days, in September 2020\./], ["closings", /^40% of the fly ash sold near Denver comes from units that run past 2030\./], ["trucks", /^48 trucks earn the most in Minnesota\./], ["wait", /^At 50\s°F, wait 14 days for 3,500 psi\./], ["fleet", /Looking ahead earns \$[\d,]+ more on this day/], ["haul", /at least 125\.2\skm/], ["shock", /Texas takes 10% less: 1\.9 million tonnes in a year\. .* ships? \d\.\d% less\./], ["stops", /In 2007 the Catskill kiln burned for 6,907 of 8,760 hours/], ["bids", /Bridge concrete went for \$[\d,]+ a cubic yard, placed and finished, on jobs near 100 yd³/], ["drying", /On August 17, 2023, \d+ hours near San Antonio dried 90\s°F concrete fast enough to make cracks likelier/], ["heat", /The middle peaks at 157 °F, 61 hours after the pour\. The thermometer in it read 153\.5 °F/]] as [string, RegExp][]).filter(([id]) => LATER.includes(id)),
  ];
  // Chapter by chapter.
  opens.sort(([a], [b]) => CHAPTERS.indexOf(pageOf(a)!) - CHAPTERS.indexOf(pageOf(b)!));
  for (const [id, text] of opens) {
    await reach(page, id);
    await listens(page, id);
    expect(text.test(await said(id)), `${name} ${id}: opens with “${await said(id)}”`);
    if (LABS.includes(id)) await page.waitForSelector(`#fig-${id} .stage3.live`, { timeout: 20_000 }).catch(() => notes.push(`${name} ${id}: the scene did not start within 20 s, so only its picture was tried`));
  }
  for (const [id, press] of [["rescue", ".tiles [data-set]"], ["bridges", ".spans [data-set]"]] as const) {
    await reach(page, id);
    const was = await said(id);
    await page.locator(`#fig-${id} ${press}`).first().click();
    await page.waitForFunction(([id, was]) => document.querySelector(`#fig-${id} [data-say]`)!.textContent !== was, [id, was] as const).catch(() => faults.push(`${name} ${id}: pressing one changes nothing`));
  }
  // A plant that measures the sand brings the ticket and the drum together, and the order's limit stops the hose.
  {
    const tells = (text: string) =>
      page.waitForFunction((t) => document.querySelector("#fig-hose [data-say]")!.textContent!.startsWith(t), text, { timeout: 20_000 }).catch(async () => faults.push(`${name} hose: says “${await said("hose")}” and not “${text}…”`));
    await reach(page, "hose");
    await page.locator('#fig-hose [data-key="probe"]').click();
    await tells("Ticket and drum agree at 0.442.");
    await page.locator('#fig-hose input[data-key="ask"]').evaluate((el) => (((el as HTMLInputElement).value = "40"), el.dispatchEvent(new Event("input", { bubbles: true }))));
    await tells("The engine stops the hose after 20 gallons.");
    await page.locator('#fig-hose [data-key="out"][data-value="1"]').click();
    await tells("The hose stays shut.");
  }
  // A short stop between two batches changes nothing, and a long one at the start changes most of the morning.
  {
    const set = (key: string, value: number) => page.locator(`#fig-replan input[data-key="${key}"]`).evaluate((el, v) => (((el as HTMLInputElement).value = String(v)), el.dispatchEvent(new Event("input", { bubbles: true }))), value);
    const tells = (text: string) =>
      page.waitForFunction((t) => document.querySelector("#fig-replan [data-say]")!.textContent!.startsWith(t), text, { timeout: 20_000 }).catch(async () => faults.push(`${name} replan: says “${await said("replan")}” and not “${text}…”`));
    await reach(page, "replan");
    await set("long", 15);
    await tells("Nobody to call.");
    await set("at", 0);
    await set("long", 90);
    await tells("Six loads to call about, and all 107 yards still get poured.");
    expect((await page.locator("#fig-replan .whom li").count()) === 6, `${name} replan: the list has not the six loads that it tells of`);
  }
  // A case closes once its repair is done, stays open without its cores, and needs none where there is strength to spare.
  {
    const tells = (text: string) =>
      page.waitForFunction((t) => document.querySelector("#fig-cores [data-say]")!.textContent!.startsWith(t), text, { timeout: 20_000 }).catch(async () => faults.push(`${name} cores: says “${await said("cores")}” and not “${text}…”`));
    await reach(page, "cores");
    await page.locator('#fig-cores [data-key="mended"]').click();
    await tells("Closed, now that the repair is done.");
    await page.locator('#fig-cores [data-key="skip"]').click();
    await tells("The engine won’t close the case.");
    await page.locator('#fig-cores [data-key="calc"][data-value="spare"]').click();
    await tells("Closed without a core.");
    expect(await page.locator('#fig-cores input[data-key="first"]').isHidden(), `${name} cores: the cores can still be set where none are drilled`);
  }
  // Ground where it should be still leaves the slab short by what never came, and lighter concrete fills it.
  {
    const tells = (text: string) =>
      page.waitForFunction((t) => document.querySelector("#fig-bare [data-say]")!.textContent!.startsWith(t), text, { timeout: 20_000 }).catch(async () => faults.push(`${name} bare: says “${await said("bare")}” and not “${text}…”`));
    const slide = (key: string, value: string) =>
      page.locator(`#fig-bare input[data-key="${key}"]`).evaluate((el, value) => (((el as HTMLInputElement).value = value), el.dispatchEvent(new Event("input", { bubbles: true }))), value);
    await reach(page, "bare");
    await slide("low", "0");
    await tells("The last 1.3 feet stay bare.");
    await slide("pcf", "147");
    await tells("The slab is full, with 0.5 yards to spare.");
  }
  // The map gives the day under the pointer, and a shorter month keeps to its last day.
  if (LATER.includes("drying")) {
    const tells = (text: string) =>
      page.waitForFunction((t) => document.querySelector("#fig-drying [data-say]")!.textContent!.startsWith(t), text, { timeout: 20_000 }).catch(async () => faults.push(`${name} drying: says “${await said("drying")}” and not “${text}…”`));
    await reach(page, "drying");
    const map = page.locator("#fig-drying .field");
    const { width, height } = (await map.boundingBox())!;
    await map.click({ position: { x: width - 3, y: height / 2 } });
    await tells("On August 31, 2023, ");
    await page.locator('#fig-drying input[data-key="month"]').evaluate((el) => (((el as HTMLInputElement).value = "2"), el.dispatchEvent(new Event("input", { bubbles: true }))));
    await tells("On February 28, 2023, ");
    const last = await page.locator('#fig-drying output[data-for="day"]').textContent();
    if (last !== "28") faults.push(`${name} drying: the slider says day ${last} of February`);
    await page.locator("#fig-drying select").selectOption("USW00024022");
    await page.waitForFunction(() => / near Laramie /.test(document.querySelector("#fig-drying [data-say]")!.textContent!), undefined, { timeout: 20_000 }).catch(async () => faults.push(`${name} drying: says “${await said("drying")}” and not Laramie`));
  }
  // The two troubles of the day cost the crews time, and the timetable turns from orders to trucks.
  if (LATER.includes("ownday")) {
    const tells = (text: string) =>
      page.waitForFunction((t) => document.querySelector("#fig-ownday [data-say]")!.textContent!.includes(t), text, { timeout: 30_000 }).catch(async () => faults.push(`${name} ownday: says “${await said("ownday")}” and not “${text}”`));
    await reach(page, "ownday");
    await page.locator('#fig-ownday [data-key="stop"]').click();
    await page.locator('#fig-ownday [data-key="call"]').click();
    await tells("With 15 trucks, crews wait 2.7 hours a day in all.");
    await page.locator('#fig-ownday [data-value="trucks"]').click();
    await page.waitForFunction(() => document.querySelectorAll("#fig-ownday .by-truck .g-row").length === 15, undefined, { timeout: 30_000 }).catch(() => faults.push(`${name} ownday: 15 trucks don’t have 15 rows`));
    await page.locator('#fig-ownday input[data-key="trucks"]').evaluate((el) => (((el as HTMLInputElement).value = "12"), el.dispatchEvent(new Event("input", { bubbles: true }))));
    await tells("With 12 trucks, crews wait 7.2 hours a day in all.");
  }
  // Down with a truck its label stays over it. It used to get its place five times a second, and trailed behind in between.
  {
    await reach(page, "fleet");
    await page.waitForSelector("#fig-fleet .stage3.live", { timeout: 20_000 }).catch(() => {});
    await page.locator('#fig-fleet .desk [data-value="truck"]').click();
    const [seen, leap, gone] = await page.evaluate(async () => {
      const rest = (ms: number) => new Promise((r) => setTimeout(r, ms));
      const label = () => [...document.querySelectorAll<HTMLElement>("#fig-fleet .pins > *")].find((l) => /^Truck/.test(l.textContent!) && l.style.opacity === "1");
      for (let tries = 0; tries < 60 && !label(); tries++) await rest(100);
      await rest(4000);
      let [seen, leap, gone, was] = [0, 0, 0, undefined as number[] | undefined];
      for (const from = performance.now(); performance.now() - from < 2500; ) {
        await new Promise(requestAnimationFrame);
        const at = label()?.style.transform.match(/-?[\d.]+(?=px)/g)?.slice(0, 2).map(Number);
        if (at) seen++;
        else gone++;
        if (at && was) leap = Math.max(leap, Math.hypot(at[0]! - was[0]!, at[1]! - was[1]!));
        was = at;
      }
      return [seen, leap, gone] as const;
    });
    if (!seen && !(await page.locator("#fig-fleet .stage3.live").count())) notes.push(`${name} fleet: the scene did not start, so no truck was followed`);
    else expect(seen && !gone && leap < 25, `${name} fleet: a truck's label leaps by ${leap.toFixed(0)} px, and is away in ${gone} of ${seen + gone} pictures`);
  }
  // Lifting the booster holds the truck, and says what it may carry without.
  await reach(page, "bridge");
  await page.locator('#fig-bridge input[data-key="booster"]').evaluate((el) => (((el as HTMLInputElement).value = "1500"), el.dispatchEvent(new Event("input", { bubbles: true }))));
  await page.waitForFunction(() => /^Held\..*6 of 11 checks fail.*may carry 4 cubic yards/.test(document.querySelector("#fig-bridge [data-say]")!.textContent!), undefined, { timeout: 20_000 }).catch(async () => faults.push(`${name} bridge: with the booster up it says “${await said("bridge")}”`));
  await page.locator('#fig-bridge [data-value="booster"]').click();
  // Another footing off the list brings its sizes and its weather along, and a slider leaves the thermometer behind.
  if (LATER.includes("heat")) {
    const tells = (text: RegExp) =>
      page.waitForFunction((t) => new RegExp(t).test(document.querySelector("#fig-heat [data-say]")!.textContent!), text.source, { timeout: 20_000 }).catch(async () => faults.push(`${name} heat: says “${await said("heat")}” and not ${text}`));
    await reach(page, "heat");
    await page.locator("#fig-heat select").selectOption({ index: 1 });
    await tells(/^The middle peaks at 131 °F, 44 hours after the pour\. The thermometer in it read /);
    await page.locator('#fig-heat input[data-key="placed"]').evaluate((el) => (((el as HTMLInputElement).value = "87"), el.dispatchEvent(new Event("input", { bubbles: true }))));
    await tells(/^The middle peaks at 1\d\d °F, \d+ hours after the pour\. That is /);
    await page.locator('#fig-heat [data-value="site"]').click();
  }
  // The list picks what is built, and a press on the chart the size of the job.
  if (LATER.includes("bids")) {
    const tells = (text: string) =>
      page.waitForFunction((t) => document.querySelector("#fig-bids [data-say]")!.textContent!.startsWith(t), text, { timeout: 20_000 }).catch(async () => faults.push(`${name} bids: says “${await said("bids")}” and not “${text}…”`));
    await reach(page, "bids");
    await page.locator("#fig-bids select").selectOption("510092");
    await tells("Headwall concrete went for $");
    const plot = (await page.locator("#fig-bids .sizes .plot").boundingBox())!;
    await page.mouse.click(plot.x + plot.width * 0.8, plot.y + plot.height / 2);
    await tells("Headwall concrete: no winning bid for 5,000 to 20,000 yd³ since 2022.");
  }
  // A press on a ribbon picks its year, and a kiln without that year shows the nearest it has.
  if (LATER.includes("stops")) {
    const tells = (text: string) =>
      page.waitForFunction((t) => document.querySelector("#fig-stops [data-say]")!.textContent!.startsWith(t), text, { timeout: 20_000 }).catch(async () => faults.push(`${name} stops: says “${await said("stops")}” and not “${text}…”`));
    await reach(page, "stops");
    await page.locator('#fig-stops [data-value="Glens Falls"]').click();
    await tells("In 2007 the Glens Falls kiln burned for 3,426 of 3,672 hours");
    await page.locator("#fig-stops li button", { hasText: "2018" }).click();
    await tells("In 2018 the Glens Falls kiln burned for 2,844");
    await page.locator('#fig-stops [data-value="Catskill"]').click();
    await tells("In 2010 the Catskill kiln burned for 4,632");
  }
  // A press on the map picks a state, and with a kiln to stop it picks the district around it.
  if (LATER.includes("shock")) {
    const map = page.locator("#fig-shock .states");
    await reach(page, "shock");
    const tells = (text: RegExp, what: string) =>
      page.waitForFunction((t) => new RegExp(t).test(document.querySelector("#fig-shock [data-say]")!.textContent!), text.source, { timeout: 20_000 }).catch(async () => faults.push(`${name} shock: ${what} says “${await said("shock")}”`));
    await map.locator(`path[data-set*='"CO"']`).click();
    await tells(/^Colorado takes 10% less/, "a press on Colorado");
    expect((await page.locator('#fig-shock select[data-key="state"]').inputValue()) === "CO", `${name} shock: the list doesn’t follow the map`);
    await page.locator('#fig-shock [data-key="view"][data-value="kiln"]').click();
    await tells(/^Stop one of the three kilns in Kansas for two months, and the district ships 34,000 tonnes less\./, "a stopped kiln");
    await map.locator(`path[data-set*='"Missouri"']`).click();
    await tells(/^Stop one of the five kilns in Missouri/, "a press on Missouri");
  }
  // The map fetches the fine ground round a plant when the reader flies there. On the way back over the country it asks for none.
  const plants = page.locator("#fig-country");
  if (await plants.count()) {
    await reach(page, "country");
    await page.waitForSelector("#fig-country .stage3.live", { timeout: 40_000 }).catch(() => {});
    const tiles: string[] = [];
    const hear = (r: { url(): string; status(): number }) => void (/\/near\.\w+\/[\d-]+\.webp$/.test(r.url()) && tiles.push(`${r.status()} ${r.url().split("/").at(-1)}`));
    const fly = async (what: string, act: () => Promise<unknown>, some: boolean) => {
      tiles.length = 0;
      await act();
      for (let i = 0; some && !tiles.length && i < 40; i++) await page.waitForTimeout(250);
      await page.waitForTimeout(2500);
      const bad = tiles.filter((t) => !t.startsWith("200"));
      expect(some ? tiles.length >= 9 && !bad.length : !tiles.length, `${name} country: ${what} fetched ${tiles.length} tiles of the ground ${bad.slice(0, 3).join(", ")}`);
    };
    const look = (at: string) => plants.locator(`[data-key="look"][data-value="${at}"]`).click();
    const pick = (plant: string) => plants.locator('select[data-key="plant"]').selectOption(plant);
    if (await page.locator("#fig-country .stage3.live").count()) {
      await look("country");
      await pick("Calera, AL");
      await page.waitForTimeout(600);
      page.on("response", hear);
      await fly("the flight to Calera, AL", () => look("plant"), true);
      await fly("the flight on to Nephi, UT", () => pick("Nephi, UT"), true);
      await fly("the way back over the country", () => look("country"), false);
      page.off("response", hear);
    }
  }
  // The view of the railroads fetches its tracks when it is opened, and has a heading and a caption of its own.
  if (LATER.includes("haul")) await reach(page, "haul");
  const rail = page.locator('#fig-haul [data-key="look"][data-value="rail"]');
  if (await rail.count()) {
    await rail.scrollIntoViewIfNeeded();
    // The scene fetches them, so it has to be there first. On a busy computer that alone may take longer than the tracks may.
    await page.waitForSelector("#fig-haul [data-stage3].live", { timeout: 60_000 }).catch(() => faults.push(`${name} haul: the map did not start within a minute`));
    const tracks = page.waitForResponse((r) => /\/rails\.\w+\.json$/.test(r.url()), { timeout: 20_000 }).catch(() => undefined);
    await rail.click();
    await page.waitForFunction(() => /Trains brought 23\.6 million tonnes/.test(document.querySelector("#fig-haul [data-say]")!.textContent!), undefined, { timeout: 20_000 }).catch(() => faults.push(`${name} haul: the rail view says nothing of trains`));
    expect(!!(await tracks), `${name} haul: the rail view did not fetch its tracks`);
    const shown = (await page.locator("#fig-haul [data-when]:visible").allTextContents()).join(" ");
    expect(/Follow the trains/.test(shown) && /2,500 tonnes/.test(shown) && !/Each light is/.test(shown), `${name} haul: the rail view shows “${shown.slice(0, 200)}”`);
    await page.locator('#fig-haul [data-key="year"][data-value="2021"]').click();
    await page.waitForFunction(() => /in 2021\./.test(document.querySelector("#fig-haul [data-say]")!.textContent!)).catch(() => faults.push(`${name} haul: another year changes nothing`));
    await page.waitForTimeout(1500);
  }
  // The view of costs fetches its rivers and tracks, answers the lists, and answers a press on the map.
  const cost = page.locator('#fig-haul [data-key="look"][data-value="cost"]');
  if (await cost.count()) {
    const says = (text: RegExp, what: string) =>
      page.waitForFunction((t) => new RegExp(t).test(document.querySelector("#fig-haul [data-say]")!.textContent!), text.source, { timeout: 20_000 }).then(() => true, async () => (faults.push(`${name} haul: ${what} says “${(await said("haul")).slice(0, 120)}”`), false));
    const ways = page.waitForResponse((r) => /\/ways\.\w+\.json$/.test(r.url()), { timeout: 20_000 }).catch(() => undefined);
    await cost.click();
    await page.locator('#fig-haul [data-key="year"][data-value="2024"]').click();
    await says(/costs at least \$12\.3\d/, "the cost view");
    expect(!!(await ways), `${name} haul: the cost view did not fetch its ways`);
    const shown = (await page.locator("#fig-haul [data-when]:visible").allTextContents()).join(" ");
    expect(/any county/.test(shown) && /without the price of the cement/.test(shown) && !/Each light is|2,500 tonnes/.test(shown), `${name} haul: the cost view shows “${shown.slice(0, 200)}”`);
    await page.locator('#fig-haul select[data-key="from"]').selectOption("port:Houston, TX");
    await says(/From the Port of Houston, TX, \$20 a tonne reaches/, "Houston");
    await page.locator('#fig-haul select[data-key="from"]').selectOption("any");
    await says(/costs at least \$12\.3\d/, "going back");
    // Kansas lies in the middle, and has counties everywhere. The scene needs a moment until its view is laid.
    await page.waitForTimeout(3000);
    if (await page.locator("#fig-haul .stage3.live").count()) {
      await page.locator("#fig-haul .stage3").click({ position: await page.locator("#fig-haul .stage3").evaluate((e) => ({ x: e.clientWidth / 2, y: e.clientHeight / 2 })) });
      if (await says(/^(A tonne reaches|From )/, "a press on the map")) await page.locator("#fig-haul [data-say] ~ * .reopen, #fig-haul .reopen").first().click();
      await says(/costs at least \$12\.3\d/, "“See the whole country”");
    }
  }
  await v.done();
}

async function terminal(browser: Browser, name: string) {
  const v = await visit(browser, name, "/terminal/", DESK);
  const { page } = v;
  const status = page.locator("[data-status]");
  const answered = async () => {
    await page.waitForFunction(() => /^(exit|The engine)/.test(document.querySelector("[data-status]")!.textContent!));
    return (await status.textContent())!;
  };
  expect((await answered()).startsWith("exit 0"), `${name}: the first command says ${await status.textContent()}`);
  const input = page.locator("#command");
  // Every example the project documents, not only the first of each command.
  let ran = 0;
  const read = page.locator("[data-read]");
  for (const b of await page.locator(".real [data-run]").all()) {
    await b.click();
    const said = await answered();
    expect(/^exit 0/.test(said) && ((await read.textContent()) ?? "").length > 200, `${name}: “${await b.textContent()}” says ${said}`);
  }
  for (const b of await page.locator("[data-verb]").all()) {
    await b.evaluate((el) => (el as HTMLElement).click());
    const verb = (await b.getAttribute("data-verb"))!;
    const said = await answered();
    expect(/^exit 0/.test(said) || (verb === "doctor" && /^exit 4/.test(said)), `${name}: “${verb}” says ${said}`);
    expect((await b.getAttribute("aria-current")) === "true", `${name}: “${verb}” isn’t marked as the one shown`);
    for (const line of (JSON.parse((await b.getAttribute("data-more"))!) as string[]).slice(1)) {
      await input.fill(line);
      await input.press("Enter");
      const more = await answered();
      expect(/^exit [03]/.test(more), `${name}: “${line}” says ${more}`);
      const next = await read.evaluate((e) => {
        const said = e.querySelector(".refused .next code")?.textContent;
        return said && ![...document.querySelectorAll<HTMLElement>("[data-verb]")].some((b) => `${said} `.startsWith(`fconc ${b.dataset.verb} `)) ? said : "";
      });
      expect(!next, `${name}: “${line}” sends the reader to “${next}”, which the engine doesn’t have`);
      ran++;
    }
    ran++;
  }
  notes.push(`${name}: ${ran} documented examples ran in the terminal`);
  // A mistyped command gets the engine's own sentence, not the page's excuse.
  await input.fill("load limit");
  await input.press("Enter");
  const mistyped = await answered();
  const told = (await read.textContent()) ?? "";
  expect(/^exit 2/.test(mistyped) && /Unknown command[^]*Next: fconc robot-docs/.test(told), `${name}: a mistyped command gives “${told}” and ${mistyped}`);
  await input.fill("refusal explain 131");
  await input.press("Enter");
  await answered();
  expect(/below what the scatter[^]*Next: fconc quality fcr/.test((await read.textContent()) ?? ""), `${name}: explaining a refusal gives no rule or no next step: ${await read.textContent()}`);
  const out = page.locator("[data-out]");
  expect((await read.isVisible()) && !(await out.isVisible()), `${name}: the terminal doesn’t open on the readable answer`);
  await page.locator("[data-part=json]").click();
  expect((await out.isVisible()) && !(await read.isVisible()), `${name}: JSON doesn’t take the readable answer’s place`);
  expect(JSON.parse((await out.textContent())!).data, `${name}: the JSON has no answer in it`);
  await page.locator("[data-part=read]").click();
  await input.fill("mix nonsense");
  await input.press("Enter");
  expect(/^exit 2/.test(await answered()), `${name}: a wrong command says ${await status.textContent()}`);
  await input.press("ArrowUp");
  await input.press("ArrowUp");
  expect((await input.inputValue()) !== "mix nonsense", `${name}: the up arrow doesn’t go back`);
  // A visitor's own file, used in a command.
  const [path, text] = Object.entries(fixtures).find(([p]) => p.includes("dispatch/simulation_load_limits"))!;
  await page.locator("[data-file]").setInputFiles({ name: "mine.json", mimeType: "application/json", buffer: Buffer.from(text) });
  await page.waitForFunction(() => /mine\.json/.test(document.querySelector("[data-status]")!.textContent!));
  await input.fill("dispatch simulate --input mine.json");
  await input.press("Enter");
  expect(/^exit 0/.test(await answered()), `${name}: a file like ${path} says ${await status.textContent()}`);
  expect(!page.url().includes("?"), `${name}: the command is in the query string`);
  await v.done();
}

/** Sideways scrolling, targets too small to tap, and the axe rules, at one size. */
async function shape(browser: Browser, name: string, path: string, width: number, touch: boolean) {
  const v = await visit(browser, `${name} ${path} ${width}`, path, { viewport: { width, height: 900 }, hasTouch: touch, reducedMotion: "reduce" });
  const { page } = v;
  await page.evaluate(() => document.fonts.ready);
  // What is far below lays itself out one section after the other, and the rules must not read places while they move.
  await page.waitForFunction(() => !document.querySelector(":is(.sec, section.band:not(#why)):not(.laid)"));
  const found = await page.evaluate(() => {
    const root = document.documentElement;
    // A drawing cuts its own lines off where it ends, and is itself in this list.
    const cut = (el: Element) => el instanceof SVGElement && !!el.ownerSVGElement && getComputedStyle(el.ownerSVGElement).overflowX === "hidden";
    const wide = [...document.querySelectorAll<HTMLElement>("main *")]
      .filter((el) => el.getBoundingClientRect().right > root.clientWidth + 1 && !cut(el) && !el.closest("pre,.stage,.stage3,.peeks,.asks,.jumps,.paths,.refusals ul,thead,.sheet"))
      .slice(0, 3)
      .map((el) => `${el.tagName}.${el.className}`);
    const small = [...document.querySelectorAll<HTMLElement>("button,summary,select,input:not([hidden]),.btn,.chapters a,.menu a")]
      .filter((el) => el.offsetParent && el.getBoundingClientRect().height < (el.closest(".hint,.tiles") ? 24 : 40))
      .map((el) => `${el.tagName} “${(el.textContent || el.getAttribute("aria-label") || "").trim().slice(0, 24)}”`);
    return { over: root.scrollWidth - root.clientWidth, wide, small };
  });
  expect(found.over <= 0, `${name} ${path} at ${width}: scrolls ${found.over}px sideways`);
  expect(!found.wide.length, `${name} ${path} at ${width}: off the edge: ${found.wide.join(", ")}`);
  if (touch) expect(!found.small.length, `${name} ${path} at ${width}: small targets: ${found.small.slice(0, 5).join(", ")}`);
  if (name === "Chrome" && [390, 1024, 1440].includes(width)) {
    await page.evaluate(axe);
    const bad = await page.evaluate(async () => {
      const r = await (window as any).axe.run(document, { runOnly: ["wcag2a", "wcag2aa", "wcag21aa", "wcag22aa", "best-practice"] });
      return r.violations.map((x: any) => `${x.id} (${x.nodes.length}): ${x.nodes.slice(0, 2).map((n: any) => `${n.target.join(" ")} ${(n.any[0]?.message ?? "").slice(0, 140)}`).join(" | ")}`);
    });
    for (const b of bad) faults.push(`${name} ${path} at ${width}: axe ${b}`);
  }
  await v.done();
}

/** In a low laptop window the drawing still fills its frame, whatever the cards over it need, and no card is cut short. */
async function low(browser: Browser, name: string) {
  const v = await visit(browser, `${name} low`, CHAPTERS[0]!, { viewport: { width: 1366, height: 650 }, reducedMotion: "reduce" });
  const { page } = v;
  let tried = 0;
  for (const path of CHAPTERS) {
    await turn(page, path);
    await page.evaluate(() => document.fonts.ready);
    for (const id of await page.locator(".fig.lab").evaluateAll((all) => all.map((e) => e.id))) {
      const fig = page.locator("#" + id);
      await fig.evaluate((e) => e.scrollIntoView({ block: "center", behavior: "instant" }));
      await page.waitForTimeout(400);
      const views = fig.locator('button:is([data-key="view"], [data-key="look"])');
      for (let i = 0; i < Math.max(1, await views.count()); i++) {
        if (await views.count()) await views.nth(i).evaluate((b) => (b as HTMLElement).click());
        await page.waitForTimeout(250);
        const { bare, cut } = await fig.evaluate((f) => {
          const at = (q: string) => f.querySelector<HTMLElement>(q)!;
          const hidden = (e: HTMLElement) => e.scrollHeight - e.clientHeight;
          const [stage, view, footer] = [".stage3", ".view", ":scope > footer"].map((q) => at(q).getBoundingClientRect()) as [DOMRect, DOMRect, DOMRect];
          // The answer lies over the drawing, or it is the band between the drawing and the footer.
          const bare = view.top < stage.bottom - 2 ? footer.top - stage.bottom : Math.max(view.top - stage.bottom, footer.top - view.bottom);
          return { bare, cut: Math.max(hidden(at(".desk")), hidden(at(".view"))) };
        });
        tried++;
        expect(Math.abs(bare) <= 2, name + " " + id + " view " + (i + 1) + ": " + bare.toFixed(0) + " px of the frame are bare under the drawing");
        expect(cut <= 1, name + " " + id + " view " + (i + 1) + ": a card hides " + cut + " px of what it says");
      }
    }
  }
  expect(tried > 3, name + ": only " + tried + " views were tried in a low window");
  await v.done();
}
async function follows(browser: Browser, name: string, on: string, viewport: { width: number; height: number }) {
  const v = await visit(browser, `${name} stays on ${on}`, CHAPTERS[0]!, { ...PHONE, viewport, reducedMotion: "reduce" });
  const { page } = v;
  let tried = 0;
  for (const path of CHAPTERS) {
    await turn(page, path);
    // Until every section has its height, the page can still move under a control that was just brought into view.
    await page.waitForFunction(() => !document.querySelector(":is(.sec, section.band:not(#why)):not(.laid)"));
    for (const id of await page.locator(".fig.lab").evaluateAll((all) => all.map((e) => e.id))) {
      const controls = page.locator(`#${id} .controls :is(input, select, button):visible`);
      for (const control of [controls.first(), controls.last()]) {
        await control.evaluate((e) => e.scrollIntoView({ block: "center", behavior: "instant" }));
        await page.waitForTimeout(400);
        // A scene is put in its place when a frame is drawn, and a busy computer may not have drawn one yet.
        await page.evaluate(async () => {
          for (let i = 0; i < 2; i++) await new Promise((r) => requestAnimationFrame(r));
        });
        const { seen, off, hint, under, wide, apart } = await control.evaluate((e) => {
          const stage = e.closest(".place")!.querySelector(".stage3")!;
          const bar = document.querySelector(".barrow")!.getBoundingClientRect().bottom;
          const [s, c, b] = [stage, stage.querySelector("canvas")!, e].map((x) => x.getBoundingClientRect()) as [DOMRect, DOMRect, DOMRect];
          const [controls, beside] = [".desk", ".view"].map((q) => stage.parentElement!.querySelector(q)!.getBoundingClientRect()) as [DOMRect, DOMRect];
          const hit = document.elementFromPoint(b.left + b.width / 2, b.top + b.height / 2);
          const foot = Number(getComputedStyle(e.closest(".place")!).getPropertyValue("--foot") || 0.5);
          const nudge = stage.querySelector(".nudge");
          // How far the hint stands from where it is at rest, just above the foot of the picture.
          const hint = nudge ? c.bottom - nudge.getBoundingClientRect().bottom - parseFloat(getComputedStyle(nudge).bottom) : 0;
          return { seen: s.bottom - bar, off: c.bottom - s.bottom - (bar - s.top) * foot, hint, under: !!hit && stage.contains(hit), wide: s.width / s.height, apart: beside.top >= controls.bottom - 1 || beside.left >= controls.right - 1 };
        });
        tried++;
        expect(seen > 190, `${name} ${id}: only ${seen.toFixed(0)} px of the scene are in sight of its controls on ${on}`);
        // WebKit says a few pixels too little of how far a scene has moved that stays where it is.
        expect(Math.abs(off) < 12, `${name} ${id}: the scene stands ${off.toFixed(0)} px off what should be in sight of it`);
        // One that stays behind has the scene's labels slide into it.
        expect(Math.abs(hint) < 12, `${name} ${id}: the hint stays ${hint.toFixed(0)} px behind its scene on ${on}`);
        expect(!under, `${name} ${id}: a control is hidden under the scene`);
        expect(apart, `${name} ${id}: the answer lies on the controls on ${on}`);
        const words = await sliced(page, id);
        expect(!words, `${name} ${id}: the scene cuts through its label “${words}” on ${on}`);
        expect(wide < 2.02, `${name} ${id}: at ${wide.toFixed(2)} times its height the scene is wider than its still picture on ${on}`);
      }
    }
  }
  expect(tried > 6, `${name}: only ${tried} controls were tried under a scene on ${on}`);
  await v.done();
}
/** On phones and tablets the scene stays in sight, with its middle in view, while its controls pass below it or beside it, and none of them hides under it. */
async function stays(browser: Browser, name: string) {
  await follows(browser, name, "a phone", { width: 390, height: 664 });
  await follows(browser, name, "a tablet", { width: 1024, height: 768 });
  await follows(browser, name, "a phone on its side", { width: 844, height: 390 });
  // Beside its controls a scene fills a desktop's window. Whoever looks at one still has it before them when the window gets narrower.
  const wide = await visit(browser, `${name} narrower`, "/", { ...DESK, reducedMotion: "reduce" });
  for (const path of ["/", ...CHAPTERS]) {
    await wide.page.setViewportSize({ width: 1440, height: 900 });
    await turn(wide.page, path);
    const laid = () => wide.page.waitForFunction(() => !document.querySelector(":is(.sec, section.band:not(#why)):not(.laid)"));
    await laid();
    const stage = wide.page.locator(".fig.lab .stage3").last();
    if (!(await stage.count())) continue;
    const line = () => stage.evaluate((e) => (innerHeight / 3 - e.getBoundingClientRect().top) / e.clientHeight);
    // The window changes as soon as the scene is on the screen: the page knows the reader's place while it still moves.
    await stage.evaluate((e) => {
      scrollBy({ top: e.getBoundingClientRect().top + 0.3 * e.clientHeight - innerHeight / 3, behavior: "instant" });
      return new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
    });
    const was = await line();
    await wide.page.setViewportSize({ width: 1080, height: 900 });
    await wide.page.waitForTimeout(500);
    await laid();
    await wide.page.waitForTimeout(400);
    const off = Math.abs((await line()) - was);
    expect(off < 0.25, `${name} ${path}: a narrower window takes the reader ${(100 * off).toFixed(0)}% of a scene's height away from where they looked`);
  }
  await wide.done();
}
/**
 * Has the drawing worker run a line of ours before its own. The live site sends the script packed, and what is passed on here
 * is unpacked, so the label has to go: Firefox believes it, and would never run the script. Even so its scenes never start on
 * the live site once a script is held up here, and start in five seconds when none is, so there these parts can't be tried.
 */
const drawFirst = (page: Page, line: string) =>
  page.route("**/a/drawer-*.js", async (route) => {
    const response = await route.fetch();
    const { "content-encoding": _, "content-length": __, ...headers } = response.headers();
    await route.fulfill({ status: response.status(), headers, body: line + (await response.text()) });
  });

/** Takes the graphics card away from the scenes, as a phone does to a page in the background, and gives it back. */
async function lost(browser: Browser, name: string, path: string) {
  if (given && name === "Firefox") return void notes.push(`${name}: a lost graphics card can only be tried on a built folder`);
  const context = await browser.newContext({ ...DESK, reducedMotion: "reduce" });
  const page = await context.newPage();
  page.on("pageerror", (e) => faults.push(`${name} lost: ${e.message}`));
  // The worker's first line keeps hold of what it draws with.
  const keep = `if (!self.held) { self.held = []; const ask = OffscreenCanvas.prototype.getContext; OffscreenCanvas.prototype.getContext = function (kind, ...more) { const c = ask.call(this, kind, ...more); if (c && kind.startsWith("webgl")) held.push(c.getExtension("WEBGL_lose_context")); return c; }; }\n`;
  await drawFirst(page, keep);
  await page.goto(base + path, { waitUntil: "load" });
  /** What each worker said to it, for when none had a card to take. */
  const told: string[] = [];
  const all = async (what: "loseContext" | "restoreContext") => {
    let n = 0;
    told.length = 0;
    for (const w of page.workers()) {
      const had = await w.evaluate((call) => ((self as any).held ?? []).map((x: any) => x[call]()).length, what).catch((error) => String(error).split("\n")[0]!);
      told.push(`${w.url().split("/").at(-1)}: ${had}`);
      if (typeof had === "number") n += had;
    }
    return n;
  };
  const go = async (id: string) => {
    const canvas = page.locator(`#${id} [data-stage3] canvas`);
    await canvas.evaluate((c) => c.scrollIntoView({ block: "center", behavior: "instant" }));
    await page.waitForSelector(`#${id} [data-stage3].live`, { timeout: 60_000 });
    await page.waitForTimeout(1200);
    return canvas;
  };
  const look = (canvas: Locator) =>
    canvas.evaluate((c) => {
      const small = Object.assign(document.createElement("canvas"), { width: 32, height: 20 }).getContext("2d", { willReadFrequently: true })!;
      small.drawImage(c as HTMLCanvasElement, 0, 0, 32, 20);
      return [...small.getImageData(0, 0, 32, 20).data].filter((_, i) => i % 4 < 3);
    });
  // What the reader sees of it, whether that is the canvas or the still picture under it: the average color of 32 by 20
  // fields. Shrinking it in one step would only take a dot of each, and compare how sharp the two are.
  const desk = await context.newPage();
  const sight = async (canvas: Locator) => {
    const shot = (await canvas.screenshot()).toString("base64");
    return desk.evaluate(async (shot) => {
      const image = Object.assign(new Image(), { src: `data:image/png;base64,${shot}` });
      await image.decode();
      const { width, height } = image;
      const whole = Object.assign(document.createElement("canvas"), { width, height }).getContext("2d")!;
      whole.drawImage(image, 0, 0);
      const { data } = whole.getImageData(0, 0, width, height);
      const [sums, dots] = [new Array<number>(32 * 20 * 3).fill(0), new Array<number>(32 * 20).fill(0)];
      for (let y = 0; y < height; y++)
        for (let x = 0; x < width; x++) {
          const field = Math.floor((y * 20) / height) * 32 + Math.floor((x * 32) / width);
          dots[field]!++;
          for (let c = 0; c < 3; c++) sums[field * 3 + c]! += data[(y * width + x) * 4 + c]!;
        }
      return sums.map((v, i) => v / dots[Math.floor(i / 3)]!);
    }, shot);
  };
  const apart = (a: number[], b: number[]) => a.reduce((sum, v, i) => sum + Math.abs(v - b[i]!), 0) / a.length;
  // Nothing moves of itself here, so that every picture from the same place should be the same. A double press goes back there.
  const home = (canvas: Locator) => canvas.evaluate((c) => c.dispatchEvent(new MouseEvent("dblclick", { bubbles: true })));
  const closer = (canvas: Locator) => canvas.evaluate((c) => c.dispatchEvent(new WheelEvent("wheel", { ctrlKey: true, deltaY: -25, bubbles: true, cancelable: true })));
  // All of them first: the ones that are off the screen lose it too.
  const scenes = await page.locator(".fig.lab:has([data-stage3])").evaluateAll((list) => list.map((e) => e.id));
  const before = new Map<string, number[]>();
  for (const id of scenes) before.set(id, await look(await go(id)));
  for (const [id, seen] of before) expect(seen.some((v) => v > 40), `${name} ${id}: the stage is dark once the scene shows`);
  // With no motion asked for, a machine runs unseen for six seconds and then shows one moment of it, which is the one to keep.
  // A busy computer may not have drawn it yet when the scene is back in view, and its first picture would pass for it.
  if (moving.length) await page.waitForTimeout(7000);
  for (const id of scenes) {
    if (!moving.includes(id.replace("fig-", ""))) continue;
    const canvas = await go(id);
    let now = await look(canvas);
    for (let i = 0; i < 30 && apart(before.get(id)!, now) < 0.2; i++) {
      await page.waitForTimeout(300);
      now = await look(canvas);
    }
    before.set(id, now);
  }
  const last = await go(scenes.at(-1)!);
  const whole = await sight(last);
  expect(await all("loseContext"), `${name}: there was no graphics card to take away (${told.join(", ") || "no worker"})`);
  await home(last);
  await page.waitForTimeout(600);
  // A canvas that shows its own drawing goes blank with the card, and the still picture takes its place. The right one is
  // about 1 apart, and one that lies four dots to the side already 2.
  const without = apart(whole, await sight(last));
  notes.push(`${name} ${scenes.at(-1)}: ${without.toFixed(2)} of 255 apart without a graphics card`);
  expect(without < 2, `${name} ${scenes.at(-1)}: the picture did not stay while the graphics card was gone (${without.toFixed(1)} of 255 apart)`);
  await all("restoreContext");
  for (const id of scenes.toReversed()) {
    const canvas = await go(id);
    const until = async (right: (off: number) => boolean) => {
      let off = NaN;
      for (let i = 0; i < 25 && !right(off); i++) {
        await page.waitForTimeout(300);
        off = apart(before.get(id)!, await look(canvas));
      }
      return off;
    };
    // A step closer shows that it draws again, or the old picture would pass for the new one.
    await closer(canvas);
    expect((await until((off) => off > 1.5)) > 1.5, `${name} ${id}: the scene draws no more once the graphics card is back`);
    await home(canvas);
    const off = await until((off) => off < 1.5);
    expect(off < 1.5, `${name} ${id}: the scene did not come back as it was (${off.toFixed(1)} of 255 apart)`);
  }
  expect(scenes.length > (path === "/" ? 3 : 0), `${name}: only ${scenes.length} scenes lost their graphics card`);
  if (scenes.length < 2) return void (await context.close());
  // Once more, and now it goes while the next scene is being built. That one has to wait, or it shows an empty canvas. The card
  // stays away for as long as the scene would need, so that a fault shows every time.
  await page.goto(base + path, { waitUntil: "load" });
  const showing = (id: string) => page.locator(`#${id} [data-stage3].live`).count();
  const middle = (id: string) => page.locator(`#${id} [data-stage3]`).evaluate((c) => c.scrollIntoView({ block: "center", behavior: "instant" }));
  await middle(scenes[0]!);
  await page.waitForSelector(`#${scenes[0]} [data-stage3].live`, { timeout: 60_000 });
  let next = 1;
  while (next < scenes.length && (await showing(scenes[next]!))) next++;
  await middle(scenes[next - 1]!);
  await all("loseContext");
  if (next < scenes.length) await page.waitForSelector(`#${scenes[next]} [data-stage3].live`, { timeout: 14_000 }).catch(() => undefined);
  const dark = async (canvas: Locator) => !(await look(canvas)).some((v) => v > 40);
  for (const id of scenes) {
    const canvas = page.locator(`#${id} [data-stage3] canvas`);
    if (await showing(id)) expect(!(await dark(canvas)), `${name} ${id}: the scene shows without a graphics card, and is black`);
  }
  await all("restoreContext");
  // Each has ten seconds to draw again: with every scene in a context of its own, a busy computer needs a few to build them anew.
  for (const id of scenes) {
    const canvas = await go(id);
    let black = await dark(canvas);
    for (let i = 0; i < 33 && black; i++) {
      await page.waitForTimeout(300);
      black = await dark(canvas);
    }
    expect(!black, `${name} ${id}: the scene is black after it lost its graphics card on the way`);
  }
  await context.close();
}

/**
 * Makes the processor slow in two ways and then the graphics card, and gives the card its speed back. Only the card is helped
 * by fewer dots, and only as long as it is slow. The canvas keeps its size all the while.
 */
async function tired(browser: Browser, name: string) {
  if (given && name === "Firefox") return void notes.push(`${name}: a slow graphics card can only be tried on a built folder`);
  await refused(browser, name);
  if (name === "Firefox") await late(browser, name);
  const context = await browser.newContext(DESK);
  const page = await context.newPage();
  page.on("pageerror", (e) => faults.push(`${name} tired: ${e.message}`));
  // The worker is in several files, and the line in one is enough. A processor that is late starts every picture 60 ms
  // late, a busy one takes 40 ms longer to draw it, and a slow card says 120 ms late that it has drawn one. Otherwise it says so at once, however much the real one has to do for
  // other programs. The line also writes down how wide the scenes are drawn.
  const line = `if (!self.slow) {
    self.slow = "nothing"; self.drew = 0;
    const ask = self.requestAnimationFrame.bind(self), G = WebGL2RenderingContext.prototype, born = new WeakMap();
    self.requestAnimationFrame = (draw) => (slow === "late" ? setTimeout(() => ask(draw), 60) : ask(draw));
    const { viewport, drawElements, drawElementsInstanced, fenceSync, clientWaitSync } = G;
    let wide = 0;
    G.viewport = function (x, y, w, h) { wide = this.getParameter(this.DRAW_FRAMEBUFFER_BINDING) ? 0 : w; return viewport.call(this, x, y, w, h); };
    const seen = (f) => function (...a) { if (wide > 300) self.drew = wide; return f.apply(this, a); };
    G.fenceSync = function (...a) { for (const from = performance.now(); slow === "busy" && performance.now() - from < 40; ); const mark = fenceSync.apply(this, a); if (mark) born.set(mark, performance.now()); return mark; };
    G.clientWaitSync = function (mark, ...a) { return slow === "card" && performance.now() - born.get(mark) < 120 ? this.TIMEOUT_EXPIRED : this.ALREADY_SIGNALED; };
    Object.assign(G, { drawElements: seen(drawElements), drawElementsInstanced: seen(drawElementsInstanced) });
  }\n`;
  await drawFirst(page, line);
  await page.goto(base, { waitUntil: "load" });
  if (await page.waitForSelector(".stage.live", { timeout: 30_000 }).catch(() => undefined)) {
    const all = (kind?: string) => Promise.all(page.workers().map((w) => w.evaluate((kind) => { const s = self as any; if (kind !== undefined) s.slow = kind; return Number(s.drew ?? 0); }, kind).catch(() => 0)));
    /** The dots of a picture from side to side. Spreading it over the canvas is one plain triangle, which isn't counted. */
    const after = async (kind: string, ms: number) => {
      await all(kind);
      await page.waitForTimeout(ms);
      return Math.max(...(await all()));
    };
    const full = await page.locator(".stage canvas").evaluate((c) => (c as HTMLCanvasElement).width);
    /** It may try whether a coarser picture is quicker. When it isn't, the scene has to take that back. */
    const kept = async (kind: string) => {
      let wide = await after(kind, 6000);
      for (let i = 0; i < 25 && wide < full; i++) wide = await after(kind, 1000);
      return wide;
    };
    const [late, busy] = [await kept("late"), await kept("busy")];
    // It takes 45 slow pictures, which are more than seven seconds on a computer that is very busy.
    let weak = await after("card", 7000);
    for (let i = 0; i < 20 && weak >= busy * 0.9; i++) weak = await after("card", 1000);
    // One more step down may have been due.
    const least = await after("nothing", 1500);
    let fast = least;
    // It tries after 180 pictures, which are three seconds, or more than thirty on a computer that is very busy.
    for (let i = 0; i < 90 && fast <= least; i++) fast = await after("nothing", 1000);
    const [dots, wanted] = await page.locator(".stage canvas").evaluate((c) => [(c as HTMLCanvasElement).width, c.clientWidth * Math.min(devicePixelRatio, 1.75)]);
    expect(Math.abs(dots! - wanted!) < 2, `${name}: a slow scene's canvas went from ${wanted} dots to ${dots}`);
    expect(late >= full && busy >= full, `${name}: a scene of ${full} dots draws ${late} for a processor that is late and ${busy} for a busy one, which doesn't help it`);
    expect(weak < busy * 0.9, `${name}: a scene still draws ${weak} dots of ${busy} for a card that can't keep up`);
    expect(fast > least, `${name}: a scene stayed at ${least} dots after the card had time again`);
    if (process.env.TELL) console.log(`  · ${name} tired: ${full} dots, late ${late}, busy ${busy}, weak ${weak}, fast ${fast}, of ${wanted}`);
  } else notes.push(`${name} tired: the scene did not start within 30 s`);
  await context.close();
}
/**
 * A graphics card that needs four seconds for a scene's first picture. In Firefox the page shows the canvas that the scene
 * draws on, which is black until then, so the still picture has to stay for as long.
 */
async function late(browser: Browser, name: string) {
  const context = await browser.newContext({ ...DESK, reducedMotion: "reduce" });
  const page = await context.newPage();
  page.on("pageerror", (e) => faults.push(`${name} late: ${e.message}`));
  // Only the pictures as wide as the stage count. What is rehearsed before them is eight dots wide.
  const line = `if (self.first === undefined) {
    self.first = 0;
    const G = WebGL2RenderingContext.prototype, { viewport, drawElements, drawElementsInstanced, clientWaitSync } = G, now = () => performance.timeOrigin + performance.now();
    let wide = 0;
    G.viewport = function (x, y, w, h) { wide = this.getParameter(this.DRAW_FRAMEBUFFER_BINDING) ? 0 : w; return viewport.call(this, x, y, w, h); };
    const seen = (f) => function (...a) { if (wide > 300) self.first ||= now(); return f.apply(this, a); };
    G.clientWaitSync = function (...a) { return self.first && now() - self.first < 4000 ? this.TIMEOUT_EXPIRED : clientWaitSync.apply(this, a); };
    Object.assign(G, { drawElements: seen(drawElements), drawElementsInstanced: seen(drawElementsInstanced) });
  }\n`;
  await drawFirst(page, line);
  await page.goto(`${base}/kiln/`, { waitUntil: "load" });
  const shown = await page.locator("#fig-kiln [data-stage3]").evaluate(async (stage) => {
    stage.scrollIntoView({ block: "center", behavior: "instant" });
    for (const from = performance.now(); performance.now() - from < 90_000; await new Promise((go) => setTimeout(go, 20)))
      if (stage.classList.contains("live")) return performance.timeOrigin + performance.now();
    return 0;
  });
  const first = Math.max(...(await Promise.all(page.workers().map((w) => w.evaluate(() => Number((self as any).first ?? 0)).catch(() => 0)))));
  expect(shown && first, `${name} late: the kiln ${shown ? "showed without a picture" : "never showed"}`);
  if (shown && first) expect(shown - first > 3900, `${name} late: the still picture went ${((shown - first) / 1000).toFixed(1)} s after the first picture was asked for, and the card needed 4`);
  await context.close();
}
/**
 * A graphics card that is only just starting refuses the drawing worker at first, and has a context for it a moment later. It
 * asks again. One that gave up would leave the drawing to the page, which then stutters, or to nobody.
 */
async function refused(browser: Browser, name: string) {
  const context = await browser.newContext({ ...DESK, reducedMotion: "reduce" });
  const page = await context.newPage();
  page.on("pageerror", (e) => faults.push(`${name} refused: ${e.message}`));
  const line = `if (self.asked === undefined) {
    self.asked = 0;
    const ask = OffscreenCanvas.prototype.getContext;
    OffscreenCanvas.prototype.getContext = function (kind, ...more) { return kind.startsWith("webgl") && self.asked++ < 3 ? null : ask.call(this, kind, ...more); };
  }\n`;
  await drawFirst(page, line);
  await page.goto(`${base}/kiln/`, { waitUntil: "load" });
  await page.locator("#fig-kiln [data-stage3]").evaluate((stage) => stage.scrollIntoView({ block: "center", behavior: "instant" }));
  const live = await page.waitForSelector("#fig-kiln [data-stage3].live", { timeout: 60_000 }).then(() => true, () => false);
  const drawers = page.workers().filter((w) => w.url().includes("/drawer-")).length;
  expect(live && drawers, `${name} refused: the graphics card said no at first, and then the kiln ${live ? "was drawn by the page itself" : "never came up"}`);
  await context.close();
}
/** What a reader sets before a figure is listening counts as soon as it is. */
async function hasty(browser: Browser, name: string) {
  const v = await visit(browser, name, "/strength/", PHONE);
  const { page } = v;
  // All are too far down their pages to be listening yet.
  for (const [path, id, set] of [
    // One that sets the footing's sizes and weather along with its name.
    ...(LATER.includes("heat") ? [["/strength/", "heat", () => {
      const list = document.querySelector<HTMLSelectElement>("#fig-heat select")!;
      list.selectedIndex = 1;
      list.dispatchEvent(new Event("change", { bubbles: true }));
    }] as const] : []),
    ["/strength/", "dependence", () => document.querySelector<HTMLElement>("#fig-dependence button[data-value='0.85']")!.click()],
    ["/proof/", "evidence", () => {
      const list = document.querySelector<HTMLSelectElement>("#fig-evidence select[data-key=b]")!;
      list.selectedIndex = 0;
      list.dispatchEvent(new Event("change", { bubbles: true }));
    }],
  ] as const) {
    await turn(page, path);
    // Buttons are there from the start, and a list comes when its section is laid out.
    await page.waitForSelector(`#fig-${id} ${id === "dependence" ? "button" : "select"}`, { state: "attached" });
    const was = await page.locator(`#fig-${id} [data-say]`).textContent();
    await page.evaluate(set);
    expect(await page.evaluate((id) => document.querySelector<HTMLElement>(`#fig-${id}`)!.dataset.ready === undefined, id), `${name}: ${id} listened already, so this checked nothing`);
    await page.locator(`#fig-${id}`).scrollIntoViewIfNeeded();
    await page.waitForFunction(([i, before]) => document.querySelector(`#fig-${i} [data-say]`)!.textContent !== before, [id, was] as const, { timeout: 15_000 }).catch(() => faults.push(`${name}: ${id} forgot what was set before it was ready`));
  }
  // The list of refusals is far below its squares here, so the answer to a tap has to stand on the screen by itself.
  // Also for a square at the very foot of it, which the answer must not cover either.
  const to = (ref: string, block: ScrollLogicalPosition) => page.locator(`[data-atlas] [data-ref='${ref}']`).evaluate((e, b) => {
    (e as HTMLElement).style.scrollMargin = "0";
    e.scrollIntoView({ block: b, behavior: "instant" });
    (e as HTMLElement).style.scrollMargin = "";
  }, block);
  await to("104", "center");
  await page.waitForFunction(() => document.querySelector("[data-atlas]")!.closest(".sec")!.matches(".laid"));
  for (const [ref, rule, block] of [["104", "permit", "center"], ["103", "weight", "end"]] as const) {
    await to(ref, block);
    await page.locator(`[data-atlas] [data-ref='${ref}']`).tap();
    const answered = await page
      .waitForFunction(([r, word]) => {
        const note = document.querySelector("[data-picked]")!;
        const { top, bottom, height } = note.getBoundingClientRect();
        const says = note.textContent!;
        return says.includes(`FCONC-REF-${r}`) && says.includes(word) && height > 40 && bottom <= innerHeight && document.querySelector(`[data-atlas] [data-ref='${r}']`)!.getBoundingClientRect().bottom <= top;
      }, [ref, rule] as const, { timeout: 8000 })
      .catch(() => null);
    expect(answered, `${name}: square ${ref}, tapped at the ${block} of the screen, is covered by its answer or answered off the screen`);
  }
  await v.done();
}

/**
 * Runs before the page's own scripts. After it `blink()` tells every observer late, and in one go, that what it has on
 * screen left and came back. A busy page hears it that way, and a scene that went by the older change stood still for good.
 */
const blinking = () => {
  const tellAll: (() => void)[] = [];
  const Real = window.IntersectionObserver;
  window.IntersectionObserver = class extends Real {
    constructor(hear: IntersectionObserverCallback, options?: IntersectionObserverInit) {
      const newest = new Map<Element, IntersectionObserverEntry>();
      super((changes, o) => {
        for (const c of changes) newest.set(c.target, c);
        hear(changes, o);
      }, options);
      tellAll.push(() => {
        for (const [target, now] of newest) if (now.isIntersecting) hear([{ target, isIntersecting: false } as unknown as IntersectionObserverEntry, now], this);
      });
    }
  };
  (window as any).blink = () => tellAll.forEach((tell) => tell());
};

/**
 * A phone in a tunnel: every script, stylesheet and engine file fails the first time it is asked for, and comes the second
 * time. The page still has to wake up, draw its scene away from its own thread, and answer.
 */
async function tunnel(browser: Browser, name: string) {
  if (given) return void notes.push(`${name}: lost files are only tried on a built folder`);
  const context = await browser.newContext(DESK);
  const page = await context.newPage();
  page.on("pageerror", (e) => /import|module|fetch|load/i.test(e.message) || faults.push(`${name}: ${e.message}`));
  const lost = new Set<string>();
  await page.route(/\/(a|engine)\//, async (route) => {
    const { pathname } = new URL(route.request().url());
    if (lost.has(pathname)) return route.continue().catch(() => {});
    lost.add(pathname);
    await route.abort("connectionreset");
  });
  await page.goto(`${base}/strength/`, { waitUntil: "load" });
  if (!(await page.waitForSelector(".laid", { state: "attached", timeout: 60_000 }).then(() => true, () => false))) return void faults.push(`${name}: the page never woke after its script was lost once`), context.close();
  await page.waitForFunction(() => !document.querySelector(":is(.sec, section.band:not(#why)):not(.laid)"));
  const bare = await page.evaluate(() => [...document.querySelectorAll<HTMLLinkElement>("link[rel=stylesheet]")].filter((l) => !l.sheet).map((l) => l.href));
  expect(!bare.length, `${name}: never got ${bare.join(", ")}`);
  await page.locator("#fig-cubic [data-stage3]").evaluate((e) => e.scrollIntoView({ block: "center", behavior: "instant" }));
  await page.waitForSelector("#fig-cubic [data-stage3].live", { timeout: 60_000 }).catch(() => faults.push(`${name}: the scene never came after its files were lost once`));
  expect(page.workers().some((w) => /\/drawer-/.test(w.url())), `${name}: the scene is drawn on the page's own thread`);
  const range = page.locator("#fig-cubic input[type=range]:visible").first();
  await page.locator("#fig-cubic [data-exit]").evaluate((e) => (e.textContent = "waiting"));
  await range.focus();
  await range.press("End");
  await page.waitForFunction(() => /ran here in/.test(document.querySelector("#fig-cubic [data-exit]")!.textContent!), undefined, { timeout: 60_000 }).catch(() => faults.push(`${name}: the engine never answered after its files were lost once`));
  expect(lost.size > 20, `${name}: only ${lost.size} files were lost, so this tried little`);
  await context.close();
}

/** On a slow line the morning's switches answer from what the site knows, and the engine comes to a figure that somebody reads. */
async function ahead(browser: Browser, name: string) {
  if (given) return void notes.push(`${name}: a slow line is only tried on a built folder`);
  const v = await visit(browser, name, "/", DESK);
  const { page } = v;
  let come = () => {};
  const held = new Promise<void>((done) => (come = done));
  let asked = false;
  await page.route(/\/engine\/fconc\.\w+\.wasm$/, async (route) => {
    asked = true;
    await held;
    await route.continue().catch(() => {});
  });
  const ran = page.locator("[data-ran]");
  const outcome = async () => (await page.locator("[data-outcome]").textContent()) ?? "";
  for (const [key, placed] of [["outage", "29 of 45"], ["driver", "of 45"]] as const) {
    await page.locator(`.hero button[data-key=${key}]`).click();
    await page.waitForFunction(() => document.querySelector("[data-ran]")!.textContent === "Stored answer" && !document.querySelector(".hero")!.classList.contains("busy"), undefined, { timeout: 10_000 }).catch(() => {});
    expect((await ran.textContent()) === "Stored answer" && (await outcome()).includes(placed), `${name}: before the engine came, ${key} says “${await ran.textContent()}, ${(await outcome()).slice(0, 80)}”`);
  }
  expect(asked, `${name}: a switch did not ask for the engine`);
  const stored = (await outcome()).replace("Stored answer", "");
  come();
  await page.waitForFunction(() => /^\d+ runs, \d+ ms$/.test(document.querySelector("[data-ran]")!.textContent!), undefined, { timeout: 60_000 }).catch(() => faults.push(`${name}: the engine never took over from the stored answer`));
  const own = (await outcome()).replace(/\d+ runs, \d+ ms/, "");
  expect(own === stored, `${name}: the engine says “${own}” where the stored answer was “${stored}”`);
  await v.done();
  // Who reads a figure for a second gets the engine before the first touch. Who only opens the page doesn't.
  const phone = await visit(browser, `${name} on a phone`, "/strength/", PHONE);
  const engine = () => phone.asked.some((u) => /\/fconc\.[^/]*wasm$/.test(u));
  await phone.page.waitForTimeout(2500);
  expect(!engine(), `${name}: opening a chapter fetched the engine`);
  await reach(phone.page, "margin");
  await listens(phone.page, "margin");
  await phone.page.locator("#fig-margin").evaluate((e) => e.scrollIntoView({ block: "center", behavior: "instant" }));
  for (let i = 0; i < 100 && !engine(); i++) await phone.page.waitForTimeout(100);
  expect(engine(), `${name}: the engine did not come to a figure that is being read`);
  await phone.done();
}

/** Without scripts the page still shows every figure's real result; with reduced motion nothing animates by itself. */
async function quiet(browser: Browser, name: string) {
  const bare = await visit(browser, `${name} without scripts`, "/", { ...DESK, javaScriptEnabled: false });
  const fronts = await bare.page.locator(".fig [data-say]").allTextContents();
  expect(fronts.length > 5 && fronts.every((s) => s.trim().length > 20), `${name}: without scripts a figure on the front page is empty`);
  const says: string[] = [];
  for (const path of CHAPTERS) {
    await turn(bare.page, path);
    says.push(...(await bare.page.locator(".fig [data-say]").allTextContents()));
  }
  expect(says.length === FIGURES.length + MACHINES.length && says.every((s) => s.trim().length > 20), `${name}: without scripts a figure is empty`);
  await bare.done();
  /** Who asks for a frame within 1.2 s, and each time the opening scene says what its last thirty pictures cost. */
  const frames = async (page: Page) =>
    page.evaluate(async () => {
      const asked: string[] = [];
      const raf = window.requestAnimationFrame;
      window.requestAnimationFrame = (f) => (asked.push(String(f).replace(/\s+/g, " ").slice(0, 70)), raf(f));
      const drawn = new MutationObserver((told) => told.forEach(() => asked.push("thirty pictures of the opening scene", "thirty pictures of the opening scene")));
      drawn.observe(document.querySelector("[data-stage]")!, { attributeFilter: ["data-cost"] });
      await new Promise((r) => setTimeout(r, 1200));
      drawn.disconnect();
      window.requestAnimationFrame = raf;
      return asked;
    });
  /** Who goes on asking. A figure that is laid out late on a busy computer asks once or twice, and what goes on does so in every while. */
  const going = async (page: Page) => {
    let asked = await frames(page);
    for (let k = 0; k < 4 && asked.length > 1; k++) asked = await frames(page);
    return asked.length > 1 ? [...new Set(asked)].join("; ") : "";
  };
  const still = await visit(browser, `${name} reduced motion`, "/", { ...DESK, reducedMotion: "reduce" });
  // Building the page is not animating. What counts is what goes on once everything stands.
  await still.page.waitForFunction(() => document.querySelector("[data-stage].live") && !document.querySelector(":is(.sec, section.band:not(#why)):not(.laid)")).catch(() => notes.push(`${name}: the page was still being built when it was watched`));
  await still.page.waitForTimeout(2500);
  const moving = await frames(still.page);
  expect(moving.length <= 1, `${name}: something animates under reduced motion: ${[...new Set(moving)].join("; ")}`);
  await still.done();
  // With the detail in the address a stage tells what its pictures cost, every thirty of them.
  const away = await visit(browser, `${name} scrolled away`, "/?detail=full", DESK, blinking);
  const clock = () => document.querySelector("[data-clock]")!.textContent!;
  const first = await away.page.evaluate(clock);
  await away.page.waitForFunction((was) => document.querySelector("[data-stage]")!.classList.contains("live") && document.querySelector("[data-clock]")!.textContent !== was, first);
  // A picture takes the scene on by 0.2 s at most, and the longest minute of this morning by 10.5 s. Where a busy graphics card
  // lets few pictures through the clock is slow, so it stands still when both 30 seconds and 240 pictures have not moved it.
  const goesOn = (blink: boolean) =>
    away.page.evaluate(async (blink) => {
      const clock = document.querySelector("[data-clock]")!;
      let pictures = 0;
      const count = new MutationObserver((told) => (pictures += 30 * told.length));
      count.observe(document.querySelector("[data-stage]")!, { attributeFilter: ["data-cost"] });
      if (blink) (window as any).blink();
      const was = clock.textContent;
      const from = performance.now();
      const past = () => (performance.now() - from) / 1000;
      while (clock.textContent === was && past() < 120 && (past() < 30 || pictures < 240)) await new Promise((r) => setTimeout(r, 50));
      const [on, took, drew] = [clock.textContent !== was, Math.round(past()), pictures];
      while (blink && !pictures && past() < 60) await new Promise((r) => setTimeout(r, 50));
      count.disconnect();
      return { on, took, drew, draws: pictures > 0 };
    }, blink);
  const before = await goesOn(false);
  expect(before.on, `${name}: the morning stands still: ${before.took} s and ${before.drew} pictures in the same minute`);
  const after = await goesOn(true);
  expect(after.on, `${name}: the morning stood still after it left the screen and came back: ${after.took} s and ${after.drew} pictures in the same minute`);
  expect(after.draws, `${name}: the opening scene stood still after it left the screen and came back`);
  await away.page.evaluate(() => document.querySelector("#market")!.scrollIntoView({ behavior: "instant" }));
  await away.page.waitForTimeout(1500);
  const unseen = await going(away.page);
  expect(!unseen, `${name}: the morning keeps drawing out of sight: ${unseen}`);
  await away.done();
}

async function ways(browser: Browser, name: string) {
  // A link to a section opens where it says, once every height has settled. All of it was one page once, and the links
  // from then go on to the page that a section is on now. So they do for a
  // reader who touches the page at once, on a phone that takes longer over the heights than the seconds kept for late
  // pictures, and there also in an older Safari, which doesn't keep a place when something above it grows.
  const touched = () => addEventListener("DOMContentLoaded", () => setTimeout(() => dispatchEvent(new Event("touchstart")), 60));
  // Without the browser's own help, which saves three of four.
  const alone = () => addEventListener("DOMContentLoaded", () => document.head.append(Object.assign(document.createElement("style"), { textContent: "* { overflow-anchor: none !important }" })));
  const older = () => void (CSS.supports = () => false);
  const sluggish = () => {
    const wait = setTimeout;
    window.setTimeout = ((f: () => void, ms?: number, ...more: unknown[]) => wait(f, ms === 4000 ? 200 : ms, ...more)) as typeof setTimeout;
  };
  const asks: [path: string, id: string, size: BrowserContextOptions, said?: string, ...first: (() => void)[]][] = [
    ["/#season", "season", DESK],
    ["/strength/#season", "season", PHONE],
    ["/#refuse", "refuse", PHONE],
    ["/#questions", "questions", PHONE],
    ["/#proof", "proof", PHONE, "touched at once", touched],
    ["/proof/#refuse", "refuse", PHONE, "slowly", alone, sluggish],
    ["/proof/#refuse", "refuse", PHONE, "slowly in an older Safari", older, alone, sluggish],
  ];
  await Promise.all(
    asks.map(async ([path, id, size, said = "", ...first]) => {
      const deep = await visit(browser, `${name} ${path} ${size.viewport!.width}${said && `, ${said}`}`, path, size, ...first);
      await deep.page.waitForFunction(() => !document.querySelector(":is(.sec, section.band:not(#why)):not(.laid)"));
      await deep.page.waitForTimeout(800);
      const off = await deep.page.evaluate((id) => {
        const was = scrollY;
        document.getElementById(id)!.scrollIntoView({ block: "start", behavior: "instant" });
        return Math.round(scrollY - was);
      }, id);
      expect(Math.abs(off) < 12, `${name}: ${path} at ${size.viewport!.width} opens ${off}px from its place${said && `, ${said}`}`);
      await deep.done();
    }),
  );
  // A press never moves the page, or its release would come down on something else and the click would be lost.
  // While its sections get their height a touch is what takes the page to its place, so this waits until they all have it.
  const pressed = () =>
    addEventListener("DOMContentLoaded", function wait() {
      if (document.querySelector(":is(.sec, section.band:not(#why)):not(.laid)")) return void setTimeout(wait, 50);
      requestAnimationFrame(() =>
        requestAnimationFrame(() =>
          setTimeout(() => {
            scrollBy({ top: -300, behavior: "instant" });
            const was = scrollY;
            dispatchEvent(new Event("pointerdown"));
            document.documentElement.dataset.pressed = String(Math.round(scrollY - was));
          }, 100),
        ),
      );
    });
  await Promise.all(
    [DESK, PHONE].map(async (size) => {
      const wide = size.viewport!.width;
      const own = await visit(browser, `${name} pressed ${wide}`, "/proof/#refuse", size, pressed);
      await own.page.waitForFunction(() => document.documentElement.dataset.pressed);
      const off = await own.page.evaluate(() => document.documentElement.dataset.pressed);
      expect(off === "0", `${name}: at ${wide} a press moves the page by ${off}px`);
      await own.done();
    }),
  );
  // A window made narrower and wide again leaves the reader where they were, and everything gets its new height. A phone
  // turned and turned back still shows the same lines: Safari by itself is some 120 px off then.
  await Promise.all(
    ([[DESK, 40, [[1300, 900], [1200, 900], [1100, 900], [1440, 900]]], [PHONE, 200, [[844, 390], [390, 844]]]] as const).map(async ([size, most, steps]) => {
      const wide = size.viewport!.width;
      // While `holds` is set, no script of the page hears that it has scrolled, as on a computer too busy to draw a picture.
      const turned = await visit(browser, `${name} new width ${wide}`, "/", size, () =>
        addEventListener("scroll", (e) => (window as any).holds && e.stopImmediatePropagation(), { capture: true }),
      );
      const laid = () => turned.page.waitForFunction(() => !document.querySelector(":is(.sec, section.band:not(#why)):not(.laid)"));
      await laid();
      const top = () => turned.page.evaluate(() => Math.round(document.querySelector("#agents")!.getBoundingClientRect().top));
      await turned.page.evaluate(() => document.querySelector("#agents")!.scrollIntoView({ block: "start", behavior: "instant" }));
      await turned.page.waitForTimeout(500);
      const was = await top();
      // On the way there too: a phone on its side shows the section that it showed upright.
      const [width, height] = steps[0];
      await turned.page.setViewportSize({ width, height });
      await turned.page.waitForTimeout(700);
      const there = (await top()) - was;
      expect(Math.abs(there) < height, `${name}: from ${wide} to ${width} the reader is ${there}px from their place`);
      for (const [width, height] of steps.slice(1)) {
        await turned.page.setViewportSize({ width, height });
        await turned.page.waitForTimeout(120);
      }
      await turned.page.waitForTimeout(300);
      await laid();
      await turned.page.waitForTimeout(300);
      const off = (await top()) - was;
      expect(Math.abs(off) < most, `${name}: after new widths and back to ${wide} the reader is ${off}px from their place`);
      // A slow computer tells the page of a new width before it tells that the reader has jumped to the top.
      const jumped = await turned.page.evaluate(() => {
        scrollTo({ top: 0, behavior: "instant" });
        Object.defineProperty(window, "innerWidth", { configurable: true, value: innerWidth - 100 });
        dispatchEvent(new Event("resize"));
        return Math.round(scrollY);
      });
      expect(jumped === 0, `${name}: a new width at ${wide} takes a reader who has just gone to the top back down ${jumped}px`);
      // What gets its height above the reader moves the page too, and the browser makes up for it by itself. That was not the
      // reader: when it has another height at the next width, they still get their place back.
      const strayed = await turned.page.evaluate(async () => {
        const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));
        const agents = document.querySelector("#agents")!;
        const top = () => agents.getBoundingClientRect().top;
        // The page has just had a new width and is still coming to rest. Who jumps somewhere now stays there.
        const near = top();
        agents.scrollIntoView({ block: "start", behavior: "instant" });
        const aim = top();
        await wait(1600);
        const was = top();
        if (Math.abs(was - aim) > innerHeight / 2) return `back ${Math.round(was - aim)} of ${Math.round(near - aim)}`;
        // The page has to hear of it first. A busy graphics card can go without a picture for longer than 80 ms, and until the
        // next one a page can't tell what the browser did from a reader who went just as far.
        const heard = new Promise((go) => addEventListener("scroll", go, { once: true }));
        const more = document.createElement("div");
        more.style.height = "1700px";
        agents.previousElementSibling!.before(more);
        await wait(80);
        if (CSS.supports("overflow-anchor", "auto")) await Promise.race([heard, wait(5000)]);
        const y = scrollY;
        document.documentElement.style.overflowAnchor = "none";
        more.remove();
        scrollTo({ top: y, behavior: "instant" });
        Object.defineProperty(window, "innerWidth", { configurable: true, value: innerWidth - 100 });
        dispatchEvent(new Event("resize"));
        await wait(900);
        return Math.round(top() - was);
      });
      if (typeof strayed === "string") faults.push(`${name}: at ${wide} a reader who jumps down right after a new width is taken ${strayed}px`);
      else expect(Math.abs(strayed) < most, `${name}: at ${wide} the reader is ${strayed}px from their place when something above grew and shrank`);
      // Who jumps down right after a new width stays there, even if the page comes to rest before it hears of the jump.
      const taken = await turned.page.evaluate(async () => {
        const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));
        const agents = document.querySelector("#agents")!;
        document.documentElement.style.overflowAnchor = "";
        scrollTo({ top: 0, behavior: "instant" });
        await wait(900);
        Object.defineProperty(window, "innerWidth", { configurable: true, value: innerWidth - 20 });
        dispatchEvent(new Event("resize"));
        (window as any).holds = true;
        agents.scrollIntoView({ block: "start", behavior: "instant" });
        const aim = agents.getBoundingClientRect().top;
        await wait(1600);
        (window as any).holds = false;
        return Math.round(agents.getBoundingClientRect().top - aim);
      });
      expect(Math.abs(taken) < most, `${name}: at ${wide} a reader who jumps down right after a new width is taken back ${taken}px when the page hears of it late`);
      await turned.done();
    }),
  );
  // Clearing the refusal search while its list is still on the way leaves it cleared.
  const slow = await visit(browser, `${name} slow list`, "/proof/", DESK);
  await slow.page.route(/refusals\.[0-9a-f]+\.json/, async (r) => {
    await new Promise((go) => setTimeout(go, 800));
    await r.continue();
  });
  const late = slow.page.waitForResponse(/refusals\.[0-9a-f]+\.json/);
  await slow.page.locator("[data-refusal-search]").fill("105");
  await slow.page.locator("[data-refusal-search]").fill("");
  await (await late).finished();
  await slow.page.waitForTimeout(300);
  const left = (await slow.page.locator("[data-refusal-count]").textContent()) ?? "";
  expect(/Six/.test(left), `${name}: a cleared refusal search says “${left}”`);
  await slow.done();
  // The search opens on a key, finds a refusal by its number, and goes there.
  const find = await visit(browser, `${name} search`, "/", DESK);
  await find.page.keyboard.press("/");
  await find.page.locator("[data-find-box]").fill("load limits");
  await find.page.waitForFunction(() => /load limits/.test(document.querySelector("#found-0")?.textContent ?? ""));
  await find.page.keyboard.press("Enter");
  await find.page.waitForURL(/terminal\/#run=load/);
  await find.page.waitForFunction(() => /^exit/.test(document.querySelector("[data-status]")!.textContent!));
  expect((await find.page.locator("#command").inputValue()).startsWith("load limits"), `${name}: the search doesn’t open the command`);
  await find.done();
  // The commands for one's own machine are copied as they are typed, one to a line.
  const take = await visit(browser, `${name} copy`, "/#start", DESK);
  await take.page.evaluate(() => Object.defineProperty(navigator, "clipboard", { value: { writeText: async (text: string) => void (document.body.dataset.took = text) } }));
  await take.page.locator("[data-take]").click();
  await take.page.waitForFunction(() => document.querySelector("[data-take]")!.textContent === "Copied");
  const took = (await take.page.evaluate(() => document.body.dataset.took)) ?? "";
  expect(/^curl -O https:\S+\/fconc\.mjs\nnode fconc\.mjs quality fcr( --[a-z-]+ \d+){3}$/.test(took), `${name}: the copy button takes “${took}”`);
  await take.done();
  // A forecast whose answer is in can be scored again in the terminal, with the score that the card shows.
  const score = await visit(browser, `${name} score`, "/market/#tape", DESK);
  const shown = (await score.page.locator(".landed section .ours em").first().textContent())!;
  await score.page.locator(".landed .again").first().click();
  await score.page.waitForURL(/terminal\/#run=forecast/);
  await score.page.waitForFunction(() => /^exit 0/.test(document.querySelector("[data-status]")!.textContent!));
  const again = await score.page.evaluate(() => document.querySelector("#main, main")!.textContent!);
  expect(again.includes("0.0736") || again.includes("735674322941"), `${name}: the terminal doesn’t give the score behind the card’s ${shown}`);
  await score.done();
  const phone = await visit(browser, `${name} menu`, "/", PHONE);
  await phone.page.locator(".menu summary").click();
  expect(await phone.page.locator(".menu nav").isVisible(), `${name}: the menu doesn’t open`);
  await phone.page.keyboard.press("Escape");
  expect(!(await phone.page.locator(".menu nav").isVisible()), `${name}: Escape doesn’t close the menu`);
  await phone.page.locator(".menu summary").click();
  await phone.page.locator(".menu nav a", { hasText: "The kiln" }).click();
  await phone.page.waitForURL(/\/kiln\/$/);
  expect(/cheapest rock/.test((await phone.page.locator("h1").textContent()) ?? ""), `${name}: the menu doesn’t lead to the kiln`);
  // From there on to the next chapter, and back to where the reader was.
  const foot = phone.page.locator("#onward .ahead").first();
  const stands = () => foot.evaluate((el) => Math.round(el.getBoundingClientRect().top));
  await phone.page.waitForFunction(() => !document.querySelector(":is(.sec, section.band:not(#why)):not(.laid)"));
  await foot.scrollIntoViewIfNeeded();
  const stood = await stands();
  await foot.click();
  await phone.page.waitForURL(/\/market\/$/);
  await phone.page.goBack({ waitUntil: "load" });
  await phone.page.waitForFunction((was) => Math.abs(document.querySelector("#onward .ahead")!.getBoundingClientRect().top - was) < 40, stood, { timeout: 10_000 }).catch(async () => faults.push(`${name}: the way on from the chapter stood at ${stood} px, and at ${await stands()} after going back to it`));
  await phone.done();
}

/* ---------- Everything at once, a few pages at a time ---------- */
const cache = join(homedir(), "Library/Caches/ms-playwright");
const kits = existsSync(cache) ? readdirSync(cache).filter((d) => d.startsWith("webkit-")).map((d) => join(cache, d, "pw_run.sh")) : [];
const part = process.env.PART;
const browsers: [string, Browser][] = [];
for (const [name, starts] of [
  ["Chrome", [() => chromium.launch({ channel: "chrome", args: ["--use-angle=metal"] })]],
  ["WebKit", [undefined, ...kits].map((executablePath) => () => webkit.launch({ executablePath }))],
  ["Firefox", [() => firefox.launch()]],
] as [string, (() => Promise<Browser>)[]][]) {
  if (part && !part.startsWith(name) && !name.startsWith(part)) continue;
  let b: Browser | undefined;
  for (const start of starts) b ??= await start().catch(() => undefined);
  if (b) browsers.push([name, b]);
  else notes.push(`${name} isn’t installed here, so it was left out`);
}

const began = performance.now();
/** The name of a part, what it does in a browser, and which browser that is. */
const jobs: [string, (b: Browser) => Promise<void>, Browser][] = [];
for (const [name, b] of browsers) {
  for (const path of CHAPTERS) for (const [on, size] of [["desk", DESK], ["phone", PHONE]] as const) jobs.push([`${name} figures ${path.slice(1, -1)} ${on}`, (b) => figures(path, size)(b, `${name} ${on}`), b]);
  for (const path of ["/", ...CHAPTERS.filter((path) => LABS.some((id) => pageOf(id) === path && !html["/"]!.includes(`id="fig-${id}"`)))]) jobs.push([`${name} lost ${path.slice(1, -1) || "front"}`, (b) => lost(b, `${name} ${path}`, path), b]);
  jobs.push([`${name} morning`, (b) => morning(b, name), b], [`${name} labs`, (b) => labs(b, name), b], [`${name} hasty`, (b) => hasty(b, name), b], [`${name} low`, (b) => low(b, name), b], [`${name} stays`, (b) => stays(b, name), b], [`${name} tired`, (b) => tired(b, name), b], [`${name} terminal`, (b) => terminal(b, name), b], [`${name} quiet`, (b) => quiet(b, name), b], [`${name} tunnel`, (b) => tunnel(b, name), b], [`${name} ahead`, (b) => ahead(b, name), b],[`${name} ways`, (b) => ways(b, name), b]);
  for (const path of ["/", ...CHAPTERS, "/terminal/", "/404.html"]) for (const width of [320, 390, 768, 1024, 1440]) jobs.push([`${name} ${path} ${width}`, (b) => shape(b, name, path, width, width < 800), b]);
}
let over = false;
for (const [name, b] of browsers) b.on("disconnected", () => over || faults.push(`${name}: the browser itself ended, which no page does`));
if (part) jobs.splice(0, jobs.length, ...jobs.filter(([n]) => n.startsWith(part)));
if (!jobs.length) faults.push(`no job's name begins with "${part}", so nothing was tried`);
/** A part that never ends would keep the whole test from saying anything. Firefox takes twice as long on a busy computer. */
const longest = (name: string) => (name.startsWith("Firefox") ? 480 : 240);
/** The same browser, which also closes every page that was opened through it. A part that is given up would go on drawing. */
function lent(b: Browser) {
  const open: BrowserContext[] = [];
  let over = false;
  const kept = async (o?: BrowserContextOptions) => {
    if (over) throw Error("This part was given up");
    const c = await b.newContext(o);
    open.push(c);
    return c;
  };
  return {
    b: new Proxy(b, { get: (b, key) => (key === "newContext" ? kept : typeof (b as any)[key] === "function" ? (b as any)[key].bind(b) : (b as any)[key]) }),
    close() {
      over = true;
      return Promise.race([Promise.all(open.map((c) => c.close().catch(() => {}))), new Promise((go) => setTimeout(go, 10_000))]);
    },
  };
}
/**
 * How many parts run side by side. Firefox draws all its pages in one process, and is done sooner with two than with eight.
 * The others share one graphics card, and with six pages of moving scenes some had not started after 20 seconds.
 */
const pools: [typeof jobs, number][] = [[jobs.filter(([n]) => n.startsWith("Firefox")), 2], [jobs.filter(([n]) => !n.startsWith("Firefox")), moving.length ? 4 : 6]];
const lanes = pools.flatMap(([jobs, side]) => Array.from({ length: side }, async () => {
  for (let j; (j = jobs.shift()); ) {
    const name = j[0];
    let late: ReturnType<typeof setTimeout> | undefined;
    const from = performance.now();
    if (process.env.TELL) console.log(`  > ${name}`);
    const end = new Promise<void>((go) => (late = setTimeout(() => (faults.push(`${name}: not done after ${longest(name)} s`), go()), longest(name) * 1000)));
    const own = lent(j[2]);
    let left = false;
    // One that was left can only complain that its pages are gone.
    const work = j[1](own.b).catch((e) => left || faults.push(`${name}: ${String(e.message).split("\n").slice(0, 3).join(" ")}${/smoke\.ts:\d+/.exec(String(e.stack))?.[0].replace("smoke.ts:", ", line ") ?? ""}`));
    await Promise.race([work, end]);
    clearTimeout(late);
    left = true;
    await own.close();
    if (process.env.TELL) console.log(`  < ${name}, ${((performance.now() - from) / 1000).toFixed(0)} s`);
  }
}));
await Promise.all(lanes);
over = true;
await Promise.race([Promise.all(browsers.map(([, b]) => b.close())), new Promise((go) => setTimeout(go, 15_000))]);
await server?.stop(true);
for (const n of notes) console.log(`  · ${n}`);
if (faults.length) console.error([...new Set(faults)].map((f) => `  ✗ ${f}`).join("\n"));
console.log(`smoke: ${base} in ${browsers.map(([n]) => n).join(" and ")}, ${((performance.now() - began) / 1000).toFixed(0)} s, ${new Set(faults).size} fault${new Set(faults).size === 1 ? "" : "s"}`);
process.exit(faults.length ? 1 : 0);
