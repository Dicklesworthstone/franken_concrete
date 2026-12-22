/**
 * Builds the site into `out/`. Every live figure is drawn here first by running the real engine, so the page holds
 * real results before any script loads. Run `bun run wasm` once beforehand to compile the engine.
 */
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { CARDS } from "./cards";
import type { Found } from "./client/chrome";
import { run } from "./client/wasi";
import { engineDir, fixtures, refusals, verbs } from "./data";
import { tables, type Ask, type Figure } from "./figures/lib";
import { chapters, home, nav } from "./home";
import { origin, shell, type Picture, type Shell } from "./layout";
import { stills } from "./parts";
import { records } from "./records";
import { calm, play } from "./scenarios/day";
import { worked } from "./tables";
import { FIRST, needsDisk, REAL, terminal } from "./terminal";

const root = resolve(import.meta.dir, "..");
// OUT_DIR lets two builds run side by side without clearing each other's output.
const out = resolve(root, process.env.OUT_DIR ?? "out");
rmSync(out, { recursive: true, force: true });
function emit(path: string, data: string | Uint8Array) {
  const dest = join(out, path);
  mkdirSync(dirname(dest), { recursive: true });
  writeFileSync(dest, data);
}
const hash = (data: string | Uint8Array) => Bun.hash(data).toString(16).padStart(16, "0").slice(0, 10);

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
const known = await worked(ask, hash(wasm));
tables.load = async () => known;
const recordFiles = ["pittsburgh", "country", "tape"] as const;
const record = (name: string) => JSON.parse(readFileSync(join(root, "data", `${name}.json`), "utf8"));
records.load = async (name) => record(name);
const figureDir = join(root, "src/figures");
const names = readdirSync(figureDir)
  .filter((f) => f.endsWith(".ts") && !f.endsWith(".test.ts") && f !== "lib.ts")
  .map((f) => f.slice(0, -3))
  .sort();
for (const name of names) {
  const spec = (await import(join(figureDir, `${name}.ts`))).default as Figure;
  const data = await spec.run(ask, spec.state);
  stills.set(name, { spec, exit: last, say: spec.say(spec.state, data), view: spec.view(spec.state, data), shot: spec.shot(spec.state, data), scene: spec.scene?.(spec.state, data), data });
}
/** The files behind the real-record figures, so the terminal has them on its disk too. */
const real: Record<string, string> = Object.fromEntries(REAL.flatMap(([, name]) => Object.entries(stills.get(name)!.shot.files!).map(([k, v]) => [k, JSON.stringify(v)])));
const body = home(await play(ask, calm), await play(ask, { ...calm, outage: 60 }), known);

/* ---------- Data the page asks for later ---------- */
const later = (name: string, data: unknown) => {
  const text = JSON.stringify(data);
  const path = `/a/${name}.${hash(text)}.json`;
  emit(path, text);
  return path;
};
/** What the search box can find: the page's own sections, every command, and every refusal. */
const words = (html: string) => html.replace(/<[^>]+>/g, "").replaceAll("&quot;", '"').replaceAll("&lt;", "<").replaceAll("&gt;", ">").replaceAll("&amp;", "&").trim();
const sections = body.split(/(?=<section class="(?:sec|opener|band)[ "])/).slice(1).map((part): Found => {
  const id = part.match(/ id="([\w-]+)"/)![1]!;
  const head = part.match(/<h[23][^>]*>([\s\S]*?)<\/h[23]>/)![1]!;
  const text = part.match(/<\/h[23]><p[^>]*>([\s\S]*?)<\/p>/)?.[1] ?? "";
  return ["Section", words(head), words(text), `/#${id}`];
});
const lookup = (code: string) => `/terminal/#run=${encodeURIComponent(`refusal explain ${code}`)}`;
const found: Found[] = [
  ...sections,
  ...verbs.map((v): Found => ["Command", v.name, v.about, needsDisk(v) ? "/terminal/" : `/terminal/#run=${encodeURIComponent(v.examples[0]!.replace(/^fconc ?/, ""))}`]),
  ...refusals.map((r): Found => ["Refusal", `${r.code.slice(-3)} ${r.name}`, r.meaning || "Next: " + r.fix.replaceAll("`", ""), lookup(r.code.slice(-3))]),
];
const define = Object.fromEntries(
  Object.entries({
    REFUSALS: later("refusals", refusals.map((r) => [r.code, r.name, r.meaning, r.fix, r.planned ? 1 : 0])),
    FIXTURES: later("fixtures", { ...fixtures, ...real }),
    TABLES: later("tables", { mornings: known.mornings, evidence: known.evidence }),
    SEARCH: later("search", found),
    RECORDS: Object.fromEntries(recordFiles.map((name) => [name, later(name, record(name))])),
    ENGINE_WASM: wasmPath,
  }).map(([k, v]) => [k, JSON.stringify(v)]),
);

/* ---------- Styles ---------- */
const styles = join(root, "src/styles");
const css = readdirSync(styles)
  .filter((f) => f.endsWith(".css"))
  .sort()
  .map((f) => readFileSync(join(styles, f), "utf8"))
  .join("\n");
const sheet = `/a/site.${hash(css)}.css`;
emit(sheet, css);

/* ---------- Scripts ---------- */
async function bundle(entries: string[], extra: Record<string, string>, splitting: boolean) {
  const table = `export const figures = {\n${names.map((n) => `  ${JSON.stringify(n)}: () => import(${JSON.stringify(join(figureDir, `${n}.ts`))}),`).join("\n")}\n};\n`;
  const built = await Bun.build({
    entrypoints: entries.map((e) => join(root, "src/client", e)),
    target: "browser",
    format: "esm",
    splitting,
    minify: true,
    naming: { entry: "[name]-[hash].[ext]", chunk: "[name]-[hash].[ext]" },
    define: { ...define, ...extra },
    plugins: [
      {
        name: "figures",
        setup(b) {
          b.onResolve({ filter: /^virtual:figures$/ }, () => ({ path: "virtual:figures", namespace: "figures" }));
          b.onLoad({ filter: /.*/, namespace: "figures" }, () => ({ contents: table, loader: "js" }));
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
const scripts = await bundle(["home.ts", "terminal.ts", "bare.ts"], { ENGINE_WORKER: JSON.stringify(worker) }, true);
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
const head = (js: string) => `<link rel="stylesheet" href="${sheet}"><link rel="modulepreload" href="${js}"><script type="module" src="${js}"></script>`;
const page = (o: Omit<Shell, "nav">) => emit(o.path === "/404/" ? "404.html" : `${o.path}index.html`, shell({ ...o, nav }));

page({ path: "/", title: "FrankenConcrete · Run the pour before the truck leaves", body, head: head(script("home")), share: share("home") });
for (const c of chapters) page({ path: `/${c.id}/`, title: c.label, description: c.blurb, body, head: head(script("home")), start: c.id, share: share(c.id) });
page({
  path: "/terminal/",
  title: "Terminal",
  description: "Run FrankenConcrete in your browser on real bridges, real cement prices and real plants, or on a file of yours.",
  body: terminal((await ask(FIRST.split(" "), real)).data),
  head: head(script("terminal")),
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

/* ---------- Files ---------- */
// Tools leave hidden folders of their own beside the pictures. None of those belong on the site.
const shown = (path: string) => !basename(path).startsWith(".");
cpSync(join(root, "static"), out, { recursive: true, filter: shown });
if (existsSync(media)) cpSync(media, join(out, "media"), { recursive: true, filter: shown });
for (const [name, pkg, file] of [
  ["inter", "inter", "inter-latin-wght-normal"],
  ["mono", "jetbrains-mono", "jetbrains-mono-latin-wght-normal"],
] as const) {
  const dir = join(root, "node_modules/@fontsource-variable", pkg);
  emit(`/fonts/${name}.woff2`, readFileSync(join(dir, "files", `${file}.woff2`)));
  emit(`/fonts/${name}-license.txt`, readFileSync(join(dir, "LICENSE")));
}
const pages = ["/", ...chapters.map((c) => `/${c.id}/`), "/terminal/"];
emit("sitemap.xml", `<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">${pages.map((p) => `<url><loc>${origin}${p}</loc></url>`).join("")}</urlset>`);
emit("robots.txt", `User-agent: *\nAllow: /\nSitemap: ${origin}/sitemap.xml\n`);
emit("_headers", ["/a/*", "/fonts/*", "/engine/*"].map((p) => `${p}\n  Cache-Control: public, max-age=31536000, immutable\n`).join("") + "/*\n  X-Content-Type-Options: nosniff\n  Referrer-Policy: strict-origin-when-cross-origin\n");
console.log(`Built ${pages.length + 1} pages into ${out}: ${names.length} figures drawn by ${wasmPath}.`);
