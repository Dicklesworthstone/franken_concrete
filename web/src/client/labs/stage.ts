/**
 * The room every lab is built in: a canvas that fills its stage, a camera that circles a subject and glides to another,
 * and labels pinned to places. It draws only while it is on screen, and only when something moves. A device that cannot
 * keep up gets fewer pixels, never fewer parts.
 *
 * A room knows its stage on the page only through a channel (`link.ts`), so it runs in the drawing worker, where building
 * and drawing never hold up scrolling, and on the page itself in a browser that has no such workers. `client/stages.ts` is
 * the other end.
 *
 * All rooms draw with one WebGL context, since phones allow few, and copy the picture to their own canvas. In Firefox that
 * copy is slow, and a room is alone in its worker and draws on its canvas itself. What one scene
 * has compiled and uploaded is then there for the next.
 */
import { cull, type Mirror, mirrors } from "../../models/culled";
import * as THREE from "three";
import { outdoors, type Outdoors, type Weather } from "../../models/light";
import { paper } from "../../models/paper";
import { breathe, due, nextFrame, quiet } from "../../models/slowly";
import { slim } from "../../models/still";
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
  /** Where the subject sits from the middle, as shares of the stage: right and down. And how many times as much to show from the same place. */
  offset?: (narrow: boolean, layout: Layout) => [x: number, y: number, more?: number];
  /** Whether it is framed as on a phone: under 820 pixels, unless the scene knows better. */
  narrow?: (layout: Layout) => boolean;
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
  /** Something that moves is asked for its place with every picture, or its label would trail behind it. */
  at: THREE.Vector3 | (() => THREE.Vector3);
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
  /** Whether the device stays behind although the picture already has far fewer dots. */
  strained(): boolean;
  /** Whether anything may move by itself. */
  still: boolean;
  /**
   * Glides to a view, or jumps there. A function is asked again for every frame, so that the camera can follow something.
   * `way` makes another flight of the plain one, where it can't go straight there. Returns how long it takes, ms.
   */
  go(look: Look | (() => Look), jump?: boolean, ms?: number, way?: Way): number;
  /** How far the last glide has come, 0 to 1, for what has to change along with it. */
  gliding(): number;
  /** How far the camera is from what it looks at in the picture that is being made. A step of `always` is told before it's drawn. */
  distance(): number;
  pins(list: Pin[]): void;
  /** Calls `step(0..1)` over some milliseconds. A second motion under the same name replaces the first. */
  move(name: string, ms: number, step: (t: number) => void): void;
  /** Runs on every frame while the lab is on screen, for things that never stop. */
  always(step: (seconds: number) => void): void;
  poke(): void;
  /**
   * Changes the scene behind a short black, as a film goes from one shot to the next. The black lifts with the first
   * picture of what is new. A second change before the first has happened takes its place.
   */
  cut(change: () => void): Promise<void>;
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
/** Whether the room draws on the canvas that the page shows. A page that has to draw for itself has all rooms in one place. */
const alone = page.alone && typeof document === "undefined";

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

export interface Flight {
  /** The look at a share of the way. What it flies to may go on moving. */
  look(k: number, to: Look): Look;
  /** The least time it takes, ms. */
  least: number;
}
export type Way = (from: Look, to: Look, plain: Flight) => Flight;
/** The plain flight between two looks. */
export function straight(from: Look, first: Look): Flight {
  const far = from.at.distanceTo(first.at) / Math.max(from.distance, first.distance);
  // To race there along the ground would only be a flicker.
  const high = far > 8;
  // Nor can it come down from a whole city to one truck by even steps: the last one would be the longest by far.
  const steep = Math.abs(Math.log(first.distance / from.distance)) > Math.log(30);
  return {
    least: high ? Math.min(3200, 340 * flight(from.distance, first.distance, from.at.distanceTo(first.at)).long) : 0,
    look(k, to) {
      const [over, distance] = high || steep
        ? flight(from.distance, to.distance, Math.max(1e-3, from.at.distanceTo(to.at))).at(k)
        : // A long way off, it rises on the way over.
          [k, mix(from.distance, to.distance, k) * (1 + Math.sin(k * Math.PI) * Math.min(0.5, far * 0.35))];
      const rise = mix(from.rise, to.rise, k);
      return {
        at: from.at.clone().lerp(to.at, over),
        distance,
        turn: mix(from.turn, to.turn, k),
        // From high up it looks further down, on the way and not at what lies beyond it.
        rise: high ? mix(rise, Math.max(rise, 50), smooth(clamp(Math.log(distance / mix(from.distance, to.distance, k)) / 4))) : rise,
      };
    },
  };
}

/** The one renderer, on a sheet that nobody sees or on the canvas it is given. Throws where there is no WebGL. */
export function press(canvas: OffscreenCanvas | HTMLCanvasElement = paper(1, 1)) {
  if (shared) return shared;
  const o = { antialias: true, powerPreference: "high-performance" } as const;
  // Nothing of the page may shine through a canvas that is seen itself.
  const context = alone ? (canvas.getContext("webgl2", { ...o, alpha: false }) as WebGL2RenderingContext) : undefined;
  shared = new THREE.WebGLRenderer({ canvas, ...o, ...(context && { context }) });
  shared.toneMapping = THREE.ACESFilmicToneMapping;
  shared.shadowMap.enabled = true;
  shared.shadowMap.type = THREE.PCFSoftShadowMap;
  shared.localClippingEnabled = true;
  shared.setPixelRatio(1);
  // Asking a shader for its errors waits until the driver has built it. The photo tools ask; readers don't wait.
  shared.debug.checkShaderErrors = pinned;
  // Counted over a whole frame, shadows included.
  shared.info.autoReset = false;
  const gl = shared.getContext();
  const { deleteBuffer } = gl;
  gl.deleteBuffer = (room) => {
    if (room) vacated.add(room);
    deleteBuffer.call(gl, room);
  };
  // The answer waits until the graphics card has done all it was asked. Now that is nothing, later a tenth of a second.
  shared.capabilities.getMaxAnisotropy();
  // The driver has the shader that shapes are sent with ready by the time the first come.
  tray = new THREE.WebGLRenderTarget(1, 1);
  shared.setRenderTarget(tray);
  shared.compile(new THREE.Mesh(new THREE.BufferGeometry(), plain), benchEye, bench);
  shared.setRenderTarget(null);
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
/** What stands in for the materials that three.js draws shadows with, by what tells their shaders apart. */
const shades = new Map<string, THREE.MeshDepthMaterial>();
let dusk: THREE.WebGLRenderTarget | undefined;
/**
 * The things of a model that throw a shadow, one of each kind, made of what their shadow is drawn with. three.js asks for
 * those shaders only in the picture that first has the shadow, and then the whole scene waits for them. It takes one that is
 * there if it comes out the same, so a stand-in has all that `getDepthMaterial` in its WebGLShadowMap goes by.
 */
function shadesOf(model: THREE.Object3D, scene: THREE.Object3D): THREE.Object3D[] {
  let sun = false;
  scene.traverse((o) => void (sun ||= (o as THREE.Light).isLight && o.castShadow));
  const kinds = new Map<string, THREE.Object3D>();
  if (sun)
    model.traverse((c) => {
      const o = c as THREE.Mesh & { isLine?: true; isPoints?: true; isInstancedMesh?: true; instanceColor?: unknown; isSkinnedMesh?: true };
      if (!o.castShadow || !(o.isMesh || o.isLine || o.isPoints)) return;
      for (const m of [o.material].flat() as THREE.MeshStandardMaterial[]) {
        const side = m.shadowSide ?? [THREE.BackSide, THREE.FrontSide, THREE.DoubleSide][m.side]!;
        const cut = m.alphaToCoverage ? 0.5 : m.alphaTest;
        const of = `${side} ${cut > 0} ${m.map?.channel} ${m.alphaMap?.channel} ${m.wireframe}`;
        let shade = o.customDepthMaterial;
        // Its side is set by what it is drawn for, the same way.
        if (shade) shade.side = side;
        else if (!(shade = shades.get(of))) {
          const plain = (t?: THREE.Texture | null) => (t ? Object.assign(new THREE.Texture(), { channel: t.channel }) : null);
          shade = new THREE.MeshDepthMaterial({ depthPacking: THREE.RGBADepthPacking, side, alphaTest: cut, map: plain(m.map), alphaMap: plain(m.alphaMap), wireframe: !!m.wireframe });
          shades.set(of, shade as THREE.MeshDepthMaterial);
        }
        const key = `${shade.uuid} ${side} ${!!o.isInstancedMesh} ${!!o.instanceColor} ${!!o.isSkinnedMesh} ${o.geometry.morphAttributes.position?.length}`;
        if (!kinds.has(key)) kinds.set(key, Object.create(o, { material: { value: shade } }));
      }
    });
  return [...kinds.values()];
}
/** Meshes whose shaders are asked for in one step. */
const FEW = 24;
/**
 * Has the driver build the shaders of a model, as `scene` lights it, for the target that is set at the moment. The driver has
 * threads of its own for that, but to ask takes time too. `compileAsync` asks for all in one step, 20 to 30 ms for a scene.
 */
async function build(renderer: THREE.WebGLRenderer, model: THREE.Object3D, camera: THREE.Camera, scene = model) {
  const drawn: THREE.Object3D[] = [];
  model.traverse((o) => void ((o as THREE.Mesh).material && drawn.push(o)));
  const rest = turns();
  const waiting = new Set<THREE.Material>();
  const ask = async (all: THREE.Object3D[], scene: THREE.Object3D, target: THREE.WebGLRenderTarget | null) => {
    while (all.length) {
      const some = all.splice(0, FEW);
      // They stay where they are in the scene. It has the lights already, so this has none to show.
      const part = Object.assign(new THREE.Object3D(), { traverse: (f: (o: THREE.Object3D) => void) => some.forEach(f), traverseVisible: () => {} });
      const was = renderer.getRenderTarget();
      renderer.setRenderTarget(target);
      for (const m of renderer.compile(part, camera, scene as THREE.Scene)) waiting.add(m);
      renderer.setRenderTarget(was);
      await rest();
    }
  };
  await ask(drawn, scene, renderer.getRenderTarget());
  const throwers = shadesOf(model, scene);
  // three.js draws shadows as if there were neither fog nor surroundings, and into a picture of their own.
  if (throwers.length) await ask(throwers, Object.assign(new THREE.Object3D(), { isScene: true, fog: null, environment: null, traverseVisible: (f: (o: THREE.Object3D) => void) => scene.traverseVisible(f) }), (dusk ??= new THREE.WebGLRenderTarget(1, 1)));
  type Programs = { programs?: Map<string, { isReady(): boolean }> };
  const ready = (m: THREE.Material) => [...((renderer.properties.get(m) as Programs).programs?.values() ?? [])].every((p) => p.isReady());
  for (;;) {
    for (const m of waiting) if (ready(m)) waiting.delete(m);
    if (!waiting.size) return;
    await new Promise((go) => setTimeout(go, 10));
  }
}
/** Bytes that go to the graphics card in one piece, and those that may be on their way. With more it makes this thread wait. */
const [BITE, AFLOAT] = [5e5, 4e6];
type Pace = (bytes?: number) => Promise<void>;
/** Lets other things run after some milliseconds, and the graphics card catch up after some megabytes. */
function pace(renderer: THREE.WebGLRenderer): Pace {
  const rest = turns();
  let afloat = 0;
  return async (bytes = 0) => {
    if ((afloat += bytes) < AFLOAT) return rest();
    afloat = 0;
    // While no scene draws, as before the first of a page, waiting would only make this one later.
    if (quiet()) return rest();
    // A card that has much else to do gets a little time and no more: a scene has 40 such waits.
    await done(renderer, 40);
  };
}
/** Points of a photograph that go to the graphics card in one piece. */
const PIECE = 400_000;
/** Pictures that are still on their way. Another scene that shows one too waits for it. */
const arriving = new Map<THREE.Texture, Promise<void>>();
async function send(renderer: THREE.WebGLRenderer, t: THREE.Texture, rest: Pace): Promise<void> {
  const before = arriving.get(t);
  if (before) {
    await before;
    // The other scene may have gone and handed the picture back before all of it was there.
    const { __version } = renderer.properties.get(t) as { __version?: number };
    return __version === t.version ? undefined : send(renderer, t, rest);
  }
  const job = strips(renderer, t, rest).finally(() => arriving.delete(t));
  arriving.set(t, job);
  await job;
}
/** Sends one picture. A large one goes in strips: the 10 million points of a city's photograph take a tenth of a second. */
async function strips(renderer: THREE.WebGLRenderer, t: THREE.Texture, rest: Pace) {
  const { width, height, data } = t.image as ImageBitmap & { data?: unknown };
  // What was worked out here comes as numbers.
  const numbers = data instanceof Uint8Array && data;
  const piece = numbers ? BITE / 4 : PIECE;
  const kept = renderer.properties.get(t) as { __version?: number; __webglTexture?: WebGLTexture };
  const fits = Math.max(width, height) <= renderer.capabilities.maxTextureSize && t.format === THREE.RGBAFormat && t.type === THREE.UnsignedByteType && !t.flipY;
  if (kept.__version === t.version || !(numbers || t.image instanceof ImageBitmap) || width * height < 2 * piece || !fits) renderer.initTexture(t);
  else {
    // Only the room for it and its smaller copies first.
    t.source.dataReady = false;
    renderer.initTexture(t);
    t.source.dataReady = true;
    // Not with `copyTextureToTexture`: it asks the graphics card for its settings, and that waits for all it has to do.
    const gl = renderer.getContext() as WebGL2RenderingContext;
    // Leaves bring smaller copies of their own, or they would thin out with the distance.
    const levels = (numbers && t.mipmaps?.length ? t.mipmaps : [t.image]) as { width: number; height: number; data: Uint8Array }[];
    for (const [level, { width, height, data }] of levels.entries()) {
      const rows = Math.ceil(piece / width);
      for (let y = 0; y < height; y += rows) {
        renderer.state.bindTexture(gl.TEXTURE_2D, kept.__webglTexture);
        gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
        gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, t.premultiplyAlpha);
        gl.pixelStorei(gl.UNPACK_ALIGNMENT, t.unpackAlignment);
        gl.pixelStorei(gl.UNPACK_COLORSPACE_CONVERSION_WEBGL, gl.NONE);
        gl.pixelStorei(gl.UNPACK_ROW_LENGTH, width);
        const high = Math.min(rows, height - y);
        if (numbers) gl.texSubImage2D(gl.TEXTURE_2D, level, 0, y, width, high, gl.RGBA, gl.UNSIGNED_BYTE, data, y * width * 4);
        else {
          gl.pixelStorei(gl.UNPACK_SKIP_ROWS, y);
          gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, y, width, high, gl.RGBA, gl.UNSIGNED_BYTE, t.image as ImageBitmap);
        }
        gl.pixelStorei(gl.UNPACK_ROW_LENGTH, 0);
        gl.pixelStorei(gl.UNPACK_SKIP_ROWS, 0);
        if (t.generateMipmaps && y + rows >= height) gl.generateMipmap(gl.TEXTURE_2D);
        renderer.state.unbindTexture();
        await rest(width * high * 4);
        // Its scene may have gone meanwhile and handed the picture back. Then there is nothing left to fill.
        if (renderer.properties.get(t) !== kept) return;
      }
    }
  }
  await rest();
}
/** The pictures that a material shows, also those that only its own shader knows. */
function* picturesOf(m: THREE.Material): Generator<THREE.Texture> {
  const own = Object.values((m as THREE.ShaderMaterial).uniforms ?? {}).map((u) => u?.value);
  for (const v of [...Object.values(m), ...own].flat()) if (v instanceof THREE.Texture && v.image && !v.isRenderTargetTexture) yield v;
}
/** Which scenes near the screen show a picture. Scenes that share the graphics card's memory share their pictures too. */
const shownBy = new Map<THREE.Texture, Set<THREE.Object3D>>();
/** The same for the numbers of shapes. The same trees and trucks stand in several scenes. */
const drawnBy = new WeakMap<object, Set<THREE.Object3D>>();
const numbersOf = (g: THREE.BufferGeometry) => [g.index, ...Object.values(g.attributes)].filter((a) => a !== null);
/** Hands back what a shape has on the graphics card, except for what another scene near the screen draws too. */
function putAway(g: THREE.BufferGeometry, scene: THREE.Object3D) {
  const { attributes, index } = g;
  const mine = (a: object) => {
    const scenes = drawnBy.get(a);
    scenes?.delete(scene);
    return !scenes?.size;
  };
  // three.js forgets all that the shape has at that moment.
  g.attributes = Object.fromEntries(Object.entries(attributes).filter(([, a]) => mine(a)));
  g.index = index && mine(index) ? index : null;
  g.dispose();
  [g.attributes, g.index] = [attributes, index];
}
/** Hands back the pictures that no other scene near the screen shows. Their files stay, so that they can be sent again. */
function takeDown(scene: THREE.Object3D) {
  for (const [picture, scenes] of shownBy) {
    if (!scenes.delete(scene) || scenes.size) continue;
    shownBy.delete(picture);
    picture.dispose();
  }
}
/** Room on the graphics card, and the numbers that belong there. */
type Owed = [room: WebGLBuffer, numbers: ArrayBufferView];
/** Rooms that were given back. */
const vacated = new WeakSet<WebGLBuffer>();
/** Numbers that are still on their way. Another scene that shows them too waits for them. */
const underway = new Map<ArrayBufferView, Promise<void>>();
/** Does what makes three.js send shapes. Of large ones it sends nothing but asks for their room, and says what is owed. */
function rooms(renderer: THREE.WebGLRenderer, sending: () => void): Owed[] {
  const gl = renderer.getContext() as WebGL2RenderingContext;
  const owed: Owed[] = [];
  const own = gl as { bufferData?: unknown };
  const bufferData = gl.bufferData as (target: number, numbers: ArrayBufferView | number, usage: number) => void;
  own.bufferData = (target: number, numbers: ArrayBufferView, usage: number) => {
    if (numbers.byteLength <= BITE) return bufferData.call(gl, target, numbers, usage);
    bufferData.call(gl, target, numbers.byteLength, usage);
    owed.push([gl.getParameter(target === gl.ARRAY_BUFFER ? gl.ARRAY_BUFFER_BINDING : gl.ELEMENT_ARRAY_BUFFER_BINDING), numbers]);
  };
  try {
    sending();
  } finally {
    // The one it has from its class is back then.
    delete own.bufferData;
  }
  return owed;
}
/** Brings the numbers to their room in bites. A single shape can have 20 MB, and in one go they take a tenth of a second. */
async function fill(renderer: THREE.WebGLRenderer, [room, { buffer, byteOffset, byteLength }]: Owed, rest: Pace) {
  const gl = renderer.getContext() as WebGL2RenderingContext;
  const bytes = new Uint8Array(buffer, byteOffset, byteLength);
  for (let at = 0; at < byteLength; at += BITE) {
    if (vacated.has(room) || gl.isContextLost()) return;
    const long = Math.min(BITE, byteLength - at);
    // This place to bind it to is nobody else's, so nothing that three.js has bound is lost.
    gl.bindBuffer(gl.COPY_WRITE_BUFFER, room);
    gl.bufferSubData(gl.COPY_WRITE_BUFFER, at, bytes, at, long);
    gl.bindBuffer(gl.COPY_WRITE_BUFFER, null);
    await rest(long);
  }
}
/** Uploads textures and geometry for some milliseconds at a time. What is there already costs nothing. */
async function upload(renderer: THREE.WebGLRenderer, model: THREE.Object3D, scene = model) {
  const pictures = new Set<THREE.Texture>();
  const shapes = new Set<THREE.BufferGeometry>();
  model.traverse((o) => {
    const m = o as THREE.Mesh;
    if (!m.isMesh) return;
    shapes.add(m.geometry);
    for (const kind of [m.material, m.customDepthMaterial ?? []].flat()) for (const t of picturesOf(kind)) pictures.add(t);
  });
  const rest = pace(renderer);
  for (const t of pictures) {
    let scenes = shownBy.get(t);
    if (!scenes) shownBy.set(t, (scenes = new Set()));
    scenes.add(scene);
    await send(renderer, t, rest);
  }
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
    // Nothing of them is drawn, or the graphics card would still be busy with a room when its numbers come.
    const ranges = batch.map((g) => g.drawRange);
    for (const g of batch) g.drawRange = { start: 0, count: 0 };
    const owed = rooms(renderer, () => renderer.render(bench, benchEye));
    batch.forEach((g, i) => (g.drawRange = ranges[i]!));
    renderer.setRenderTarget(was);
    bench.clear();
    const sent = bytes - owed.reduce((sum, [, { byteLength }]) => sum + byteLength, 0);
    [batch, bytes] = [[], 0];
    for (const one of owed) {
      const numbers = one[1];
      const job = fill(renderer, one, rest).finally(() => underway.delete(numbers));
      underway.set(numbers, job);
      await job;
    }
    await rest(Math.max(0, sent));
  };
  for (const g of shapes) {
    await slim(g, rest);
    // Else the first picture works it out, for all of a batch at once.
    if (!g.boundingSphere) {
      g.computeBoundingSphere();
      await rest();
    }
    batch.push(g);
    for (const a of numbersOf(g)) {
      let scenes = drawnBy.get(a);
      if (!scenes) drawnBy.set(a, (scenes = new Set()));
      scenes.add(scene);
      bytes += a.array?.byteLength ?? 0;
    }
    if (bytes > 1.5e6) await flush();
  }
  await flush();
  for (const g of shapes) for (const a of numbersOf(g)) await underway.get(a instanceof THREE.InterleavedBufferAttribute ? a.data.array : a.array);
}

/** Waits until the graphics card has done what it was asked so far, or for `most` milliseconds, without holding anything up. */
async function done(renderer: THREE.WebGLRenderer, most = 1000) {
  const gl = renderer.getContext() as WebGL2RenderingContext;
  const mark = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
  if (!mark) return;
  gl.flush();
  const until = performance.now() + most;
  while (performance.now() < until && gl.clientWaitSync(mark, gl.SYNC_FLUSH_COMMANDS_BIT, 0) === gl.TIMEOUT_EXPIRED) await new Promise((go) => setTimeout(go, 1));
  gl.deleteSync(mark);
}
/**
 * How long a still picture stands in for one that the graphics card is late with, ms. In Firefox the page shows the canvas
 * that a scene draws on, and what was rehearsed there has left it black. On a busy computer the first picture can take
 * seconds, and nothing on the page tells that it isn't there yet.
 */
const LATEST = 20_000;
let hall: THREE.WebGLRenderTarget | undefined;
/**
 * Where a scene that is shown rehearses what joins it, when its canvas is the one that the page shows and would flash. three.js gives a picture its
 * final colors, and so the shaders of the canvas, only on the canvas or in what it takes for the view of a headset.
 */
const aside = () => {
  if (hall || !alone) return hall ?? null;
  hall = new THREE.WebGLRenderTarget(8, 8, { samples: 4, colorSpace: THREE.SRGBColorSpace, internalFormat: "RGBA8" });
  return Object.assign(hall, { isXRRenderTarget: true });
};
/** Spreads the picture in the corner of the canvas, `w` by `h` dots, over all of it. */
let glass: { scene: THREE.Scene; eye: THREE.Camera; at: THREE.Vector2; image: { value: THREE.FramebufferTexture | null } } | undefined;
function spread(renderer: THREE.WebGLRenderer, w: number, h: number) {
  if (!glass) {
    const image = { value: null };
    const m = new THREE.RawShaderMaterial({
      glslVersion: THREE.GLSL3,
      uniforms: { image },
      vertexShader: "in vec3 position; out vec2 at; void main() { at = position.xy * .5 + .5; gl_Position = vec4(position.xy, 0., 1.); }",
      fragmentShader: "precision highp float; uniform sampler2D image; in vec2 at; out vec4 dot_; void main() { dot_ = vec4(texture(image, at).rgb, 1.); }",
      depthTest: false,
      depthWrite: false,
    });
    const sheet = new THREE.Mesh(new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute([-1, -1, 0, 3, -1, 0, -1, 3, 0], 3)), m);
    sheet.frustumCulled = false;
    glass = { scene: new THREE.Scene().add(sheet), eye: new THREE.Camera(), at: new THREE.Vector2(), image };
  }
  const { image } = glass;
  if (image.value?.image.width !== w || image.value.image.height !== h) {
    image.value?.dispose();
    // The canvas has no alpha, and then its copy may have none either.
    image.value = Object.assign(new THREE.FramebufferTexture(w, h), { format: THREE.RGBFormat, internalFormat: "RGB8" });
    image.value.minFilter = image.value.magFilter = THREE.LinearFilter;
  }
  renderer.copyFramebufferToTexture(image.value, glass.at);
  const { width, height } = renderer.domElement;
  renderer.setViewport(0, 0, width, height);
  renderer.setScissorTest(false);
  renderer.render(glass.scene, glass.eye);
}
const STAGED = 31;
/**
 * Draws every kind of thing in a model once, very small, a few at a time. The first drawing of a material makes the
 * graphics card set it up, and the whole browser waits for that. All at once in the first frame it is a freeze.
 */
async function rehearse(renderer: THREE.WebGLRenderer, scene: THREE.Scene, camera: THREE.Camera, model: THREE.Object3D, target: THREE.WebGLRenderTarget | null) {
  type Drawn = THREE.Mesh & { isPoints?: true; isLine?: true; isSprite?: true; isInstancedMesh?: true; instanceColor?: unknown; count?: number };
  const lights: THREE.Object3D[] = [];
  scene.traverse((o) => (o as THREE.Light).isLight && lights.push(o));
  // How far a figure with bones reaches is worked out from every point of its skin, for each figure anew.
  const skins: THREE.SkinnedMesh[] = [];
  model.traverse((o) => void (o instanceof THREE.SkinnedMesh && !o.boundingSphere && skins.push(o)));
  if (skins.length) scene.updateMatrixWorld();
  const rest = turns();
  for (const s of skins) {
    s.computeBoundingSphere();
    await rest();
  }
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
      // Beside a scene that draws, its pictures are in the queue before this one. Only what comes after them is this one's time.
      const before = done(renderer).then(() => performance.now());
      const from = performance.now();
      // Shadows that are drawn only when asked for would be used up here, with nothing but these few things to throw them.
      const owed = lights.flatMap((l) => (l as THREE.DirectionalLight).shadow ?? []).filter((shadow) => shadow.needsUpdate);
      renderer.render(scene, camera);
      const asked = performance.now();
      for (const shadow of owed) shadow.needsUpdate = true;
      renderer.setRenderTarget(null);
      camera.layers.mask = seen;
      for (const l of lit) l.layers.disable(STAGED);
      undo.reverse().forEach((f) => f());
      await done(renderer);
      const took = asked - from + performance.now() - Math.max(asked, await before);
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
      const built = build(renderer, model, eye, scene);
      renderer.setRenderTarget(null);
      await built;
      await go(eye, m.target);
    }
    await go(camera, target);
  } finally {
    pools.forEach(([o], i) => (o.onBeforeRender = hooks[i]!));
  }
}

interface Label {
  /** The number under which the page knows it. */
  i: number;
  /** What it names. */
  name: string;
  /** Whether the scene has it now. */
  on: boolean;
  html: string;
  cls: string;
  /** Which words the page last got, and whether it has measured them. */
  words: number;
  sized: boolean;
  /** The same words give or take the digits take the same room. */
  form: string;
  at: Pin["at"];
  w: number;
  h: number;
  side: boolean;
  /** How far it stands over its place just now, to make way for others. Below zero, while it is not shown. */
  lift: number;
}

export function room(stage: Stage, o: RoomOptions): Room {
  const canvas = stage.canvas;
  const sheet = alone ? undefined : (canvas as HTMLCanvasElement).getContext("2d", { alpha: false })!;
  const renderer = press(alone ? canvas : undefined);
  const scene = new THREE.Scene();
  scene.background = new THREE.Color(INK);
  const air = o.weather && outdoors(renderer, scene, o.weather, detail === "full" ? 4096 : 2048);
  const camera = new THREE.PerspectiveCamera(o.fov, 1, 1, 5000);
  let layout: Layout = { width: 0, height: 0, dots: 1, covers: [] };
  let [width, height, ready, seen, raf, last] = [0, 0, false, false, 0, 0];
  const narrow = () => o.narrow?.(layout) ?? width < 820;

  /* ---------- Where the camera is, and where the reader has turned it ---------- */
  let look: Look = { at: V(0, 0, 0), distance: 100, turn: 0, rise: 30 };
  /** What the camera follows once it has glided there. */
  let follow: (() => Look) | undefined;
  /** On the way there it is aimed once more just before the picture. By then what it follows has moved on. */
  let aim = () => {};
  let [turned, raised, zoomed] = [0, 0, 1];
  /** Where `zoomed` is on its way to, while a turn of the wheel glides. */
  let bound = 1;
  const [near, far] = o.zoom ?? [0.4, 1.5];
  const moves = new Map<string, { from: number; ms: number; step: (t: number) => void }>();
  /**
   * What moves goes by the stage's own time, in milliseconds. That goes on with each picture, and not far at once if the
   * picture came later than they usually do: a flight goes on from where it was, and doesn't leap to where it would have
   * been. Where all pictures take long, it keeps to the clock.
   */
  let passed = 0;
  const loops: ((s: number) => void)[] = [];
  /** When the first picture was drawn, which shows the scene as the still picture before it did. */
  let born = 0;
  const distance = () => look.distance * (layout.frame?.[2] ?? 1) * zoomed;
  /** A scene may write over what it said last. The next flight would begin where it ends. */
  const copied = ({ at, distance, turn, rise }: Look): Look => ({ at: at.clone(), distance, turn, rise });
  const frame = (now: number) => {
    if (follow) moves.has("look") ? aim() : (look = copied(follow()));
    const sway = still || !mouse ? 0 : Math.sin((now - born) / 9000) * (o.sway ?? 3);
    const [a, e] = [THREE.MathUtils.degToRad(look.turn + turned + sway), THREE.MathUtils.degToRad(clamp(look.rise + raised, ...(o.rise ?? [12, 80])))];
    const set = layout.frame;
    const d = distance();
    camera.position.set(look.at.x + Math.sin(a) * Math.cos(e) * d, look.at.y + Math.sin(e) * d, look.at.z + Math.cos(a) * Math.cos(e) * d);
    camera.lookAt(look.at);
    camera.near = d / 40;
    camera.far = Math.max(o.depth ?? 0, d * 8);
    const [x, y, more] = set ? [set[0], set[1], set[3]] : (o.offset?.(narrow(), layout) ?? [0, 0]);
    if (more) camera.fov = 2 * THREE.MathUtils.radToDeg(Math.atan(Math.tan(THREE.MathUtils.degToRad(o.fov) / 2) * more));
    camera.setViewOffset(width, height, -width * x!, -height * y!, width, height);
    camera.updateProjectionMatrix();
  };

  /* ---------- Labels ---------- */
  /** In the order the scene gave them. A later one makes way for those before it. */
  let list: Label[] = [];
  /** All there ever were. One that is gone is left for a new one to take. */
  const known: Label[] = [];
  const spot = V(0, 0, 0);
  /** Where each label was last put: x, y, lift, shown. */
  let spots = new Float32Array(0);
  const taken: Box[] = [];
  let placed = 0;
  /** New words wait for the next picture and go to the page with their places, or they would stand at the old ones first. */
  const words = new Map<number, Extract<ToPage, { labels: unknown }>["labels"][number]>();
  const place = (now: number) => {
    const share = 1 - Math.exp(-clamp(now - placed, 0, 100) / 80);
    placed = now;
    if (spots.length !== known.length * 4) {
      const were = spots;
      spots = new Float32Array(known.length * 4).fill(-1);
      spots.set(were);
    }
    taken.length = 0;
    if (layout.hint) taken.push(layout.hint);
    let moved = false;
    const put = (at: number, v: number, by: number) => {
      if (Math.abs(spots[at]! - v) <= by) return;
      spots[at] = v;
      moved = true;
    };
    for (const p of known) {
      if (p.on) continue;
      put(p.i * 4 + 3, 0, 0);
      p.lift = -1;
    }
    for (const p of list) {
      spot.copy(typeof p.at === "function" ? p.at() : p.at).project(camera);
      const over = (spot.x * 0.5 + 0.5) * width;
      // One without room over its place moves in from the edge, for as long as its place is in the picture.
      const x = p.side ? over - p.w / 2 - 12 : over > 0 && over < width ? clamp(over, p.w / 2 + 6, width - p.w / 2 - 6) : over;
      let y = (-spot.y * 0.5 + 0.5) * height + (p.side ? p.h / 2 : 0);
      const [left, right] = [x - p.w / 2, x + p.w / 2];
      const slid = !p.side && Math.abs(x - over) >= 8;
      let shown = p.sized && spot.z < 1 && left > 0 && right < width && y > p.h + 8 && y < height && !layout.covers.some((c) => right > c.left - 6 && left < c.right + 6 && y > c.top && y - p.h < c.bottom + 6);
      const foot = y;
      for (let tries = 0; shown && tries < 8; tries++) {
        const under = taken.find((t) => left < t.right + 6 && right > t.left - 6 && y > t.top - 6 && y - p.h < t.bottom + 6);
        if (!under) break;
        // Moved in from the edge and up as well, it would be too far from its place.
        if (slid) shown = false;
        y = under.top - 7;
      }
      if (shown) taken.push({ left, right, top: y - p.h, bottom: y });
      put(p.i * 4 + 3, shown ? 1 : 0, 0);
      // A hidden one stays where it was, so that it fades out in its place.
      if (!shown) {
        p.lift = -1;
        continue;
      }
      // One that has to make way, or no longer has to, slides there.
      const rest = foot - y - p.lift;
      p.lift = still || p.lift < 0 || Math.abs(rest) < 0.5 ? foot - y : p.lift + rest * share;
      if (p.lift !== foot - y) poke();
      put(p.i * 4, x, 0.05);
      put(p.i * 4 + 1, foot - p.lift, 0.05);
      put(p.i * 4 + 2, p.lift, 0.05);
    }
    if (words.size) stage.say({ labels: [...words.values()], spots });
    else if (moved) stage.say({ spots });
    words.clear();
  };

  /** Share of the full resolution. */
  let sharp = 1;
  /** What is usual lately: the seconds between two pictures, those spent on drawing one, and how many had to wait for the card. */
  let [usual, busy, waits] = [1 / 60, 0, 0];
  /** Pictures since the last change, how many of them it takes to try a sharper one, and whether that was the last change. */
  let [counted, patience, tried] = [0, 180, false];
  /**
   * What drawing took before a step down that nothing but the drawing spoke for, and for how many pictures it has no say
   * after such a step was in vain. A picture also takes long to draw when other programs leave this one little time.
   */
  let [hoped, vain] = [0, 0];
  /** Whether the next picture has had to wait. */
  let stuck = false;
  let [shown, since] = [0, 0];
  /** What the scene's own reckoning has taken since then, ms. */
  let reckoned = 0;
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
    if (canvas.width !== w || canvas.height !== h) sheet ? ([canvas.width, canvas.height] = [w, h]) : renderer.setSize(w, h, false);
    camera.aspect = width / height;
  };
  /** Set down after each picture, and reached by the graphics card when it is drawn. */
  const marks: { mark: WebGLSync; at: number }[] = [];
  /**
   * Whether two pictures still wait for the graphics card. A worker is let draw as often as it likes, and what a weak card
   * can't do in time would queue up, until a scene follows the hand seconds later. A mark counts for a second at most: in
   * Safari, one that was waiting when the card was lost is never reached.
   */
  const behind = () => {
    const gl = renderer.getContext() as WebGL2RenderingContext;
    while (marks.length && (performance.now() - marks[0]!.at > 1000 || gl.clientWaitSync(marks[0]!.mark, 0, 0) !== gl.TIMEOUT_EXPIRED)) gl.deleteSync(marks.shift()!.mark);
    return marks.length > 1;
  };
  const draw = (now: number) => {
    raf = 0;
    // A scene on its way to the card keeps its last picture. Drawn now, all that is missing would go within this one.
    if (!ready || !seen || !width || asleep || !sent) {
      // What is on its way while nobody can see it has arrived by the next picture.
      for (const m of moves.values()) m.from = -Infinity;
      glideFrom = -Infinity;
      return void (last = 0);
    }
    if (behind()) return void ((stuck = true), poke());
    const from = performance.now();
    if (last && (stuck || now - last < 400)) {
      usual += (Math.min(0.2, (now - last) / 1000) - usual) * 0.08;
      waits += (Number(stuck) - waits) * 0.08;
      counted++;
      // Fewer dots help a card that is behind, or a browser that waits for it in the middle of drawing. They do nothing for
      // a computer that is busy with other things, or a phone that saves its battery with half the pictures.
      const late = waits > 0.25;
      const heavy = late || (!vain && busy > usual * 0.6);
      if (vain) vain--;
      if (hoped && counted === 45) {
        // With a third of the dots gone and drawn no quicker, it wasn't the dots.
        if (!late && busy > hoped * 0.85) [sharp, counted, vain] = [Math.min(1, sharp / 0.8), 0, 1800];
        hoped = 0;
      } else if (counted > 45 && usual > 1 / 36 && heavy && sharp > 0.5 && !pinned) {
        // The sharper picture was too much after all, so the next try comes much later.
        if (tried) patience *= 4;
        [sharp, counted, tried] = [Math.max(0.5, sharp * 0.8), 0, false];
        hoped = late ? 0 : busy;
      } else if (counted > patience && (usual < 1 / 50 || !heavy) && sharp < 1) [sharp, counted, tried] = [Math.min(1, sharp / 0.78), 0, true];
    }
    stuck = false;
    const gone = last ? Math.min(Math.max(70, usual * 1500), now - last) : 16;
    passed += gone;
    last = now;
    for (const [name, m] of moves) {
      const t = clamp((passed - m.from) / m.ms);
      m.step(t);
      if (t === 1 && moves.get(name) === m) moves.delete(name);
    }
    // Down to five pictures a second a truck is as fast as in life, and no scene takes a step longer than 0.05 s. Where the
    // steps themselves are what takes long, catching up would make the next picture later still, so that ends at a quarter.
    const long = Math.min(200, gone);
    const steps = Math.ceil(long / 50);
    const begun = performance.now();
    if (!still) for (let i = 0; i < steps && (!i || performance.now() - begun < gone / 4); i++) for (const f of loops) f(long / steps / 1000);
    reckoned += performance.now() - begun;
    picture(now);
    const gl = renderer.getContext() as WebGL2RenderingContext;
    const mark = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
    if (mark) marks.push({ mark, at: from });
    gl.flush();
    busy += ((performance.now() - from) / 1000 - busy) * 0.08;
    if (pinned && ++shown % 30 === 0) {
      const { calls, triangles } = renderer.info.render;
      stage.say({ cost: [calls, triangles, 30000 / (now - since), reckoned / 30] });
      [since, reckoned] = [now, 0];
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
    place(now);
    for (const go of waiting.splice(0)) go();
  };
  /** Who waits for the next picture. */
  const waiting: (() => void)[] = [];
  /** How many changes have gone through black. */
  let shots = 0;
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
    if (sheet && (whole.width < w || whole.height < h)) renderer.setSize(Math.max(whole.width, w), Math.max(whole.height, h), false);
    renderer.setViewport(0, 0, w, h);
    renderer.setScissor(0, 0, w, h);
    renderer.setScissorTest(true);
    renderer.toneMappingExposure = air?.exposure ?? o.exposure ?? 1.1;
    renderer.info.reset();
    if (scene.onBeforeRender !== before) [own, scene.onBeforeRender] = [scene.onBeforeRender, before];
    drawing = true;
    renderer.render(scene, camera);
    drawing = false;
    if (sheet) sheet.drawImage(whole, 0, whole.height - h, w, h, 0, 0, canvas.width, canvas.height);
    else if (w < canvas.width || h < canvas.height) spread(renderer, w, h);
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
  // A canvas of its own goes blank with the graphics card, so the still picture takes its place until there is a new one.
  let blank = false;
  const reveal = async () => {
    if (!blank || !ready || !width) return;
    blank = false;
    picture(performance.now());
    await done(renderer, LATEST);
    await breathe();
    if (!blank) stage.classList.add("live");
  };
  const veil = () => {
    blank = true;
    stage.classList.remove("live");
  };
  /** How often the graphics card was taken away. */
  let losses = 0;
  renderer.domElement.addEventListener("webglcontextlost", () => {
    gone = true;
    losses++;
    marks.length = 0;
    if (alone) veil();
    if (asleep && close) setTimeout(() => renderer.forceContextRestore());
  });
  renderer.domElement.addEventListener("webglcontextrestored", () => {
    gone = false;
    const late = kept.map((again) => again());
    shade();
    void Promise.all(late).then(shade, (error) => console.warn(error)).then(asleep ? wake : reveal);
  });
  /** Whether the reader is within a few screens, whether the scene gave up its graphics context, and whether that is gone. */
  let [close, asleep, gone] = [true, false, false];
  /** Everything goes to the new context in pieces, as it did at the start, with the still picture in front of it. */
  const wake = async () => {
    fit();
    await build(renderer, scene, camera);
    await upload(renderer, scene);
    await rehearse(renderer, scene, camera, scene, null);
    [asleep, sent] = [false, true];
    if (!close) return leave();
    poke();
    await reveal();
  };
  /**
   * A scene far away hands its shapes and pictures back to the graphics card, and its shadows, which are up to 128 MB. They
   * are sent again before the reader is back.
   */
  const leave = () => {
    sent = false;
    trip++;
    const shapes = new Set<THREE.BufferGeometry>();
    scene.traverse((c) => {
      const { geometry } = c as THREE.Mesh;
      if (geometry) shapes.add(geometry);
      const { shadow } = c as THREE.DirectionalLight;
      if (!shadow?.map) return;
      shadow.map.dispose();
      shadow.map = null;
      shadow.needsUpdate = true;
    });
    for (const g of shapes) putAway(g, scene);
    takeDown(scene);
    if (!alone) return;
    // Nor does its canvas keep the room of a large picture, which is a hundred megabytes.
    veil();
    renderer.setSize(1, 1, false);
  };
  /** Counts how often it was put away or brought back, so that whoever comes back from the card knows whether that still holds. */
  let trip = 0;
  const bring = async () => {
    const mine = ++trip;
    // Whatever went wrong there, three.js sends with the next picture.
    await upload(renderer, scene).catch((error) => console.warn(error));
    // The reader went on in the meantime, and what came after that is put away too. Marked as sent, all of it would have to
    // go to the card within the next picture.
    if (mine !== trip) return void (close || asleep || leave());
    sent = true;
    poke();
    await reveal();
  };
  const move: Room["move"] = (name, ms, step) => {
    if (still || !ready || !seen) {
      moves.delete(name);
      step(1);
    } else moves.set(name, { from: passed, ms, step });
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
      if (ready && seen && sent && !asleep) picture(performance.now());
      poke();
    } else if ("seen" in m) {
      seen = m.seen;
      if (seen) poke();
    } else if ("near" in m) {
      close = m.near;
      if (!ready) return;
      if (asleep) {
        // Once it is waking it looks at the end whether the reader is still near.
        if (close && gone) renderer.forceContextRestore();
      } else if (!close) leave();
      else if (!sent) void bring();
    } else if ("sleep" in m) {
      if (!ready || close || asleep || gone) return;
      asleep = true;
      renderer.forceContextLoss();
    } else if ("sizes" in m) {
      for (const [i, words, w, h] of m.sizes) if (known[i]?.words === words) Object.assign(known[i]!, { w, h, sized: true });
      poke();
    } else if ("press" in m) pressed(m);
    else if ("pinch" in m) {
      // Quick notches of a wheel add up from where the last one was bound for.
      const to = clamp((moves.has("closer") ? bound : zoomed) * Math.exp(m.pinch * 0.01), near, far);
      const from = zoomed;
      bound = to;
      // A pinch comes in steps too small to see. A notch is a big one, and glides.
      if (Math.abs(m.pinch) > 12) return move("closer", 180, (t) => (zoomed = mix(from, to, 1 - (1 - t) ** 2)));
      moves.delete("closer");
      zoomed = to;
      poke();
    } else if ("home" in m) {
      moves.delete("closer");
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
    strained: () => sharp < 0.6 && usual > 1 / 36,
    still,
    distance,
    gliding: () => (moves.has("look") ? smooth(clamp((passed - glideFrom) / glideFor)) : 1),
    go(wanted, jump, ms = 1500, way) {
      const from = copied(look);
      const [t0, r0, z0] = [turned, raised, zoomed];
      const there = typeof wanted === "function" ? wanted : copied(wanted);
      const ask = typeof there === "function" ? there : () => there;
      follow = typeof wanted === "function" ? wanted : undefined;
      const first = ask();
      if (jump) {
        moves.delete("look");
        look = copied(first);
        poke();
        return 0;
      }
      // The short way round.
      from.turn -= 360 * Math.round((from.turn - first.turn) / 360);
      const plain = straight(from, first);
      const path = way ? way(from, first, plain) : plain;
      ms = Math.max(ms, path.least);
      [glideFrom, glideFor] = [passed, ms];
      move("look", ms, (t) => {
        const k = smooth(t);
        aim = () => {
          const next = ask();
          look = path.look(k, next);
        };
        aim();
        turned = mix(t0, 0, k);
        raised = mix(r0, 0, k);
        zoomed = mix(z0, 1, k);
      });
      return ms;
    },
    pins(next) {
      // A label is the same one for as long as it names the same thing, wherever the scene lists it.
      const free = new Set(known);
      const take = (l: Label | undefined) => (l && free.delete(l) ? l : undefined);
      const names = next.map((p) => /<b>(.*?)<\/b>/.exec(p.html)?.[1] ?? p.html);
      const same = names.map((name) => take(known.find((l) => l.name === name && free.has(l))));
      const were = list;
      list = next.map((p, i) => {
        const fresh = (): Label => ({ i: known.length, name: "", on: true, html: "", cls: "", words: 0, sized: false, form: "", at: p.at, w: 0, h: 0, side: false, lift: -1 });
        let l = same[i] ?? take(were[i]) ?? take([...free].find((l) => !l.on));
        if (!l) known.push((l = fresh()));
        if (l.name !== names[i]) [l.name, l.lift] = [names[i]!, -1];
        return Object.assign(l, { at: p.at, on: true });
      });
      for (const l of free) l.on = false;
      next.forEach((p, i) => {
        const cls = `pin ${p.cls ?? ""}`;
        const l = list[i]!;
        if (l.html === p.html && l.cls === cls) return;
        const form = `${cls} ${p.html.replace(/\d/g, "0")}`;
        const measure = form !== l.form;
        Object.assign(l, { html: p.html, cls, form, side: cls.includes("side") });
        if (measure) l.words = ++said;
        words.set(l.i, { i: l.i, words: l.words, html: p.html, cls, measure: measure || !!words.get(l.i)?.measure });
      });
      poke();
    },
    move,
    always: (f) => void loops.push(f),
    poke,
    async cut(change) {
      const mine = ++shots;
      if (!still) {
        stage.classList.add("cut");
        await new Promise((go) => setTimeout(go, 230));
        if (mine !== shots) return;
      }
      change();
      await new Promise<void>((go) => (waiting.push(go), poke()));
      if (mine === shots) stage.classList.remove("cut");
    },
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
    send: (picture) => send(renderer, picture, pace(renderer)),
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
      const built = build(renderer, model, camera, scene);
      const mine = turn.then(async () => {
        await built;
        await upload(renderer, model, scene);
        await rehearse(renderer, scene, camera, model, ready ? aside() : null);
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
      const built = build(renderer, other, eye);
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
      // A graphics card that is taken away meanwhile takes all of it along, and without one there is no first picture. The still one stays until then.
      const lost = () => renderer.getContext().isContextLost();
      for (let had = -1; had !== losses || lost(); ) {
        if (lost()) await new Promise<void>((go) => renderer.domElement.addEventListener("webglcontextrestored", () => go(), { once: true }));
        had = losses;
        await build(renderer, scene, camera);
        await upload(renderer, scene);
        await rehearse(renderer, scene, camera, scene, null);
      }
      blank = false;
      ready = true;
      picture((born = performance.now()));
      if (alone) await done(renderer, LATEST);
      // The first picture is on its canvas when the page hears of it, so the still one can fade into it.
      await breathe();
      // It may have been sent away in the meantime, and then its canvas is empty until it is back.
      if (!blank) stage.classList.add("live");
      // Whoever has gone on by now comes back to a scene that is sent again, like any other.
      if (!close && !asleep) return leave();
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
