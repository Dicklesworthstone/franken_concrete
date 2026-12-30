/**
 * The page's end of every stage. It hands the canvas to the drawing worker, tells the room there how the stage is laid out,
 * whether it is on screen and what the pointer does, and puts the labels where the room says. In a browser that can't draw
 * away from the page, the same room runs here, at the other end of the same channel.
 */
import { closer } from "./closer";
import type { Layout, ToPage, ToRoom } from "./link";
import { onHidden, onScreen, page } from "./page";
import { parts } from "./parts";
import { cached, hired, sure } from "./sure";

declare const DRAWER: string;
declare const GROWER: string;
page.grower = GROWER;

/**
 * A worker that draws, or nothing where there is none that can. Then the page draws for itself and stutters, so a worker that
 * is only late is waited for: a computer with its hands full may need twenty seconds, and the still pictures stand there.
 */
const start = async () => {
  if (typeof OffscreenCanvas === "undefined" || !("transferControlToOffscreen" in HTMLCanvasElement.prototype)) return;
  const w = await hired(DRAWER, JSON.stringify(page), parts("drawer"));
  return new Promise<Worker | undefined>((done) => {
    let given = false;
    const give = (up: boolean) => {
      if (given) return;
      given = true;
      clearTimeout(late);
      if (up) w.terminate();
      done(up ? undefined : w);
    };
    const late = setTimeout(give, 60_000, true);
    w.onmessage = ({ data }: MessageEvent<{ able: boolean }>) => give(!data.able);
    // Before it has answered, an error means that it cannot draw. Later it is one scene's mistake, and the others go on.
    w.onerror = (e) => {
      if (given) return console.error("A 3D stage stumbled", e.message);
      // One without a word never got its script. The next stage tries again.
      if (!e.message) drawer = undefined;
      give(true);
    };
    const tell = () => w.postMessage({ hidden: page.hidden });
    onHidden(tell);
    // Its name says how things stood when it was asked for.
    tell();
  });
};
let drawer: Promise<Worker | undefined> | undefined;
/** The one for the next stage: the same for all of them, or for each its own. */
const thread = () => {
  const mine = (drawer ??= start());
  if (page.alone) drawer = undefined;
  return mine;
};
/** Starts it early, so that its scripts are there when the first stage opens. */
export const warmStages = () => void (drawer ??= start());

/**
 * Waits for a scene's first picture. In Safari it reaches the page some time after the word that it was drawn, and perhaps
 * only when somebody looks. Until then the canvas is clear, and without the still picture behind it the stage would be black.
 *
 * Looking means reading a dot, and for that the page stands still until the graphics card has done all it was asked: up to
 * 110 ms in Chrome and 540 ms in Firefox. In Chrome a canvas takes its new size along with its first picture, so its width
 * tells the same at no cost. In Firefox it does so seconds earlier, with what is rehearsed on it, and there the scene says
 * that it shows only once the graphics card has drawn it (`LATEST` in labs/stage.ts).
 *
 * A computer with its hands full may need seconds. The still picture stands there for as long as that takes.
 */
async function arrived(canvas: HTMLCanvasElement, before: number) {
  const dot = navigator.vendor.startsWith("Apple") && Object.assign(document.createElement("canvas"), { width: 1, height: 1 }).getContext("2d", { willReadFrequently: true });
  const there = () => {
    if (!dot || !canvas.width || !canvas.height) return canvas.width !== before && canvas.width > 1;
    dot.drawImage(canvas, 0, 0, 1, 1, 0, 0, 1, 1);
    return dot.getImageData(0, 0, 1, 1).data[3]! > 0;
  };
  for (let i = 0; i < 300 && !there(); i++) await new Promise((go) => setTimeout(go, i < 120 ? 16 : 100));
}

/**
 * How many stages with a graphics context of their own keep it. A driver sets aside a few hundred megabytes for each to
 * draw with, and Firefox takes the oldest away by itself once a page has sixteen.
 */
const AWAKE = 4;
/** Those that have theirs, the longest unseen first. */
const awake: { near: boolean; sleep(): void }[] = [];
function heed(stage: (typeof awake)[number], near: boolean) {
  stage.near = near;
  const at = awake.indexOf(stage);
  if (at >= 0) awake.splice(at, 1);
  awake.push(stage);
  for (const s of awake.filter((s) => !s.near).slice(0, Math.max(0, awake.length - AWAKE))) {
    awake.splice(awake.indexOf(s), 1);
    s.sleep();
  }
}

/** Stages whose scenes wait to be built, each with what starts it, and how many are being built. */
const queue = new Map<HTMLElement, () => void>();
let building = 0;
/** Has the nearest one built if no other is. One that the reader has left far behind waits until they come back. */
function next() {
  if (building) return;
  const off = (el: HTMLElement) => {
    const { top, bottom } = el.getBoundingClientRect();
    return Math.max(top - innerHeight, -bottom, 0);
  };
  const [first] = [...queue.keys()].filter((el) => off(el) <= 2 * innerHeight).sort((a, b) => off(a) - off(b));
  if (first) queue.get(first)!();
}
/**
 * One thread builds all scenes, a few milliseconds of each in turn, so every further one holds up the others. A scene in
 * view is built at once. The rest wait until no other is being built.
 */
const turn = (stage: HTMLElement) =>
  new Promise<void>((go) => {
    const seen = new IntersectionObserver((changes) => void (changes.at(-1)!.isIntersecting && start()));
    const near = new IntersectionObserver(next, { rootMargin: "200% 0px" });
    const start = () => {
      if (!queue.delete(stage)) return;
      seen.disconnect();
      near.disconnect();
      building++;
      go();
    };
    queue.set(stage, start);
    seen.observe(stage);
    near.observe(stage);
    next();
  });
const built = () => {
  building--;
  next();
};

export interface Opened {
  update(scene: unknown): void;
}

/** Opens a lab on its stage. Rejects when the lab can't be built, and then the still picture stays. */
export async function openStage(name: string, stage: HTMLElement, choose: (values: Record<string, unknown>) => void = () => {}, tell: (now: any) => void = () => {}): Promise<Opened> {
  const canvas = stage.querySelector("canvas")!;
  const unused = canvas.width;
  const tags = stage.querySelector<HTMLElement>("[data-pins]")!;
  const scripts = cached(parts(`scene ${name}`));
  const worker = await thread();
  const { port1: port, port2: far } = new MessageChannel();
  const send = (m: ToRoom) => port.postMessage(m);

  /* ---------- Labels ---------- */
  interface Label {
    el: HTMLElement;
    lift: number;
    x: number;
    y: number;
    shown: boolean;
    /** When it was hidden. It takes a moment to fade. */
    hidden: number;
    size: [width: number, height: number];
  }
  const labels: Label[] = [];
  let wide = Infinity;
  // The room leaves out a label that would cross the edge, but hears of longer words a little late. Here they are known at once.
  const show = ({ el, x, y, shown, size: [w, h] }: Label) => void (el.style.opacity = shown && x - w / 2 >= 0 && x + w / 2 <= wide && y - h >= 0 ? "1" : "0");
  /** Beside the controls the stage shows only a part of itself. A label that it would cut, or that slides under the bar, is marked, and fades. */
  let whole: IntersectionObserver | undefined;
  /** Whether a scene is changing behind a black. */
  let dark = false;
  /** A label fades out where it is, with the words it has. In the dark it goes at once. */
  const leave = ({ el }: Label) => {
    whole!.unobserve(el);
    if (dark) return el.remove();
    el.style.opacity = "0";
    setTimeout(() => el.remove(), 300);
  };
  const relabel = ({ labels: fresh, spots }: Extract<ToPage, { labels: unknown }>) => {
    whole ??= new IntersectionObserver((changes) => changes.forEach((c) => c.target.toggleAttribute("data-cut", c.intersectionRatio < 0.97)), {
      rootMargin: `-${document.querySelector<HTMLElement>("header.top")?.offsetHeight ?? 0}px 0px 100% 0px`,
      threshold: 0.97,
    });
    const measure: [number, number][] = [];
    for (const l of fresh) {
      let known: Label | undefined = labels[l.i];
      const [x, y, , shown] = [...spots.subarray(l.i * 4, l.i * 4 + 4)] as [number, number, number, number];
      // Words for something elsewhere come up there, while the old ones fade out here.
      if (known && (known.shown ? !shown || Math.hypot(x - known.x, y - known.y) > 40 : performance.now() - known.hidden < 300)) {
        leave(known);
        known = undefined;
      }
      if (!known) {
        known = { el: tags.appendChild(document.createElement("span")), lift: -1, x: 0, y: 0, shown: false, hidden: 0, size: labels[l.i]?.size ?? [0, 0] };
        labels[l.i] = known;
        whole.observe(known.el);
      }
      const { el } = known;
      if (el.className !== l.cls) el.className = l.cls;
      el.innerHTML = l.html;
      if (l.measure) measure.push([l.i, l.words]);
    }
    // Measuring makes the browser lay the page out, so it is done once for all of them, and only for words of a new length.
    if (!measure.length) return put(spots);
    for (const [i] of measure) labels[i]!.size = [labels[i]!.el.offsetWidth, labels[i]!.el.offsetHeight];
    put(spots);
    send({ sizes: measure.map(([i, words]) => [i, words, ...labels[i]!.size]) });
  };
  const put = (spots: Float32Array) => {
    for (let i = 0; i < labels.length && i * 4 < spots.length; i++) {
      const l = labels[i]!;
      const { style } = l.el;
      const [x, y, lift, shown] = [spots[i * 4]!, spots[i * 4 + 1]!, spots[i * 4 + 2]!, spots[i * 4 + 3]!];
      style.transform = `translate3d(${x.toFixed(1)}px,${y.toFixed(1)}px,0) translate(-50%,-100%)`;
      if (lift !== l.lift) style.setProperty("--drop", `${(l.lift = lift).toFixed(1)}px`);
      if (l.shown && !shown) l.hidden = performance.now();
      [l.x, l.y, l.shown] = [x, y, !!shown];
      show(l);
    }
  };

  /* ---------- What the room says ---------- */
  /** Whether the room last said that its canvas shows the scene. */
  let live = false;
  const opened = new Promise<void>((done, fail) => {
    port.onmessage = ({ data }: MessageEvent<ToPage>) => {
      if ("labels" in data) relabel(data);
      else if ("spots" in data) put(data.spots);
      else if ("tell" in data) tell(data.tell);
      else if ("cls" in data && data.cls === "live") {
        live = data.on;
        // The picture may take a while to arrive, and the scene may be gone again by then.
        if (live) void arrived(canvas, unused).then(() => stage.classList.toggle("live", live));
        else stage.classList.remove("live");
      } else if ("cls" in data && data.cls === "cut") {
        dark = data.on;
        if (dark) stage.classList.add("cut");
        // A picture comes on screen a moment after the word that it's made.
        else requestAnimationFrame(() => requestAnimationFrame(() => dark || stage.classList.remove("cut")));
      } else if ("cls" in data) stage.classList.toggle(data.cls, data.on);
      else if ("choose" in data) choose(data.choose);
      else if ("cost" in data) stage.dataset.cost = data.cost.join(" ");
      else if ("open" in data) done();
      else fail(Error(data.failed));
    };
  });

  /* ---------- How it is laid out, and whether it is on screen ---------- */
  const covers = [...stage.parentElement!.querySelectorAll<HTMLElement>(".desk, .view, [data-cover]")];
  const hint = stage.querySelector(".nudge");
  const lay = () => {
    const box = stage.getBoundingClientRect();
    const within = (c: DOMRect) => ({ left: c.left - box.left, top: c.top - box.top, right: c.right - box.left, bottom: c.bottom - box.top });
    const said = hint?.getBoundingClientRect();
    // On one column the scene stays on the screen while its controls pass below it. They cover nothing there.
    const apart = getComputedStyle(stage).position === "sticky";
    const layout: Layout = {
      width: stage.clientWidth,
      height: stage.clientHeight,
      dots: devicePixelRatio || 1,
      covers: covers
        .map((el) => ({ c: el.getBoundingClientRect(), side: el.dataset.cover ?? "" }))
        .filter(({ c }) => c.width && !apart && c.top < box.bottom - 20 && c.bottom > box.top + 20)
        .map(({ c, side }) => ({ ...within(c), side })),
      ...(said?.width ? { hint: within(said) } : {}),
      ...(stage.dataset.frame ? { frame: stage.dataset.frame.split(" ").map(Number) as Layout["frame"] } : {}),
    };
    wide = layout.width;
    send({ layout });
  };
  const grown = new ResizeObserver(lay);
  for (const el of [stage, ...covers, ...(hint ? [hint] : [])]) grown.observe(el);
  new MutationObserver(lay).observe(stage, { attributeFilter: ["data-frame"] });
  // It starts to draw a little before it comes into view, so that nobody meets an old picture.
  onScreen(stage, "12% 0px", (seen) => send({ seen }));
  const place = { near: true, sleep: () => send({ sleep: true }) };
  onScreen(stage, "300% 0px", (near) => {
    send({ near });
    if (page.alone) heed(place, near);
  });

  /* ---------- Turning it by hand, and coming closer ---------- */
  const tellPress = (press: "down" | "move" | "up" | "leave") => (e: PointerEvent) => {
    if (press === "down") {
      if (e.button) return;
      canvas.setPointerCapture(e.pointerId);
    }
    send({ press, id: e.pointerId, x: e.offsetX, y: e.offsetY, mouse: e.pointerType === "mouse" });
  };
  canvas.addEventListener("pointerdown", tellPress("down"));
  canvas.addEventListener("pointermove", tellPress("move"));
  canvas.addEventListener("pointerup", tellPress("up"));
  canvas.addEventListener("pointercancel", tellPress("up"));
  canvas.addEventListener("pointerleave", tellPress("leave"));
  closer(canvas, navigator.maxTouchPoints > 0, (pinch) => send({ pinch }));
  // The hint is written for fingers. It isn't on the page yet, and a mouse needs to know more.
  if (matchMedia("(pointer: fine)").matches) {
    const nudge = stage.querySelector(".nudge");
    if (nudge) nudge.textContent = `Drag to look around, pinch or ${/Mac/.test(navigator.platform) ? "⌘" : "Ctrl"} + scroll to come closer`;
  }
  canvas.addEventListener("dblclick", () => send({ home: true }));

  // Before it takes its turn: a scene whose scripts are late must not hold up those that have theirs.
  if (worker) await scripts;
  // In Firefox each has a thread of its own.
  if (!page.alone) {
    await turn(stage);
    void opened.catch(() => {}).then(built);
  }
  if (worker) {
    const away = canvas.transferControlToOffscreen();
    worker.postMessage({ open: name, canvas: away, port: far }, [away, far]);
  } else {
    const { openLab } = await sure(() => import("./labs"));
    void openLab(name, canvas, far);
  }
  await opened;
  /** The tables that the room has already, by name. To send one again would be to copy it again, on both sides. */
  const had = new Map<string, unknown>();
  return {
    update(scene) {
      const [update, same]: [Record<string, unknown>, string[]] = [{}, []];
      for (const [name, value] of Object.entries(scene as object)) {
        if (typeof value === "object" && had.get(name) === value) same.push(name);
        else {
          had.set(name, value);
          update[name] = value;
        }
      }
      send({ update, same });
    },
  };
}
