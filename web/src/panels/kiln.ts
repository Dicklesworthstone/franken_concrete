import { FEET } from "../models/kiln-dims";
import { choose, machineLab, slide, toggle, when } from "../parts";

export default () =>
  machineLab({
    name: "kiln",
    todo: "Open up a cement kiln",
    controls: `${choose("view", "Look at", [["line", "Line"], ["fire", "Fire"], ["nodules", "Nodules"], ["drive", "Drive"], ["cooler", "Cooler"]], "line")}${when("kiln", "view=line|fire", slide("kiln", "at", "Read the heat", 0, FEET, 2))}${slide("kiln", "rpm", "Kiln speed", 0.4, 3.7, 0.1)}${when("kiln", "view=line|nodules|drive|cooler", slide("kiln", "fill", "Bed", 3, 12, 0.5))}${when("kiln", "view=line|fire|drive", toggle("scan", "Heat camera on the shell", false))}`,
    note: "Nodules: our own grain solver, live, drawn at 2 to 6 inches so that thousands are enough.",
    sources:
      "Kiln: 4.8 by 72 m, from its maker’s size table and the Holderbank cement seminar. Gas and bed heat: our kiln model, run on the published audit of Mugher Cement’s line 3 in Ethiopia, 4.4 by 66 m; the shell is as the plant measured it. Time in the kiln: Sullivan’s formula, US Bureau of Mines, 1927.",
    alt: "A cement kiln line at dusk: the preheater tower, the long sloping kiln cut open on its flame, and the clinker cooler.",
  });
