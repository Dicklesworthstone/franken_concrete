/**
 * Serves the built site locally the way the Worker does: index.html for a folder, the 404 page when there is nothing,
 * WebAssembly with its own content type, and the headers of the folder's `_headers`, so that a browser keeps what it would
 * keep from the live site. PORT picks the port.
 */
import { existsSync, readFileSync, statSync } from "node:fs";
import { join, normalize, resolve } from "node:path";

const out = resolve(import.meta.dir, "..", process.env.OUT_DIR ?? "out");

const find = (out: string, path: string) => {
  const target = normalize(join(out, decodeURIComponent(path)));
  if (!target.startsWith(out)) return undefined;
  if (existsSync(target) && statSync(target).isFile()) return target;
  const index = join(target, "index.html");
  return existsSync(index) ? index : undefined;
};

/** The rules of a `_headers` file: a path, which may end in a star, and under it the headers that it adds. */
const rules = (folder: string) => {
  const file = join(folder, "_headers");
  const list: { path: string; add: [string, string][] }[] = [];
  for (const line of existsSync(file) ? readFileSync(file, "utf8").split("\n") : [])
    if (/^\S/.test(line)) list.push({ path: line.trim(), add: [] });
    else if (line.includes(":")) list.at(-1)!.add.push([line.slice(0, line.indexOf(":")).trim(), line.slice(line.indexOf(":") + 1).trim()]);
  return (path: string) => list.filter((r) => (r.path.endsWith("*") ? path.startsWith(r.path.slice(0, -1)) : path === r.path)).flatMap((r) => r.add);
};

export const serve = (port: number, folder = out) => {
  const added = rules(folder);
  return Bun.serve({
    port,
    // Not "localhost", which is two addresses: another program may have the same port on the other, and a browser may ask that.
    hostname: "127.0.0.1",
    fetch(request) {
      const path = new URL(request.url).pathname;
      const found = find(folder, path);
      if (!found) {
        // One lab on a page of its own is built without the page for what is missing.
        const missing = join(folder, "404.html");
        return new Response(existsSync(missing) ? Bun.file(missing) : "404", { status: 404, headers: { "content-type": "text/html; charset=utf-8" } });
      }
      const headers = new Headers(added(path));
      if (found.endsWith(".wasm")) headers.set("content-type", "application/wasm");
      if (found.endsWith(".wasm") && /\bbr\b/.test(request.headers.get("accept-encoding") ?? "") && existsSync(`${found}.br`)) {
        headers.set("content-encoding", "br");
        return new Response(Bun.file(`${found}.br`), { headers });
      }
      return new Response(Bun.file(found), { headers });
    },
  });
};

if (import.meta.main) console.log(`serving ${out} at ${serve(Number(process.env.PORT ?? 8863)).url}`);
