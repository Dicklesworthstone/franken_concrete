# Seeded ready-mix dispatch days

A toy closed loop (plan §44.9 and §44.10): a seed makes a day, a dispatcher plays it, the event log becomes dollars, and
two dispatchers are compared on the same days.

## Inputs

- `day::Day::new(seed)` makes one `Micro-Drum-01` day: 3 plants with one loading bay each, 35 trucks, 10 to 17 orders.
  A caller can also fill in a `Day` by hand.
- `day::Day::on(ground, seed)` makes a day on real ground (plan §44.28, BD-115), with as many trucks and orders for each
  plant as `Day::new` has. `ground::Ground::read` takes the plants, homes and roads from a table such as
  `archive/twin/ground.json`, and gives none for a table with a gap. Each home built
  there since 2020 is as likely to be the order, and the site is the middle of its block group.
- `day::Day::tested` gives a day sites that test every load's slump (plan §44.29, BD-116). A site then pours only what
  is within an inch of the ordered 4 in. It gives a load that is too stiff water once, and refuses what is still off.
- `day::Day::with_late_sites` gives a day sites that may be ready only some time after the ordered one (plan §44.10).
  Trucks wait until then, and the crew's waiting counts from then. `day::Day::ready` says when. A dispatcher sees it
  when it happens, in `play::Site::ready`.
- `day::Day::with_thinking` gives a day on which thinking takes time (plan §28.6, BD-031). `play::Game::answer` takes
  the seconds that an answer cost. The world goes on for so long, and then the actions are carried out. `think::Pace`
  tells the seconds from the tokens, `think::tokens` counts them in a text, and `think::step` is the text that a
  built-in dispatcher is charged for. `policy::Slow` lets one think longer. `policy::allowing` gives a planner
  that knows how long its answers take: it plans from the second in which this one takes effect, and sends what the next
  one would send late. `play::Game::act` costs nothing, as before.
- `think::read` reads a line of a program outside. A step may carry its `thoughts`, which count. It refuses a step
  that names its own latency, time or tokens. `think::replay` plays the lines of one day again.
- `day::Day::busy` makes a day with some percent of the usual orders, and `day::Day::staffed` gives a day another number
  of trucks (plan §44.43, BD-130). `fleet::row` plays one day of `archive/twin/fleet/days.csv`: what it earns before
  drivers and trucks are paid, how long the drivers are paid, and what was poured.
- `day::Day::own` holds what a supplied day says itself (plan §44.53, BD-140): its mean times for loading, the yard and
  washing, and for each order how fast its crew pours and within how many seconds of loading its discharge must begin.
  Its plants carry the way to every site. `Day::serves` tells whether a plant's average way leaves `SPARE`, 6 minutes,
  of an order's limit; `rolling` and `punctual` never load for an order at another plant. They look three hours ahead,
  or an hour beyond the longest way (`Day::reach`), and `punctual` expects a stop that has lasted two hours to last as
  long again. Without `own` nothing changes. `fconc gym day` makes such a day from a file.
- A `policy::Dispatcher` is asked for actions whenever it could do something, and at least every 5 minutes. It gets a
  `play::Seen`, which has no way to reach an order that has not come in, a later cancellation, a later plant stop, or
  how long a phase will take.
- `policy::BUILT_IN` lists three dispatchers by name. `nearest` uses the plant nearest the site. `rolling` plans the
  loads of the next 3 hours on expected times and starts what must start now. `punctual` does so too, but plans first
  what must start first, expects what is overdue to take longer still, and charges for the chance of being late.
- Its actions are `Load {truck, order}`, for an idle truck at the plant where it stands, and `Return {truck, plant}`,
  for a truck that is ready to leave a site.

| What a day is made of | Value | Source |
|---|---|---|
| Mean minutes: loading 6, yard 11, drive out 25, pour 16, wash 8, drive back 29 | US | MIT CSHub, 36,000 deliveries (2023) |
| Drives | 1.3 × the straight distance, or on real ground the shortest way by street, at the speeds that cover 14 miles in 25 and 29 minutes | NRMCA (2023) for the 28-mile round trip; 1.3 assumed; streets from Census's TIGER/Line file for 2025 |
| Spread, uniform, ± | loading 54%, yard 36%, drives 30%, pour 42%, wash 67% | drives and pour: 15 Hong Kong pours; loading and wash: Colombia; yard: assumed |
| Load | 8.5 yd³; with `Sizes::Us`, trucks hold 10 yd³ and pour each yard as fast | NRMCA (2023) average; 10 assumed |
| Order volume | 11.5 to 200 yd³, median 59.5 | the quantiles of one Saudi plant's fit |
| Order volume with `Sizes::Us` | 1 to 200 yd³, mean 29, and 26 to 45 orders a day instead of 10 to 17 | an assumed exponential that gives the average US load, with the toy's volume a day (plan §44.10) |
| Share of orders called in on the day 20%, stops 10% per plant and day | | assumed |
| Cancelled orders | 10% | the same Saudi plant |
| How late a site is ready, on a day with late sites | 10 minutes on average, exponential, an hour at most | the mean from 176 Hong Kong pours under 20 m³, on 37% of which trucks waited more than 10 minutes; the shape is assumed |
| What an answer costs, on a day on which thinking takes time | 30 s and 0.05 s for each token, one token for every 4 bytes of text; half and twice of it | assumed (OPEN-GYM-3); no model was timed |
| Refusal of a load | 90 minutes from the start of loading | a purchaser's term, assumed; ASTM C94 no longer sets it |

- `load::loads(day, log, setting)` takes a day, its log and a `load::Setting`: drum speed, retarder, the air at the 24
  full hours of the day, and the concrete's temperature.
- `compare::each`, `mill_bill::work_out`, `mill_hours::year`, `kiln_year::Plant::years` and `kiln_stock::Today::courses`
  take the control of their calculation, `fconc_core::kernel::KernelCtl`. A step is one day with one dispatcher, one
  hour of a mill, or one play of a kiln. If they are stopped they give `Stopped` and nothing else.
- `weather::Year::parse` takes a station's hourly file from `archive/twin/weather/`.
- `haul::costs` takes the sites of each origin and the places as points in whole metres. `haul::least_haul` takes
  those costs with the tons of each origin and place.

The sources are in `planning/research/R8_ready_mix_operations_sources.md`. No US source gives a spread or an order-size
distribution. The region's size is set by the drives: on days 1 to 60 a load from the nearest plant drives 24.6 minutes
out and 28.4 back, against 25 and 29 in the US. Its whole trip takes 109 minutes against the US 114, because it waits 11
minutes to pour and the US mean is 19.

Days with late sites and US-sized orders, set against the 118 pours of more than 20 m³ that were measured in Hong Kong
(R8, section 10). Nothing here was fitted to these pours. `day.py us late match 1 60` prints it:

| | Measured | `nearest` | `rolling` | `punctual` |
|---|---|---|---|---|
| Share of a pour in which the crew has no concrete | 13% | 16% | 19% | 13% |
| Pours where that is under 10% | 57% | 52% | 43% | 51% |
| Time trucks wait and unload, against the pour's length | 127% | 135% | 116% | 130% |
| Pours where that is under 150% | 80% | 67% | 81% | 72% |
| Pours where trucks wait more than 10 minutes on average | 52% | 40% | 23% | 30% |

## Outputs

- `play::Game::log`: every event, with its second, truck, order, load, plant and volume.
- `score::score`: cents by line, from the log alone. The rates are constants in `src/score.rs`: price, materials and
  truck hour are the owner's illustrative base case, and the other five are assumptions.
- `load::loads`: for each load, its batch ticket and its concrete at every event and every 5 minutes, from the end of
  loading to the pour: age, drum turns, slump, temperature and yield stress.
- `weather::Year::day`: the 24 hours of a day by a station's standard time. `weather::Hour::evaporation`: how fast fresh
  concrete dries in one of them.
- `haul::least_haul`: who ships how much where, for the fewest ton-metres, and what one more ton at each origin saves.
  `haul::Plan::proven` checks a plan against the floor that these values give (BD-113). It is `None` when the two
  sides do not add up to the same tons.
- `own::outcomes`: from the log, for each order how late its first pour was, how long its crew waited, the longest pause
  in the pour, the loads refused, what was never poured and when it ended. A crew that does not get all of its concrete
  waits until the plants close. `own::trucks_out`: how long the trucks were
  out in all, the most at once and when the last was home. `own::rank` is the least value that so many percent of the
  days do not exceed. `own::shared` spreads another number of trucks over the same shifts.
- `compare::paired`: the mean difference between two dispatchers on the same days, its standard deviation, an
  approximate 95% interval from 30 days on, and how much the pairing reduced the variance.
- `ceiling::ceiling` and `ceiling::bad_luck`, in twelfths of a cent: the most that anybody can earn on a day with every
  drawn time at its mean, and what the drawn times cost beyond their means. `compare::reach`: how far a dispatcher goes
  from another one towards the mean ceiling (BD-108). `tests/toy_days.rs` proves the method behind it on two small days
  that are solved exactly, and with it a tighter floor that the full day does not have yet.
- `alarm::Alarm`: a stake that a dispatcher multiplies by 100 only if it times loads by draws it cannot know, or with a
  chance of at most 1 in 100. `alarm::bets` takes the bets from the event log (BD-108).

## Invariants

`tests/rules.rs` checks each of these on 10,000 random small days, and on all 35,640 days with one plant, up to 2 trucks,
2 orders and 3 loads, at most one stop and one cancellation, and every time on a 5-point grid.

- **Conservation.** At every decision, an order's volume is poured, on its way, or still wanted.
- **No foresight.** Two days that agree on everything up to a second are played alike up to that second.
- **Progress.** A day ends with every load poured, or its order cancelled, or no truck free before the plants closed.
- **Ceiling.** Profit plus bad luck is at most the ceiling, whatever the dispatcher does and knows. The mean bad luck of
  a dispatcher without foresight is zero. The ceiling leaves out all waiting, so it may lie above what is possible. Every
  whole second of a drawn time counts as equally likely; with 32-bit draws that is so to within a millionth of a second.
- **Alarm.** A bet is fixed by the events up to the second in which its time begins, bets are settled in that order, and
  rounding only takes from the stake (`tests/alarm.rs`).
- **Thinking.** The actions of an answer are checked against the view that it answers, and carried out when its
  seconds are over. A load whose order was called off meanwhile, or that would leave after closing, lapses: its truck
  stays where it is, and `answer` returns it. A truck that became ready to leave a site meanwhile waits until the
  dispatcher has seen it. If anything happened meanwhile, the dispatcher is asked again at once. A refused answer
  changes nothing, and its seconds are added to the next one's. The seconds come from the text alone, so one
  transcript gives one day on every machine.
- **Time shift.** Moving every clock by an amount moves every event by that amount.
- **Renaming.** Other numbers for the trucks and orders change nothing but the numbers.
- **One use at a time.** One truck in a bay, one load on a truck, one pour at a site. `fconc_core::dispatch::plan`, which
  shares no code with this engine, accepts every day as played.

Twelve days on real ground are held to the same rules, and `tests/ground.rs` requires them to equal
`reference/day.py`. So are 10,000 random days and all the small ones with sites that test the slump; `tests/slump.rs`
requires equal logs, cents, tickets and readings from the Python reference on such days. And so are 10,000 random days
with late sites, with 12 full ones. `tests/reference.rs` requires equal logs and cents on 15 full days with late
sites, on 15 that have US-sized orders too, on 15 that test the slump too, and on three with another future. Another
10,000 random days are played with every pace of thinking. `tests/think.rs` requires equal logs and cents on 48 full
days with each of three dispatchers, 16 of them with planners that allow for their thinking, and the same times for each
step of three transcripts.

10,000 random supplied days, each with its own times, paces and limits, are held to the same rules, except for the
ceiling, which is not worked out for them. On 2,000 of them the test requires that neither planning dispatcher ever loads for an order
at a plant that is too far. `tests/own.rs` works the outcomes out by hand, and `crates/fconc-cli/tests/gym_day.rs`
requires the figures of whole supplied days, and one timetable load by load, to equal `reference/day.py own`.

Every random number is the BLAKE3 hash of its seed, stream, entity and index. A dispatcher that chooses differently
meets the same orders, traffic and pours. `reference/day.py` is a second implementation of the same rules, and
`tests/reference.rs` requires equal logs and equal cents on 41 days.

## The concrete of a load (plan §44.24, BD-110)

| Value | From | Tested range |
|---|---|---|
| Slump | WA-RD 831.1, table 7-4: a Class 4000 concrete in a truck mixer, two tests a row | 4 and 8 rpm, 5 to 120 minutes; 15 rpm, 5 to 90 |
| Temperature, cold air | ACI 306R-88, eq. 3-6, for a revolving drum | air up to 40 °F |
| Temperature, hot air | FHWA/TX-89+1117-2, fig. 5.21: 19 Texas loads | air above 90 °F, concrete 81 to 90 °F, 15 to 90 minutes |
| Yield stress | NISTIR 6094, eq. 19, off by 162 Pa on average | slump above 100 mm |
| Weights asked for | NRMCA's average 4000 psi mix of the Pacific Northwest (2019) | |
| Weights shown, first slump | drawn evenly inside ASTM C94's tolerances | generated |

- Outside a tested range the value is `load::Unknown` with the reason, and not the nearest measured one.
- Between two measured minutes the slump lies on a straight line. The measured rows are scaled to the load's own first
  slump.
- A dispatcher changes when things happen to a load and nothing else about it.
- A load meets the air of the full hour nearest the end of its loading, and keeps it on the way.
- `reference/load.py` is a second implementation. `tests/loads.rs` requires equal tickets and readings under five
  settings and on a measured day, and equal digests on eight more days.

## The slump at the site (plan §44.29, BD-116)

| What | Value | Source |
|---|---|---|
| Ordered slump and tolerance | 4 in, 1 in either way | ASTM C94/C94M-20, 7.1.2 |
| Loss on the way | 4 rpm without retarder, scaled to the load's first slump | WA-RD 831.1, table 7-4 |
| First slump | what gives 4 in after the mean way, up to 1 in off, drawn evenly | assumed |
| Water for a stiff load | 10 lb/yd³ for an inch, once | NRMCA, CIP 26 (2014); ASTM C94, 12.7 |
| Most water that a site adds | 15 lb/yd³, 5% of the mix's | assumed, as in one Texas trial |
| What water gives | one of 18 gains from truck mixers, 0.35 to 2.8 in for a gallon in each yd³ | FHWA/TX-88+1117-1, figs. 4.1 to 4.4 |
| Mixing after water | 150 seconds, 30 turns at 12 rpm | ASTM C94, 12.7; the speed is assumed |

- A cancelled order and the 90 minutes come before the test, and nobody pours at a site while water is mixed in there.
- After its water a load loses slump as if it had always had that much.
- The dispatcher's view does not show a load's slump. The log shows `watered` and `refused` once they have happened.
- How many loads are refused depends on which of the study's concretes is used, so it is no forecast (plan §44.29).

## Drying (plan §44.25, BD-112)

- `Hour::evaporation` is Menzel's equation, 0.44 (e_s − e_d)(0.253 + 0.096 v) lb/ft²/h, with pressures in psi and wind in
  mph (Texas CTR 0-5106-1, eq. 3-35). It is computed in whole numbers and rounded once, to a millionth.
- `reference/weather.py` is a second implementation in decimals of 40 digits. `tests/weather.rs` requires equal numbers
  on two stations' whole years, and values within 4% of the Portland Cement Association's chart at 5 to 20 mph.
- A missing reading gives no rate, and a dew point above the concrete's temperature gives 0.
- The equation wants the wind 0.5 m above the concrete. A station measures it about 10 m up, so the rate is more likely too
  high than too low.

## A kiln line (plan §44.47, BD-134)

`kiln_line::solve` finds the steady state of a line with a preheater, a calciner, a rotary kiln and a grate cooler:
the fuel of both burners, the temperature of each stage, the gas and every flow of heat, for one kilogram of clinker.

- Inputs: `Heats`, what each of sixteen substances holds at the table's temperatures, counted from the elements at
  298.15 K; `Line`, the settings; `gain`, how far the air comes to the clinker's temperature in each of the cooler's
  ten layers, or none, and then it is found from the clinker's temperature behind the cooler.
- Units: billionths of a kilogram, millionths of a kelvin, millijoules for a kilogram of substance; shares in
  millionths. Only whole numbers, rounded half up, so every machine gives the same answer.
- Invariants: mass closes to a few millionths and heat to a hundred-thousandth, dust and half-calcined dust included.
- `NoLine` says why settings describe no line that could run. It carries no refusal code.
- It does not know: how a cyclone, a leak or a loss answers to a change, alkalis, sulfur in the meal, chlorine, a
  bypass, the limits of a fan or a burner, or whether the kiln can burn the meal. Gas and meal leave a stage at one
  temperature.

## The hours of a mill (plan §44.54, BD-141)

`mill_hours::plan` finds the cheapest hours for a mill that fills a silo, when each hour has a price. `mill_hours::year`
plays a long span of prices with breakdowns, one `Way` of running the mill at a time.

- Inputs: `Mill`, with amounts in any one unit, power in kW and the cost of a start in thousandths of a cent; prices in
  whole cents per MWh; what is drawn in each hour; the hours in which it has to stand; the share of the hours that it
  needs. `year` takes a `Case` and the hour of the day of each price.
- Invariants: no plan overfills the silo or runs in a barred hour, and none that keeps these rules costs less. Standing
  is always possible, so there always is a plan. Equal inputs give equal plans, also where several cost the same.
- The seed fixes in which hours a running mill would break and for how long, by the streams `Stops` and `StopLength`, so
  all ways meet the same luck.
- It refuses nothing. Without prices it panics, and the command checks its input first.
- It does not know a charge for the highest load, a second mill, a rate or power that changes, the kiln's gas that a raw
  mill needs, or what a stop does to the product.

## A mill on a tariff (plan §44.56, BD-143)

`mill_bill::work_out` goes through the hours of a year from the last to the first. For every content of the silo,
running or standing, and every set of charges paid in the month it keeps what the rest of the year costs on average.

- Inputs: the mill and its silo, the period and month of each hour, each period's price for an hour of the mill and its
  charge for a month, a rule, and the states whose decision is asked for. Money is in thousandths of a cent, the silo in
  hundredths of the mill's output in an hour, counts and hours in millionths. There is no floating point.
- Invariants: `Rule::Best` costs no more than any other rule from any state; a month's charge is counted once, with the
  first hour of running in its period; a repair that ends in the next month finds nothing paid; the silo never holds
  more than it can, and what it lacks costs `lost`.
- A repair takes 1 to 2 x `repair` - 1 hours, all equally likely. Its mean is a running sum over the hours that follow.
- It refuses nothing. Without hours or periods it panics, and the command checks its input first.
- It does not know a second mill, the rest of the plant's load, what the sales of the day are, or part of an hour.

## A cement plant from today on (plan §44.57, BD-144)

`kiln_stock::Today::course` plays the days ahead once, from what the stores hold today, with one or more kilns.
`kiln_stock::Now` finds the minute of a record of stops from which a kiln goes on.

- Inputs: the plant and the units of `kiln_year`, today's clinker and cement, bought clinker by its day, for each kiln
  the first day of its overhaul (before day 0 if it is under way) or none, and the days at whose end the stock is asked for.
- Invariants: those of a year of `kiln_year`. Bought clinker comes before the mills grind; what finds no room is counted
  as `over`. `first` is the first day on which cement was lacking, and there is one if `short` is not nothing.
- It refuses nothing. It panics for a minute that the record does not have, and if a kiln has no place in the starts.
- It does not know what a crew would do when stock runs low: the plan stays as it is.

## The CO2 of a cement plant's kilns (plan §24, BD-035)

`kiln_carbon::work_out` does the sums of 40 CFR 98 subparts H and C for one kiln and one year. `Rule::read` takes the
rule's numbers from `archive/twin/carbon.json`, and `Rule::factor` is equations H-3 and H-4 alone.

- Inputs: exact fractions. Tons are short tons, percentages are parts of one, heat is in millions of Btu. A number that
  nobody measured is None and counts as the rule says.
- Outputs: tonnes of CO2, methane and nitrous oxide, each apart, with the biogenic part of the CO2 beside it.
- Invariants: nothing is rounded. All CO2 is that of the stone and that of the fuels; the biogenic part is in both the
  worked-out and the measured sum, and is taken off once.
- It refuses with 172 what does not fit into 128 bits after reduction. It does not check that parts are at most one or
  that the months are all there; the command does.
- It does not say whether a plant meets the rule, and it turns no gas into another.

## The year of a cement plant (plan §44.55, BD-142)

`kiln_year::Plant::year` plays one year of one or more kilns, a clinker store, mills, cement silos and sales, day by day,
with one overhaul of each kiln or none. `kiln_year::plays` draws the years. `kiln_year::Search` looks for the days on
which the overhauls of several kilns should begin.

- Inputs: clinker in grams, cement in kilograms, a kiln's runs and stops in minutes, the plan of sales by month, and
  what real months came to in thousandths of the plan, and by what years a plant missed what its region did.
- Invariants: no store holds more than it can or less than nothing; the mills grind no more than there is clinker for;
  what is made with full stores is counted as `over`, and what is wanted with empty ones as `short`. Equal inputs give
  equal years.
- The seed fixes where in the record of stops a year begins, for each kiln by its place in the list, and which misses of
  sales it has, by the streams `Stops` and `Size`, so all starts of the overhaul meet the same luck.
- `Search::descend` moves one kiln at a time and ends where no single move to another week helps. It is never worse than
  where it began. That need not be the best of all.
- The first pass of a year only fills the stores; the second is counted. The year is the same both times.
- It refuses nothing. With a wrong number of days it panics, and the command checks its input first.
- It does not know a second cement, a mill that fails, clinker that is bought or sold, frost, prices or crews.

## Refusals

`play::Game::act` checks a whole list of actions before it carries out any. A list with one bad action is refused, with
the reason, and nothing changes; the dispatcher may try again.

## What it does not claim

The seconds of an answer are assumed, and no model was timed. The world counts what it is sent. A program that keeps
its reasoning to itself pays for its actions alone, so two programs are comparable only if both say what they thought.

Everything about the day is a toy (`ToyFixture`). The two implementations have one author, so they catch slips, not
wrong assumptions. A result says how two dispatchers compare in this made-up world. It is no evidence about a real
plant, carries no authority, and closes no M0 gate. Real ground changes the map and nothing else: the speeds are US
averages, no street is one-way, and the trucks and orders are not those of the firm that owns the plants. The engine does not model axle limits or hours of service. A
load's concrete does not change the day: slump refuses no load and costs nothing. There is one mix, no water is added
on site, and strength, air content and viscosity are left out. The share of loads that arrive out of tolerance is no
forecast, because a plant can batch wetter to arrive on target.
