/** Draws the world behind the headline, and pins what each truck and each job is doing to its place in the picture. */
import * as THREE from "three";
import type { Site, Trip } from "../scenarios/day";
import { INK, siteNames, V, world } from "./world";

export interface Scene {
  load(trips: Trip[], outage?: number): void;
  show(minute: number): void;
}
const clamp = (v: number, lo = 0, hi = 1) => Math.min(hi, Math.max(lo, v));
/** Lets the browser answer the reader between two pieces of work. */
const breathe = () => new Promise<void>((done) => setTimeout(done));

export async function build(stage: HTMLElement): Promise<Scene> {
  const canvas = stage.querySelector("canvas")!;
  const tags = stage.querySelector<HTMLElement>(".tags")!;
  const renderer = new THREE.WebGLRenderer({ canvas, antialias: true, powerPreference: "high-performance" });
  renderer.toneMapping = THREE.ACESFilmicToneMapping;
  renderer.toneMappingExposure = 1.12;
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = THREE.PCFShadowMap;
  await breathe();
  const w = await world(breathe);
  const fog = (w.scene.fog = new THREE.Fog(INK, 1, 1000));

  const tag = (cls: string) => {
    const el = document.createElement("span");
    el.className = `tag ${cls}`;
    tags.append(el);
    return el;
  };
  const units = [1, 2, 3, 4].map(() => tag("unit"));
  const signs = { tower: tag("job"), footing: tag("job"), slab: tag("job") } as Record<Site, HTMLElement>;
  const plant = tag("job");
  const size = new Map<HTMLElement, { w: number; h: number }>();
  const say = (el: HTMLElement, html: string, cls: string) => {
    if (el.dataset.html === html && el.className === cls && size.has(el)) return;
    el.dataset.html = html;
    el.innerHTML = html;
    el.className = cls;
    size.set(el, { w: el.offsetWidth, h: el.offsetHeight });
  };

  const camera = new THREE.PerspectiveCamera(24, 1, 20, 900);
  let [width, height, minute, lean, leanTo, ready] = [0, 0, 0, 0, 0, false];
  const spot = V(0, 0, 0);
  /** Puts each label over its place, and lifts one that would cover a label already there. */
  function pin(labels: [el: HTMLElement, at: THREE.Vector3][]) {
    const taken: { x: number; y: number; w: number; h: number }[] = [];
    for (const [el, at] of labels) {
      const { w, h } = size.get(el)!;
      spot.copy(at).project(camera);
      const x = clamp((spot.x * 0.5 + 0.5) * width, w / 2 + 8, width - w / 2 - 8);
      let y = (-spot.y * 0.5 + 0.5) * height;
      for (let tries = 0; tries < 8; tries++) {
        const under = taken.find((t) => Math.abs(t.x - x) < (t.w + w) / 2 + 3 && y > t.y - t.h - 3 && y - h < t.y + 3);
        if (!under) break;
        y = under.y - under.h - 4;
      }
      taken.push({ x, y, w, h });
      el.style.transform = `translate(${x.toFixed(1)}px,${y.toFixed(1)}px) translate(-50%,-100%)`;
    }
  }
  /** Fits the place to the stage: beside the headline on a wide one, above it on a phone. */
  function frame() {
    const narrow = width < 961;
    const azimuth = THREE.MathUtils.degToRad(33 + lean * 5);
    const elevation = THREE.MathUtils.degToRad(narrow ? 34 : 25 - lean * 0.6);
    const span = narrow ? 96 : Math.max(136, camera.aspect * 74);
    const distance = span / 2 / Math.tan(THREE.MathUtils.degToRad(camera.fov) / 2) / camera.aspect;
    const target = V(-1, 7, 1);
    camera.position.set(target.x + Math.sin(azimuth) * Math.cos(elevation) * distance, target.y + Math.sin(elevation) * distance, target.z + Math.cos(azimuth) * Math.cos(elevation) * distance);
    camera.lookAt(target);
    camera.near = Math.max(10, distance - 110);
    camera.far = distance + 220;
    fog.near = distance + 8;
    fog.far = distance + 120;
    camera.setViewOffset(width, height, narrow ? 0 : -width * 0.19, narrow ? 0 : height * 0.075, width, height);
    camera.updateProjectionMatrix();
  }
  function draw() {
    if (!width || !ready) return;
    lean += (leanTo - lean) * 0.08;
    frame();
    const now = w.to(minute);
    renderer.render(w.scene, camera);
    const labels: [HTMLElement, THREE.Vector3][] = [];
    for (const [s, el] of Object.entries(signs) as [Site, HTMLElement][]) {
      const p = now.pours[s];
      const full = p.placed > p.ordered - 0.01;
      say(el, `<span>${siteNames[s]}</span><i>${Math.round(p.placed)}/${p.ordered}</i>`, `tag job ${full ? "done" : ""}`);
      el.style.setProperty("--f", (p.placed / p.ordered).toFixed(3));
      labels.push([el, p.at]);
    }
    say(plant, now.down ? "<em>Plant down</em>" : "<span>Batch plant</span>", `tag ${now.down ? "hold" : ""}`);
    labels.push([plant, w.plant]);
    now.units.forEach((u, i) => {
      const age = u.age == null ? "" : `<i>${Math.floor(u.age)} min</i>`;
      say(units[i]!, `<b>${i + 1}</b>${u.note ? `<em>${u.note}</em>` : age ? `<span>${u.yards} yd³</span>${age}` : ""}`, `tag unit ${u.note ? "hold" : u.state === "live" ? "live" : ""}`);
    });
    // The nearer truck keeps its label where it is; the one behind moves up.
    for (const i of [0, 1, 2, 3].sort((a, b) => camera.position.distanceTo(now.units[a]!.at) - camera.position.distanceTo(now.units[b]!.at))) labels.push([units[i]!, now.units[i]!.at]);
    pin(labels);
  }

  let raf = 0;
  const poke = () =>
    (raf ||= requestAnimationFrame(() => {
      raf = 0;
      draw();
      if (Math.abs(leanTo - lean) > 0.002) poke();
    }));
  new ResizeObserver(() => {
    width = stage.clientWidth;
    height = stage.clientHeight;
    if (!width || !height) return;
    renderer.setPixelRatio(Math.min(devicePixelRatio || 1, width < 700 ? 2 : 1.75));
    renderer.setSize(width, height, false);
    camera.aspect = width / height;
    draw();
  }).observe(stage);
  // The graphics driver builds the shaders on its own threads; drawing before they are done would stop the page.
  await renderer.compileAsync(w.scene, camera);
  await breathe();
  ready = true;
  if (matchMedia("(hover: hover) and (prefers-reduced-motion: no-preference)").matches)
    stage.parentElement!.addEventListener("pointermove", (e) => {
      leanTo = clamp((e.clientX / innerWidth) * 2 - 1, -1, 1);
      poke();
    });

  return {
    load(next, outage = 0) {
      w.load(next, outage);
      poke();
    },
    show(t) {
      minute = t;
      draw();
    },
  };
}
