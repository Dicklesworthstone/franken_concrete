/**
 * The room every lab is built in: a canvas that fills its stage, a camera that circles a subject and glides to another,
 * and labels pinned to places. It draws only while it is on screen, and only when something moves. A device that cannot
 * keep up gets fewer pixels, never fewer parts.
 *
 * A room knows its stage on the page only through a channel (`link.ts`), so it runs in the drawing worker, where building
 * and drawing never hold up scrolling, and on the page itself in a browser that has no such workers. `client/stages.ts` is
 * the other end.
 *
 * All rooms draw with one WebGL context, since phones allow few, and copy the picture to their own canvas. What one scene
 * has compiled and uploaded is then there for the next.
 */
import { cull, type Mirror, mirrors } from "../../models/culled";
import * as THREE from "three";
import { outdoors, type Outdoors, type Weather } from "../../models/light";
import { paper } from "../../models/paper";
import { breathe, due, nextFrame } from "../../models/slowly";
import type { Box, Layout, ToPage, ToRoom } from "../link";
import { page } from "../page";

export const INK = 0x07080a;
export const V = (x: number, y: number, z: number) => new THREE.Vector3(x, y, z);
export const clamp = (v: number, lo = 0, hi = 1) => Math.min(hi, Math.max(lo, v));
export const mix = (a: number, b: number, t: number) => a + (b - a) * t;
export const smooth = (t: number) => t * t * (3 - 2 * t);
export { breathe };

export interface Look {
  at: THREE.Vector3;
  distance: number;
  /** Degrees around the subject, 0 looking north. */
  turn: number;
  /** Degrees above the ground. */
  rise: number;
}
export interface RoomOptions {
  /** Upright field of view, degrees. */
  fov: number;
  /** Where the subject sits from the middle, as shares of the stage: right and down. */
  offset?: (narrow: boolean, layout: Layout) => [x: number, y: number];
  /** Degrees the camera drifts to either side by itself. */
  sway?: number;
  /** Lowest and highest view, degrees above the ground. */
  rise?: [number, number];
  /** How far a reader can turn the view to either side of where a look has it, degrees, for a scene with walls. */
  turn?: [least: number, most: number];
  /** Outdoor light, with the sky it comes from. Without it a scene brings its own lamps. */
  weather?: Weather;
  /** For a scene with its own lamps. */
  exposure?: number;
  /** How far the camera sees, m, for a scene with a horizon. */
  depth?: number;
  /** How far a reader may zoom: the nearest and furthest share of the look's distance. */
  zoom?: [number, number];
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

/** The far end of a room's channel, and the canvas it was given. */
export interface Stage {
  canvas: OffscreenCanvas | HTMLCanvasElement;
  say(m: ToPage, give?: Transferable[]): void;
  /** Hears everything from the page from now on, starting with where things stand. */
  listen(f: (m: ToRoom) => void): void;
  /** The classes of the stage's element. */
  classList: { add(name: string): void; remove(name: string): void; toggle(name: string, on: boolean): void };
}
export function stageOn(port: MessagePort, canvas: Stage["canvas"]): Stage {
  const say: Stage["say"] = (m, give = []) => port.postMessage(m, give);
  const classes = new Set<string>();
  const cls = (name: string, on: boolean) => {
    if (classes.has(name) === on) return;
    on ? classes.add(name) : classes.delete(name);
    say({ cls: name, on });
  };
  const ears: ((m: ToRoom) => void)[] = [];
  // The newest of each, for whoever starts listening later.
  let [layout, seen, near]: (ToRoom | undefined)[] = [];
  port.onmessage = ({ data }: MessageEvent<ToRoom>) => {
    if ("layout" in data) layout = data;
    if ("seen" in data) seen = data;
    if ("near" in data) near = data;
    for (const f of ears) f(data);
  };
  return {
    canvas,
    say,
    listen(f) {
      ears.push(f);
      for (const m of [layout, near, seen]) if (m) f(m);
    },
    classList: { add: (name) => cls(name, true), remove: (name) => cls(name, false), toggle: cls },
  };
}

export interface Room {
  /** Shared by every stage on the page. Clipping planes and shadows are on; exposure belongs to the room. */
  renderer: THREE.WebGLRenderer;
  scene: THREE.Scene;
  camera: THREE.PerspectiveCamera;
  /** How many dots high the picture is drawn, for what has a size in dots. */
  tall(): number;
  /** Sun, sky and shadows, for a stage with weather. Aim the shadows with `air.shadowAt`. */
  air?: Outdoors;
  narrow(): boolean;
  /** How finely to build machines: "light" on a phone or a small computer. */
  detail: "full" | "light";
  /** Whether anything may move by itself. */
  still: boolean;
  /** Glides to a view, or jumps there. A function is asked again for every frame, so that the camera can follow something. */
  go(look: Look | (() => Look), jump?: boolean, ms?: number): void;
  /** How far the last glide has come, 0 to 1, for what has to change along with it. */
  gliding(): number;
  pins(list: Pin[]): void;
  /** Calls `step(0..1)` over some milliseconds. A second motion under the same name replaces the first. */
  move(name: string, ms: number, step: (t: number) => void): void;
  /** Runs on every frame while the lab is on screen, for things that never stop. */
  always(step: (seconds: number) => void): void;
  poke(): void;
  /** Draws again what was drawn once and kept, after the browser has taken the graphics card away and given it back. */
  regained(again: () => void | Promise<void>): void;
  /** The pinned or picked thing nearest a pointer, by index into `places`. */
  pick(places: () => THREE.Vector3[], reach: number, choose: (i: number) => void, hover?: (i: number) => void): void;
  /** Sends a model that joins a running scene to the graphics card in pieces. Add it, unseen, before; show it after. */
  prepare(model: THREE.Object3D): Promise<void>;
  /** Has the shaders and pictures of another scene ready that is about to be drawn into a target of its own. */
  draft(other: THREE.Scene, eye: THREE.Camera, target: THREE.WebGLRenderTarget): Promise<void>;
  /** The same for a picture that a running scene is about to show. */
  send(picture: THREE.Texture): Promise<void>;
  start(): Promise<void>;
}

const { still, mouse, detail, pinned } = page;

let shared: THREE.WebGLRenderer | undefined;
/**
 * The way from one close view to another a long way off: up until both are in sight, over, and down again, at a pace that
 * looks the same all along (van Wijk and Nuij, "Smooth and efficient zooming and panning", 2003). It gives how long the
 * way is, and for a share of it how far over the camera is, 0 to 1, and how far from what it looks at.
 */
const flight = (from: number, to: number, over: number) => {
  const bend = 1.42;
  const b = bend * bend * over;
  const [r0, r1] = [-Math.asinh((to * to - from * from + b * b) / (2 * from * b)), -Math.asinh((to * to - from * from - b * b) / (2 * to * b))];
  const long = (r1 - r0) / bend;
  return {
    long,
    at(k: number) {
      const r = bend * long * k + r0;
      return [k === 1 ? 1 : (from * (Math.cosh(r0) * Math.tanh(r) - Math.sinh(r0))) / b, k === 1 ? to : (from * Math.cosh(r0)) / Math.cosh(r)] as const;
    },
  };
};

/** The one renderer. Throws where there is no WebGL. */
export function press() {
  if (shared) return shared;
  shared = new THREE.WebGLRenderer({ canvas: paper(1, 1), antialias: true, powerPreference: "high-performance" });
  shared.toneMapping = THREE.ACESFilmicToneMapping;
  shared.shadowMap.enabled = true;
  shared.shadowMap.type = THREE.PCFSoftShadowMap;
  shared.localClippingEnabled = true;
  shared.setPixelRatio(1);
  // Asking a shader for its errors waits until the driver has built it. The photo tools ask; readers don't wait.
  shared.debug.checkShaderErrors = pinned;
  // Counted over a whole frame, shadows included.
  shared.info.autoReset = false;
  return shared;
}

/* ---------- Sending models to the graphics card in pieces ---------- */
const bench = new THREE.Scene();
const benchEye = new THREE.PerspectiveCamera();
const plain = new THREE.MeshBasicMaterial();
let tray: THREE.WebGLRenderTarget | undefined;
/** The milliseconds that sending may take before the worker sees to other things. */
const turns = () => {
  let from = performance.now();
  return async () => {
    if (performance.now() - from < 6 && !due()) return;
    await breathe();
    from = performance.now();
  };
};
/** Points of a picture that go to the graphics card in one piece. */
const PIECE = 400_000;
/** Sends one picture. A large one goes in strips: the 10 million points of a city's photograph take a tenth of a second. */
async function send(renderer: THREE.WebGLRenderer, t: THREE.Texture, rest: () => Promise<void>) {
  const { width, height } = t.image as ImageBitmap;
  const kept = renderer.properties.get(t) as { __version?: number; __webglTexture?: WebGLTexture };
  const fits = Math.max(width, height) <= renderer.capabilities.maxTextureSize && t.format === THREE.RGBAFormat && t.type === THREE.UnsignedByteType && !t.flipY;
  if (kept.__version === t.version || !(t.image instanceof ImageBitmap) || width * height < 2 * PIECE || !fits) renderer.initTexture(t);
  else {
    // Only the room for it and its smaller copies first.
    t.source.dataReady = false;
    renderer.initTexture(t);
    t.source.dataReady = true;
    // Not with `copyTextureToTexture`: it asks the graphics card for its settings, and that waits for all it has to do.
    const gl = renderer.getContext() as WebGL2RenderingContext;
    const rows = Math.ceil(PIECE / width);
    for (let y = 0; y < height; y += rows) {
      renderer.state.bindTexture(gl.TEXTURE_2D, kept.__webglTexture);
      gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
      gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, t.premultiplyAlpha);
      gl.pixelStorei(gl.UNPACK_ALIGNMENT, t.unpackAlignment);
      gl.pixelStorei(gl.UNPACK_COLORSPACE_CONVERSION_WEBGL, gl.NONE);
      gl.pixelStorei(gl.UNPACK_ROW_LENGTH, width);
      gl.pixelStorei(gl.UNPACK_SKIP_ROWS, y);
      gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, y, width, Math.min(rows, height - y), gl.RGBA, gl.UNSIGNED_BYTE, t.image);
      gl.pixelStorei(gl.UNPACK_ROW_LENGTH, 0);
      gl.pixelStorei(gl.UNPACK_SKIP_ROWS, 0);
      if (t.generateMipmaps && y + rows >= height) gl.generateMipmap(gl.TEXTURE_2D);
      renderer.state.unbindTexture();
      await rest();
    }
  }
  await rest();
}
/** The pictures that a material shows, also those that only its own shader knows. */
function* picturesOf(m: THREE.Material): Generator<THREE.Texture> {
  const own = Object.values((m as THREE.ShaderMaterial).uniforms ?? {}).map((u) => u?.value);
  for (const v of [...Object.values(m), ...own].flat()) if (v instanceof THREE.Texture && v.image && !v.isRenderTargetTexture) yield v;
}
/** Uploads textures and geometry for some milliseconds at a time. What is there already costs nothing. */
async function upload(renderer: THREE.WebGLRenderer, model: THREE.Object3D) {
  const pictures = new Set<THREE.Texture>();
  const shapes = new Set<THREE.BufferGeometry>();
  model.traverse((o) => {
    const m = o as THREE.Mesh;
    if (!m.isMesh) return;
    shapes.add(m.geometry);
    for (const kind of [m.material, m.customDepthMaterial ?? []].flat()) for (const t of picturesOf(kind)) pictures.add(t);
  });
  tray ??= new THREE.WebGLRenderTarget(1, 1);
  const rest = turns();
  for (const t of pictures) await send(renderer, t, rest);
  let [batch, bytes]: [THREE.BufferGeometry[], number] = [[], 0];
  const flush = async () => {
    if (!batch.length) return;
    for (const g of batch) {
      const m = new THREE.Mesh(g, plain);
      m.frustumCulled = false;
      bench.add(m);
    }
    const was = renderer.getRenderTarget();
    renderer.setRenderTarget(tray!);
    renderer.render(bench, benchEye);
    renderer.setRenderTarget(was);
    bench.clear();
    [batch, bytes] = [[], 0];
    await rest();
  };
  for (const g of shapes) {
    batch.push(g);
    for (const a of [g.index, ...Object.values(g.attributes)]) bytes += (a as THREE.BufferAttribute | null)?.array?.byteLength ?? 0;
    if (bytes > 1.5e6) await flush();
  }
  await flush();
}

/** Waits until the graphics card has done what it was asked so far, without holding anything up. */
async function done(renderer: THREE.WebGLRenderer) {
  const gl = renderer.getContext() as WebGL2RenderingContext;
  const mark = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
  if (!mark) return;
  gl.flush();
  for (let i = 0; i < 200 && gl.clientWaitSync(mark, gl.SYNC_FLUSH_COMMANDS_BIT, 0) === gl.TIMEOUT_EXPIRED; i++) await new Promise((go) => setTimeout(go, 1));
  gl.deleteSync(mark);
}
const STAGED = 31;
/**
 * Draws every kind of thing in a model once, very small, a few at a time. The first drawing of a material makes the
 * graphics card set it up, and the whole browser waits for that. All at once in the first frame it is a freeze.
 */
async function rehearse(renderer: THREE.WebGLRenderer, scene: THREE.Scene, camera: THREE.Camera, model: THREE.Object3D) {
  type Drawn = THREE.Mesh & { isPoints?: true; isLine?: true; isSprite?: true; isInstancedMesh?: true; instanceColor?: unknown; count?: number };
  const lights: THREE.Object3D[] = [];
  scene.traverse((o) => (o as THREE.Light).isLight && lights.push(o));
  let some = 2;
  /** Everything that `eye` could see of the model, once into its picture. */
  const go = async (eye: THREE.Camera, target: THREE.WebGLRenderTarget | null) => {
    const one = new Map<string, Drawn>();
    model.traverse((c) => {
      const o = c as Drawn;
      if (!(o.isMesh || o.isPoints || o.isLine || o.isSprite) || !o.layers.test(eye.layers)) return;
      const shape = Object.entries(o.geometry.attributes).map(([k, a]) => `${k}${a.itemSize}${a.normalized}${a.array.constructor.name}`);
      const key = [[o.material].flat().map((m) => m.uuid), shape, !!o.isInstancedMesh, !!o.instanceColor, o.castShadow, o.receiveShadow].join("|");
      if (!one.has(key)) one.set(key, o);
    });
    const waiting = [...one.values()];
    const lit = lights.filter((l) => l.layers.test(eye.layers));
    while (waiting.length) {
      const undo: (() => void)[] = [];
      const show = (o: THREE.Object3D | null) => {
        for (; o; o = o.parent) {
          if (o.visible) continue;
          const hidden = o;
          hidden.visible = true;
          undo.push(() => (hidden.visible = false));
        }
      };
      for (const o of waiting.splice(0, some)) {
        const { frustumCulled, count } = o;
        show(o);
        o.layers.enable(STAGED);
        o.frustumCulled = false;
        if (count === 0) o.count = 1;
        undo.push(() => (o.layers.disable(STAGED), (o.frustumCulled = frustumCulled), count === 0 && (o.count = 0)));
      }
      for (const l of lit) l.layers.enable(STAGED);
      const seen = camera.layers.mask;
      camera.layers.set(STAGED);
      renderer.setRenderTarget(target);
      renderer.setViewport(0, 0, 8, 8);
      renderer.setScissor(0, 0, 8, 8);
      renderer.setScissorTest(true);
      const from = performance.now();
      // Shadows that are drawn only when asked for would be used up here, with nothing but these few things to throw them.
      const owed = lights.flatMap((l) => (l as THREE.DirectionalLight).shadow ?? []).filter((shadow) => shadow.needsUpdate);
      renderer.render(scene, camera);
      for (const shadow of owed) shadow.needsUpdate = true;
      renderer.setRenderTarget(null);
      camera.layers.mask = seen;
      for (const l of lit) l.layers.disable(STAGED);
      undo.reverse().forEach((f) => f());
      await done(renderer);
      const took = performance.now() - from;
      if (took < 10) some = Math.min(16, some + 1);
      else if (took > 20) some = Math.max(1, some >> 1);
    }
  };
  // Water draws the scene once more, with shaders of its own for everything that shows in it.
  const pools: [THREE.Object3D, Mirror][] = [];
  model.traverse((o) => mirrors.has(o) && pools.push([o, mirrors.get(o)!]));
  const hooks = pools.map(([o]) => o.onBeforeRender);
  for (const [o] of pools) o.onBeforeRender = () => {};
  try {
    for (const [, m] of pools) {
      const eye = m.eye(camera);
      renderer.setRenderTarget(m.target);
      const built = renderer.compileAsync(model, eye, scene);
      renderer.setRenderTarget(null);
      await built;
      await go(eye, m.target);
    }
    await go(camera, null);
  } finally {
    pools.forEach(([o], i) => (o.onBeforeRender = hooks[i]!));
  }
}

interface Label {
  html: string;
  cls: string;
  /** Which words the page last got, and whether it has measured them. */
  words: number;
  sized: boolean;
  /** The same words give or take the digits take the same room. */
  form: string;
  at: THREE.Vector3;
  w: number;
  h: number;
  side: boolean;
}

export function room(stage: Stage, o: RoomOptions): Room {
  const canvas = stage.canvas;
  const sheet = (canvas as HTMLCanvasElement).getContext("2d", { alpha: false })!;
  const renderer = press();
  const scene = new THREE.Scene();
  scene.background = new THREE.Color(INK);
  const air = o.weather && outdoors(renderer, scene, o.weather, detail === "full" ? 4096 : 2048);
  const camera = new THREE.PerspectiveCamera(o.fov, 1, 1, 5000);
  let layout: Layout = { width: 0, height: 0, dots: 1, covers: [] };
  let [width, height, ready, seen, raf, last] = [0, 0, false, false, 0, 0];
  const narrow = () => width < 820;

  /* ---------- Where the camera is, and where the reader has turned it ---------- */
  let look: Look = { at: V(0, 0, 0), distance: 100, turn: 0, rise: 30 };
  /** What the camera follows once it has glided there. */
  let follow: (() => Look) | undefined;
  let [turned, raised, zoomed] = [0, 0, 1];
  const [near, far] = o.zoom ?? [0.4, 1.5];
  const moves = new Map<string, { from: number; ms: number; step: (t: number) => void }>();
  const loops: ((s: number) => void)[] = [];
  /** When the first picture was drawn, which shows the scene as the still picture before it did. */
  let born = 0;
  const frame = (now: number) => {
    if (follow && !moves.has("look")) look = follow();
    const sway = still || !mouse ? 0 : Math.sin((now - born) / 9000) * (o.sway ?? 3);
    const [a, e] = [THREE.MathUtils.degToRad(look.turn + turned + sway), THREE.MathUtils.degToRad(clamp(look.rise + raised, ...(o.rise ?? [12, 80])))];
    const set = layout.frame;
    const d = look.distance * (set?.[2] ?? 1) * zoomed;
    camera.position.set(look.at.x + Math.sin(a) * Math.cos(e) * d, look.at.y + Math.sin(e) * d, look.at.z + Math.cos(a) * Math.cos(e) * d);
    camera.lookAt(look.at);
    if (set?.[3]) camera.fov = 2 * THREE.MathUtils.radToDeg(Math.atan(Math.tan(THREE.MathUtils.degToRad(o.fov) / 2) * set[3]));
    camera.near = d / 40;
    camera.far = Math.max(o.depth ?? 0, d * 8);
    const [x, y] = set ?? o.offset?.(narrow(), layout) ?? [0, 0];
    camera.setViewOffset(width, height, -width * x!, -height * y!, width, height);
    camera.updateProjectionMatrix();
  };

  /* ---------- Labels ---------- */
  const list: Label[] = [];
  const spot = V(0, 0, 0);
  /** Where each label was last put: x, y, lift, shown. */
  let spots = new Float32Array(0);
  const taken: Box[] = [];
  const place = () => {
    if (spots.length !== list.length * 4) spots = new Float32Array(list.length * 4).fill(-1);
    taken.length = 0;
    let moved = false;
    const put = (at: number, v: number, by: number) => {
      if (Math.abs(spots[at]! - v) <= by) return;
      spots[at] = v;
      moved = true;
    };
    list.forEach((p, i) => {
      spot.copy(p.at).project(camera);
      const x = (spot.x * 0.5 + 0.5) * width + (p.side ? -p.w / 2 - 12 : 0);
      let y = (-spot.y * 0.5 + 0.5) * height + (p.side ? p.h / 2 : 0);
      const [left, right] = [x - p.w / 2, x + p.w / 2];
      const shown = p.sized && spot.z < 1 && left > 0 && right < width && y > p.h + 8 && y < height && !layout.covers.some((c) => right > c.left - 6 && left < c.right + 6 && y > c.top && y - p.h < c.bottom + 6);
      const foot = y;
      for (let tries = 0; shown && tries < 8; tries++) {
        const under = taken.find((t) => left < t.right + 6 && right > t.left - 6 && y > t.top - 6 && y - p.h < t.bottom + 6);
        if (!under) break;
        y = under.top - 7;
      }
      if (shown) taken.push({ left, right, top: y - p.h, bottom: y });
      put(i * 4 + 3, shown ? 1 : 0, 0);
      // A hidden one stays where it was, so that it fades out in its place.
      if (!shown) return;
      put(i * 4, x, 0.05);
      put(i * 4 + 1, y, 0.05);
      put(i * 4 + 2, foot - y, 0.05);
    });
    if (moved) stage.say({ spots });
  };

  /** Share of the full resolution, and the usual time between two frames. */
  let [sharp, usual, counted] = [1, 1 / 60, 0];
  let [shown, since] = [0, 0];
  const dots = () => Math.min(layout.dots, narrow() ? 2 : 1.75);
  /** A length of the picture in dots, from its length on the page. */
  const drawn = (length: number) => Math.round(Math.round(length * dots()) * sharp);
  /**
   * Brings the canvas to the size it should have. That wipes it, so it is only done with a picture to follow at once. A
   * stage that can't keep up draws a smaller picture and leaves its canvas alone: Firefox shows a canvas that has changed
   * its size in the old frame for a while, with the edges smeared over the rest.
   */
  const fit = () => {
    const [w, h] = [Math.round(width * dots()), Math.round(height * dots())];
    if (canvas.width !== w || canvas.height !== h) [canvas.width, canvas.height] = [w, h];
    camera.aspect = width / height;
  };
  const draw = (now: number) => {
    raf = 0;
    if (!ready || !seen || !width) return void (last = 0);
    const s = last ? Math.min(0.05, (now - last) / 1000) : 0.016;
    if (last && now - last < 400) {
      usual += (Math.min(0.2, (now - last) / 1000) - usual) * 0.08;
      if (++counted > 45 && usual > 1 / 36 && sharp > 0.5 && !pinned) {
        sharp = Math.max(0.5, sharp * 0.8);
        counted = 0;
      }
    }
    last = now;
    for (const [name, m] of moves) {
      const t = clamp((now - m.from) / m.ms);
      m.step(t);
      if (t === 1 && moves.get(name) === m) moves.delete(name);
    }
    if (!still) for (const f of loops) f(s);
    picture(now);
    if (pinned && ++shown % 30 === 0) {
      const { calls, triangles } = renderer.info.render;
      stage.say({ cost: [calls, triangles, 30000 / (now - since)] });
      since = now;
    }
    if (moves.size || (!still && (mouse || loops.length))) poke();
    else last = 0;
  };
  const picture = (now: number) => {
    // Until the browser gives the graphics card back, the last picture stays.
    if (renderer.getContext().isContextLost()) return;
    fit();
    frame(now);
    render();
    place();
  };
  /** What the scene itself wants done before a picture, and then the trees that nobody would see left out. */
  let own = scene.onBeforeRender;
  let drawing = false;
  const before: typeof own = (...a) => {
    own.apply(scene, a);
    if (drawing && a[2] === camera) cull(scene, camera, air?.sun);
  };
  /** Draws the scene in the corner of the shared sheet, and copies it off before the browser wipes that. */
  const render = () => {
    const [w, h] = [drawn(width), drawn(height)];
    const whole = renderer.domElement;
    if (whole.width < w || whole.height < h) renderer.setSize(Math.max(whole.width, w), Math.max(whole.height, h), false);
    renderer.setViewport(0, 0, w, h);
    renderer.setScissor(0, 0, w, h);
    renderer.setScissorTest(true);
    renderer.toneMappingExposure = air?.exposure ?? o.exposure ?? 1.1;
    renderer.info.reset();
    if (scene.onBeforeRender !== before) [own, scene.onBeforeRender] = [scene.onBeforeRender, before];
    drawing = true;
    renderer.render(scene, camera);
    drawing = false;
    sheet.drawImage(whole, 0, whole.height - h, w, h, 0, 0, canvas.width, canvas.height);
  };
  const poke = () => void (raf ||= nextFrame(draw));
  // three.js sends everything again by itself, and only what was drawn on the card is lost. It heard of this first.
  const kept: (() => void | Promise<void>)[] = [];
  const shade = () => {
    scene.traverse((o) => {
      const { shadow } = o as THREE.DirectionalLight;
      if (shadow) shadow.needsUpdate = true;
    });
    poke();
  };
  renderer.domElement.addEventListener("webglcontextrestored", () => {
    const late = kept.map((again) => again());
    shade();
    void Promise.all(late).then(shade, (error) => console.warn(error));
  });
  const move: Room["move"] = (name, ms, step) => {
    if (still || !ready || !seen) {
      moves.delete(name);
      step(1);
    } else moves.set(name, { from: performance.now(), ms, step });
    poke();
  };

  /** What the graphics card is getting ready for now. */
  let turn: Promise<unknown> = Promise.resolve();

  /* ---------- What the page says ---------- */
  let laid: () => void;
  const measured = new Promise<void>((done) => (laid = done));
  let sent = true;
  let [glideFrom, glideFor] = [0, 0];
  let held: { x: number; y: number; turned: number; raised: number; far: number } | undefined;
  const fingers = new Map<number, { x: number; y: number }>();
  let pinch: { apart: number; zoomed: number } | undefined;
  const apart = () => {
    const [a, b] = [...fingers.values()];
    return Math.hypot(a!.x - b!.x, a!.y - b!.y) || 1;
  };
  const pickers: { nearest(x: number, y: number): number; choose(i: number): void; hover?(i: number): void; was: number }[] = [];
  const pressed = ({ press: kind, id, x, y, mouse: byMouse }: Extract<ToRoom, { press: unknown }>) => {
    if (kind === "down") {
      fingers.set(id, { x, y });
      if (fingers.size === 2) pinch = { apart: apart(), zoomed };
      held = { x, y, turned, raised, far: pinch ? 99 : 0 };
    } else if (kind === "move") {
      if (fingers.has(id)) fingers.set(id, { x, y });
      if (pinch && fingers.size === 2) {
        zoomed = clamp((pinch.zoomed * pinch.apart) / apart(), near, far);
        return poke();
      }
      if (!held) {
        for (const p of pickers) {
          if (!mouse) continue;
          const i = p.nearest(x, y);
          if (i === p.was) continue;
          p.was = i;
          stage.classList.toggle("over", i >= 0);
          p.hover?.(i);
        }
        return;
      }
      const [dx, dy] = [x - held.x, y - held.y];
      held.far = Math.max(held.far, Math.hypot(dx, dy));
      if (held.far < 5) return;
      stage.classList.add("held");
      turned = clamp(held.turned - dx * 0.22, ...(o.turn ?? [-Infinity, Infinity]));
      if (byMouse) raised = held.raised + dy * 0.16;
      poke();
    } else if (kind === "up") {
      if (held && held.far < 5)
        for (const p of pickers) {
          const i = p.nearest(x, y);
          if (i >= 0) p.choose(i);
        }
      fingers.delete(id);
      pinch = undefined;
      held = undefined;
      stage.classList.remove("held");
    } else for (const p of pickers) if (p.was >= 0) p.hover?.((p.was = -1));
  };
  stage.listen((m) => {
    if ("layout" in m) {
      layout = m.layout;
      [width, height] = [layout.width, layout.height];
      if (!width || !height) return;
      laid();
      // In one go with the new size, so that no frame of the page finds the canvas wiped.
      if (ready && seen && sent) picture(performance.now());
      poke();
    } else if ("seen" in m) {
      seen = m.seen;
      if (seen) poke();
    } else if ("near" in m) {
      if (!ready) return;
      // A scene far away hands its geometry back to the graphics card. It is sent again before the reader is back.
      if (!m.near) {
        sent = false;
        scene.traverse((c) => (c as THREE.Mesh).geometry?.dispose());
      } else if (!sent) void upload(renderer, scene).then(() => ((sent = true), poke()));
    } else if ("sizes" in m) {
      for (const [i, words, w, h] of m.sizes) if (list[i]?.words === words) Object.assign(list[i]!, { w, h, sized: true });
      poke();
    } else if ("press" in m) pressed(m);
    else if ("pinch" in m) {
      zoomed = clamp(zoomed * Math.exp(m.pinch * 0.01), near, far);
      poke();
    } else if ("home" in m) {
      const from = [turned, raised, zoomed] as const;
      move("home", 500, (t) => ([turned, raised, zoomed] = [mix(from[0], 0, smooth(t)), mix(from[1], 0, smooth(t)), mix(from[2], 1, smooth(t))]));
    }
  });

  let said = 0;
  if (pinned) (((globalThis as any).rooms ??= []) as unknown[]).push({ scene, camera });
  return {
    renderer,
    scene,
    camera,
    tall: () => drawn(height),
    air,
    narrow,
    detail,
    still,
    gliding: () => (moves.has("look") ? smooth(clamp((performance.now() - glideFrom) / glideFor)) : 1),
    go(wanted, jump, ms = 1500) {
      const from = { ...look, at: look.at.clone() };
      const [t0, r0, z0] = [turned, raised, zoomed];
      const ask = typeof wanted === "function" ? wanted : () => wanted;
      follow = typeof wanted === "function" ? wanted : undefined;
      const first = ask();
      if (jump) {
        moves.delete("look");
        look = first;
        return poke();
      }
      const far = from.at.distanceTo(first.at) / Math.max(from.distance, first.distance);
      // The short way round.
      from.turn -= 360 * Math.round((from.turn - first.turn) / 360);
      // To race there along the ground would only be a flicker.
      const high = far > 8;
      if (high) ms = Math.max(ms, Math.min(3200, 340 * flight(from.distance, first.distance, from.at.distanceTo(first.at)).long));
      [glideFrom, glideFor] = [performance.now(), ms];
      move("look", ms, (t) => {
        const k = smooth(t);
        const next = ask();
        const [over, distance] = high
          ? flight(from.distance, next.distance, Math.max(1e-3, from.at.distanceTo(next.at))).at(k)
          : // A long way off, it rises on the way over.
            [k, mix(from.distance, next.distance, k) * (1 + Math.sin(k * Math.PI) * Math.min(0.5, far * 0.35))];
        look = {
          at: from.at.clone().lerp(next.at, over),
          distance,
          turn: mix(from.turn, next.turn, k),
          rise: mix(from.rise, next.rise, k),
        };
        // From high up it looks further down, on the way and not at what lies beyond it.
        if (high) look.rise = mix(look.rise, Math.max(look.rise, 50), smooth(clamp(Math.log(distance / mix(from.distance, next.distance, k)) / 4)));
        turned = mix(t0, 0, k);
        raised = mix(r0, 0, k);
        zoomed = mix(z0, 1, k);
      });
    },
    pins(next) {
      const fresh: Extract<ToPage, { labels: unknown }>["labels"] = [];
      const fewer = list.length > next.length;
      list.length = Math.min(list.length, next.length);
      next.forEach((p, i) => {
        const cls = `pin ${p.cls ?? ""}`;
        const l = (list[i] ??= { html: "", cls: "", words: 0, sized: false, form: "", at: p.at, w: 0, h: 0, side: false });
        l.at = p.at;
        if (l.html === p.html && l.cls === cls) return;
        const form = `${cls} ${p.html.replace(/\d/g, "0")}`;
        const measure = form !== l.form;
        Object.assign(l, { html: p.html, cls, form, side: cls.includes("side") });
        if (measure) l.words = ++said;
        fresh.push({ i, words: l.words, html: p.html, cls, measure });
      });
      if (fresh.length || fewer) stage.say({ labels: fresh, count: next.length });
      poke();
    },
    move,
    always: (f) => void loops.push(f),
    poke,
    regained: (again) => void kept.push(again),
    pick(places, reach, choose, hover) {
      const nearest = (x: number, y: number) => {
        let [best, at] = [reach, -1];
        places().forEach((p, i) => {
          spot.copy(p).project(camera);
          if (spot.z > 1) return;
          const d = Math.hypot((spot.x * 0.5 + 0.5) * width - x, (-spot.y * 0.5 + 0.5) * height - y);
          if (d < best) [best, at] = [d, i];
        });
        return at;
      };
      pickers.push({ nearest, choose, hover, was: -1 });
    },
    send: (picture) => send(renderer, picture, turns()),
    async prepare(model) {
      // It has to stand in the scene to be drawn at all, and no picture may show it yet.
      let top = model;
      while (top.parent) top = top.parent;
      const { visible } = model;
      const stray = top !== scene;
      if (stray) {
        model.visible = false;
        scene.add(model);
      }
      // The driver builds the shaders on its own threads, so they are asked for at once. The rest goes by turns.
      const built = renderer.compileAsync(model, camera, scene);
      const mine = turn.then(async () => {
        await built;
        await upload(renderer, model);
        await rehearse(renderer, scene, camera, model);
      });
      turn = mine.catch(() => {});
      await mine;
      if (stray) {
        scene.remove(model);
        model.visible = visible;
      }
    },
    async draft(other, eye, target) {
      // A shader differs with the target that it draws into.
      const was = renderer.getRenderTarget();
      renderer.setRenderTarget(target);
      const built = renderer.compileAsync(other, eye);
      renderer.setRenderTarget(was);
      const mine = turn.then(async () => {
        await built;
        await upload(renderer, other);
      });
      turn = mine.catch(() => {});
      await mine;
    },
    async start() {
      await turn;
      await measured;
      fit();
      frame(performance.now());
      await renderer.compileAsync(scene, camera);
      await upload(renderer, scene);
      await rehearse(renderer, scene, camera, scene);
      ready = true;
      picture((born = performance.now()));
      // The first picture is on its canvas when the page hears of it, so the still one can fade into it.
      await breathe();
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
  const c = paper(4, 128);
  const g = c.getContext("2d")!;
  const r = g.createLinearGradient(0, 128, 0, 0);
  r.addColorStop(0, "rgba(255,255,255,1)");
  r.addColorStop(0.55, "rgba(255,255,255,.42)");
  r.addColorStop(1, "rgba(255,255,255,0)");
  g.fillStyle = r;
  g.fillRect(0, 0, 4, 128);
  return (glow = new THREE.CanvasTexture(c));
}
