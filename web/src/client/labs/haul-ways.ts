/** The shortest ways over the rivers or the tracks of `ways.json`, from one plant or port to any terminal. */
import type { Web } from "../../records";

/** Of every node, the kilometres from the start and the line that the shortest way comes in by. */
interface Tree {
  far: Float64Array;
  by: Int32Array;
}

export function network(web: Web) {
  const joined = new Map<number, number[]>();
  web.lines.forEach(([a, b], i) => {
    for (const n of [a!, b!]) joined.set(n, [...(joined.get(n) ?? []), i]);
  });
  const size = [...joined.keys()].reduce((a, b) => Math.max(a, b), 0) + 1;
  const trees = new Map<number, Tree>();
  const from = (place: number): Tree => {
    const old = trees.get(place);
    if (old) return old;
    const tree: Tree = { far: new Float64Array(size).fill(Infinity), by: new Int32Array(size).fill(-1) };
    const start = web.stand[place]![0]!;
    tree.far[start] = 0;
    // A node goes back in line whenever a shorter way to it turns up. The networks are small enough for that.
    const queue = [start];
    for (let k = 0; k < queue.length; k++) {
      const n = queue[k]!;
      for (const i of joined.get(n) ?? []) {
        const [a, b, km] = web.lines[i] as [number, number, number];
        const other = a === n ? b : a;
        if (tree.far[n]! + km < tree.far[other]! - 1e-9) {
          tree.far[other] = tree.far[n]! + km;
          tree.by[other] = i;
          queue.push(other);
        }
      }
    }
    trees.set(place, tree);
    return tree;
  };
  /** The node of a terminal that is nearest: one with two docks has two. */
  const end = (tree: Tree, to: number) => web.stand[to]!.reduce((a, b) => (tree.far[b]! < tree.far[a]! ? b : a));
  return {
    km: (place: number, to: number) => {
      const tree = from(place);
      return tree.far[end(tree, to)]!;
    },
    /** Every line on the way, from the terminal back, with the kilometres from the start to its first and to its last node. */
    walk(place: number, to: number, each: (line: number, first: number, last: number) => void) {
      const tree = from(place);
      let n = end(tree, to);
      while (tree.by[n]! >= 0) {
        const i = tree.by[n]!;
        const [a, b] = web.lines[i] as [number, number];
        each(i, tree.far[a]!, tree.far[b]!);
        n = a === n ? b : a;
      }
    },
  };
}
