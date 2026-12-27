/**
 * Checks the built site before it ships: every page has one h1 and a title, no template leaked `undefined` or `NaN`,
 * ids are unique, every anchor has a target (on this page or the one it names), and every local address resolves to a
 * built file, the share image included. Every file has to hold what the build wrote into it.
 */
import { existsSync, readdirSync, statSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { kept, unsound } from "./sums";

const root = resolve(import.meta.dir, "..");
const out = resolve(root, process.env.OUT_DIR ?? "out");
const problems: string[] = unsound(out, kept(out));

const walk = (dir: string): string[] =>
  readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    return statSync(path).isDirectory() ? walk(path) : [path];
  });

const files = walk(out);
for (const f of files) if (/(^|\/)\./.test(relative(out, f))) problems.push(`${relative(out, f)}: a hidden file would be published`);
const pages = files.filter((f) => f.endsWith(".html"));
const local = (url: string) => !/^(?:[a-z]+:|\/\/|#|data:)/i.test(url);
const resolves = (url: string) => {
  const path = decodeURI(url.split(/[?#]/)[0]!);
  if (path === "" || path === "/") return existsSync(join(out, "index.html"));
  const target = join(out, path);
  return existsSync(target) && (statSync(target).isFile() || existsSync(join(target, "index.html")));
};

/** The ids on every page, by its address. The terminal takes a command after `#run=`. */
const idsAt = new Map<string, Set<string>>(await Promise.all(pages.map(async (page) => [`/${relative(out, page).replace(/index\.html$/, "")}`, new Set([...(await Bun.file(page).text()).matchAll(/\sid="([^"]+)"/g)].map((m) => m[1]!))] as const)));
for (const page of pages) {
  const html = await Bun.file(page).text();
  const name = relative(out, page);
  // Script bodies are code and JSON: the checks below are about markup.
  const markup = html.replace(/<script\b[^>]*>[\s\S]*?<\/script>/g, "");
  const h1 = markup.match(/<h1\b/g)?.length ?? 0;
  if (h1 !== 1) problems.push(`${name}: ${h1} h1 elements`);
  if (!/<title>[^<]+<\/title>/.test(html)) problems.push(`${name}: no title`);
  for (const bad of ["undefined", "NaN", "[object Object]"]) {
    const text = markup.replace(/<[^>]+>/g, " ");
    if (new RegExp(`\\b${bad.replace(/[[\]]/g, "\\$&")}\\b`).test(text) || markup.includes(`="${bad}"`)) {
      problems.push(`${name}: "${bad}" in the markup`);
    }
  }
  const ids = [...markup.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1]!);
  const seen = new Set<string>();
  for (const id of ids) {
    if (seen.has(id)) problems.push(`${name}: duplicate id #${id}`);
    seen.add(id);
  }
  for (const [, url] of markup.matchAll(/\s(?:href|src|srcset)="([^"]+)"/g)) {
    if (url!.startsWith("#")) {
      if (url!.length > 1 && !seen.has(url!.slice(1))) problems.push(`${name}: anchor ${url} has no target`);
    } else if (local(url!) && !resolves(url!)) {
      problems.push(`${name}: ${url} does not resolve`);
    } else if (url!.startsWith("/") && url!.includes("#") && !url!.includes("#run=")) {
      const [path, id] = url!.split("#") as [string, string];
      if (!idsAt.get(path)?.has(id)) problems.push(`${name}: ${url} has no target on that page`);
    }
  }
  for (const pattern of [/="og:image" content="https:\/\/[^/]+([^"]+)"/, /="twitter:image" content="https:\/\/[^/]+([^"]+)"/]) {
    const image = html.match(pattern)?.[1];
    if (!image || !resolves(image)) problems.push(`${name}: the share image ${image ?? ""} is missing`);
  }
}

for (const css of files.filter((f) => f.endsWith(".css"))) {
  // A data: URI carries its own internal references (an SVG filter's url(#n)): not files.
  const text = (await Bun.file(css).text()).replace(/url\((["'])data:[\s\S]*?\1\)/g, "");
  for (const [, url] of text.matchAll(/url\(["']?([^"')]+)["']?\)/g)) {
    if (local(url!) && !url!.startsWith("data:") && !resolves(url!.startsWith("/") ? url! : `/${relative(out, join(css, "..", url!))}`)) {
      problems.push(`${relative(out, css)}: ${url} does not resolve`);
    }
  }
}

if (problems.length) {
  console.error(problems.map((p) => `  ✗ ${p}`).join("\n"));
  console.error(`check: ${problems.length} problem${problems.length > 1 ? "s" : ""} in ${relative(root, out)}/`);
  process.exit(1);
}
console.log(`check: ${pages.length} pages, ${files.length} files, all links and ids resolve`);
