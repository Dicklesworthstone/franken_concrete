/**
 * The words that pass between a stage on the page and the room that draws it, which may be on another thread. Every stage
 * has a channel of its own. Nothing here is more than plain data.
 */

export interface Box {
  left: number;
  top: number;
  right: number;
  bottom: number;
}
/** The stage as the page lays it out, in CSS pixels. */
export interface Layout {
  width: number;
  height: number;
  /** Pixels of the screen to one of CSS. */
  dots: number;
  /** What lies over the stage, and on which side: `below` for the console, `above` for the page's bar, or nothing for what stands to the left. */
  covers: (Box & { side: string })[];
  /** Where it says how to look around. Labels stay clear of it. */
  hint?: Box;
  /** The studio frames the same scene for the share cards: shift right, shift down, zoom, and how many times as much to show from the same place. */
  frame?: [x: number, y: number, zoom: number, more?: number];
}
export type Press = "down" | "move" | "up" | "leave";
export type ToRoom =
  | { layout: Layout }
  /** Whether any of it is on screen, and whether it is within a few screens. */
  | { seen: boolean }
  | { near: boolean }
  /** It has been far off for longest, and gives up its graphics context until it is near again. */
  | { sleep: true }
  | { press: Press; id: number; x: number; y: number; mouse: boolean }
  /** How far to go by a pinch on a trackpad or a turn of the wheel: below zero is closer. */
  | { pinch: number }
  | { home: true }
  /** How large labels came out: which one, which words, and its size. */
  | { sizes: [label: number, words: number, width: number, height: number][] }
  /** What the scene shows now, and the names of what in it is as it was sent before. */
  | { update: Record<string, unknown>; same: string[] };
export type ToPage =
  /** The labels that are new or changed, and where all of them are now. `measure` when the words may have another length. */
  | { labels: { i: number; words: number; html: string; cls: string; measure: boolean }[]; spots: Float32Array }
  /** Four numbers a label: x, y, how far it was lifted off its place, and whether it shows. */
  | { spots: Float32Array }
  | { cls: string; on: boolean }
  | { choose: Record<string, unknown> }
  /** For the photo tools: draw calls and triangles of the last frame, with shadows, frames a second, and ms of reckoning in each. */
  | { cost: [calls: number, triangles: number, rate: number, reckoning: number] }
  | { tell: unknown }
  | { open: true }
  | { failed: string };
