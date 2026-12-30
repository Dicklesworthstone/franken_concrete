// Runs before the static assets: one canonical address over HTTPS, and the right type and packing for the engine.
export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    if (url.hostname === "www.franken-concrete.com" || (url.hostname === "franken-concrete.com" && url.protocol === "http:")) {
      url.hostname = "franken-concrete.com";
      url.protocol = "https:";
      return Response.redirect(url.href, 308);
    }
    const engine = url.pathname.startsWith("/engine/") && url.pathname.endsWith(".wasm");
    // Cloudflare writes a header of its own over the browser's, and says here what the browser takes.
    if (engine && /\bbr\b/.test(request.cf?.clientAcceptEncoding ?? request.headers.get("Accept-Encoding") ?? "")) {
      const packed = await env.ASSETS.fetch(new Request(`${url.origin}${url.pathname}.br`, { method: request.method }));
      if (packed.status === 200) {
        // The build packed it as small as it gets. What Cloudflare makes of it in passing is nearly a third larger.
        const sent = new Response(packed.body, { status: 200, headers: packed.headers, encodeBody: "manual" });
        sent.headers.set("Content-Encoding", "br");
        sent.headers.set("Vary", "Accept-Encoding");
        return typed(sent, "application/wasm");
      }
    }
    const response = await env.ASSETS.fetch(request);
    if (response.status >= 400) {
      // While a new version rolls out, a page can ask for a file its edge doesn't have yet. Don't let that answer stick.
      const missing = new Response(response.body, response);
      missing.headers.set("Cache-Control", "no-store");
      return missing;
    }
    // Streaming compilation needs application/wasm. Cloudflare compresses text and leaves files of unknown type as they are,
    // so records go as text: that of the slump tests is 527 KB, and 45 compressed.
    if (response.ok && engine) return typed(new Response(response.body, response), "application/wasm");
    if (response.ok && url.pathname.endsWith(".bin")) return typed(new Response(response.body, response), "text/plain; charset=x-user-defined");
    // The engine to take home keeps its address when it changes, so nobody may hold on to an old one.
    if (response.ok && url.pathname === "/fconc.wasm") {
      const own = new Response(response.body, response);
      own.headers.set("Content-Type", "application/wasm");
      return own;
    }
    return response;
  },
};

/** For files whose name carries the hash of what is in them. */
function typed(response, type) {
  response.headers.set("Content-Type", type);
  response.headers.set("Cache-Control", "public, max-age=31536000, immutable");
  return response;
}
