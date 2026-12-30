/** The panel of `reg status`: which federal rules apply, by what was known on a day. */
import { ENDS, MONTHS, dayOf } from "../figures/binds";
import { choose, figure, slide, toggle, when } from "../parts";

const later = Array.from({ length: MONTHS }, (_, i) => i).filter((i) => dayOf(i) >= ENDS.known);

export default () =>
  figure({
    name: "binds",
    across: true,
    todo: "Drag the day back, and see what was expected then",
    controls: `${choose("who", "You run", [["cement", "A cement plant"], ["concrete", "A concrete business"]], "concrete")}${slide("binds", "known", "By what was known on", 0, MONTHS - 1, 1)}${when("binds", "who=cement", when("binds", `known=${later.join("|")}`, toggle("ended", "If EPA ends its gas reports in June 2027", false)))}`,
    note: "Twelve federal rules, laws and standards, each followed to its documents. Press one for the words behind it. A proposal binds nobody until it is final. State law, permits and contracts can ask for more, and this is no legal advice.",
    sources: "Federal Register, Code of Federal Regulations and Public Laws, U.S. Government Publishing Office; Internal Revenue Bulletin; Unified Agenda, Office of Information and Regulatory Affairs.",
  });
