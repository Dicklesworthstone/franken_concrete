# Seeded ready-mix dispatch days

A toy closed loop (plan §44.9 and §44.10): a seed makes a day, a dispatcher plays it, the event log becomes dollars, and
two dispatchers are compared on the same days.

## Inputs

- `day::Day::new(seed)` makes one `Micro-Drum-01` day: 3 plants with one loading bay each, 35 trucks, 10 to 17 orders.
  A caller can also fill in a `Day` by hand.
- A `policy::Dispatcher` is asked for actions whenever it could do something, and at least every 5 minutes. It gets a
  `play::Seen`, which has no way to reach an order that has not come in, a later cancellation, a later plant stop, or
  how long a phase will take.
- Its actions are `Load {truck, order}`, for an idle truck at the plant where it stands, and `Return {truck, plant}`,
  for a truck that is ready to leave a site.

| What a day is made of | Value | Source |
|---|---|---|
| Mean minutes: loading 6, yard 11, drive out 25, pour 16, wash 8, drive back 29 | US | MIT CSHub, 36,000 deliveries (2023) |
| Drives | 1.3 × the straight distance, at the speeds that cover 14 miles in 25 and 29 minutes | NRMCA (2023) for the 28-mile round trip; 1.3 assumed |
| Spread, uniform, ± | loading 54%, yard 36%, drives 30%, pour 42%, wash 67% | drives and pour: 15 Hong Kong pours; loading and wash: Colombia; yard: assumed |
| Load | 8.5 yd³ | NRMCA (2023) average |
| Order volume | 11.5 to 200 yd³, median 59.5 | the quantiles of one Saudi plant's fit |
| Share of orders called in on the day 20%, stops 10% per plant and day | | assumed |
| Cancelled orders | 10% | the same Saudi plant |
| Refusal of a load | 90 minutes from the start of loading | a purchaser's term, assumed; ASTM C94 no longer sets it |

The sources are in `planning/research/R8_ready_mix_operations_sources.md`. No US source gives a spread or an order-size
distribution. The region's size is set by the drives: on days 1 to 60 a load from the nearest plant drives 24.6 minutes
out and 28.4 back, against 25 and 29 in the US. Its whole trip takes 109 minutes against the US 114, because it waits 11
minutes to pour and the US mean is 19.

## Outputs

- `play::Game::log`: every event, with its second, truck, order, load, plant and volume.
- `score::score`: cents by line, from the log alone. The rates are constants in `src/score.rs`: price, materials and
  truck hour are the owner's illustrative base case, and the other five are assumptions.
- `compare::paired`: the mean difference between two dispatchers on the same days, its standard deviation, an
  approximate 95% interval from 30 days on, and how much the pairing reduced the variance.

## Invariants

`tests/rules.rs` checks each of these on 10,000 random small days, and on all 35,640 days with one plant, up to 2 trucks,
2 orders and 3 loads, at most one stop and one cancellation, and every time on a 5-point grid.

- **Conservation.** At every decision, an order's volume is poured, on its way, or still wanted.
- **No foresight.** Two days that agree on everything up to a second are played alike up to that second.
- **Progress.** A day ends with every load poured, or its order cancelled, or no truck free before the plants closed.
- **Time shift.** Moving every clock by an amount moves every event by that amount.
- **Renaming.** Other numbers for the trucks and orders change nothing but the numbers.
- **One use at a time.** One truck in a bay, one load on a truck, one pour at a site. `fconc_core::dispatch::plan`, which
  shares no code with this engine, accepts every day as played.

Every random number is the BLAKE3 hash of its seed, stream, entity and index. A dispatcher that chooses differently
meets the same orders, traffic and pours. `reference/day.py` is a second implementation of the same rules, and
`tests/reference.rs` requires equal logs and equal cents on 41 days.

## Refusals

`play::Game::act` checks a whole list of actions before it carries out any. A list with one bad action is refused, with
the reason, and nothing changes; the dispatcher may try again.

## What it does not claim

Everything here is a toy (`ToyFixture`). The two implementations have one author, so they catch slips, not wrong
assumptions. A result says how two dispatchers compare in this made-up world. It is no evidence about a real plant,
carries no authority, and closes no M0 gate. The engine does not model axle limits, hours of service, mix designs, slump
or temperature.
