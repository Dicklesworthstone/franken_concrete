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
    if (url.pathname.endsWith(".wasm") && response.ok) {
      // Streaming compilation needs application/wasm; the file name carries its content hash.
      const typed = new Response(response.body, response);
      typed.headers.set("Content-Type", "application/wasm");
      typed.headers.set("Cache-Control", "public, max-age=31536000, immutable");
      return typed;
    }
    return response;
  },
};
