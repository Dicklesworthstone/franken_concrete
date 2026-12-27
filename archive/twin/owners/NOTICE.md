# Where these files come from

`tools/twin/owners_table.py` reads the files in this folder and writes `archive/twin/owners.json`.

- `history.psv` holds 556 lines of the Mine Safety and Health Administration's *Controller/Operator History*, the ones
  about cement plants. The file is a work of the United States government and in the public domain.
  <https://arlweb.msha.gov/OpenGovernmentData/DataSets/ControllerOperatorHistory.zip>, fetched on 26 December 2026
  (SHA-256 `7791703076b864a9b472a5bbb8def4bfb43e6babbb4ce210bbcce51da759166e`). Ten of its thirteen columns are kept.
  The number before each line is its line number in the original.
- Where the controller of a plant was a person, `history.psv` says `(a person)`. The original has the name. It is left
  out here because this project is about companies. That is also why the original itself is not in this repository.
- `deals.csv` lists the changes of owner that the U.S. Geological Survey tells of in the cement chapters of its
  *Minerals Yearbook* (1994 to 2019) and *Mineral Commodity Summaries* (2020 to 2026), which are in the public domain
  too: sales in which control of a plant or of a company with plants passed (`part` is `whole`), and sales of a
  partner's share in a plant (`share`). Left out are parents that bought the rest of their own subsidiary, moves
  within a company, Cemex's sale of its last direct interest in GCC (2017) and the joint venture of Votorantim's
  company with a Canadian one (2021), because the controller stays the same; Port Manatee (2014) and Thomaston (2025),
  which had closed before they were sold; Keystone (2019) and the purchase of Tehachapi that was agreed in 2022, which
  were given up; and the grinding plant Badger in Milwaukee, which has no number at MSHA. `words` are the Survey's
  own, on page `page` of the PDF; what they and the sentences around them say of the time was turned into the days in
  `from` and `to`. Where they tell only of an agreement, `to` is from `done_words`, the first passage that has the
  sale as done, and empty if there is none. Where the Survey names the plants, these are they. Where it names only the
  company that was sold (Medusa, Riverside, Blue Circle, Lone Star, Dyckerhoff, Lafarge in 2015, Italcementi, Ash
  Grove, Heidelberg's plants in California in 2021, Argos in 2024, Summit, Holcim in 2025), they are the plants that
  MSHA had under that company before. So for these the days are the Survey's and the plants are not.
- From "early" in a month the first ten days were made, from "mid" the 11th to the 20th, and from "late" or "the end"
  the days from the 21st. "Early in the year" is January to April, "towards yearend" September to December. Where the
  Survey names only the year, the window is the year.
- `documents.csv` has the address and the SHA-256 of each document that is cited.
