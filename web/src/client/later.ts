/**
 * Sections far down the page get their real height, and their lists and text fields, only after the top is painted
 * (see `.laid` in the styles and `later` in parts.ts).
 */
const HELD = "template[data-field]";
/** What waits its turn: the same as in the styles. The first band is on or near the first screen. */
export const LATE = ".sec, section.band:not(#why)";

/** Puts the lists and text fields in there where they belong. */
export function fields(root: ParentNode) {
  for (const t of root.querySelectorAll<HTMLTemplateElement>(HELD)) t.replaceWith(t.content);
}
/** One field, whether it is in its place yet or not. What listens to it goes along when it moves. */
export function field<T extends Element>(selector: string): T | null {
  for (const t of document.querySelectorAll<HTMLTemplateElement>(HELD)) {
    const found = t.content.querySelector<T>(selector);
    if (found) return found;
  }
  return document.querySelector<T>(selector);
}
/** Gives a section its real height. */
export function layOut(section: Element) {
  fields(section);
  section.classList.add("laid");
}
