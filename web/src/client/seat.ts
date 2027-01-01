/**
 * Keeps the reader's place when the window gets another width. Every height on the page changes then: turned on its side, a
 * phone's page is ten screens shorter, and a browser that leaves it where it was shows something else altogether. What
 * stands a third of the way down the screen is brought back when it has gone off by more than a tenth of a window, or a
 * quarter of a phone's screen. Where the browser keeps the place itself, it is never that far off, and this does nothing.
 */
import { LATE } from "./later";

interface Seat {
  el: Element;
  /** How far down in it the reader's line runs. */
  part: number;
}

/** Where a piece of the page stands. A scene that stays on the screen says only where it stays: its own place begins higher up. */
function boxOf(el: Element) {
  const { top, height } = el.getBoundingClientRect();
  const sticks = el.matches("[data-stage3]") && getComputedStyle(el).position === "sticky";
  return { top: sticks ? el.parentElement!.getBoundingClientRect().top : top, height };
}

export function keepSeat() {
  const main = document.querySelector("main")!;
  const line = () => innerHeight / 3;
  /** The piece of the page that the line crosses, and the section it is in for when that piece is drawn anew. */
  let seats: Seat[] = [];
  /** A window that can be dragged narrower while the page still moves. A phone is turned when it is at rest. */
  const desk = matchMedia("(hover: hover)").matches;
  const most = desk ? 0.1 : 0.25;
  let width = innerWidth;
  const tall = () => document.documentElement.scrollHeight;
  /** How far down the page was, and how long, when the reader's line was looked up. */
  let [down, long] = [0, 1];
  /** How far down it was when the seat was chosen. */
  let sat = 0;
  let [still, rest] = [0, 0];
  /** Whether the browser had lost the place this time. Then the last step is exact too. */
  let lost = false;

  const sit = () => {
    seats = [];
    [down, long] = [scrollY, tall()];
    sat = scrollY;
    // Between two pieces there is only the section, which is too tall to go by. The next piece is a little further down.
    for (let y = line(); y < innerHeight * 0.75; y += 30) {
      const hit = document.elementFromPoint(innerWidth / 2, y);
      // The labels move about in a scene, and its picture does while it stays, so the scene itself counts.
      const stage = hit?.closest("[data-stage3]");
      const el = stage ?? hit;
      if (!el || !main.contains(el) || el.getBoundingClientRect().height > innerHeight) continue;
      // A scene that stays on the screen says nothing about the place. What passes below it does.
      if (stage && getComputedStyle(stage).position === "sticky" && stage.getBoundingClientRect().top - stage.parentElement!.getBoundingClientRect().top > 1) continue;
      seats = [el, el.closest(LATE)].flatMap((el) => {
        if (!el) return [];
        const box = boxOf(el);
        return [{ el, part: (line() - box.top) / (box.height || 1) }];
      });
      return;
    }
  };
  /** The page has come to rest. When the window is another already and the page hasn't heard of it, what stands at the line now isn't what the reader saw. */
  const rested = () => innerWidth === width && sit();
  /** How far the seat has come away from the reader's line, where there is one. */
  const strayed = () => {
    const seat = seats.find((s) => s.el.getClientRects().length);
    if (!seat) return;
    const box = boxOf(seat.el);
    return box.top + box.height * seat.part - line();
  };
  const back = () => {
    const off = strayed();
    if (off === undefined || Math.abs(off) <= (lost ? 2 : innerHeight * most)) return;
    lost = true;
    scrollBy({ top: off, behavior: "instant" });
    // From now on this is as far down as a browser would leave the page.
    [down, long] = [scrollY, tall()];
  };
  /**
   * On a slow computer the page hears of a new width before it hears that the reader has scrolled, and then the seat is an
   * old one. A browser leaves the page as far down as it was, or at its end, or in proportion to its new length. Anywhere
   * else, and far from the seat, it was the reader who moved.
   */
  const moved = () => {
    const off = strayed();
    if (off === undefined || Math.abs(off) < innerHeight * 1.5) return false;
    return [down, Math.min(down, tall() - innerHeight), (down * tall()) / long].every((y) => Math.abs(scrollY - y) > innerHeight);
  };
  const settled = () => {
    if (main.querySelector(`:is(${LATE}):not(.laid)`)) return void (rest = window.setTimeout(settled, 100));
    // The reader may have jumped somewhere and the page not have heard of it yet. They stay there.
    if (!moved()) back();
    lost = false;
    rest = 0;
    sit();
  };

  addEventListener("resize", () => {
    // A phone's address bar changes only the height.
    if (innerWidth === width) return;
    width = innerWidth;
    clearTimeout(still);
    if (!rest && moved()) sit();
    else back();
    clearTimeout(rest);
    rest = window.setTimeout(settled, 300);
  });
  addEventListener(
    "scroll",
    () => {
      // While the window is changing, it is the browser that scrolls, not the reader. Safari does so before it says that
      // the width is another.
      if (rest || innerWidth !== width) {
        // Somewhere that no browser would go by itself the reader has jumped to, and that is their place from now on.
        if (innerWidth === width && moved()) sit();
        return;
      }
      const off = strayed();
      const went = scrollY - down;
      [down, long] = [scrollY, tall()];
      // Something grew above, and the browser made up for it: the page is further down, and the reader sees what they saw.
      if (off !== undefined && Math.abs(off) < 1) return void (sat += went);
      // On a desktop the place is known while the page moves too: up to a screen away, the old seat still tells it.
      if (!desk) seats = [];
      else if (Math.abs(down - sat) > (off === undefined ? 30 : innerHeight)) sit();
      else
        for (const seat of seats) {
          const box = boxOf(seat.el);
          if (box.height) seat.part = (line() - box.top) / box.height;
        }
      clearTimeout(still);
      still = window.setTimeout(rested, 150);
    },
    { passive: true },
  );
  // Whoever moves on in the meantime isn't called back.
  for (const kind of ["wheel", "touchmove", "keydown", "pointerdown"]) addEventListener(kind, () => rest && (seats = []), { passive: true });
  still = window.setTimeout(rested, 150);
}
