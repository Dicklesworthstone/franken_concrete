/**
 * Brings the reader back to where they were after a reload or the back button. Browsers go by the distance from the top,
 * and the sections do not have their real height yet when they do (see `.laid` in the styles).
 */
import { LATE, layOut } from "./later";

const KEY = `place:${location.pathname}`;
/** A script among them has no box: its top is always 0, and as the last one it would be taken for where the reader is. */
const sections = () => [...document.querySelectorAll<HTMLElement>("main > :not(script), .sec")];

const keep = () => {
  const list = sections();
  // The last one that starts above the middle of the screen: the innermost where one holds another.
  const i = list.findLastIndex((el) => el.getBoundingClientRect().top <= innerHeight / 2);
  try {
    if (i < 0) sessionStorage.removeItem(KEY);
    else sessionStorage.setItem(KEY, `${i} ${Math.round(list[i]!.getBoundingClientRect().top)}`);
  } catch {
    // Without storage the browser's own way has to do.
  }
};
// When one page fades into the next, Chrome has already laid the old one out differently by the time it is hidden, a few
// hundred pixels shorter. Its swap comes before that. Browsers without one, and tabs that are closed, only hide the page.
let swapped = false;
addEventListener("pageswap", () => {
  keep();
  swapped = true;
});
addEventListener("pagehide", () => {
  if (!swapped) keep();
  swapped = false;
});

/** Goes back to that place, if this visit is a return to one. Says whether it was. */
export function comeBack(): boolean {
  const how = (performance.getEntriesByType("navigation")[0] as PerformanceNavigationTiming | undefined)?.type;
  if (how !== "reload" && how !== "back_forward") return false;
  let kept: string | null = null;
  try {
    kept = sessionStorage.getItem(KEY);
  } catch {
    return false;
  }
  const [i, top] = (kept ?? "").split(" ").map(Number);
  const el = sections()[i ?? -1];
  if (!kept || !el || !Number.isFinite(top)) return false;
  history.scrollRestoration = "manual";
  for (const s of document.querySelectorAll(LATE)) layOut(s);
  scrollBy({ top: el.getBoundingClientRect().top - top!, behavior: "instant" });
  return true;
}
