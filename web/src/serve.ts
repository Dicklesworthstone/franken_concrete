/**
 * Serves the built site locally the way the Worker does: index.html for a folder, the 404 page when there is nothing,
 * and WebAssembly with its own content type. PORT picks the port.
 */
import { existsSync, statSync } from "node:fs";
import { join, normalize, resolve } from "node:path";

const out = resolve(import.meta.dir, "..", process.env.OUT_DIR ?? "out");

const find = (out: string, path: string) => {
  const target = normalize(join(out, decodeURIComponent(path)));
  if (!target.startsWith(out)) return undefined;
  if (existsSync(target) && statSync(target).isFile()) return target;
  const index = join(target, "index.html");
  return existsSync(index) ? index : undefined;
};

export const serve = (port: number, folder = out) =>
  Bun.serve({
    port,
    hostname: "localhost",
    fetch(request) {
      const found = find(folder, new URL(request.url).pathname);
      if (!found) {
        // One lab on a page of its own is built without the page for what is missing.
        const missing = join(folder, "404.html");
        return new Response(existsSync(missing) ? Bun.file(missing) : "404", { status: 404, headers: { "content-type": "text/html; charset=utf-8" } });
      }
      return new Response(Bun.file(found), { headers: found.endsWith(".wasm") ? { "content-type": "application/wasm" } : undefined });
    },
  });

if (import.meta.main) console.log(`serving ${out} at http://localhost:${serve(Number(process.env.PORT ?? 8863)).port}/`);
