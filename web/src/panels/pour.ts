import { choose, machineLab, slide, when } from "../parts";

export default () =>
  machineLab({
    name: "pour",
    todo: "Run the pump and the crane",
    controls: `${choose("view", "Look at", [["site", "The site"], ["deck", "The deck"], ["pump", "The pump"], ["crane", "The crane"]], "site")}${when("pour", "view=site|deck|pump", slide("pour", "strokes", "Pump strokes", 4, 31, 1))}${when("pour", "view=site|deck", slide("pour", "poured", "Move the hose", 1, 100, 1))}${when("pour", "view=deck|pump", slide("pour", "slump", "Slump", 3, 8, 0.5))}${when("pour", "view=crane", `${choose("hook", "Send the hook", [["up", "Up to the pour"], ["down", "Down to the yard"]], "up")}${choose("load", "On the hook", [["bucket", "Concrete"], ["rebar", "Rebar"]], "bucket")}`)}${when("pour", "view=site|crane", slide("pour", "wind", "Wind", 0, 45, 1))}`,
    note: "The boom’s bend and bounce, the crane’s swinging load and the trees in the wind: FrankenSim’s solid, modal and multibody solvers, live.",
    sources:
      "Line pressure: our pipe-flow model. Pump: Putzmeister 39Z-Meter with its .16H cell. Crane: Potain MDT 139.",
    alt: "A concrete pump’s boom and a tower crane over a building under construction on a city street.",
  });
