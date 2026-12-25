import { choose, lab, slide } from "../parts";

export default () =>
  lab({
    name: "bridge",
    todo: "Lift the booster, move the load, and see which axles take it",
    controls: `${choose("look", "Look at", [["truck", "The truck"], ["booster", "The booster"]], "truck")}${slide("bridge", "yards", "Concrete aboard", 3, 11, 0.25)}${slide("bridge", "booster", "Load on the booster", 1500, 13_000, 500)}${slide("bridge", "pusher", "Load on the pusher", 1500, 19_500, 500)}`,
    note: "Every axle and every group of neighbors has a limit of its own: 16 checks for five axles. The engine makes them all in one call, with the error of the scales on every reading. It also compares the taped spans, and turns down a set that can’t all be true.",
    sources:
      "Limits: 23 U.S.C. 127, and the table in the Federal Highway Administration’s Bridge Formula Weights, which rounds an exact half down. States can set others for their own roads. Scales: Haenni WL 101, good to 25 kg up to 2,500 kg and to 50 kg above. Booster: 13,000 lb, 427 inches behind the steer axle, as Construction Equipment describes such trucks, on the arms of US patents 6,938,716 and 7,175,189. The truck is no maker’s: its weights, its balance and the place of its body are worked out here. So is the way it settles on its springs, with published spring rates.",
    alt: "A white and yellow concrete mixer on five axles in a lay-by beside a country road. Its booster axle is swung down on two yellow arms behind the drum, a flat scale lies under every wheel, and two weight inspectors in lime vests stand by.",
  });
