/** The panel of `mix wait`: days until cold or warm concrete has the strength that is needed. */
import { figure, pickOne, slide } from "../parts";
import { MIXES } from "../scenarios/wait";

export default () =>
  figure({
    name: "wait",
    todo: "Set how cold the concrete is, then drag the strength you need",
    controls: `${pickOne("wait", "mix", "What’s in the mix", MIXES.map((m): [string, string] => [m.id, m.name]))}${slide("wait", "temp", "The concrete’s own temperature", 41, 106, 1)}${slide("wait", "need", "Strength you need", 2000, 4500, 100)}`,
    note: "It’s for planning when to test. Go by the concrete’s temperature at its coldest edge, which can be far from the air’s.",
    sources: "Six concretes from Samuel Wade’s thesis at Auburn University (2005), broken at six ages after a cool, a normal and a hot cure. The engine counts each day by its degrees above 32 °F, the way Nurse and Saul did, and reads the strength off the laboratory’s own tests.",
  });
