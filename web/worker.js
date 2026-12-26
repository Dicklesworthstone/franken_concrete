// Runs before the static assets: one canonical address over HTTPS, and the right type for the engine.
export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    if (url.hostname === "www.franken-concrete.com" || (url.hostname === "franken-concrete.com" && url.protocol === "http:")) {
      url.hostname = "franken-concrete.com";
      url.protocol = "https:";
      return Response.redirect(url.href, 308);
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
    const type = url.pathname.endsWith(".wasm") ? "application/wasm" : url.pathname.endsWith(".bin") ? "text/plain; charset=x-user-defined" : undefined;
    if (type && response.ok) {
      // The file name carries its content hash.
      const typed = new Response(response.body, response);
      typed.headers.set("Content-Type", type);
      typed.headers.set("Cache-Control", "public, max-age=31536000, immutable");
      return typed;
    }
    return response;
  },
};
