/**
 * Asks again for a file that did not arrive. A phone can lose its connection for a moment, and in the first seconds of a
 * release a server may not have the new files yet.
 */
export const sure = <T>(get: () => Promise<T>, waits = [800, 2500, 6000]): Promise<T> =>
  get().catch((error) => {
    const [wait, ...rest] = waits;
    if (wait === undefined) throw error;
    return new Promise((r) => setTimeout(r, wait)).then(() => sure(get, rest));
  });

/** Fetches a file and reads it. One that breaks off half way is asked for again too. */
export const bring = <T>(url: string, read: (r: Response) => Promise<T>, how?: RequestInit): Promise<T> =>
  sure(async () => {
    const r = await fetch(url, how);
    if (!r.ok) throw Error(`${url}: ${r.status}`);
    return read(r);
  });

const here = new Map<string, Promise<unknown>>();
/**
 * Brings scripts into the browser's cache before anything imports them. They come in one go, where each would otherwise
 * ask for the next only once it is there itself. Safari, moreover, never asks a second time for a part that another script
 * imports, so one that got lost would stay away for as long as the page is open.
 */
export const cached = (scripts: readonly string[]): Promise<unknown> =>
  Promise.all(
    scripts.map((path) => {
      if (!here.has(path)) here.set(path, bring(path, async (r) => void (await r.arrayBuffer())).catch(() => void here.delete(path)));
      return here.get(path);
    }),
  );

/** Starts a worker once its scripts are here, since one whose script gets lost says nothing but that it failed. */
export const hired = (script: string, name: string, parts: readonly string[] = []) => cached([script, ...parts]).then(() => new Worker(script, { type: "module", name }));
