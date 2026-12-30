/**
 * Photographs the sections that the front page only has a card for, for the picture on that card.
 *
 *   bun src/art/peeks.ts                 all of them, off the build in out/ (or OUT_DIR)
 *   bun src/art/peeks.ts simulate hours  only these
 *
 * A scene's card is cut from its still picture (art/still.ts), so take that one first when the scene has changed. The others
 * are taken off the chapter's own page as they open, at the width of a small tablet: there a drawing stands in one column with
 * large type, so its top fits on the card from edge to edge and can still be read at a third of the size.
 */
import { existsSync, mkdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { chromium } from "playwright-core";
import { serve } from "../serve";

const only = process.argv.slice(2);
const media = resolve(import.meta.dir, "../../media");
mkdirSync(join(media, "peek"), { recursive: true });
const server = serve(0);
const cards = [...(await (await fetch(server.url)).text()).matchAll(/<a href="(\/[a-z]+\/)#([\w-]+)"><img src="\/media\/peek\//g)].map((m) => ({ path: m[1]!, id: m[2]! })).filter((c) => !only.length || only.includes(c.id));
const browser = await chromium.launch({ channel: "chrome" });
const [WIDE, HIGH] = [800, 500];
/** Where the drawing itself begins, for those that open with a row of numbers. */
const FROM: Record<string, string> = { joules: ".line-heat", owners: ".held b.rest", docks: ".berth", bills: ".slips", cores: ".threecores", slag: ".slagfeed", silo: ".monthend", overhaul: ".overhaul", lasting: ".micro + .thousand", grind: ".grind", tariff: ".tariff", leftover: ".leftover", dollar: ".dollar", co2: ".byrule", binds: ".bound" };

async function shrink(from: string, input: Uint8Array | undefined, id: string) {
  const p = Bun.spawn(["magick", from, "-gravity", input ? "NorthWest" : "Center", "-crop", `${WIDE}:${HIGH}`, "+repage", "-resize", `${WIDE}x${HIGH}!`, "-quality", "74", "-define", "webp:method=6", join(media, "peek", `${id}.webp`)], { stdin: input });
  if (await p.exited) throw Error(`magick could not write the card of ${id}`);
}

for (const path of new Set(cards.map((c) => c.path))) {
  const page = await browser.newPage({ viewport: { width: 540, height: 1000 }, deviceScaleFactor: 2, reducedMotion: "reduce" });
  page.on("pageerror", (e) => console.error(`${path}: ${e.message}`));
  await page.goto(new URL(path, server.url).href, { waitUntil: "load" });
  await page.addStyleTag({ content: ".top,.nudge{visibility:hidden!important}.reveal{opacity:1!important;transform:none!important}" });
  // What would stand cut in half at the foot of a card.
  await page.addStyleTag({ content: ".tally:has(+.docks),.docks .land,.casefile~*,.slagfeed>div+div,.price-of .xs,.tariff .key,.tariff .key~*,.setmore,.ribbons>.key,.leftover table,.dollar ol li:nth-child(n+9),.byrule .from,.calendar li:nth-child(n+6){visibility:hidden!important}" });
  for (const { id } of cards.filter((c) => c.path === path)) {
    const scene = await page.evaluate((id) => document.querySelector<HTMLElement>(`#${id} .fig.lab`)?.id.slice(4), id);
    const still = join(media, "lab", `${scene}.webp`);
    if (scene) {
      if (!existsSync(still)) throw Error(`${still} is missing: run \`bun src/art/still.ts ${scene}\` first.`);
      await shrink(still, undefined, id);
      continue;
    }
    const what = page.locator(`#${id} :is([data-view], .panel > header + *)`).first();
    await what.evaluate((e) => {
      e.closest(".sec")!.classList.add("laid");
      scrollTo({ top: e.getBoundingClientRect().top + scrollY - 200, behavior: "instant" });
    });
    await page.waitForSelector(`#${id}:not(:has([data-fig]:not([data-ready])))`);
    await page.waitForTimeout(700);
    const box = (await what.boundingBox())!;
    if (FROM[id]) box.y = (await what.locator(FROM[id]).boundingBox())!.y - 14;
    // Without the panel's own border, or the card would have two.
    const width = box.width - 2;
    const png = await page.screenshot({ clip: { x: box.x + 1, y: box.y, width, height: (width * HIGH) / WIDE } });
    await shrink("png:-", png, id);
  }
  await page.close();
}
await browser.close();
await server.stop(true);
console.log(`Drew the pictures of ${cards.length} cards.`);
