/**
 * Builds the site into `out/`. Every live figure is drawn here first by running the real engine, so the page holds
 * real results before any script loads. Run `bun run wasm` once beforehand to compile the engine.
 *
 * ONLY=mixer,country builds a front page with nothing but those panels on it, for working on one (see `look.ts`).
 */
import { made, STAMP } from "./art/tree-stamp";
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { basename, dirname, join, relative, resolve } from "node:path";
import { CARDS } from "./cards";
import type { Found } from "./client/chrome";
import { run } from "./client/wasi";
import { asCompiled, engineDir, fixtures, knows, refusals, textAsCompiled, verbs } from "./data";
import { PLACES } from "./figures/drying";
import { tables, type Ask, type Figure } from "./figures/lib";
import { chapters, hero, nav, pages } from "./home";
import { origin, repo, shell, tagline, type Picture, type Shell } from "./layout";
import type { Machine } from "./machines/lib";
import { launcher, llms } from "./own";
import { machines, moves, stills } from "./parts";
import { records, ROUNDS, skies } from "./records";
import { landed } from "./results";
import { calm, play } from "./scenarios/day";
import { keep, sum, type Sums } from "./sums";
import { bills } from "./scenarios/tariff";
import { losses, worked, type Worked } from "./tables";
import { FIRST, needsDisk, REAL, terminal } from "./terminal";

const root = resolve(import.meta.dir, "..");
// OUT_DIR lets two builds run side by side without clearing each other's output.
const out = resolve(root, process.env.OUT_DIR ?? "out");
rmSync(out, { recursive: true, force: true });
const sums: Sums = new Map();
function emit(path: string, data: string | Uint8Array) {
  const dest = join(out, path);
  mkdirSync(dirname(dest), { recursive: true });
  writeFileSync(dest, data);
  sums.set(relative(out, dest), sum(data));
}
const hash = (data: string | Uint8Array) => sum(data).slice(0, 10);

/* ---------- The engine ---------- */
const wasmFile = join(engineDir, "fconc.wasm");
if (!existsSync(wasmFile)) throw Error(`${wasmFile} is missing: run \`bun run wasm\` first.`);
const wasm = readFileSync(wasmFile);
const wasmPath = `/engine/fconc.${hash(wasm)}.wasm`;
emit(wasmPath, wasm);
const module = await WebAssembly.compile(wasm);
let last = 0;
const ask: Ask = async (args, files = {}) => {
  const tree = new Map<string, Uint8Array>([["self/fconc.wasm", wasm]]);
  for (const [k, v] of Object.entries(files)) tree.set(k, new TextEncoder().encode(typeof v === "string" ? v : JSON.stringify(v)));
  const r = await run(module, args, tree);
  const e = JSON.parse(r.stdout);
  last = r.exit;
  return { exit: r.exit, data: e.data, refusal: e.refusal, ms: r.ms, text: r.stdout };
};

/* ---------- The figures, drawn once by the engine ---------- */
const only = process.env.ONLY?.split(",");
const known = only ? ({ mornings: {}, evidence: {}, losses: only.includes("haul") ? await losses(ask) : [], bills: only.includes("tariff") ? await bills(ask) : {} } as unknown as Worked) : await worked(ask, hash(wasm));
tables.load = async () => known;
/** Our own extracts lie in `data/`; the rest are the project's archives, read as they are. */
const recordFiles: Record<string, string> = {
  pittsburgh: "data/pittsburgh.json",
  country: "data/country.json",
  "san-antonio": "data/san-antonio.json",
  ...Object.fromEntries(ROUNDS.map((name) => [name, `data/${name}.json`])),
  tape: "data/tape.json",
  plants: "../archive/twin/plants.json",
  terminals: "../archive/twin/terminals.json",
  ash: "../archive/twin/ash.json",
  weather: "../archive/twin/weather.json",
  haul: "../archive/twin/haul.json",
  rails: "data/rails.json",
  ways: "data/ways.json",
  yards: "data/yards.json",
  mugher: "../workers/fsim/reference/kiln-mugher.json",
  interchange: "data/interchange.json",
  "round-austin": "data/round-austin.json",
  column: "data/column.json",
};
/** The haul's scene rebuilds the engine's plan from this table, so the two go together. */
const record = (name: string) => (name === "haul" ? asCompiled("archive/twin/haul.json", "twin haul") : JSON.parse(readFileSync(join(root, recordFiles[name]!), "utf8")));
records.load = async (name) => record(name);
/** The weather is the engine's own: it refuses a file that has changed since it was compiled. */
const weather = (station: string) => textAsCompiled(`archive/twin/weather/${station}.txt`, "twin weather");
skies.load = async (station) => weather(station);
/** The names of a folder's files, without the ones that hold what the others share. */
const within = (folder: string, shared: string) =>
  readdirSync(join(root, "src", folder))
    .filter((f) => f.endsWith(".ts") && !f.endsWith(".test.ts") && f !== shared && (!only || only.includes(f.slice(0, -3))))
    .map((f) => f.slice(0, -3))
    .sort();
const figureDir = join(root, "src/figures");
const names: string[] = [];
const machineNames = within("machines", "lib.ts");
for (const name of machineNames) machines.set(name, (await import(join(root, "src/machines", `${name}.ts`))).default as Machine);
for (const name of within("figures", "lib.ts")) {
  const spec = (await import(join(figureDir, `${name}.ts`))).default as Figure;
  if (spec.needs && !knows.has(spec.needs)) continue;
  names.push(name);
  const data = await spec.run(ask, spec.state);
  stills.set(name, { spec, exit: last, say: spec.say(spec.state, data), view: spec.view(spec.state, data), shot: spec.shot(spec.state, data), scene: spec.scene?.(spec.state, data), data });
}
/** The files behind the real-record figures, so the terminal has them on its disk too. */
const real: Record<string, string> = Object.fromEntries(REAL.filter(([, name]) => stills.has(name)).flatMap(([, name]) => Object.entries(stills.get(name)!.shot.files!).map(([k, v]) => [k, JSON.stringify(v)])));
const site = only
  ? { front: only.includes("opening") ? hero(await play(ask, calm)) : `<section class="wrap">${(await Promise.all(only.map(async (name) => (await import(join(root, "src/panels", `${name}.ts`))).default() as string))).join("")}</section>`, own: {} }
  : pages(await play(ask, calm), await play(ask, { ...calm, outage: 60 }), known, await landed(ask));
/** The page each part of the site is on, by its id. What stands on the front page and in a chapter belongs to the chapter. */
const where = new Map<string, string>();
const idsOf = (html: string) => [...html.matchAll(/ id="([\w-]+)"/g)].map((m) => m[1]!);
for (const [path, html] of [...Object.entries(site.own).map(([id, html]) => [`/${id}/`, html] as const), ["/", site.front] as const])
  for (const id of idsOf(html)) if (!where.has(id)) where.set(id, path);
/** The copy says `#margin` wherever it stands. On a page that hasn't got it, the link goes to the page that has. */
const joined = (html: string) => {
  const here = new Set(idsOf(html));
  return html.replace(/href="#([\w-]+)"/g, (link, id) => {
    if (here.has(id)) return link;
    // With only some of the panels on it, the site lacks what others link to.
    if (only && !where.has(id)) return link;
    if (!where.has(id)) throw Error(`A link goes to #${id}, which is on no page`);
    return `href="${where.get(id)}#${id}"`;
  });
};

/* ---------- Data the page asks for later ---------- */
const later = (name: string, data: unknown) => {
  const text = JSON.stringify(data);
  const path = `/a/${name}.${hash(text)}.json`;
  emit(path, text);
  return path;
};
/** The pictures that only the scenes ask for, each under a name that changes with it. */
const pictures = (folder: string): Record<string, string> =>
  Object.fromEntries(
    readdirSync(folder)
      .filter((f) => f.endsWith(".webp"))
      .map((f) => {
        const data = readFileSync(join(folder, f));
        const path = `/a/${f.replace(".webp", `.${hash(data)}.webp`)}`;
        emit(path, data);
        return [f.slice(0, -5), path];
      }),
  );
/** The painted bark and leaves of every species, the ground from the air, and what lies along the trucks' ways. */
const [TREE_FOLDER, AIR_FOLDER, STREET_FOLDER, NEAR_FOLDER] = [join(root, "media/trees"), join(root, "media/air"), join(root, "media/streets"), join(root, "media/near")];
/** The fine ground round the cement plants, in one folder that is renamed when any tile of it changes. */
const tiles = () => {
  const files = readdirSync(NEAR_FOLDER).filter((f) => f.endsWith(".webp")).sort();
  const all = files.map((f) => readFileSync(join(NEAR_FOLDER, f)));
  const folder = `/a/near.${hash(Buffer.concat(all))}`;
  files.forEach((f, k) => emit(`${folder}/${f}`, all[k]!));
  return { folder, tiles: files.map((f) => f.slice(0, -5)) };
};
/** The square kilometres along the trucks' ways: one folder that is renamed when any of them changes, and a bit for each that there is. */
const squares = () => {
  const files = readdirSync(STREET_FOLDER).filter((f) => f.endsWith(".bin")).sort();
  const all = files.map((f) => readFileSync(join(STREET_FOLDER, f)));
  const folder = `/a/streets.${hash(Buffer.concat(all))}`;
  const { wide, tall } = record("san-antonio") as { wide: number; tall: number };
  const have = new Uint8Array(Math.ceil(((wide / 1000) * tall) / 1000 / 8));
  files.forEach((f, k) => {
    const [i, j] = f.slice(0, -4).split("-").map(Number) as [number, number];
    const at = (j * wide) / 1000 + i;
    have[at >> 3]! |= 1 << (at & 7);
    emit(`${folder}/${f}`, all[k]!);
  });
  const heights = readFileSync(join(root, "media/rises.bin"));
  const rises = `/a/rises.${hash(heights)}.bin`;
  emit(rises, heights);
  return { folder, have: Buffer.from(have).toString("base64"), rises };
};
const stamp = join(TREE_FOLDER, STAMP);
if (!existsSync(stamp) || readFileSync(stamp, "utf8") !== made()) throw Error("The painted trees in media/trees are not what the code paints now: run `bun run trees`.");
/** What the search box can find: the site's sections, every command, and every refusal. */
const words = (html: string) => html.replace(/<[^>]+>/g, "").replaceAll("&quot;", '"').replaceAll("&lt;", "<").replaceAll("&gt;", ">").replaceAll("&amp;", "&").trim();
const parts = [...Object.values(site.own), site.front].flatMap((html) =>
  html.split(/(?=<section class="(?:sec|opener|band)[ "])/).slice(1).map((part) => {
    const id = part.match(/ id="([\w-]+)"/)![1]!;
    const head = part.match(/<h[123][^>]*>([\s\S]*?)<\/h[123]>/)![1]!;
    const text = part.match(/<\/h[123]><p[^>]*>([\s\S]*?)<\/p>/)?.[1] ?? "";
    return { id, head, text, own: html !== site.front };
  }),
);
/** Each once, and without the way on to the next chapter. */
const sections = parts.filter((p) => p.id !== "onward" && p.own === (where.get(p.id) !== "/")).map((p): Found => ["Section", words(p.head), words(p.text), `${where.get(p.id)}#${p.id}`]);
/** All of it was one page once. Links to a part that has left the front page go on to where it is now, before anything shows. */
const here = new Set(idsOf(site.front));
const left = Object.fromEntries(parts.filter((p) => p.own && p.id !== "onward" && !here.has(p.id)).map((p) => [p.id, where.get(p.id)]));
const forward = `<script>{const to=${JSON.stringify(left)}[location.hash.slice(1)];if(to)location.replace(to+location.hash)}</script>`;
const lookup = (code: string) => `/terminal/#run=${encodeURIComponent(`refusal explain ${code}`)}`;
const found: Found[] = [
  ...sections,
  ...verbs.map((v): Found => ["Command", v.name, v.about, needsDisk(v) ? "/terminal/" : `/terminal/#run=${encodeURIComponent(v.examples[0]!.replace(/^fconc ?/, ""))}`]),
  ...refusals.map((r): Found => ["Refusal", `${r.code.slice(-3)} ${r.name}`, r.meaning || "Next: " + r.fix.replaceAll("`", ""), lookup(r.code.slice(-3))]),
];
/** The hours of each station that can be picked, in one folder that is renamed when any of them changes. */
const hours = () => {
  if (!names.includes("drying")) return "";
  const files = PLACES.map(([station]) => [station, weather(station)] as const);
  const folder = `/a/hours.${hash(files.join())}`;
  for (const [station, text] of files) emit(`${folder}/${station}.txt`, text);
  return folder;
};
/** Where the recorded slump tests are, or nothing where none have been run. */
const recording = () => {
  const file = join(root, "physics/out/slump.bin");
  if (!existsSync(file)) return "";
  const data = readFileSync(file);
  const path = `/engine/slump.${hash(data)}.bin`;
  emit(path, data);
  return path;
};
const define = Object.fromEntries(
  Object.entries({
    REFUSALS: later("refusals", refusals.map((r) => [r.code, r.name, r.meaning, r.fix, r.planned ? 1 : 0])),
    FIXTURES: later("fixtures", { ...fixtures, ...real }),
    TABLES: later("tables", { mornings: known.mornings, evidence: known.evidence, losses: known.losses, bills: known.bills }),
    SEARCH: later("search", found),
    RECORDS: Object.fromEntries(Object.keys(recordFiles).map((name) => [name, later(name, record(name))])),
    ENGINE_WASM: wasmPath,
    TREES: pictures(TREE_FOLDER),
    AIR: pictures(AIR_FOLDER),
    SLUMPS: recording(),
    HOURS: hours(),
    STREETS: names.includes("fleet") ? squares() : { folder: "", have: "", rises: "" },
    NEAR: names.includes("country") ? tiles() : { folder: "", tiles: [] },
  }).map(([k, v]) => [k, JSON.stringify(v)]),
);

/* ---------- Styles ---------- */
const styles = join(root, "src/styles");
/** A sheet without its comments and the space around its signs. What stands in quotes stays as it is. */
const pressed = (css: string) => css.replace(/("(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')|\/\*[\s\S]*?\*\/|\s*([{};,])\s*|\s+/g, (all, quoted, sign) => quoted ?? sign ?? (all.startsWith("/*") ? "" : " "));
const sheets = readdirSync(styles)
  .filter((f) => f.endsWith(".css"))
  .sort()
  .map((f) => ({ figure: /^5-(.+)\.css$/.exec(f)?.[1] ?? "", css: pressed(readFileSync(join(styles, f), "utf8")) }));
/** Whether a sheet is that of one figure. Nothing is drawn before the sheets are there, so a page loads only its own. */
const single = new Set(readdirSync(join(root, "src/figures")).concat(readdirSync(join(root, "src/machines"))).map((f) => f.replace(".ts", "")));
const link = (name: string, css: string) => {
  const path = `/a/${name}.${hash(css)}.css`;
  emit(path, css);
  return `<link rel="stylesheet" href="${path}">`;
};
const dress = link("site", sheets.filter((s) => !single.has(s.figure)).map((s) => s.css).join(""));
/** The styles of the figures that stand on a page. */
const own = (body: string) => {
  const css = sheets.filter((s) => single.has(s.figure) && body.includes(`id="fig-${s.figure}"`)).map((s) => s.css).join("");
  return css && link("own", css);
};

/* ---------- Scripts ---------- */
async function bundle(entries: string[], extra: Record<string, string>, splitting: boolean) {
  const table = (name: string, folder: string, files: string[]) => `export const ${name} = {\n${files.map((n) => `  ${JSON.stringify(n)}: () => import(${JSON.stringify(join(root, "src", folder, `${n}.ts`))}),`).join("\n")}\n};\n`;
  // A stage has the name of the figure or the machine it belongs to. Other files in its folder are parts of one.
  const staged = within("client/labs", "stage.ts").filter((n) => n === "opening" || names.includes(n) || machineNames.includes(n));
  const tables: Record<string, string> = { figures: table("figures", "figures", names), machines: table("machines", "machines", machineNames), labs: table("labs", "client/labs", staged) };
  const built = await Bun.build({
    entrypoints: entries.map((e) => join(root, "src/client", e)),
    target: "browser",
    format: "esm",
    splitting,
    minify: !process.env.PLAIN,
    naming: { entry: "[name]-[hash].[ext]", chunk: "[name]-[hash].[ext]" },
    define: { ...define, ...extra },
    plugins: [
      {
        name: "tables",
        setup(b) {
          b.onResolve({ filter: /^virtual:/ }, ({ path }) => ({ path: path.slice(8), namespace: "tables" }));
          b.onLoad({ filter: /.*/, namespace: "tables" }, ({ path }) => ({ contents: tables[path]!, loader: "js" }));
          if (only && !only.includes("opening")) b.onLoad({ filter: /client\/morning\.ts$/ }, () => ({ contents: "export const morning = () => {};", loader: "js" }));
        },
      },
    ],
  });
  if (!built.success) throw new AggregateError(built.logs, "The scripts did not bundle");
  const paths: string[] = [];
  for (const file of built.outputs) {
    const path = `/a/${file.path.replace(/^\.?\//, "")}`;
    if (file.kind === "entry-point") paths.push(path);
    emit(path, new Uint8Array(await file.arrayBuffer()));
  }
  return paths;
}
const [worker] = await bundle(["engine.worker.ts"], {}, false);
const [mover] = await bundle(["physics-worker.ts"], {}, false);

/* ---------- The physics ---------- */
const motion = join(root, "physics/out");
if (!moves) console.warn("physics/out/motion.wasm is missing, so every machine on this build stands still: run `bun run physics`.");
/** Its script, its module and its worker, where `client/physics.ts` looks for them. */
const physics = moves
  ? [...["motion.js", "motion.wasm"].map((name) => {
      const data = readFileSync(join(motion, name));
      const path = `/engine/${name.replace(".", `.${hash(data)}.`)}`;
      emit(path, data);
      return path;
    }), mover]
  : [];
const threads = await bundle(["drawer.ts", "grower.ts"], { ENGINE_WORKER: JSON.stringify(worker) }, true);
const [drawer, grower] = ["drawer", "grower"].map((name) => threads.find((p) => p.includes(`/${name}-`))!);
const scripts = await bundle(["home.ts", "terminal.ts", "bare.ts"], { ENGINE_WORKER: JSON.stringify(worker), DRAWER: JSON.stringify(drawer), GROWER: JSON.stringify(grower) }, true);
const script = (name: string) => scripts.find((p) => p.includes(`/${name}-`))!;

/* ---------- Pages ---------- */
const media = join(root, "media");
const art = !!process.env.ART;
const share = (name: keyof typeof CARDS): Picture => {
  const url = (file: string) => {
    const path = join(media, "share", file);
    // The studio photographs the site itself for some of its pictures, so its own build may run before they exist.
    if (!existsSync(path) && !art) throw Error(`${path} is missing: run \`bun run art\` first.`);
    return `/media/share/${file}?v=${existsSync(path) ? hash(readFileSync(path)) : "0"}`;
  };
  return { src: url(`${name}.jpg`), wide: url(`${name}-wide.jpg`), alt: CARDS[name].alt };
};
const head = (js: string) => `${physics.length ? `<meta name="fconc-physics" content="${physics.join(" ")}">` : ""}<link rel="alternate" type="text/plain" title="For agents" href="/llms.txt">${dress}<link rel="modulepreload" href="${js}"><script type="module" src="${js}"></script>`;
/** What search engines read about the site: its name, the program, and where a page belongs. */
const facts = (...things: object[]) => `<script type="application/ld+json">${JSON.stringify({ "@context": "https://schema.org", "@graph": things }).replaceAll("<", "\\u003c")}</script>`;
const about = facts(
  { "@type": "WebSite", name: "FrankenConcrete", url: `${origin}/` },
  {
    "@type": "SoftwareApplication",
    name: "FrankenConcrete",
    description: tagline,
    url: `${origin}/`,
    image: origin + share("home").src,
    applicationCategory: "BusinessApplication",
    operatingSystem: "Any, in a browser or with Node",
    downloadUrl: `${origin}/fconc.mjs`,
    sameAs: repo,
    license: `${repo}/blob/main/LICENSE`,
    offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
  },
);
const trail = (path: string, name: string) =>
  facts({
    "@type": "BreadcrumbList",
    itemListElement: [
      { "@type": "ListItem", position: 1, name: "FrankenConcrete", item: `${origin}/` },
      { "@type": "ListItem", position: 2, name, item: origin + path },
    ],
  });
const page = (o: Omit<Shell, "nav">) => emit(o.path === "/404/" ? "404.html" : `${o.path}index.html`, shell({ ...o, head: o.head.replace(dress, dress + own(o.body)), nav }));

page({ path: "/", title: "FrankenConcrete · Run the pour before the truck leaves", body: joined(site.front), head: (only ? "" : forward) + head(script("home")) + about, share: share("home") });
if (!only) {
  for (const c of chapters) page({ path: `/${c.id}/`, title: c.title, description: c.blurb, body: joined(site.own[c.id]!), head: head(script("home")) + trail(`/${c.id}/`, c.title), share: share(c.id) });
  page({
    path: "/terminal/",
    title: "Run the concrete engine in your browser",
    description: "Run FrankenConcrete in your browser on real bridges, real cement prices and real plants, or on a file of yours.",
    body: terminal((await ask(FIRST.split(" "), real)).data),
    head: head(script("terminal")) + trail("/terminal/", "Terminal"),
    solid: true,
    share: share("terminal"),
  });
  page({
    path: "/404/",
    title: "Page not found",
    body: `<section class="missing opener" data-chapter="dispatch"><img class="art" src="/media/art/dispatch.webp" width="1600" height="1000" alt=""><div class="wrap"><p class="micro">404</p><h1>This page <em>never left the plant</em>.</h1><p class="lede">There’s nothing at this address.</p><div class="cta"><a class="btn paint" href="/">Back to the start</a><a class="btn" href="/terminal/">Open the terminal</a></div></div></section>`,
    head: head(script("bare")),
    solid: true,
    share: share("home"),
  });
}

/* ---------- Files ---------- */
// Tools leave hidden folders of their own beside the pictures. None of those belong on the site.
const shown = (path: string) => !basename(path).startsWith(".") && ![TREE_FOLDER, AIR_FOLDER, STREET_FOLDER, NEAR_FOLDER].includes(path);
const copy = (from: string, to: string) => {
  for (const f of readdirSync(from, { withFileTypes: true })) {
    const path = join(from, f.name);
    if (!shown(path)) continue;
    if (f.isDirectory()) copy(path, join(to, f.name));
    else emit(join(to, f.name), readFileSync(path));
  }
};
copy(join(root, "static"), "");
if (existsSync(media)) copy(media, "media");
for (const [name, pkg, file] of [
  ["inter", "inter", "inter-latin-wght-normal"],
  ["mono", "jetbrains-mono", "jetbrains-mono-latin-wght-normal"],
] as const) {
  const dir = join(root, "node_modules/@fontsource-variable", pkg);
  emit(`/fonts/${name}.woff2`, readFileSync(join(dir, "files", `${file}.woff2`)));
  emit(`/fonts/${name}-license.txt`, readFileSync(join(dir, "LICENSE")));
}
const paths = ["/", ...chapters.map((c) => `/${c.id}/`), "/terminal/"];
emit("sitemap.xml", `<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">${paths.map((p) => `<url><loc>${origin}${p}</loc></url>`).join("")}</urlset>`);
// What people and agents take away with them. These addresses stay while what is behind them changes.
emit("fconc.mjs", launcher());
emit("fconc.wasm", wasm);
emit("llms.txt", llms());
emit("robots.txt", `User-agent: *\nAllow: /\nSitemap: ${origin}/sitemap.xml\n`);
emit("_headers", ["/a/*", "/fonts/*", "/engine/*"].map((p) => `${p}\n  Cache-Control: public, max-age=31536000, immutable\n`).join("") + "/llms.txt\n  Content-Type: text/plain; charset=utf-8\n/*\n  X-Content-Type-Options: nosniff\n  Referrer-Policy: strict-origin-when-cross-origin\n");
keep(out, sums);
console.log(`Built ${paths.length + 1} pages into ${out}: ${names.length} figures drawn by ${wasmPath}, ${machineNames.length} machines.`);
