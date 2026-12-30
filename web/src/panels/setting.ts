/** The panel of `mix setting`: when the crew can expect the concrete to set, on the clock of the day. */
import { figure, pickOne, slide } from "../parts";
import { MORTARS } from "../scenarios/setting";

export default () =>
  figure({
    name: "setting",
    across: true,
    todo: "Set how cold the concrete is and when it was mixed",
    controls: `${pickOne("setting", "mix", "What’s in the mix", MORTARS.map((m): [string, string] => [m.id, m.name]))}${slide("setting", "temp", "The concrete’s own temperature", 41, 121, 1)}${slide("setting", "hour", "Mixed at", 5, 20, 1)}`,
    note: "The dots are four mortars from NRMCA’s report on concrete with much fly ash (2008), each tested by ASTM C403 at four temperatures. Go by the concrete’s temperature, which can be far from the air’s, and test your own mix once at the temperature you expect.",
    sources:
      "The rule is Arrhenius’s law with one number, found from 228 setting times of 55 mixes in eight documents: K. H. Obla and others (NRMCA), R. W. Weakley and K. P. Keith (Auburn University), N. J. Carino (National Bureau of Standards), A. K. Schindler and others and M. Juenger and others (University of Texas at Austin), O. Eren and others, and V. H. Dodson. Compared by this project, and not reviewed by them. The lighter bar runs from the earliest initial to the latest final set and held 206 of 214 laboratory tests. The rule of thumb, from NRMCA’s sheet on cold weather, says that 20 °F less doubles the time.",
  });
