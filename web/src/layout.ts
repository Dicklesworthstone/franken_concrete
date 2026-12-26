/** The document around every page: head, header, search and footer. */
import { escape, icon } from "./parts";

export const origin = "https://franken-concrete.com";
export const repo = "https://github.com/Dicklesworthstone/franken_concrete";
export const planUrl = `${repo}/blob/main/COMPREHENSIVE_PLAN_FOR_FRANKEN_CONCRETE.md`;
export const readmeUrl = `${repo}#readme`;

export const tagline =
  "An open-source engine for cement and concrete, written in Rust. It saves a bad morning, checks a truck against 204 real bridges at once and finds the cheapest mix with proof. Run it in your browser on real records.";

/** A cracked slab, stitched. Crews repair concrete this way: steel staples set across the crack. */
export const mark = `<svg class="mark" viewBox="0 0 32 32" aria-hidden="true"><path class="slab" d="M8 2h16a6 6 0 0 1 6 6v16a6 6 0 0 1-6 6H8a6 6 0 0 1-6-6V8a6 6 0 0 1 6-6z"/><path class="crack" d="M19 2l-5 8 5 6-6 7 2 7"/><path class="staple" d="M10.500 8.500l9 3M10.500 17.500l10-2M9 23.500l9 3"/></svg>`;

export interface Picture {
  /** Without its folder: `home` for /media/share/home.jpg. */
  src: string;
  /** The 2:1 cut that X shows. */
  wide: string;
  alt: string;
}
export interface Shell {
  title: string;
  path: string;
  body: string;
  description?: string;
  nav: string;
  head: string;
  /** Pages without a picture behind the header get a solid one. */
  solid?: boolean;
  share: Picture;
}

/** A page that a pointer rests on, or a finger touches, is fetched before it is asked for, where the browser can do that. */
const ahead = `<script type="speculationrules">${JSON.stringify({ prefetch: [{ where: { selector_matches: "a[href^='/']:not([href*='.'])" }, eagerness: "moderate" }] })}</script>`;

export function shell(o: Shell) {
  const nav = o.nav.replace(`href="${o.path}"`, `href="${o.path}" aria-current="page"`);
  const description = o.description ?? tagline;
  const full = o.path === "/" ? o.title : `${o.title} · FrankenConcrete`;
  const missing = o.path === "/404/";
  const meta = (attr: string, name: string, value: string) => `<meta ${attr}="${name}" content="${escape(value)}">`;
  return `<!doctype html><html lang="en"${o.solid ? ' class="solid"' : ""}><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover"><meta name="theme-color" content="#07080a"><title>${escape(full)}</title>${meta("name", "description", description)}${
    missing ? '<meta name="robots" content="noindex">' : `<link rel="canonical" href="${origin + o.path}">`
  }${meta("property", "og:type", "website")}${meta("property", "og:site_name", "FrankenConcrete")}${meta("property", "og:title", full)}${meta("property", "og:description", description)}${meta("property", "og:url", origin + o.path)}${meta("property", "og:image", origin + o.share.src)}${meta("property", "og:image:type", "image/jpeg")}${meta("property", "og:image:width", "1200")}${meta("property", "og:image:height", "630")}${meta("property", "og:image:alt", o.share.alt)}${meta("name", "twitter:card", "summary_large_image")}${meta("name", "twitter:title", full)}${meta("name", "twitter:description", description)}${meta("name", "twitter:image", origin + o.share.wide)}${meta("name", "twitter:image:alt", o.share.alt)}<link rel="icon" href="/icon.svg" type="image/svg+xml"><link rel="preload" href="/fonts/inter.woff2" as="font" type="font/woff2" crossorigin>${ahead}${o.head}</head>
<body><a class="skip" href="#main">Skip to content</a>
<header class="top"><div class="barrow"><a href="/" class="brand">${mark}<span>FrankenConcrete</span></a><nav class="chapters" aria-label="Chapters">${nav}</nav><div class="tools"><button type="button" class="btn small find" data-find aria-label="Search" aria-haspopup="dialog">${icon("search")}<span>Search</span><kbd aria-hidden="true">/</kbd></button><a class="btn small paint gh" href="${repo}">GitHub${icon("out")}</a><details class="menu"><summary aria-label="Menu">${icon("menu")}</summary><nav aria-label="Menu">${nav}<a href="${planUrl}">The plan</a><a href="${repo}">GitHub</a></nav></details></div></div><div class="progress" aria-hidden="true"><i data-progress></i></div></header>
<main id="main">${o.body}</main>
<footer class="outro"><div class="wrap"><a href="/" class="brand">${mark}<span>FrankenConcrete</span></a><p>Open source. MIT with the OpenAI/Anthropic rider.</p><nav aria-label="Project"><a href="${readmeUrl}">README</a><a href="${planUrl}">The plan</a><a href="/terminal/">Terminal</a><a href="${repo}">GitHub</a></nav></div></footer>
<dialog class="palette" data-palette aria-label="Search"><label>${icon("search")}<input type="text" role="combobox" aria-expanded="true" aria-controls="found" aria-autocomplete="list" aria-label="Search" placeholder="A command, a rule, a refusal number" autocomplete="off" spellcheck="false" data-find-box><kbd>esc</kbd></label><ul id="found" role="listbox" aria-label="Results" data-find-list></ul></dialog></body></html>`;
}
