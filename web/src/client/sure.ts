/**
 * Asks again for a script that did not arrive. A phone can lose its connection for a moment, and in the first seconds of a
 * release a server may not have the new files yet.
 */
export const sure = <T>(get: () => Promise<T>, waits = [800, 2500, 6000]): Promise<T> =>
  get().catch((error) => {
    const [wait, ...rest] = waits;
    if (wait === undefined) throw error;
    return new Promise((r) => setTimeout(r, wait)).then(() => sure(get, rest));
  });
