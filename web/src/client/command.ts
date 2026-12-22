/** A command as a shell would take it. */
const quote = (a: string) => (/^[\w./:,%=+-]+$/.test(a) ? a : `'${a.replaceAll("'", `'\\''`)}'`);
export const line = (args: string[]) => ["fconc", ...args].map(quote).join(" ");
const esc = (s: string) => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;");
/** The same line as markup that wraps between arguments, never inside a `--flag`. */
export const wrapped = (args: string[]) => ["fconc", ...args].map((a) => `<span>${esc(quote(a))}</span>`).join(" ");
