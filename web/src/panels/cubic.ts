import prices from "../../data/prices.json";
import { choose, lab, pickOne, slide } from "../parts";

export default () =>
  lab({
    name: "cubic",
    todo: "Move the market",
    controls: `${choose("view", "Look at", [["all", "All"], ["cube", "Cube"], ["powder", "Powders"], ["water", "Water"]], "all")}${pickOne("cubic", "where", "Cement at the price in", prices.map((p) => `${p[0]} · $${Number(p[1]).toFixed(0)}`))}${slide("cubic", "slag", "Slag", 60, 200, 5)}${slide("cubic", "ash", "Fly ash", 40, 200, 5)}${slide("cubic", "wet", "Sand pile", 0, 10, 0.5)}${slide("cubic", "wc", "Water to cement, at most", 38, 55, 1)}`,
    note: "The specification asks for at least 529 lb of cementitious material and allows 40% of it to be slag or ash.",
    sources:
      "Cement prices: USGS Minerals Yearbook 2023, table 11, dollars a tonne at the mill. The slag price starts at the top of the range USGS gives for 2025. Kiln CO₂ uses the national average from the EPA and USGS tables. Heaps, vessels and cube have their true sizes, and the scale on a vessel counts gallons. The view through the water and the bright line behind it are traced ray by ray, by the laws of refraction.",
    alt: "A sawn cube of concrete, one yard on a side, in a batch plant’s yard at evening, with heaps of the stone, sand, cement and fly ash that are in it and its water in clear vessels.",
  });
