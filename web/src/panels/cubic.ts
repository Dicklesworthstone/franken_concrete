import prices from "../../data/prices.json";
import { lab, pickOne, slide } from "../parts";

export default () =>
  lab({
    name: "cubic",
    todo: "Move the market",
    controls: `${pickOne("cubic", "where", "Cement at the price in", prices.map((p) => `${p[0]} · $${Number(p[1]).toFixed(0)}`))}${slide("cubic", "slag", "Slag", 60, 200, 5)}${slide("cubic", "ash", "Fly ash", 40, 200, 5)}${slide("cubic", "wet", "Sand pile", 0, 10, 0.5)}${slide("cubic", "wc", "Water to cement, at most", 38, 55, 1)}`,
    source: "Cement prices: USGS Minerals Yearbook 2023, table 11, dollars a tonne at the mill. The slag price starts at the top of the range USGS gives for 2025. The specification asks for at least 529 lb of cementitious material and allows 40% of it to be slag or ash. Kiln CO₂ uses the national average from the EPA and USGS tables.",
    alt: "A cubic yard of concrete taken apart into layers of stone, sand, cement, water and air, beside the same yard poured and cut open.",
  });
