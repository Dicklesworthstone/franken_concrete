import { like, nameOf } from "../figures/heat";
import { choose, lab, slide, startFrom, toggle } from "../parts";
import { MEASURED } from "../scenarios/heat";

const month = (iso: string) => new Date(`${iso}T00:00:00Z`).toLocaleString("en-US", { month: "short", day: "numeric", year: "numeric", timeZone: "UTC" });

export default () =>
  lab({
    name: "heat",
    todo: "Start from a measured footing, then change what it was made of",
    controls: `${choose("look", "Look at", [["cut", "Inside"], ["site", "The site"]], "cut")}${startFrom("heat", "from", "Measured footing", MEASURED.map((m) => [m.id, `${nameOf(m)}, ${month(m.on)}`, like(m)]))}${slide("heat", "thick", "Thickness", 3.25, 10, 0.25)}${slide("heat", "share", "Cement swapped for slag and ash", 0, 50, 1)}${slide("heat", "placed", "Concrete as placed", 45, 87, 1)}${slide("heat", "air", "Air", 10, 84, 1)}${toggle("blanket", "Insulating blankets", true)}${slide("heat", "hour", "Hours since the pour", 0, 120, 1)}${toggle("play", "Run the clock", true)}`,
    note: "The engine solves the heat equation over the cross-section, with the published hardening equations for this binder. Three numbers in it were fitted to 60 bridge pours with thermometers inside, and on pours it was not fitted to it is off by 7.0 °F (rms).",
    sources:
      "The footings carry I-80 and US 34 over the Missouri. Peaks and readings are from Iowa State University’s mass concrete study (2014), the air from NOAA’s station at Omaha as a mean over the days after the pour. Forms, blankets and some placing temperatures are the report’s assumption. The other measured pours are from the University of Texas at Austin, Auburn University and North Carolina State University. The hardening equations are those of Riding and others (2012). The thermometers sat in the middle, so the middle is what was tested, and the colors toward the edges show what the engine works out there. The footing’s thickness and width are true. Its length, the bars, the pit and everyone in it are ours, and the leaves follow the temperature of the air. Peak temperatures from reports of these universities; computed from their data by this project, and not reviewed by them.",
    alt: "A bridge footing in its pit beside the Missouri, cut across to show the heat inside: pale yellow in the middle, orange around it and violet toward the forms. Steel bars stand out of the cut, blankets cover the top, and finished piers lead to the river.",
  });
