/** Sliders, buttons and lists that belong to one panel, and the values behind them. */
export interface Controlled {
  state: Record<string, any>;
  show?: Record<string, ((value: any, state: any) => string) | undefined>;
}
/** Whether a control shown only for some values, as `view=cut|gears`, applies now. */
export const applies = (when: string, state: Record<string, any>) => {
  const [key, values] = when.split("=") as [string, string];
  return values.split("|").includes(String(state[key]));
};
/** Puts values into the state, makes every control say the same, and calls `changed` unless it only follows something. */
export type Put = (values: Record<string, unknown>, follow?: boolean) => void;

export function controls(root: HTMLElement, spec: Controlled, state: Record<string, any>, changed: () => void): Put {
  const readout = (name: string) => {
    const el = root.querySelector<HTMLOutputElement>(`output[data-for="${name}"]`);
    const text = spec.show?.[name]?.(state[name], state) ?? String(state[name]);
    if (el) el.textContent = text;
    return text;
  };
  const fits = () => {
    for (const el of root.querySelectorAll<HTMLElement>("[data-when]")) el.hidden = !applies(el.dataset.when!, state);
  };
  const put: Put = (values, follow) => {
    for (const [name, value] of Object.entries(values)) {
      state[name] = typeof spec.state[name] === "number" ? Number(value) : value;
      for (const el of root.querySelectorAll<HTMLElement>(`[data-key="${name}"]`)) {
        if (el instanceof HTMLInputElement) {
          el.value = String(state[name]);
          el.style.setProperty("--p", `${((state[name] - Number(el.min)) / (Number(el.max) - Number(el.min))) * 100}%`);
          el.setAttribute("aria-valuetext", readout(name));
        } else if (el instanceof HTMLSelectElement) {
          // What was picked elsewhere, as on a map, joins a list that doesn't have it.
          const own = String(state[name]);
          if (![...el.options].some((o) => o.value === own)) el.add(new Option(spec.show?.[name]?.(state[name], state) ?? own, own));
          el.value = own;
        } else el.setAttribute("aria-pressed", String(el.dataset.value === undefined ? !!state[name] : el.dataset.value === String(state[name])));
      }
    }
    // What some sliders say depends on another one too, as the last day does on the month.
    for (const el of root.querySelectorAll<HTMLInputElement>('input[type="range"][data-key]')) {
      const name = el.dataset.key!;
      if (!(name in values) && spec.show?.[name]?.length === 2) el.setAttribute("aria-valuetext", readout(name));
    }
    fits();
    if (!follow) changed();
  };
  root.addEventListener("input", (e) => {
    const el = e.target as HTMLInputElement;
    if (el.dataset.key && el.type === "range") put({ [el.dataset.key]: el.value });
  });
  root.addEventListener("change", (e) => {
    const el = e.target as HTMLSelectElement;
    // A choice may stand for a setting of other controls too.
    if (el.tagName === "SELECT" && el.dataset.key) put({ [el.dataset.key]: el.value, ...JSON.parse(el.selectedOptions[0]?.dataset.set ?? "{}") });
  });
  root.addEventListener("click", (e) => {
    const cell = (e.target as Element).closest<HTMLElement>("[data-set]");
    if (cell) return put(JSON.parse(cell.dataset.set!));
    const el = (e.target as Element).closest<HTMLElement>("button[data-key]");
    if (el && root.contains(el)) put({ [el.dataset.key!]: el.dataset.value ?? !state[el.dataset.key!] });
  });
  const say = root.querySelector<HTMLElement>(".desk .say");
  if (say) steady(say);
  return put;
}

/**
 * Keeps the room of the longest sentence that a panel has said. The controls stand below it, and one more line in an answer
 * would move a slider away from under the finger that holds it.
 */
function steady(say: HTMLElement) {
  let [width, most] = [0, 0];
  new ResizeObserver((changes) => {
    const { inlineSize, blockSize } = changes.at(-1)!.borderBoxSize[0]!;
    if (Math.abs(inlineSize - width) > 1) {
      // On a panel of another width all of it is different. That changes its height, so it waits until this measure is over.
      width = inlineSize;
      requestAnimationFrame(() => {
        say.style.minHeight = "";
        most = say.offsetHeight;
        say.style.minHeight = `${most}px`;
      });
    } else if (blockSize > most + 1) {
      most = blockSize;
      say.style.minHeight = `${most}px`;
    }
  }).observe(say);
}

/** Takes over what a reader set, or the browser put back after a reload, before the panel was listening. */
export function takeOver(root: HTMLElement, put: Put) {
  const set: Record<string, unknown> = {};
  // A choice may stand for a setting of other controls too, except for those that were moved as well.
  for (const el of root.querySelectorAll<HTMLSelectElement>("select[data-key]")) {
    const picked = el.selectedOptions[0];
    if (!picked?.defaultSelected) Object.assign(set, { [el.dataset.key!]: el.value }, JSON.parse(picked?.dataset.set ?? "{}"));
  }
  for (const el of root.querySelectorAll<HTMLInputElement>("input[data-key]")) if (el.value !== el.defaultValue) set[el.dataset.key!] = el.value;
  if (Object.keys(set).length) put(set);
}
