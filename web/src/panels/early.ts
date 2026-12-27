/** The panel of `quality early`: what a break after a few days says about day 28. */
import { choose, figure, slide } from "../parts";

export default () =>
  figure({
    name: "early",
    todo: "Enter your early break",
    controls: `${choose("age", "Broken after", [["3", "3 days"], ["7", "7 days"], ["14", "14 days"]], "7")}${slide("early", "psi", "It broke at", 2400, 6000, 100)}${slide("early", "month", "Made in", 1, 12, 1)}${choose("fc", "Specified at 28 days", [["3000", "3,000"], ["4000", "4,000"], ["5000", "5,000"]], "4000")}`,
    note: "Concrete made in January gains about half as much again after an early break as concrete made in July. Give `--pairs` your own earlier samples and they count beside the lists. Acceptance stays with the 28-day test.",
    sources:
      "Learned from 3,202 early breaks of 2,486 samples on Tennessee’s public roads and bridges, 2018 to 2024, each with the 28-day test of the same sample: Tennessee Department of Transportation, Division of Materials and Tests, weekly cylinder break results, as kept by the Internet Archive; the state endorses nothing here. On contracts it had not seen, the rule was off by 493 psi from day 7, and ACI 209’s printed curve by 894. The gain is the newest year’s. Concrete with much slag or fly ash can gain more.",
  });
