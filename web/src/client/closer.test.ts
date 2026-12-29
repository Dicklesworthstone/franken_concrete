import { expect, test } from "bun:test";
import { closer, NOTCH } from "./closer";

const tried = (glass = false) => {
  const [canvas, went] = [new EventTarget(), [] as number[]];
  closer(canvas, glass, (by) => went.push(by));
  /** Sends one event, and tells whether the page may still have it. */
  const send = (kind: string, more: object) => canvas.dispatchEvent(Object.assign(new Event(kind, { cancelable: true }), more));
  return { went, send };
};
const wheel = { deltaMode: 0, ctrlKey: false, metaKey: false };

test("a plain wheel scrolls the page and leaves the scene alone", () => {
  const { went, send } = tried();
  expect(send("wheel", { ...wheel, deltaY: 100 })).toBe(true);
  expect(went).toEqual([]);
});

test("a pinch goes through as it is, and a notch of a wheel is a small step", () => {
  const { went, send } = tried();
  expect(send("wheel", { ...wheel, ctrlKey: true, deltaY: -3.5 })).toBe(false);
  for (const deltaY of [-100, 120]) send("wheel", { ...wheel, metaKey: true, deltaY });
  // Firefox can say three lines.
  send("wheel", { ...wheel, ctrlKey: true, deltaMode: 1, deltaY: -3 });
  expect(went).toEqual([-3.5, -NOTCH, NOTCH, -NOTCH]);
});

test("in Safari the scene grows by as much as the fingers spread", () => {
  const { went, send } = tried();
  const far = () => Math.exp(went.reduce((a, b) => a + b, 0) * 0.01);
  expect(send("gesturestart", { scale: 1 })).toBe(false);
  for (const scale of [1.1, 1.4, 2]) expect(send("gesturechange", { scale })).toBe(false);
  expect(far()).toBeCloseTo(1 / 2, 9);
  // The next pinch counts from one again.
  send("gesturestart", { scale: 1 });
  send("gesturechange", { scale: 0.5 });
  expect(far()).toBeCloseTo(1, 9);
});

test("on glass the fingers are told as presses, and not a second time", () => {
  const { went, send } = tried(true);
  send("gesturestart", { scale: 1 });
  send("gesturechange", { scale: 2 });
  expect(went).toEqual([]);
});
