/** The scripts that each scene and each figure on this page needs. The build knows them all, and wrote them into the page. */
const written = typeof document === "undefined" ? null : document.getElementById("parts");
const { files, of }: { files: string[]; of: Record<string, number[]> } = written ? JSON.parse(written.textContent!) : { files: [], of: {} };

/** Those of `scene kiln`, of `figure margin`, or of the `drawer`, the worker that draws. */
export const parts = (what: string) => (of[what] ?? []).map((i) => `/a/${files[i]}.js`);
