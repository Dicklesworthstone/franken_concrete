/** Coming closer to a scene by trackpad or by wheel. Fingers on the glass are told as presses, and the room works those out. */

/** The most that one event may ask for. A notch of a mouse's wheel says 100 or more, where a pinch says a few at a time. */
export const NOTCH = 24;
/** Pixels to a line, for a browser that counts a wheel in lines. */
const LINE = 16;

/** Safari's own word for a pinch on a trackpad. `scale` counts from where the fingers were set down. */
type Gesture = Event & { scale: number };

/**
 * Listens on a canvas, and hands on how far to go: below zero is closer, and 100 is about 2.7 times as far off. A plain wheel
 * scrolls the page. `glass` is whether the screen feels fingers: there Safari tells of the same pinch in both ways.
 */
export function closer(canvas: EventTarget, glass: boolean, go: (by: number) => void) {
  // Everywhere but in Safari, a pinch on a trackpad arrives as a wheel with ctrl held.
  canvas.addEventListener(
    "wheel",
    (event) => {
      const e = event as WheelEvent;
      if (!e.ctrlKey && !e.metaKey) return;
      e.preventDefault();
      const by = e.deltaMode ? e.deltaY * LINE : e.deltaY;
      if (by) go(Math.max(-NOTCH, Math.min(NOTCH, by)));
    },
    { passive: false },
  );
  if (glass) return;
  let was = 1;
  canvas.addEventListener("gesturestart", (e) => {
    e.preventDefault();
    was = 1;
  });
  canvas.addEventListener("gesturechange", (e) => {
    e.preventDefault();
    const { scale } = e as Gesture;
    if (!(scale > 0)) return;
    go(-100 * Math.log(scale / was));
    was = scale;
  });
}
