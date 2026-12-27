/** The panel of `dispatch replan`: a plant goes down in the middle of the morning, and the list of loads that change. */
import { figure, slide } from "../parts";
import { REACH, STEP } from "../scenarios/replan";

export default () =>
  figure({
    name: "replan",
    across: true,
    todo: "Move the breakdown through the morning",
    controls: `${slide("replan", "at", "The north plant stops at", 0, 110, 10)}${slide("replan", "long", "It is down for", 15, 90, 15)}`,
    note: `The morning is ours: two plants, six trucks, three pours, and drives of 12 to 30 minutes. A plant finishes the batch it is at. Each load may start at any of ${REACH / STEP + 1} times from either plant, and the deck may wait 45 minutes at most between one truck and the next. With your own plants, trucks and drives you get your own list.`,
  });
