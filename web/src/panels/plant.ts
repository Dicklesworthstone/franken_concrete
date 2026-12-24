import { choose, machineLab, slide, when } from "../parts";

export default () =>
  machineLab({
    name: "plant",
    todo: "Load a truck",
    controls: `${choose("view", "Look at", [["yard", "The yard"], ["scales", "The scales"], ["truck", "The truck"]], "yard")}${slide("plant", "yards", "On the ticket", 3, 11, 0.5)}${when("plant", "view=yard|scales", slide("plant", "moisture", "Water in the sand", 2, 8, 0.5))}<button type="button" class="call" data-key="next">Load the next truck</button>`,
    note: "Concrete in the drum: FrankenSim’s lattice solver, live.",
    sources:
      "Mix: our engine’s cheapest yard at Missouri prices, 4,500 psi. Scales, belts and screws run on published rates: CON-E-CO LO-PRO 12, CEMA for the belts, KWS for 9 in screws. Order of loading: TxDOT.",
    alt: "A ready-mix batch plant loading a mixer truck, with its stockpiles and a wheel loader behind it.",
  });
