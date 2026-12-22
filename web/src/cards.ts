/** What each page's share card says. The art studio draws them; the pages carry the alt text. */
import { engine, refusals, verbs } from "./data";

export interface Card {
  /** The chapter whose color it wears. */
  chapter: string;
  kick: string;
  /** Lines of the headline. `*…*` is in color. */
  head: string[];
  facts: string[];
  /** The figure behind the headline: a numeral, or nothing. */
  cast: string;
  alt: string;
}

export const CARDS: Record<"home" | "dispatch" | "load" | "strength" | "kiln" | "market" | "proof" | "terminal", Card> = {
  home: {
    chapter: "dispatch",
    kick: "Open source · Rust · runs in your browser",
    head: ["Run the pour", "before the", "*truck leaves.*"],
    facts: ["96 mornings in seconds", "204 real bridges in one call", "The cheapest mix, proven"],
    cast: "",
    alt: "A model building site before sunrise, with a yellow pump boom over a concrete frame and mixer trucks under the work lamps, and the words: Run the pour before the truck leaves.",
  },
  dispatch: {
    chapter: "dispatch",
    kick: "Dispatch",
    head: ["It played 96", "mornings *to", "save this one.*"],
    facts: ["As booked: −$2,220", "Best plan: −$24", "All 45 yards placed"],
    cast: "",
    alt: "A wall of 96 colored tiles, each one a whole morning with the money it lost. One glows green at $24. The words: It played 96 mornings to save this one.",
  },
  load: {
    chapter: "load",
    kick: "The load",
    head: ["One truck.", "204 bridges.", "*51 say no.*"],
    facts: ["Real Pittsburgh", "Federal bridge ratings", "One call"],
    cast: "",
    alt: "Pittsburgh at night in 3D, with the bridges rated below a loaded mixer truck glowing red, and the words: One truck. 204 bridges. 51 say no.",
  },
  strength: {
    chapter: "strength",
    kick: "Strength",
    head: ["The cheapest", "mix, with", "*the proof.*"],
    facts: ["$54.76 of materials", "Real cement price", "Gap to the minimum: 0"],
    cast: "",
    alt: "A cubic yard of concrete taken apart into layers of stone, sand, cement, fly ash, water and air, beside the same yard poured, with the words: The cheapest mix, with the proof.",
  },
  kiln: {
    chapter: "kiln",
    kick: "The kiln",
    head: ["The cheapest rock", "that *still makes", "clinker.*"],
    facts: ["Cheapest blend, proven", "Every kg of CO₂ counted"],
    cast: "4",
    alt: "A rotary cement kiln glowing orange from inside, with the words: The cheapest rock that still makes clinker.",
  },
  market: {
    chapter: "market",
    kick: "The market",
    head: ["Two public", "tables *bound", "90 plants.*"],
    facts: ["USGS + EPA, 2023", "Exact ranges", "Florida’s records clash"],
    cast: "",
    alt: "A 3D map of the United States with 90 cement plants as glowing columns and Florida in red, with the words: Two public tables bound 90 plants.",
  },
  proof: {
    chapter: "proof",
    kick: "Proof",
    head: ["Check the answer", "*without trusting", "the solver.*"],
    facts: [`${refusals.length} refusals`, "Exact fractions", "Separate checker"],
    cast: "6",
    alt: "A wall of small concrete tiles lit green, one of them glowing red and pushed out of line, with the words: Check the answer without trusting the solver.",
  },
  terminal: {
    chapter: "dispatch",
    kick: "Terminal",
    head: ["Ask it", "something", "*real.*"],
    facts: [`${verbs.length} commands`, "Real records loaded", `${(engine.gzip / 1e6).toFixed(1)} MB engine`],
    cast: "",
    alt: "A terminal window showing the cheapest cubic yard at Missouri prices, with the words: Ask it something real.",
  },
};
