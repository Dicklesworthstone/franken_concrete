/**
 * Shapes that nobody changes any more once they are built. On their way to the graphics card their numbers are packed, and
 * what several shapes have alike is kept only once: the same mixer truck stands in most scenes of the page.
 */
import * as THREE from "three";

type Numbers = THREE.BufferAttribute | THREE.InterleavedBufferAttribute;
type Rest = () => Promise<void>;

const STILL = new WeakSet<THREE.BufferGeometry>();
/** Says of a finished shape that it stays as it is. */
export const still = <G extends THREE.BufferGeometry>(g: G): G => (STILL.add(g), g);

/** What stands for 1, and the least there can be. Colours are linear and need the finer steps in the dark. */
const PACKED: Record<string, { make: new (n: number) => Int16Array | Uint16Array | Uint8Array; one: number; least: number; whole?: true }> = {
  normal: { make: Int16Array, one: 32767, least: -1 },
  color: { make: Uint16Array, one: 65535, least: 0 },
  wear: { make: Uint8Array, one: 255, least: 0 },
  finish: { make: Uint8Array, one: 255, least: 0 },
  look: { make: Uint8Array, one: 255, least: 0 },
  gloss: { make: Uint8Array, one: 255, least: 0 },
  // Only where every point hangs on one bone. Shares have to add up to exactly 1.
  skinWeight: { make: Uint8Array, one: 255, least: 0, whole: true },
};
/**
 * Four numbers to a point, also where only three are used: of three that lie close together Chrome keeps a second copy on a
 * Mac, larger than what was saved.
 */
async function pack(name: string, a: THREE.BufferAttribute, rest: Rest): Promise<Numbers> {
  const kind = PACKED[name];
  const [from, size, n] = [a.array, a.itemSize, a.count];
  if (!kind || !(from instanceof Float32Array) || size > 4 || a instanceof THREE.InstancedBufferAttribute) return a;
  const { one, least, whole } = kind;
  const to = new kind.make(n * 4);
  for (let i = 0; i < n; i++) {
    for (let k = 0; k < size; k++) {
      const v = from[i * size + k]!;
      // What doesn't fit stays as it came.
      if (!(v > least - 1e-5 && v < 1 + 1e-5) || (whole && v !== 0 && v !== 1)) return a;
      to[i * 4 + k] = Math.max(least * one, Math.min(one, Math.round(v * one)));
    }
    if (i % 20_000 === 19_999) await rest();
  }
  // Of a colour with four numbers three.js takes the last for how much shows through.
  return name === "color" ? new THREE.InterleavedBufferAttribute(new THREE.InterleavedBuffer(to, 4), 3, 0, true) : new THREE.BufferAttribute(to, 4, true);
}

const arrayOf = (a: Numbers): THREE.TypedArray => (a instanceof THREE.InterleavedBufferAttribute ? a.data.array : a.array);
const wordsOf = (a: THREE.TypedArray) => new Uint32Array(a.buffer, a.byteOffset, a.byteLength >> 2);
/** Those met so far, by what `sketch` says of them. */
const met = new Map<string, WeakRef<Numbers>[]>();
/** A thousand of the numbers, from all over. Adding up every one took longer than all the comparing it saved. */
const sketch = (words: Uint32Array) => {
  let sum = 2166136261;
  for (let i = 0, step = (words.length >> 10) | 1; i < words.length; i += step) sum = Math.imul(sum ^ words[i]!, 16777619);
  return sum >>> 0;
};
/** The same numbers where another shape has them already, or `a` itself. */
function twin(a: Numbers): Numbers {
  const array = arrayOf(a);
  if (array.byteLength < 4096 || array.byteOffset % 4 || a instanceof THREE.InstancedBufferAttribute) return a;
  const words = wordsOf(array);
  const key = [sketch(words), array.constructor.name, array.length, a.itemSize, a.normalized].join();
  const like = (met.get(key) ?? []).filter((r) => r.deref());
  met.set(key, like);
  const last = array.length - 1;
  for (const r of like) {
    const other = r.deref();
    if (!other) continue;
    const theirs = arrayOf(other);
    const same = wordsOf(theirs);
    let i = 0;
    while (i < words.length && words[i] === same[i]) i++;
    if (i === words.length && theirs[last] === array[last]) return other;
  }
  like.push(new WeakRef(a));
  return a;
}

/** Tells in the console, which the browser test reads, when somebody changes what was said to be still. */
const guarded = <A extends Numbers>(a: A): A =>
  Object.defineProperty(a, "needsUpdate", { configurable: true, set: () => console.error("A shape that was said to be still has been changed") });

const small = new WeakMap<Numbers, Promise<Numbers>>();
const slimming = new WeakMap<THREE.BufferGeometry, Promise<void>>();
/** Packs and shares the numbers of a shape that was said to be still. Of any other it leaves everything as it is. */
export function slim(g: THREE.BufferGeometry, rest: Rest): Promise<void> | undefined {
  if (!STILL.delete(g)) return slimming.get(g);
  const one = (name: string, a: Numbers) => {
    let to = small.get(a);
    if (!to) {
      to = (a instanceof THREE.BufferAttribute ? pack(name, a, rest) : Promise.resolve(a)).then(twin);
      small.set(a, to);
      void to.then((b) => (guarded(a), guarded(b), small.set(b, to!)));
    }
    return to;
  };
  const all = (async () => {
    for (const [name, a] of Object.entries(g.attributes) as [string, Numbers][]) g.setAttribute(name, await one(name, a));
    if (g.index) g.setIndex((await one("index", g.index)) as THREE.BufferAttribute);
  })();
  slimming.set(g, all);
  return all;
}
