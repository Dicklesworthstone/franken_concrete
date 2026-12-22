/**
 * The room every lab is built in: a canvas that fills its stage, a camera that circles a subject and glides to another,
 * and labels pinned to places. It draws only while it is on screen, and only when something moves.
 */
import * as THREE from "three";

export const INK = 0x07080a;
export const V = (x: number, y: number, z: number) => new THREE.Vector3(x, y, z);
export const clamp = (v: number, lo = 0, hi = 1) => Math.min(hi, Math.max(lo, v));
export const mix = (a: number, b: number, t: number) => a + (b - a) * t;
export const smooth = (t: number) => t * t * (3 - 2 * t);

export interface Look {
  at: THREE.Vector3;
  distance: number;
  /** Degrees around the subject, 0 looking north. */
  turn: number;
  /** Degrees above the ground. */
  rise: number;
}
export interface Pin {
  at: THREE.Vector3;
  html: string;
  cls?: string;
}
/** What a lab gives back: a way to show the figure's newest answer. */
export interface Lab {
  update(scene: any): void;
}

export interface Room {
  renderer: THREE.WebGLRenderer;
  scene: THREE.Scene;
  camera: THREE.PerspectiveCamera;
  narrow(): boolean;
  /** Glides to a view, or jumps there. */
  go(look: Look, jump?: boolean): void;
  pins(list: Pin[]): void;
  /** Calls `step(0..1)` over some milliseconds. A second motion under the same name replaces the first. */
  move(name: string, ms: number, step: (t: number) => void): void;
  /** Runs on every frame while the lab is on screen, for things that never stop. */
  always(step: (seconds: number) => void): void;
  poke(): void;
  /** The pinned or picked thing nearest a pointer, by index into `places`. */
  pick(places: () => THREE.Vector3[], reach: number, choose: (i: number) => void, hover?: (i: number) => void): void;
  start(): Promise<void>;
}

const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
const mouse = matchMedia("(hover: hover)").matches;

export function room(stage: HTMLElement, o: { fov: number; offset?: (narrow: boolean) => [x: number, y: number]; sway?: number; rise?: [number, number]; exposure?: number; shadow?: boolean }): Room {
  const canvas = stage.querySelector("canvas")!;
  const tags = stage.querySelector<HTMLElement>("[data-pins]")!;
  const renderer = new THREE.WebGLRenderer({ canvas, antialias: true, powerPreference: "high-performance" });
  renderer.toneMapping = THREE.ACESFilmicToneMapping;
  renderer.toneMappingExposure = o.exposure ?? 1.1;
  renderer.shadowMap.enabled = !!o.shadow;
  renderer.shadowMap.type = THREE.PCFShadowMap;
  const scene = new THREE.Scene();
  scene.background = new THREE.Color(INK);
  const camera = new THREE.PerspectiveCamera(o.fov, 1, 1, 5000);
  let [width, height, ready, seen, raf, last] = [0, 0, false, false, 0, 0];
  const narrow = () => width < 820;

  /* ---------- Where the camera is, and where the reader has turned it ---------- */
  let look: Look = { at: V(0, 0, 0), distance: 100, turn: 0, rise: 30 };
  let [turned, raised] = [0, 0];
  const moves = new Map<string, { from: number; ms: number; step: (t: number) => void }>();
  const loops: ((s: number) => void)[] = [];
  const frame = (now: number) => {
    const sway = still || !mouse ? 0 : Math.sin(now / 9000) * (o.sway ?? 3);
    const [a, e] = [THREE.MathUtils.degToRad(look.turn + turned + sway), THREE.MathUtils.degToRad(clamp(look.rise + raised, ...(o.rise ?? [12, 80])))];
    // The studio frames the same scene for the share cards: shift right, shift down, zoom.
    const set = stage.dataset.frame?.split(" ").map(Number);
    const d = look.distance * (set?.[2] ?? 1);
    camera.position.set(look.at.x + Math.sin(a) * Math.cos(e) * d, look.at.y + Math.sin(e) * d, look.at.z + Math.cos(a) * Math.cos(e) * d);
    camera.lookAt(look.at);
    camera.near = d / 40;
    camera.far = d * 8;
    const [x, y] = set ?? o.offset?.(narrow()) ?? [0, 0];
    camera.setViewOffset(width, height, -width * x!, -height * y!, width, height);
    camera.updateProjectionMatrix();
  };

  /* ---------- Labels ---------- */
  let list: { el: HTMLElement; at: THREE.Vector3; w: number; h: number; side: boolean }[] = [];
  const spot = V(0, 0, 0);
  /** The panels lying over the stage, which a label may not slip under. */
  let covers: DOMRect[] = [];
  const place = () => {
    const taken: { x: number; y: number; w: number; h: number }[] = [];
    for (const p of list) {
      spot.copy(p.at).project(camera);
      const side = p.side ? -p.w / 2 - 12 : 0;
      const x = (spot.x * 0.5 + 0.5) * width + side;
      let y = (-spot.y * 0.5 + 0.5) * height + (p.side ? p.h / 2 : 0);
      const shown = spot.z < 1 && x > p.w / 2 && x < width - p.w / 2 && y > p.h + 8 && y < height && !covers.some((c) => x + p.w / 2 > c.left - 6 && x - p.w / 2 < c.right + 6 && y > c.top && y - p.h < c.bottom + 6);
      const foot = y;
      for (let tries = 0; shown && tries < 8; tries++) {
        const under = taken.find((t) => Math.abs(t.x - x) < (t.w + p.w) / 2 + 6 && y > t.y - t.h - 6 && y - p.h < t.y + 6);
        if (!under) break;
        y = under.y - under.h - 7;
      }
      if (shown) taken.push({ x, y, w: p.w, h: p.h });
      p.el.style.transform = `translate(${x.toFixed(1)}px,${y.toFixed(1)}px) translate(-50%,-100%)`;
      p.el.style.setProperty("--drop", `${(foot - y).toFixed(1)}px`);
      p.el.style.opacity = shown ? "1" : "0";
    }
  };

  const draw = (now: number) => {
    raf = 0;
    if (!ready || !seen || !width) return void (last = 0);
    const s = last ? Math.min(0.05, (now - last) / 1000) : 0.016;
    last = now;
    for (const [name, m] of moves) {
      const t = clamp((now - m.from) / m.ms);
      m.step(t);
      if (t === 1 && moves.get(name) === m) moves.delete(name);
    }
    if (!still) for (const f of loops) f(s);
    frame(now);
    renderer.render(scene, camera);
    place();
    if (moves.size || (!still && (mouse || loops.length))) poke();
    else last = 0;
  };
  const poke = () => void (raf ||= requestAnimationFrame(draw));
  const move: Room["move"] = (name, ms, step) => {
    if (still || !ready || !seen) {
      moves.delete(name);
      step(1);
    } else moves.set(name, { from: performance.now(), ms, step });
    poke();
  };

  const size = () => {
    width = stage.clientWidth;
    height = stage.clientHeight;
    if (!width || !height) return;
    renderer.setPixelRatio(Math.min(devicePixelRatio || 1, narrow() ? 2 : 1.6));
    renderer.setSize(width, height, false);
    camera.aspect = width / height;
    for (const p of list) [p.w, p.h] = [p.el.offsetWidth, p.el.offsetHeight];
    const box = stage.getBoundingClientRect();
    covers = [...stage.parentElement!.querySelectorAll(".desk, .view")]
      .map((el) => el.getBoundingClientRect())
      .filter((c) => c.top < box.bottom - 20)
      .map((c) => new DOMRect(c.x - box.x, c.y - box.y, c.width, c.height));
    poke();
  };
  new ResizeObserver(size).observe(stage);
  new IntersectionObserver(([e]) => {
    seen = e!.isIntersecting;
    if (seen) poke();
  }).observe(stage);

  /* ---------- Turning it by hand ---------- */
  let held: { x: number; y: number; turned: number; raised: number; far: number } | undefined;
  canvas.addEventListener("pointerdown", (e) => {
    if (e.button) return;
    held = { x: e.clientX, y: e.clientY, turned, raised, far: 0 };
    canvas.setPointerCapture(e.pointerId);
  });
  canvas.addEventListener("pointermove", (e) => {
    if (!held) return;
    const [dx, dy] = [e.clientX - held.x, e.clientY - held.y];
    held.far = Math.max(held.far, Math.hypot(dx, dy));
    if (held.far < 5) return;
    stage.classList.add("held");
    turned = held.turned - dx * 0.22;
    if (e.pointerType === "mouse") raised = held.raised + dy * 0.16;
    poke();
  });
  for (const kind of ["pointerup", "pointercancel"] as const)
    canvas.addEventListener(kind, () => {
      held = undefined;
      stage.classList.remove("held");
    });

  return {
    renderer,
    scene,
    camera,
    narrow,
    go(next, jump) {
      const from = { ...look, at: look.at.clone() };
      const [t0, r0] = [turned, raised];
      if (jump) {
        look = next;
        return poke();
      }
      const far = from.at.distanceTo(next.at) / Math.max(from.distance, next.distance);
      move("look", 1500, (t) => {
        const k = smooth(t);
        look = {
          at: from.at.clone().lerp(next.at, k),
          // A long way off, it rises on the way over.
          distance: mix(from.distance, next.distance, k) * (1 + Math.sin(k * Math.PI) * Math.min(0.5, far * 0.35)),
          turn: mix(from.turn, next.turn, k),
          rise: mix(from.rise, next.rise, k),
        };
        turned = mix(t0, 0, k);
        raised = mix(r0, 0, k);
      });
    },
    pins(next) {
      while (list.length > next.length) list.pop()!.el.remove();
      next.forEach((p, i) => {
        const el = list[i]?.el ?? tags.appendChild(document.createElement("span"));
        const cls = `pin ${p.cls ?? ""}`;
        if (el.className !== cls) el.className = cls;
        if (el.dataset.html !== p.html) {
          el.dataset.html = p.html;
          el.innerHTML = p.html;
        }
        const same = list[i];
        // Measuring makes the browser lay the page out, so it only happens when the words change.
        if (!same || el.dataset.sized !== p.html) {
          el.dataset.sized = p.html;
          list[i] = { el, at: p.at, w: el.offsetWidth, h: el.offsetHeight, side: cls.includes("side") };
        } else same.at = p.at;
      });
      poke();
    },
    move,
    always: (f) => void loops.push(f),
    poke,
    pick(places, reach, choose, hover) {
      const nearest = (e: PointerEvent) => {
        const box = canvas.getBoundingClientRect();
        let [best, at] = [reach, -1];
        places().forEach((p, i) => {
          spot.copy(p).project(camera);
          if (spot.z > 1) return;
          const d = Math.hypot((spot.x * 0.5 + 0.5) * width - (e.clientX - box.left), (-spot.y * 0.5 + 0.5) * height - (e.clientY - box.top));
          if (d < best) [best, at] = [d, i];
        });
        return at;
      };
      canvas.addEventListener("pointerup", (e) => {
        if (held && held.far >= 5) return;
        const i = nearest(e);
        if (i >= 0) choose(i);
      }, { capture: true });
      if (!mouse) return;
      let was = -1;
      canvas.addEventListener("pointermove", (e) => {
        if (held) return;
        const i = nearest(e);
        if (i === was) return;
        was = i;
        stage.classList.toggle("over", i >= 0);
        hover?.(i);
      });
      canvas.addEventListener("pointerleave", () => {
        if (was >= 0) hover?.((was = -1));
      });
    },
    async start() {
      size();
      frame(performance.now());
      // The graphics driver builds the shaders on its own threads; drawing before they are done would stop the page.
      await renderer.compileAsync(scene, camera);
      ready = true;
      renderer.render(scene, camera);
      stage.classList.add("live");
      poke();
    },
  };
}

/* ---------- Materials that melt into the page at the edge of the map ---------- */
/** Fades a material to the page's color between two distances from the middle, stretched along x by `wide`. */
export function melt<M extends THREE.Material>(m: M, near: number, far: number, wide = 1, more?: (s: any) => void): M {
  m.onBeforeCompile = (s) => {
    more?.(s);
    s.vertexShader = s.vertexShader.replace("#include <common>", "#include <common>\nvarying vec3 vAt;").replace(
      "#include <project_vertex>",
      `#include <project_vertex>
vec4 atW = vec4(transformed, 1.);
#ifdef USE_INSTANCING
atW = instanceMatrix * atW;
#endif
vAt = (modelMatrix * atW).xyz;`,
    );
    s.fragmentShader = s.fragmentShader.replace("#include <common>", "#include <common>\nvarying vec3 vAt;").replace(
      "#include <dithering_fragment>",
      `#include <dithering_fragment>
float away = smoothstep(${far.toFixed(1)}, ${near.toFixed(1)}, length(vec2(vAt.x / ${wide.toFixed(2)}, vAt.z)));
${m.transparent ? "gl_FragColor.a *= away;" : "gl_FragColor.rgb = mix(vec3(0.0275, 0.0314, 0.0392), gl_FragColor.rgb, away);"}`,
    );
  };
  m.customProgramCacheKey = () => `melt ${near} ${far} ${wide} ${more?.toString() ?? ""}`;
  return m;
}

let glow: THREE.Texture | undefined;
/** White at the foot, nothing at the top: for beams of light. */
export function beam() {
  if (glow) return glow;
  const c = document.createElement("canvas");
  [c.width, c.height] = [4, 128];
  const g = c.getContext("2d")!;
  const r = g.createLinearGradient(0, 128, 0, 0);
  r.addColorStop(0, "rgba(255,255,255,1)");
  r.addColorStop(0.55, "rgba(255,255,255,.42)");
  r.addColorStop(1, "rgba(255,255,255,0)");
  g.fillStyle = r;
  g.fillRect(0, 0, 4, 128);
  return (glow = new THREE.CanvasTexture(c));
}
