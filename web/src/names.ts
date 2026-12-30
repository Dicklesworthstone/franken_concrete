/** Names of places and plants as people write them. The federal files have them in capitals, cut short and now and then misspelt. */

/** The states by their two letters. */
const STATES = Object.fromEntries(
  "AK Alaska,AL Alabama,AR Arkansas,AZ Arizona,CA California,CO Colorado,CT Connecticut,DC Washington D.C.,DE Delaware,FL Florida,GA Georgia,HI Hawaii,IA Iowa,ID Idaho,IL Illinois,IN Indiana,KS Kansas,KY Kentucky,LA Louisiana,MA Massachusetts,MD Maryland,ME Maine,MI Michigan,MN Minnesota,MO Missouri,MS Mississippi,MT Montana,NC North Carolina,ND North Dakota,NE Nebraska,NH New Hampshire,NJ New Jersey,NM New Mexico,NV Nevada,NY New York,OH Ohio,OK Oklahoma,OR Oregon,PA Pennsylvania,PR Puerto Rico,RI Rhode Island,SC South Carolina,SD South Dakota,TN Tennessee,TX Texas,UT Utah,VA Virginia,VT Vermont,WA Washington,WI Wisconsin,WV West Virginia,WY Wyoming"
    .split(",")
    .map((s) => [s.slice(0, 2), s.slice(3)]),
) as Record<string, string>;
export const stateName = (code: string) => STATES[code] ?? code;

const WORDS: Record<string, string> = { Ap: "airport", Rgnl: "Regional", Muni: "Municipal", Intl: "International", Dwtn: "Downtown", Co: "County", Llc: "LLC", Lp: "LP", Usa: "USA", Us: "US", Gcc: "GCC", Afb: "AFB", And: "and", Of: "of" };
const capitals = (name: string) => name.toLowerCase().replace(/(^|[\s\-(/.,])([a-z])/g, (_, before, letter) => before + letter.toUpperCase());
/** A plant, an airport or a town. */
export const calm = (name: string) =>
  capitals(name)
    .replace(/\b[A-Z][a-z]+\b/g, (word) => WORDS[word] ?? word)
    .replace(/\bSt (?=[A-Z])/g, "St. ");

/** What the names of terminals and plants hold beside the words above, with their misspellings put right. */
const FIRMS: Record<string, string> = {
  ...WORDS,
  ...Object.fromEntries("Hm Gccm Crh Txi Tlc Rrr Lsi Usgai Gci Mwr Ix".split(" ").map((w) => [w, w.toUpperCase()])),
  ...{ Co: "Company", Term: "Terminal", Dist: "Distribution", Mpls: "Minneapolis", Sav: "Savannah", Ste: "Ste.", Ug: "Underground", Plt: "Plant", Qy: "Quarry", Mcinnis: "McInnis", Calportland: "CalPortland", Certainteed: "CertainTeed", By: "by", At: "at", Or: "or", Lasalle: "LaSalle", Lacrosse: "La Crosse" },
  ...{ Tuscon: "Tucson", Heidelbrg: "Heidelberg", Bismark: "Bismarck", Clarksvile: "Clarksville", Unichem: "Unicem", Calvacade: "Cavalcade", Americas: "America" },
};
/**
 * A plant or terminal with its state: LAFARGE NORTH AMERICA, INC. - BISMARK TERMINAL is Lafarge North America, Bismarck
 * Terminal, ND. The legal form of a company is left out, and so is what stands behind "doing business as".
 */
export function site(name: string, state: string): string {
  const own = `${state[0]}${state[1]!.toLowerCase()} `;
  const parts = capitals(name.replace(/\s+/g, " "))
    .replace(/^.*\bD\/?b\/?a\b\s*/i, "")
    .replace(/^\d+ - /, "")
    .replace(/^S D Unified Port Dist 10th Ave Mar Term Ber/, "San Diego Unified Port District, 10th Avenue Marine Terminal, Berths")
    .replace(/\b(Co|Term|Dist)\./g, "$1")
    // INC-ST LOUIS: after the legal form a hyphen starts the next part.
    .replace(/\b(Inc|Llc|Corp|Lp|Ltd)\b\.?-/g, "$1 - ")
    .replace(/,?\s*\b(Inc|Llc|Corp|Lp|Ltd)\b\.?/g, "")
    .replace(/,?\s*\((Us|U\.\s?S\.)\)/g, "")
    .replace(/\*/g, "")
    // A place in brackets stays, a remark doesn't.
    .replace(/[\s,-]*\(([^)]*)\)/g, (_, said) => (said.length < 25 && /[a-z]/.test(said) ? `, ${said}` : ""))
    .replace(/\.{2,}/g, ".")
    .replace(/\b[A-Z][a-z]+\b/g, (word) => FIRMS[word] ?? word)
    .replace(/\bSt (?=[A-Z])/g, "St. ")
    .replace(/Ste\.\.?/g, "Ste.")
    .replace(/\b(\w+)-\1\b/g, "$1")
    .split(/\s*,\s*|\s+-\s*|\s*-\s+/)
    .map((part) => (part.startsWith(own) ? part.slice(3) : part).replace(/\s+/g, " ").replace(/(?<!St|Ste|No)\.$/, "").trim())
    // Chicago, Il: the state goes last, once.
    .filter((part, i, all) => part && !all[i + 1]?.startsWith(part) && part.toUpperCase() !== state)
    .map((part) => (part.length === 2 && STATES[part.toUpperCase()] ? part.toUpperCase() : part));
  const last = parts.length - 1;
  if (parts[last]!.toUpperCase().endsWith(` ${state}`)) parts[last] = parts[last]!.slice(0, -3);
  return [...parts, state].join(", ");
}
/** A port of entry: HOUSTON, TX is the Port of Houston, TX. */
export const port = (name: string, state: string) => `Port of ${name.split(",")[0]}, ${state}`;

const PORT = /^port of (.+), [A-Z]{2}$/;
/** An origin's name in words: `Texas, northern` is northern Texas, and three states get their "and". */
export const originName = (name: string) => {
  const port = PORT.exec(name)?.[1];
  if (port) return `Port of ${port}`;
  const half = /^Texas, (.+)$/.exec(name)?.[1];
  if (half) return `${half[0]!.toUpperCase()}${half.slice(1)} Texas`;
  return / and /.test(name) ? name : name.replace(/, ([^,]+)$/, " and $1");
};
