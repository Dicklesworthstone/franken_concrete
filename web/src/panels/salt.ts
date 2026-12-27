/** The panel of `mix salt`: which of two mixes keeps the sea's salt from the steel for longer. */
import { AGES, LB, LEVELS, OTHERS } from "../figures/salt";
import { choose, figure, pickOne, slide } from "../parts";

export default () =>
  figure({
    name: "salt",
    across: true,
    todo: "Pick a rival for your mix, then let the years go by",
    controls: `${choose("years", "Years in the sea", AGES.map((v): [string, string] => [v, v === "2" ? "2 years" : v]), "10")}${pickOne("salt", "other", "Up against", Object.entries(OTHERS).map(([k, o]): [string, string] => [k, o.name]))}${slide("salt", "water", "Water in your mix", 38, 50, 1)}${slide("salt", "cover", "Concrete over the steel", 1, 2, 0.25)}${pickOne("salt", "level", "Chloride that counts", LEVELS.map((v): [string, string] => [v, `${v}% of the binder’s weight`]))}`,
    note: `Both mixes have ${LB} lb of cement, ash, slag and silica fume in a yard. The range is part of the answer. It holds for the sound concrete between cracks, under water, in the tide or in the splash; a crack lets salt in much sooner.`,
    sources:
      "The rule was fitted to 40 concretes that stood in the sea: 19 at Träslövsläge in Sweden for up to 20 years (Boubitsas, Tang and Utgenannt, SBUF 12684, 2014), 13 from twelve Florida bridges (Sagüés, Kranc and others, FDOT BA502, 2001) and 8 at Zhanjiang in China (Fan and others, Materials 15, 8517, 2022). Judged on a coast it had not seen, it named the better of two mixes in 75 of 77 pairs in Sweden and 40 of 51 in Florida. Compared by this project, and not reviewed by the authors.",
  });
