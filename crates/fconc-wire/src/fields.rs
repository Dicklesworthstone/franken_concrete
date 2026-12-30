//! What the fields of the commands' input files and answers mean: `robot-docs COMMAND` and `robot-docs schema ID` show it
//! as `explained`. Every key of the example files, at any depth, is told in the help of the command that takes them.

type Texts = &'static [(&'static str, &'static str)];

/// The schemas that a list of texts belongs to, and each field or topic with what it means.
pub(crate) const EXPLAINED: &[(&[&str], Texts)] = &[
    (
        &["FMT-ECON-REPLAY-IN-1"],
        &[
            (
                "what_for",
                "The books of one or more claims or other losses: what you expect to pay, how that changes, what is paid and what is still open. You state every value; the program adds up and refuses what cannot be.",
            ),
            (
                "version",
                "The number `1`, without quotes. Only this and `nominal_year` stand without quotes; all other numbers are in quotes.",
            ),
            (
                "anchor_us",
                "The moment to which all present values are brought back, in microseconds. The zero is your choice (1970, or the day of the loss), the same in the whole file; one day is `86400000000`. No event and no payment may be dated before it (refused, 169).",
            ),
            (
                "money",
                "What all amounts are in. `currency`: `USD`, `CAD`, `MXN`, `EUR` or `JPY`. `nominal_year`: the year whose money it is, from 1 to 9999, without quotes. `basis`: where the price is struck: `mill_net`, `fob_plant`, `fob_port`, `delivered`, `net_of_freight` or `landed`. Nothing is converted or corrected for inflation, and no number depends on `basis`; for a claim take `delivered`.",
            ),
            (
                "discount",
                "What one dollar at that date is worth at the anchor, above 0: `\"0.95\"`, or a reduced fraction `{\"numerator\": \"20\", \"denominator\": \"21\"}`. The program works out no interest; without discounting write `\"1\"` everywhere. At the anchor itself it has to be 1, and one moment has one factor in the whole file (else 161). With many dates write decimals: exact fractions with many different denominators soon no longer add up in the numbers the program uses (172).",
            ),
            (
                "events[]",
                "One or more, in the order of `at_us`; equal times are allowed. `kind`: `recognize` puts a new loss on the books; `remeasure` gives the same loss another value; `partial_settle` records payments while the loss stays open; `settle` records the last payments and closes it; `release` closes it without a payment. All events count, whatever today is: for the books as they stood on a day, leave out what came later. The first event that is refused ends the command without an answer.",
            ),
            (
                "events[], fields of each kind",
                "All have `kind`, `exposure`, `at_us` (when it happens), `discount` and `cause`. Besides: `recognize` has `subject`, `component`, `period`, `party` and `value_major`; `remeasure` has `value_major`; `partial_settle` has `cash` and `remaining_value_major`; `settle` has `cash`; `release` has nothing more. All are required, none may be null, and any other field is refused.",
            ),
            (
                "events[].exposure",
                "Your own name for the loss, the same in all its events: 1 to 96 letters, digits, dots, underscores or hyphens.",
            ),
            (
                "names of 64 hexadecimal digits",
                "`cause.id`, `subject`, `party.id`, a payment's `id`, `entity` and `component.other`. The program checks only the form and whether two are equal. You may make them up (`1111...`) or take the SHA-256 of a document. The same thing needs the same digits each time.",
            ),
            (
                "events[].cause",
                "What led to the event: a test report, a letter, an invoice. `id`: 64 hexadecimal digits. `at_us`: its date, not after the event; it may lie before the anchor. One cause may serve several events, always with the same date.",
            ),
            ("events[].subject", "What the loss is about, such as the load or the pour."),
            (
                "events[].component",
                "The kind of loss: `investigation`, `remediation` (repair or replacement), `delay`, `warranty`, `liquidated_damages` or `churn` (lost future business). For any other write `{\"other\": \"64 hexadecimal digits\"}`. It changes no number; it tells losses apart.",
            ),
            (
                "events[].party",
                "Whose loss or claim it is. `kind`: `party` (a customer or another firm) or `project`. `id`: 64 hexadecimal digits.",
            ),
            (
                "events[].period",
                "The time that the loss covers, `start_us` to `end_us`, the end after the start. It need not hold the dates of the events or payments. It serves against double counting: two losses with the same `subject`, `component` and `party` must not overlap (633), even if the first is closed. One may begin where the other ends.",
            ),
            (
                "events[].value_major",
                "What you expect to have to pay, in dollars (or the other currency), not cents, 0 or more: a debt is positive. It is the value at the event's date; the program multiplies it by `discount`. A `remeasure` gives the new whole value, not the change.",
            ),
            (
                "events[].remaining_value_major",
                "What you expect still to pay after the payments of this `partial_settle`, 0 or more. You state it; it need not be the old value less the payments. With 50000 on the books, 20000 paid and 25000 here (all factors 1), the other 5000 comes out as -5000 in `totals.settlement_residual_pv`. Even at 0 the loss stays open until `settle` or `release`.",
            ),
            (
                "events[].cash[]",
                "The payments, at least one. `id`: once in the file. `class`: `operating`, `investing`, `debt_financing`, `owner_transfer` or `tax`, only a label. `amount_major`: what was paid, 0 or more, at most six decimals (yen: four). `paid_at_us`: when, not after the event and not before the previous event of the same loss. `discount`: the factor of that date; the payment is multiplied by it and not by the event's. `entity`: who paid.",
            ),
        ],
    ),
    (
        &["FMT-ECON-REPLAY-OUT-1"],
        &[
            (
                "the_answer",
                "`totals` for all losses together, `exposures` with a row for each. What was paid: `totals.actual_cash`. What is still owed: `totals.open_liability_pv`, and for one loss `exposures[].value`. Read `major`: the amount in dollars or the file's other currency. Names with `_pv` are present values: amounts times their discount factors, so money at the anchor. If all factors are 1 they are plain money.",
            ),
            (
                "quanta, major",
                "Each amount is an exact fraction, `numerator` divided by `denominator`, given twice: `major` in dollars, `quanta` in units of 0.000001 dollar (0.0001 yen). `major` is null when that fraction is too long to write; then use `quanta`.",
            ),
            (
                "totals, how the debt changed",
                "`recognized_pv`: the first values of all losses. `remeasurement_pv`: all changes by `remeasure`. `release_pv`: what `release` took off, 0 or negative. `settlement_residual_pv`: at each payment, what was paid plus what remains less what was on the books. Positive: it cost more than booked; negative: less.",
            ),
            (
                "totals, paid and owed",
                "`actual_cash`: all payments, not discounted. `actual_cash_pv`: each payment times its own factor. `open_liability_pv`: the last values of the losses that are still open. `accounted_pv`: the sum of the four terms of the entry above; it equals paid plus owed, and `reconciliation_residual`, the difference, is always 0.",
            ),
            (
                "exposures[]",
                "A row for each loss, sorted by name. `alias`: your name for it. `id`: a digest of its `key` that the program makes. `key`: `subject`, `component`, `period` and `party` as you gave them. `state`: `Open`, `Settled` or `Released`. `value`: the last value at its own date; `liability_pv`: the same at the anchor; both are 0 once it is closed. `valuation_at_us` and `discount`: date and factor of its last event.",
            ),
            (
                "exposures[].history[]",
                "A row for each event of the loss. `liability_before_pv`, `liability_after_pv`: owed before and after. `actual_cash_pv`: paid in this event. `delta_pv`: what the event adds to one of the four terms in `totals`, that is after less before, plus what was paid. `cash_ids`: the payments. `kind`, `at_us`, `discount` and `cause` are yours.",
            ),
            (
                "cash_flows[]",
                "A row for each payment, sorted by `id`: `class`, `amount` (not discounted), `paid_at_us`, `discount`, `entity`. `exposure` is the `id` of its loss, not your name for it.",
            ),
            (
                "other fields",
                "`events_applied`, `exposure_count`, `cash_flow_count`: how many. `last_event_us`: the time of the last event. `input_digest`: the BLAKE3 digest of your file. `scope` is always `SimToy` and `input_status` always `SuppliedSimulationInputs`: the numbers are yours and nobody checked them. `limitation` says it at length.",
            ),
        ],
    ),
    (
        &["FMT-LEDGER-AUDIT-IN-1"],
        &[
            (
                "what_for",
                "You list the stocks, reactions and movements of a process, step by step, in moles. The program checks that each substance and each element adds up and refuses the file if one does not (226). You state every closing stock; it fills in none. It does not look at a `fconc` ledger folder.",
            ),
            (
                "general",
                "`schema` is `fconc.conservation.scenario.v1`. Every list is required and may be empty (`[]`); only `carbon`, `quantization` and `attribution` may be left out. Nothing may be null. Names are any text of your own up to 256 bytes.",
            ),
            (
                "cause, evidence, enthalpy_claim",
                "64 hexadecimal digits that stand for an event or a document. You may make them up, but not all zeros (204). `cause` stands in `transitions[]`, each time a new one (231), and in `quantizations[]`; `evidence` in `flows` and `observations[]`; both are required. `enthalpy_claim` names the source of a reaction's heat; nothing is calculated from it.",
            ),
            (
                "species[]",
                "`id`: your name for the substance. `atoms`: how many atoms of each element it has, from 1. Elements: H, C, N, O, Na, Mg, Al, Si, P, S, Cl, K, Ca, Fe.",
            ),
            (
                "reactions[]",
                "`id`: your name. `stoichiometry`: whole moles of each substance for one mole of reaction, negative if used up, positive if made. Every element must balance.",
            ),
            (
                "opening[]",
                "Stocks before the first step: `compartment` (your name for a place, such as `kiln`), `species`, `moles` (not kilograms), 0 or more. A stock that is not listed is 0.",
            ),
            (
                "transitions[]",
                "The steps, in order. `flows` cross the system's border: `compartment`, `species`, `boundary` (your name, such as `stack`), `direction` (`Input` or `Output`), `moles`, `evidence`. `transfers` stay inside: `species`, `from`, `to`, `moles`. `reactions`: `reaction` (an `id` from above), `compartment`, `moles` of reaction. All these `moles` are above 0. A step that has only `closing` is refused.",
            ),
            (
                "transitions[].closing[]",
                "The stocks after the step, like `opening`, for exactly the stocks that it touches: the stock of each flow, both ends of each transfer and every substance of each reaction, also where 0 is left.",
            ),
            (
                "transitions[].energy[]",
                "Heat accounts. `key`: your name. `basis`: `HHV` or `LHV` (higher or lower heating value), the same in every amount (else 161). `opening`, `closing` and the lists `inputs`, `outputs` hold amounts `{quanta, basis}`; `quanta` are whole units of 0.00000001 joule. Opening plus inputs less outputs must be the closing, and the next `opening` of the same `key` this `closing`.",
            ),
            (
                "transitions[].deliveries[]",
                "`load`: its name, once in the file. `ticketed`, `rejected`, `returned`, `delivered`: whole micrograms; the first less the next two must be the last.",
            ),
            (
                "transitions[].journals[]",
                "Bookkeeping entries. `id`: once in the file. `currency`: three capitals. `price_year`: in quotes. `postings`: two or more of `account`, `debit`, `credit` in whole cents, one of the two 0; debits must equal credits.",
            ),
            (
                "quantizations[]",
                "Roundings to be checked. `operation`: your name, once. `unit`: any text. `input`: the exact value. `quantum`: the step, a whole number from 1. `output`: the nearest multiple of the step, at a tie the even one. `residual`: `output` less `input`. A wrong one is refused (173).",
            ),
            (
                "observations[]",
                "Measurements, which need not add up. `id`: once. `support`: what and when, any text. `unit`: any text. `opening`, `closing` and the lists `inputs`, `outputs` hold readings: `raw`, 0 or more, and `quantization`, the `operation` of the rounding whose `output` this reading is, if any (same `unit`). With observations, each rounding with a residual must belong to exactly one reading (227). Leave `attribution` out: any text there is refused (213).",
            ),
            (
                "carbon",
                "Give it to see where the carbon ends up. `period`: any text. `denominator`: what the file's masses are for: `facility_year`, `tonne_clinker`, `tonne_cement`, `cubic_yard` or `cubic_metre`; a label, nothing is divided by it. Inside a step things count in this order: inflows, reactions, transfers, outflows; list transfers of CO2 in the order in which they happen, for it cannot leave a place before it is there (226).",
            ),
            (
                "carbon.origins",
                "For each reaction that makes CO2 or CO, where its carbon comes from: `process_raw_carbonate`, `process_raw_organic`, `fossil_fuel`, `biogenic_fuel` or `purchased_electricity`, or several with shares that add up to 1: `{\"fossil_fuel\": \"0.6\", \"biogenic_fuel\": \"0.4\"}`. A missing one is refused (161). CO2 and CO are known by their `atoms`, not by their names. A reaction that uses up CO or CO2 needs an origin for what it makes too; nothing checks that the two agree. CO2 or CO that is there at the start or comes in from outside is refused too: it has no origin.",
            ),
            (
                "carbon.states[]",
                "For each `compartment` and `species` with carbon a `state`: `feed` (raw meal, fuel), `clinker`, `gas`, `captured`, `stored`, or `product:` and a name, such as `product:ckd` for kiln dust. CO2 and CO cannot be `feed` or `clinker`; other substances cannot be `gas`, `captured` or `stored`. A stock with carbon but no state is refused (226).",
            ),
        ],
    ),
    (
        &["FMT-LEDGER-AUDIT-OUT-1"],
        &[
            (
                "the_answer",
                "Exit 0 means that every step adds up; a file that does not is refused and has no answer. `inventory` holds the stocks at the end. For a kiln's carbon read `carbon.states` (where it is at the end) and `carbon.flows` (which CO2 moved). For measurements read `observations[].physical_residual`, what is not accounted for.",
            ),
            ("numerator, denominator", "Each amount is an exact fraction: divide the first by the second."),
            ("inventory[]", "`compartment`, `species` and `moles` after the last step, with the stocks that are 0."),
            (
                "transitions[].species_balances[]",
                "For each stock that the step touched, in moles: `opening` plus `input` less `output` plus `reaction_net` (made less used up) is `closing`. A transfer is an output of one place and an input of the other.",
            ),
            (
                "transitions[].element_balances[]",
                "The same for each `element` in all substances of a touched `compartment`, in moles of atoms. There is no reaction term, because reactions neither make nor destroy atoms.",
            ),
            (
                "transitions[], counts",
                "`energy_balances_checked`, `delivery_reconciliations_checked`, `balanced_journal_entries_checked`: how many the step had. All of them held.",
            ),
            (
                "observations[]",
                "Your readings, unchanged (`quantization` null if none was named), and three sums in your `unit`. `raw_residual`: opening plus inputs less outputs less closing; positive if more went in than is found again. `quantization_contribution`: the part that comes from the named roundings. `physical_residual`: the rest. `attribution` always has the `status` `Indeterminate` and the `reason` `NonIdentifiable`: the program never says whether a scale, a leak or a mistake is the cause. `required_next_evidence`: what it would take.",
            ),
            (
                "quantizations[]",
                "Your roundings, all found right. `rule` is always `HalfEven`: to the nearest step, at a tie to the even one. `residual_output_minus_input` is your `residual`.",
            ),
            (
                "carbon",
                "Null if the file has no `carbon`. `total`: kilograms of carbon (C, not CO2) that were there at the start or came in; the sum of `states`. `states[]`: `mass` of carbon in each `state`. What went into the air counts as `gas`. `ledger` is the `input_digest`.",
            ),
            (
                "carbon.flows[]",
                "A row for each movement of `gas` (`co2` or `co`) and each `origin`. `mass`: kilograms of the gas, not of carbon. `dir`: `emitted` (kiln gas to the air), `captured` (into the capture plant), `stored`, `utilized` (into a product) or `leaked` (out of capture or storage). Never add up different `dir`: what is captured and then stored has two rows. A gas counts as well mixed: what leaves a stock has the stock's shares of the origins. `evidence`: the flow's, or for a transfer the step's `cause`.",
            ),
            (
                "carbon.flows[].basis, method",
                "`denominator` and `period` are your labels, `origin` is repeated. `boundary` is always `physical_stack` and `basis.method` always `inventory`: masses from a simulated balance, not a report to an agency. `method.physical_ledger` is the `input_digest`.",
            ),
            (
                "units and other fields",
                "`molecular_unit`: `mol`. `elemental_unit`: `mol_atoms`. `energy_quantum`: `1e-8J`. `delivery_quantum`: `ug`, micrograms. `mass_unit`: `kg`. `writes_performed` is always false. `input_digest`: the BLAKE3 digest of your file. `scope`: always `SuppliedSimConservation`: your own numbers, unchecked.",
            ),
        ],
    ),
    (
        &["FMT-YIELD-AUDIT-IN-1", "FMT-MARKET-RESERVE-IN-1"],
        &[(
            "numbers",
            "All in quotes. An amount is a decimal (`\"5639.2\"`) or a reduced fraction (`{\"numerator\": \"6\", \"denominator\": \"11\"}`); a time or a count is a whole number. No plus sign, leading zeros, commas or `1e3`. A number without quotes is refused (175); so is a field that is not named here (exit 2). Times are microseconds from any zero that you choose, the same in the whole file: an hour is `3600000000`, a day `86400000000`.",
        )],
    ),
    (
        &["FMT-YIELD-AUDIT-OUT-1", "FMT-MARKET-RESERVE-OUT-1", "FMT-DISPATCH-RESERVATIONS-OUT-1"],
        &[(
            "input_digest, scope",
            "`input_digest`: the BLAKE3 digest of your file. `scope` is always `Sim`: calculated from what you supplied, nothing was looked up or done.",
        )],
    ),
    (
        &["FMT-YIELD-AUDIT-IN-1"],
        &[
            (
                "schema",
                "`fconc.yield.audit.v1`. All fields are required but `weighed_cement` and `calibrations`, which may be left out or null.",
            ),
            ("support", "The period to be audited. `plant`, `silo`: any names. `start_us` counts, `end_us` does not."),
            ("batch_scale", "Your name for the plant's cement scale, whose readings are the `cement` of the loads."),
            (
                "stock",
                "Cement in the silo, in pounds, 0 or more. `opening_lb` and `closing_lb` are ranges `{low, high}`: the least and the most that can have been there; write the same number twice if you are sure. `receipts_lb`: all deliveries into the silo in the period. `other_withdrawals_lb`: cement taken out for anything but the listed loads.",
            ),
            (
                "loads[]",
                "At least one; list every load of the period, for a load left out looks like missing cement. `id`: any name, once. `batched_us`: when, inside the period. `gross_lb`, `tare_lb`: the truck full and empty; if you know only the weight of the concrete, give that and 0. `components`: what the batch scales showed, rows `{id, lb}`; one must be called `cement`, the others as you like. `design_cement_lb`: the cement that the mix design asks for in the whole load, not in a yard.",
            ),
            (
                "loads[], volume",
                "`ticketed_yd3`: cubic yards on the ticket. `measured_pcf`: the fresh unit weight measured on this load, pounds per cubic foot. `reference_pcf`: the unit weight to compare with, such as the mix design's. All are above 0.",
            ),
            (
                "weighed_cement",
                "The cement of the same loads weighed again on another scale. `evidence`: any text that names the record. `instrument`: that scale's name, not `batch_scale`. `support`: the same four values as above. `load_ids`: all loads, each once. `net_lb`: the range `{low, high}` of the pounds in all loads together. If one of these does not match, the file is refused (190).",
            ),
            (
                "calibrations[]",
                "Tests of the batch scale with known weights. `id`: any name, once. `plant`, `scale`: the names from `support.plant` and `batch_scale`. `checked_us`: when it was tested. `valid_from_us`: not before that. `valid_until_us`: from this moment on it no longer counts. `capacity_lb`: rated capacity. `test_weights_lb`: the certified weights at hand, at least 10% of the capacity. `error_lb`: how far the scale can be off at the time of the test, up or down. `drift_lb_per_day`: how much that can grow in a day. No two may have the same `valid_from_us`. A bad entry is refused (110).",
            ),
            (
                "calibrations[].points[]",
                "At least two; both weights rise from row to row. `applied_lb`: the true weight, at most the capacity. `indicated_lb`: what the scale showed. `substitution_ref`: any text that names the record of a test with substitute load; required where `applied_lb` is above `test_weights_lb`, else leave it out (null is refused). Between two points a straight line is drawn; beyond them there is no estimate.",
            ),
        ],
    ),
    (
        &["FMT-YIELD-AUDIT-OUT-1"],
        &[
            (
                "the_answer",
                "`loads[].relative_yield`: measured yards divided by the ticket's; below 1 the load was short. `period.separation`: was too much cement batched, or is the scale wrong? It can tell only with `weighed_cement` or `calibrations`; without them its `state` is `NonIdentifiable`.",
            ),
            (
                "numbers",
                "Each is an exact fraction, `numerator` divided by `denominator`; a range has a `low` and a `high`. `_lb` is pounds, `_yd3` cubic yards.",
            ),
            (
                "loads[]",
                "`observations`: your row. `batch_lb`: gross less tare. `indicated_components_lb`: the sum of `components`. `net_minus_components_lb`: the first less the second. `measured_yd3`: `batch_lb` divided by `measured_pcf` and by 27. `reference_yd3`: the same with `reference_pcf`. `reference_minus_measured_yd3`: the yards that the difference in unit weight makes. `ticket_minus_measured_yd3`: positive if the load was short, negative if it was over.",
            ),
            (
                "period",
                "`indicated_cement_lb`: cement of all loads by the batch scale. `design_cement_lb`: by the mix designs. `indicated_minus_design_lb`: the first less the second. `stock_use_lb`: opening plus receipts less closing less other withdrawals. `stock_minus_indicated_lb`: positive if more cement left the silo than the scale showed. `support`, `batch_scale`, `stock`: your input.",
            ),
            (
                "difference_lb, direction",
                "In `separation` and `calibration` each comparison `X_minus_Y` has the range `difference_lb` and a `direction`. `Above`: X is surely more. `Below`: X is surely less. `Equal`: exactly the same. `NonIdentifiable`: the range reaches 0 or spans it, so nothing is sure.",
            ),
            (
                "period.separation",
                "With `weighed_cement`: `evidence` (your input); `indication_minus_weighed` (`Above`: the batch scale shows too much); `weighed_minus_design` (`Above`: too much cement went into the loads); `stock_minus_weighed` (`Above`: more left the silo than went into the loads). Without it, but with calibrations that cover every load: `state` `CheckweightEstimate`, `indicated_minus_calibrated` and `calibrated_minus_design`. Otherwise `state` `NonIdentifiable` and in `next_action` what is needed.",
            ),
            (
                "period.calibration",
                "There only if you gave `calibrations`. `curves`: your input. `loads[]`: the `load`, the `curve` used and the `result`. The calibration with the latest `valid_from_us` up to the load's time counts, even if it has expired; `curve` is null if none had begun. `state` `Supported`: `nominal_lb` is the true cement by the curve, `cement_lb` its range. `Unverified`: no estimate; `reason` is `Expired`, `OutsideIndicatedRange` or `NoEffectiveCurve`, `refusal` is 110, and the command still ends with exit 0.",
            ),
            (
                "period.calibration.totals",
                "Null unless every load is `Supported`. `cement_lb`: the true cement of all loads. Comparisons: `indicated_minus_calibrated`, `calibrated_minus_design`, `stock_minus_calibrated`, `weighed_minus_calibrated`. `weighing_agreement`: `Disjoint` if the second weighing and the calibration cannot both be right, else `Overlap`. The last two are null without `weighed_cement`.",
            ),
        ],
    ),
    (
        &["FMT-MARKET-RESERVE-IN-1"],
        &[
            (
                "what_is_compared",
                "A buyer who hopes to win a job pays you a fee to keep a plant's capacity free for it: the option. Or you take a firm job for the same capacity now. You state the money of both; the program tells which has the higher expected margin.",
            ),
            ("schema", "`fconc.market.reserve.v1`. All fields are required, none may be null."),
            (
                "plant_window",
                "`resource`: any name for the plant. `volume_yd3`: whole cubic yards, 1 or more; each use takes all of it. `offered_at_us`: when the option is granted. `exercise_at_us`: when the buyer would call it, from `offered_at_us` on and before `expires_us` (at that very moment it is too late: refused, 866). `expires_us`: after `offered_at_us` and at the latest `start_us`. `start_us`, `end_us`: when the concrete would be delivered. The times decide only whether the plan is possible; no interest is reckoned.",
            ),
            (
                "terms",
                "US dollars of `nominal_usd_year` (a year in quotes), at most six decimals. `option_fee`: what the buyer pays for the option; you keep it in any case. `credit_on_conversion`: `true` or `false` without quotes: is the fee taken off the invoice if the buyer calls? `gross_delivery_invoice`: the whole price of the job, before the fee is taken off. `fulfillment_cost`: your cost to deliver it. Only the invoice less this cost counts, so if you know just the margin, give it as the invoice and 0 as the cost. The amounts are 0 or more, and a credited fee is at most the invoice (606).",
            ),
            (
                "terms, margins",
                "`salvage_margin`: what you still earn with the capacity if the option lapses. `firm_margin`: what the firm job earns after its costs. Both may be negative.",
            ),
            (
                "award_probabilities[]",
                "One or more chances that the buyer wins the job and calls the option, from 0 to 1, not in percent. Each gets a row in `valuations`.",
            ),
        ],
    ),
    (
        &["FMT-MARKET-RESERVE-OUT-1"],
        &[
            (
                "the_answer",
                "`valuations[].choice` for each of your chances: `Reserve` (grant the option), `Firm` (take the firm job) or `Tie`. `break_even.probability`: the chance at which both earn the same.",
            ),
            (
                "numbers",
                "Each chance and amount is an exact fraction, `numerator` divided by `denominator`; amounts are US dollars of `nominal_usd_year`.",
            ),
            (
                "break_even",
                "`kind` `At`: equal at `probability`. Above it the option wins if `converted.margin_if_fulfilled` is more than `expired.margin`, else below it. `All`: equal at every chance. `None`: the same one wins at every chance; see `valuations` for which. For the last two `probability` is null.",
            ),
            (
                "valuations[]",
                "`award_probability`: yours. `expected_reserve_margin`: the chance times `converted.margin_if_fulfilled` plus the rest times `expired.margin`. It is held against `firm.margin_if_fulfilled`.",
            ),
            (
                "reserved",
                "The option just granted. `nonrefundable_fee_cash`: the fee, received now. `delivered_revenue`: always 0, for no concrete is delivered yet.",
            ),
            (
                "converted",
                "The buyer called and you delivered. `gross_invoice_if_fulfilled`: the whole price. `fee_credit_if_fulfilled`: the fee taken off it, 0 without a credit. `invoice_balance_if_fulfilled`: what the buyer still pays. `margin_if_fulfilled`: fee plus balance less your cost.",
            ),
            ("expired", "The option lapsed. `retained_fee_cash` plus `salvage_margin` is `margin`."),
            ("firm", "The firm job taken instead; `margin_if_fulfilled` is your `firm_margin`."),
            (
                "position",
                "The plant's book in each of the four cases. `at_us`: at which moment. `allocation_id`: `option` or `firm`. `status`: `Reserved`, `Ordered` (sold) or `Expired`. `order`: `awarded-job` or `firm-job`, names that the program gives, or null. `expires_us`: null once it is sold. `allocated_yd3`, `available_yd3`: cubic yards taken and free.",
            ),
        ],
    ),
    (
        &["FMT-DISPATCH-RESERVATIONS-IN-1"],
        &[
            (
                "schema",
                "`fconc.dispatch.reservations.v1`. All fields are required, none may be null; `events` and `queries` may be `[]`.",
            ),
            (
                "times and numbers",
                "Whole numbers in quotes, without plus sign or leading zeros. Times are microseconds from any zero that you choose, the same in the whole file: a minute is `60000000`. If the zero is now, minute 20 is `1200000000`. The example's `20` and `40` are microseconds, not minutes.",
            ),
            ("initial_us", "The clock at the start. No event may be earlier."),
            (
                "resources[]",
                "`resource`: any name, once. `slots`: how many of them there are in all, from 1: four trucks are `\"4\"`.",
            ),
            (
                "events[]",
                "What happens, in order of time; equal times are allowed. `kind`: `reserve` holds resources until a deadline; `book_order` takes them for a firm order at once; `convert` makes a hold firm; `cancel` frees them; `tick` only moves the clock. The first event that is not possible ends the command without an answer: 866 if slots are short, a hold has lapsed or a name is taken, mostly 606 for other mistakes.",
            ),
            (
                "events[], fields of each kind",
                "All have `kind`, `id`, `at_us` (when it happens). `reserve` also has `allocation`, `start_us`, `end_us`, `expires_us`, `claims`, `cancellable`. `book_order` has the same with `order` in place of `expires_us`. `convert` has `allocation` and `order`, `cancel` has `allocation`, `tick` nothing more. All are required; no other is allowed.",
            ),
            (
                "events[].id",
                "Your name for the event. The same event sent twice counts once: a second one with this `id` and the same content is passed over and counted in `duplicate_events`. The example does that with `e3` on purpose. The same `id` with other content is refused (866).",
            ),
            (
                "events[].allocation, order",
                "`allocation`: your name for the hold or booking, new for each one; `convert` and `cancel` use it. `order`: your name for the firm order; several bookings may serve one order.",
            ),
            (
                "events[].start_us, end_us",
                "When the resources are in use, not when you book. The start is not before `at_us`. The end does not count: what begins when another ends does not clash with it.",
            ),
            (
                "events[].expires_us",
                "The deadline of a hold: after `at_us` and at the latest `start_us`. At this very moment the hold is gone already: `convert` is refused, and another booking can take its slots.",
            ),
            (
                "does a hold lapse by itself",
                "Yes, but time passes only with events. Every new event at or after `expires_us` finds the hold lapsed, whatever its `kind`. The answers in `availability` are as of the last event; if that is before `expires_us`, the hold still counts, even for a later window. To ask as of a later time, end with a `tick` at that time.",
            ),
            (
                "events[].claims[]",
                "What the booking needs, all at the same time: rows of `resource` and `slots` (1 or more), one for each resource. It gets everything or is refused (866).",
            ),
            (
                "events[].cancellable",
                "`true` or `false`, without quotes: may a later `cancel` free it? Only before `start_us`, and for a hold only before it lapses. It has no other effect.",
            ),
            (
                "queries[]",
                "What you want to know: `resource`, `start_us`, `end_us`. The start may not lie before the last event (606).",
            ),
        ],
    ),
    (
        &["FMT-DISPATCH-RESERVATIONS-OUT-1"],
        &[
            (
                "the_answer",
                "`availability[].available_slots`: how many of the `resource` are free during the whole window `start_us` to `end_us`, that is, at its busiest moment. One row for each query, in your order.",
            ),
            (
                "as_of_us",
                "The time of the last event (without events, `initial_us`), for which the answer holds. A hold whose `expires_us` is later still counts as taken.",
            ),
            (
                "allocations[]",
                "Each hold and booking, sorted by name. `status`: `Reserved` (held), `Ordered` (firm), `Expired` (the hold lapsed, its slots are free) or `Cancelled` (free). `order`: null for a hold that was never made firm. `expires_us`: null for a firm order, also for one that began as a hold. `start_us`, `end_us` and `claims` are yours.",
            ),
            (
                "applied_events, duplicate_events",
                "How many events counted, and how many were passed over because the same event had come before.",
            ),
        ],
    ),
    (
        &["FMT-TIME-PROJECT-IN-1"],
        &[
            (
                "what_for",
                "Turns a local clock time into UTC or UTC into local time. The program holds no table of time zones: you give your zone's clock changes in `initial_offset_s` and `transitions`. The example file has those of Chicago for 2026.",
            ),
            (
                "general",
                "`schema` is `fconc.time.project.v1`. All numbers are whole and in quotes, without plus sign or leading zeros: `\"1\"`, not `\"01\"`. All fields are required but `stated_offset_s`. Moments (`_us`) are microseconds since 1970-01-01 00:00 UTC.",
            ),
            (
                "mode",
                "`civil_to_utc`: from local time to UTC; give `local` and, if you know it, `stated_offset_s`, but not `utc_us`. `utc_to_civil`: from UTC to local time; give `utc_us`, but not the other two.",
            ),
            (
                "local",
                "The clock reading: `year`, `month` (1 to 12), `day`, `hour` (0 to 23), `minute`, `second` (0 to 59), `microsecond` (0 to 999999). All are required.",
            ),
            ("utc_us", "The moment to be turned into local time."),
            (
                "stated_offset_s",
                "The offset that the source itself gives with the clock reading, in seconds: `-21600` for Central Standard Time. Leave it out or write null if it gives none. If it is there, it decides, and `fold_rule` is not used: Chicago's 01:30 on 2026-11-01 is 06:30 UTC with `-18000` and 07:30 UTC with `-21600`, also when `fold_rule` is `earlier`. One that your table does not have for that reading is refused (238), also on an ordinary day.",
            ),
            (
                "fold_rule",
                "For a local time that occurs twice, when clocks go back, and has no `stated_offset_s`. `earlier`: take the first of the two, the one in daylight time. `require_source_offset`: refuse (238). Required even if it does not come into play.",
            ),
            (
                "gap_rule",
                "For a local time that never occurs, when clocks go forward. `refuse`: always refuse (238). `source_offset`: accept it if `stated_offset_s` is the offset right before or right after the change, else refuse (238). Required even if it does not come into play.",
            ),
            (
                "support_start_us, support_end_us",
                "The span for which your table is right. The start counts, the end does not. A moment outside is refused (171). The example spans the UTC year 2026.",
            ),
            (
                "initial_offset_s",
                "Local time less UTC, in seconds, at the start of the span; negative in the Americas: `-21600` is six hours behind. From -86399 to 86399.",
            ),
            (
                "transitions[]",
                "Every clock change inside the span, in order of time and none at its very start; `[]` if there is none. `at_us`: the moment in UTC. `offset_after_s`: the offset from that moment on. In the example 2026-03-08 08:00 UTC, when Chicago goes to `-18000`, and 2026-11-01 07:00 UTC, when it goes back to `-21600`. A change that is missing here is not noticed: the answer is then an hour off.",
            ),
            (
                "zone, tzdb",
                "Labels: the zone's name, and where the clock changes come from, such as an edition of the tz database. Any text, not empty and without a space at either end (237). They are not looked up.",
            ),
            (
                "site_namespace",
                "A whole number from 1 to 18446744073709551615 that stands for your site. Take any, such as `1`. Only `table_digest` depends on it.",
            ),
        ],
    ),
    (
        &["FMT-TIME-PROJECT-OUT-1"],
        &[
            (
                "the_answer",
                "For `civil_to_utc` it is `utc_us`, microseconds since 1970-01-01 00:00 UTC. For `utc_to_civil` it is `local`, the clock reading, with its date in `civil_date`. All of them are there in both modes.",
            ),
            (
                "offset_seconds",
                "The offset that was used, local time less UTC, in seconds. Where a clock time occurs twice, it shows which of the two was taken.",
            ),
            (
                "civil_date, civil_month",
                "The local date, as in `2026-11-01`, and its month, as in `2026-11`. In the evening the UTC date can be a day later.",
            ),
            (
                "source_resolved_gap",
                "True only if the clock reading never occurred and was accepted because of `stated_offset_s`. `local` then still shows that reading.",
            ),
            (
                "table_digest",
                "A digest of your `zone`, `tzdb`, span, offsets, clock changes, both rules and `site_namespace`. Equal digests mean the same table.",
            ),
            (
                "other fields",
                "`mode`, `zone` and `tzdb_version` (your `tzdb`) are repeated. `input_digest`: the BLAKE3 digest of your file. `schema` is `fconc.time.project.out.v1`. `scope` is always `SimPinnedCivilTime`: only your table was used. `limitations` says so at length.",
            ),
        ],
    ),
    (
        &["FMT-BATCH-WATER-IN-1"],
        &[
            (
                "general",
                "Weights are kilograms for the whole batch, written as decimals, 0 or more. Every option is required but `--events`; write 0 for what the batch does not have. A water source that is left out is refused (198), because the ratio would be too low without it.",
            ),
            (
                "--cementitious-kg",
                "Cement and other cementitious materials (fly ash, slag, silica fume) as batched, above 0.",
            ),
            (
                "--metered-kg, --ice-kg",
                "Metered liquid water, without the sources that have an option of their own; and ice.",
            ),
            ("--admixture-water-kg", "The water in the liquid admixtures, not their whole weight."),
            (
                "--wash-water-kg, --wash-solids-kg",
                "Wash water left in the drum, and the solids in it. The solids count neither as water nor as cementitious material; they are only passed on to `wash_solids`.",
            ),
            (
                "--aggregates",
                "One entry for each aggregate, with `;` between them (put the whole in quotes for the shell), or `none`. Each is `oven_dry_kg:moisture:absorption`: the oven-dry weight (the damp weight on the scale divided by 1 + moisture), all the water in it, and its absorption, both as fractions of the dry weight: 4% is `0.04`. More than 1 is refused (exit 2).",
            ),
            (
                "--uptake",
                "For aggregate drier than its absorption. `immediate`: it takes all that it lacks from the liquid water at batching, and if there is too little, that is refused (226). `delayed`: it takes only what `uptake` events say. `dosage_w_cm` is the same either way.",
            ),
            (
                "--events",
                "What happens later, in order, with `;` between. `melt:KG` turns ice into liquid. `bind:KG` binds liquid water in hydration. `bleed:KG` and `evaporate:KG` take liquid water away. `uptake:N:KG` moves it into aggregate number N, counted from 1, at most what that still lacks. More than there is, is refused (226). None of these changes `dosage_w_cm`.",
            ),
            (
                "--events, field:RECORD:AUTHORITY:KG",
                "Water added on site, above 0. RECORD and AUTHORITY are any texts without `:` and `;`: which record says so and who allowed it. It raises `dosage_w_cm`. Whether it was allowed, or too much or too late, is not checked. The same record given again counts once; with another amount or authority it is refused (107).",
            ),
        ],
    ),
    (
        &["FMT-BATCH-WATER-OUT-1"],
        &[
            (
                "the_answer",
                "`dosage_w_cm`: the ratio of water to cementitious material, `numerator` divided by `denominator`: 9 and 20 are 0.45. It is `dosage_water` divided by `--cementitious-kg`.",
            ),
            (
                "dosage_water",
                "The water that counts: metered, ice, admixture and wash water plus `aggregate_correction` plus all `field` additions. All weights here are kilograms (`unit` `kg`).",
            ),
            (
                "aggregate_correction",
                "Water that the aggregates bring beyond their absorption: dry weight times (moisture less absorption), summed. Negative if they are drier than saturated surface-dry and take water away.",
            ),
            (
                "total_water",
                "All water in the batch, also that in the pores of the aggregates. It equals the sum of `phases`.",
            ),
            (
                "phases",
                "Where the water is after the last event. `mobile`: liquid. `absorbed`: in the pores of the aggregates. `ice`: not melted. `bound`: chemically bound. `bleed`: bled out. `evaporated`: gone into the air, but still counted here.",
            ),
            ("wash_solids", "Your `--wash-solids-kg`, unchanged. It is not water."),
            (
                "scope, limitation",
                "`Sim`: calculated from your numbers. The ratio describes the mix; it is no statement about strength.",
            ),
        ],
    ),
    (
        &["FMT-KILN-CLINKER-IN-1"],
        &[
            (
                "general",
                "All seven options are required. The six percentages are parts of the dry clinker's mass, from 0 to 100, as decimals: 65.5% is `65.5`. A `0.655` is not caught; it counts as 0.655%.",
            ),
            (
                "--route",
                "`h3`: the factor by Equation H-3 of EPA's greenhouse gas reporting rule for cement plants (40 CFR part 98, subpart H), with 0.785 for lime and 1.092 for magnesia. `carbonate-model`: from the molar masses of limestone (CaCO3) and magnesite (MgCO3), with the heat to split them. They are two ways to the same CO2; use one.",
            ),
            ("--cao-pct", "All CaO in the clinker, as in its oxide analysis."),
            (
                "--cao-residual-pct",
                "The part of `--cao-pct` that is still bound to CO2 because it was not calcined, given as CaO, not as CaCO3. 0 if there is none.",
            ),
            (
                "--cao-noncarbonate-pct",
                "The part of `--cao-pct` that came into the kiln without CO2, for example in slag or in the ash of the fuel. `kiln ash` gives the ash's part as `from_ash`. 0 if there is none.",
            ),
            ("--mgo-pct, --mgo-residual-pct, --mgo-noncarbonate-pct", "The same three for MgO."),
            (
                "limits",
                "For each oxide the last two together are at most the first; CaO, MgO and the CO2 still bound are together at most 100. Otherwise it is refused (184, exit 8).",
            ),
        ],
    ),
    (
        &["FMT-KILN-CLINKER-OUT-1"],
        &[
            (
                "the_answer",
                "Tonnes of CO2 for one tonne of clinker, `numerator` divided by `denominator`: `result.process_factor` with route `h3`, `result.gross_co2` with `carbonate-model`. It is the CO2 out of the minerals only: not from fuel, not from dust that leaves the kiln, not from organic carbon in the raw meal.",
            ),
            (
                "result, route h3",
                "`cao_term`: (CaO less residual less noncarbonate) divided by 100, times 0.785. `mgo_term`: the same for MgO, times 1.092. `process_factor`: their sum.",
            ),
            (
                "result, route carbonate-model",
                "`calcite_co2` and `magnesite_co2`: CO2 from CaCO3 and from MgCO3. `gross_co2`: their sum, before any capture. `calcite_reaction_heat` and `magnesite_reaction_heat`: the heat to split the two at 25 °C, in GJ for one tonne of clinker. That is not the kiln's heat use.",
            ),
            (
                "other fields",
                "`route`: yours. `basis`: always one tonne of clinker. `unit`: the unit of each number. `scope` `Sim` and `limitation`: a calculation from your numbers, not a report to EPA.",
            ),
        ],
    ),
    (
        &["FMT-KILN-CALCINE-IN-1"],
        &[
            ("general", "All five options are required. Decimals, 0 or more."),
            (
                "--calcite-kg, --magnesite-kg",
                "Kilograms of pure CaCO3 and pure MgCO3 in the feed, not of limestone or raw meal.",
            ),
            (
                "--calcite-extent, --magnesite-extent",
                "How much of each is calcined, as a fraction from 0 (nothing) to 1 (all).",
            ),
            (
                "--capture-fraction",
                "The share of the CO2 set free that is captured, from 0 to 1. All of it counts as stored. A fraction outside 0 to 1 is refused (184, exit 8).",
            ),
        ],
    ),
    (
        &["FMT-KILN-CALCINE-OUT-1"],
        &[
            (
                "the_answer",
                "`co2` in kilograms, `numerator` divided by `denominator`. `unit` is always `kg`. `gross`: all CO2 set free. `stack`: what goes up the stack. `stored`: what was captured. The last two add up to the first.",
            ),
            (
                "solids",
                "What is left, in kilograms. `unreacted_calcite`, `unreacted_magnesite`: CaCO3 and MgCO3 that were not calcined. `cao`, `mgo`: the lime and magnesia that were made.",
            ),
            (
                "carbon",
                "The same as carbon (C, not CO2), in kilograms. `residual`: still in the solids. `stack` and `stored`: in the two streams of CO2. The three add up to the carbon of the feed.",
            ),
            ("scope, limitation", "`Sim`: calculated from your numbers. CO2 from fuel is not in it."),
        ],
    ),
    (
        &["FMT-EVIDENCE-DERIVE-IN-1"],
        &[
            (
                "what_for",
                "How sure may a number be called that was made from other numbers? You say what kind of evidence the inputs are and what was done with them. The program looks at no data; it only applies the rule.",
            ),
            (
                "--inputs",
                "One or more classes with commas and no spaces between, spelled exactly so. `Measured`: observed. `Derived`: calculated from evidence. `ModelledCalibrated`: from a model that was checked against data. `ModelledUncalibrated`: from a model that was not. `Transferred`: taken over from another place or case. `Elicited`: an expert's judgment. `Assumed`: assumed. `Assertion`: a bare statement, or text read out by a program and not checked.",
            ),
            (
                "order of the classes",
                "From strong to weak: `Measured`, `Derived`, `ModelledCalibrated`; then `ModelledUncalibrated`, `Transferred` and `Elicited` side by side; then `Assumed`; then `Assertion`. Two different ones of the three that stand side by side give `Assumed`, not one of the two.",
            ),
            (
                "--transform",
                "What was done with the inputs; each has a best class that it can give. `copy`, `exact-conversion` (of units): `Measured`. `arithmetic`, `aggregation`, `regulatory-formula`, `estimated-bridge` (an estimated conversion): `Derived`. `model-calibrated`: `ModelledCalibrated`. `model-uncalibrated`: `ModelledUncalibrated`. `transfer`: `Transferred`. `elicitation`: `Elicited`. `assumption`: `Assumed`. `extraction` (text read by a program): `Assertion`.",
            ),
        ],
    ),
    (
        &["FMT-EVIDENCE-DERIVE-OUT-1"],
        &[
            (
                "the_answer",
                "`output_class`: the best class that the result may have. It is the weaker one of `ceiling` and `weakest_input`, or `Assumed` if neither is weaker.",
            ),
            ("ceiling", "The best class that this `--transform` can give, however good the inputs are."),
            (
                "weakest_input",
                "The class of the inputs taken together. It can be `Assumed` although none of them is: `ModelledUncalibrated` with `Transferred`, for example.",
            ),
            (
                "binding_constraint",
                "Which of the two decided. `TransformCeiling`: what was done. `InputEvidence`: the inputs. `Both`: they are the same class. `IncomparableMeet`: they stand side by side and neither is weaker, so the result is `Assumed`.",
            ),
            (
                "transform",
                "What you named, in `kind`. For the two models `kind` is `Model`, with `validated` true for `model-calibrated` and false for `model-uncalibrated`.",
            ),
            (
                "other fields",
                "`inputs`: yours. `rule`: the rule in short; `meet` means the weaker of two, or `Assumed` for two that stand side by side. `scope` is always `HypotheticalEvidence` and `limitation` says why: nobody checked that the inputs are what you called them.",
            ),
        ],
    ),
    (
        &["FMT-DISPATCH-PLAN-IN-1"],
        &[
            (
                "formats",
                "Six values of `schema`. If you know drive times and want to know which truck to load when, take `fconc.dispatch.routes.v1`. In every format the program picks trips so that the most cubic yards of whole pours are served.",
            ),
            (
                "fconc.dispatch.plan.v1",
                "You know every time of each possible trip and list them as `alternatives`; the program only picks among them.",
            ),
            (
                "fconc.dispatch.routes.v1",
                "You know drive times, loading and unloading times, and when each truck could start to load. The program works out the trips, drops those that miss a shift or a pour window, and picks. Adds `routes` and `shifts`; no `alternatives`.",
            ),
            (
                "fconc.dispatch.ticketed-routes.v1",
                "Adds `tickets`: the time and drum turn limits of each pour. Trips that would unload too late are dropped.",
            ),
            (
                "fconc.dispatch.load-qualified-routes.v1",
                "Adds `route_segments` and `load_evidence`: a weight check for every possible trip. Trips without a passing check are dropped.",
            ),
            (
                "fconc.dispatch.return-qualified-routes.v1",
                "Adds `returned_inventory`: which trucks still carry returned concrete. They get no new load.",
            ),
            (
                "fconc.dispatch.driver-qualified-routes.v1",
                "Adds `driver_clocks` and `driver_assignments`: who would drive each possible trip, and their hours so far. Only plans that keep every driver within the hours of service rules are taken.",
            ),
        ],
    ),
    (
        &["FMT-DISPATCH-SIMULATE-IN-1"],
        &[
            (
                "formats",
                "Five values of `schema`. Format 1 makes a new plan after each piece of news. Formats 2 to 5 keep one plan and show what delays, outages and cancellations do to it.",
            ),
            (
                "1. fconc.dispatch.simulate.v1",
                "`initial` (a `fconc.dispatch.plan.v1` file), `until_us`, `events`, `budget`. For new orders, withdrawn orders, new bookings.",
            ),
            (
                "2. fconc.dispatch.simulate.routes.v1",
                "`snapshot` (a `fconc.dispatch.routes.v1` file) and what goes wrong in the day. For the real times of each truck.",
            ),
            (
                "3. fconc.dispatch.simulate.ticketed.v1",
                "`simulation` (format 2), `tickets`: time and drum turn limits, checked at departure and at the start of unloading.",
            ),
            (
                "4. fconc.dispatch.simulate.load-qualified.v1",
                "`simulation` (format 3), `route_segments`, `load_evidence`: a weight check when a truck leaves.",
            ),
            (
                "5. fconc.dispatch.simulate.driver-qualified.v1",
                "`simulation` (format 4), `driver_clocks`, `driver_assignments`: hours of service, checked before loading, departure and drive back.",
            ),
        ],
    ),
    (
        &["FMT-DISPATCH-REPLAN-IN-1"],
        &[
            (
                "formats",
                "Two values of `schema`, with the same fields. You supply the timetable in force and, for each piece of news, the whole situation as it then stands (`scenario`). The program keeps started trips and plans the rest again.",
            ),
            (
                "fconc.dispatch.replan.v1",
                "Every situation (`initial` and each `scenario`) is a `fconc.dispatch.plan.v1` file: you list every possible trip with all its times.",
            ),
            (
                "fconc.dispatch.qualified-replan.v1",
                "Every situation is a file of one and the same `schema`: `fconc.dispatch.load-qualified-routes.v1`, `fconc.dispatch.return-qualified-routes.v1` or `fconc.dispatch.driver-qualified-routes.v1`. Trips are worked out from drive times, with ticket and weight checks; the second adds returned concrete, the third also driver hours. Plain `fconc.dispatch.routes.v1` is not taken.",
            ),
        ],
    ),
    (
        &["FMT-DISPATCH-ECONOMICS-IN-1"],
        &[
            (
                "format",
                "One format, `fconc.dispatch.economics.v1`: `simulation` is a whole file for `dispatch simulate`, `contract` says what each load costs when it goes wrong. The simulation may be `fconc.dispatch.simulate.routes.v1` (no checks), `.ticketed.v1`, `.load-qualified.v1` or `.driver-qualified.v1`; `fconc.dispatch.simulate.v1` is not taken. Take the first unless you also need ticket, weight or driver checks.",
            ),
            (
                "simulation",
                "The fields of the plain case are explained below. The wrappers are explained by `fconc robot-docs dispatch simulate`: `tickets` (`edition`, `source`, `anchor`, `assessment`, `limit_min`, `limit_revs`, `valid_from_us`, `valid_until_us`, `first_contact`, `readings`, `release_forecast` with `to_discharge_revs` and `stated_anchor_revs`), `load_evidence` (`observed_at_us`, `available_at_us`), `driver_clocks` (`history`, `staffed_until_us`, `standby_max_air_miles`) and `driver_assignments` (`max_air_miles`).",
            ),
        ],
    ),
    (
        &[
            "FMT-DISPATCH-PLAN-IN-1",
            "FMT-DISPATCH-SIMULATE-IN-1",
            "FMT-DISPATCH-REPLAN-IN-1",
            "FMT-DISPATCH-ECONOMICS-IN-1",
        ],
        &[
            (
                "numbers_and_ids",
                "Whole numbers and moments are decimal integers in quotes: `\"8\"`, not `8`. Weights, miles, money and factors may also be `\"0.5\"` or a reduced `{\"numerator\":\"1\",\"denominator\":\"3\"}`. An unknown or missing field refuses the file. Ids are any text of your own, spelled the same everywhere. `evidence` is your own words on where a fact comes from; nobody checks them.",
            ),
            (
                "times",
                "All `..._us` fields are microseconds: 1 minute is `\"60000000\"`, 1 hour `\"3600000000\"`. Moments count from any zero that you choose (midnight, say), the same in the whole file; they may be negative.",
            ),
            ("as_of_us", "The moment of the decision. No new trip starts to load before it."),
            (
                "resources[]",
                "Plants, trucks and pumps, at most 512: `id`; `kind` `plant`, `truck` or `pump`; `slots`, uses at once: 1 or more for a plant (its loading points), always `\"1\"` for a truck or pump. A `pump` stands for the unloading place: for a site without a pump truck, enter the site itself as one.",
            ),
            (
                "commitments[]",
                "Bookings that already stand, at most 512, `[]` if none: `resource`, `start_us` before `end_us`, `slots` taken; more at once than the resource has is refused (866). One use may start at the very moment another ends.",
            ),
            (
                "pours[]",
                "At most 128 jobs with 256 loads in all: `id`; `pump`; `opens_us`, before which no load starts to unload; `closes_us`, by which all unloading must have ended (exactly then passes; if you know until when a truck may arrive, add its `unloading_us`); `max_gap_us`, the longest pause between the end of one load and the start of the next, null for no limit; `loads`, 1 to 64, unloaded in the listed order. A pour is planned whole or not at all.",
            ),
            (
                "pours[].loads[]",
                "`id`, `volume_yd3` (whole cubic yards above 0) and either `alternatives` or the fields for drive times below.",
            ),
        ],
    ),
    (
        &["FMT-DISPATCH-PLAN-IN-1", "FMT-DISPATCH-SIMULATE-IN-1", "FMT-DISPATCH-REPLAN-IN-1"],
        &[(
            "pours[].loads[].alternatives[]",
            "Only in `fconc.dispatch.plan.v1`: the possible trips of the load; may be `[]`. `id`, `plant`, `truck` and, in this order, `batch_us` (loading starts), `depart_us`, `discharge_us` (unloading starts), `finish_us` (it ends), `return_us` (truck free again). The plant is taken up to `depart_us`, the pump from `discharge_us` to `finish_us`, the truck all the time.",
        )],
    ),
    (
        &[
            "FMT-DISPATCH-PLAN-IN-1",
            "FMT-DISPATCH-SIMULATE-IN-1",
            "FMT-DISPATCH-REPLAN-IN-1",
            "FMT-DISPATCH-ECONOMICS-IN-1",
        ],
        &[
            (
                "pours[].loads[], drive times",
                "`batching_us` loading and `unloading_us`, both above 0; `washout_us` washing at the site after unloading, 0 or more: it holds the truck, not the pump. `site_holds_us`: 1 to 32 extra waits before unloading that the program may try, `[\"0\"]` for none (waiting for `opens_us` is automatic). `eligible[]`: which `truck` may take the load by which `route`; `max_yd3` is the largest load for that pair.",
            ),
            (
                "routes[]",
                "`id`, from `plant` to `pump`, `outbound_us` drive to the site, `inbound_us` drive back, 0 or more.",
            ),
            (
                "shifts[]",
                "One per truck: `truck`, its home `plant`, `turnaround_us` (time at the plant after each return, 0 or more), `end_us` (it must be ready again by then; exactly then passes), `batch_starts_us`: moments at which it could start to load, at most 512, one by one, or in equal steps as `{\"from_us\": \"0\", \"to_us\": \"7200000000\", \"every_us\": \"300000000\"}`, every 5 minutes for 2 hours. The program picks only among these: give every start that you would accept.",
            ),
            (
                "how_a_trip_is_timed",
                "Loading, drive, wait for `opens_us` if early, extra wait, unloading, washout, drive back, turnaround. The plant is taken only during loading. More than 65,536 pairs of start and extra wait, or 2,048 trips that fit, are refused (606).",
            ),
        ],
    ),
    (
        &["FMT-DISPATCH-PLAN-IN-1", "FMT-DISPATCH-REPLAN-IN-1"],
        &[
            (
                "tickets[]",
                "One per `pour`. `edition` such as `C94-24`; `source`, who set the limits: `purchaser`, `producer-set` or `specification`; `anchor`, when minutes and turns start to count: `first-contact` (water meets cement), `departed`, `arrived`, `pour-started` (this load starts to unload); `assessment`: judged at `start` or `finish` of unloading; `limit_min` minutes and `limit_revs` drum turns, 0 to 65535, null for no such limit but not both. Exactly at the limit passes. Departure and the judged moment must lie at or after `valid_from_us` and before `valid_until_us`.",
            ),
            (
                "tickets[].materials[]",
                "One per `load`. `first_contact`: `\"batch_start\"`, or `{\"at_us\":...}` if water met cement at a known moment. `turn_forecasts[]`: expected drum turns per possible trip, may be `[]` without `limit_revs`; with it a trip without a row is dropped.",
            ),
            (
                "tickets[].materials[].turn_forecasts[]",
                "Names the trip by `route`, `truck`, `batch_us`, `added_site_hold_us` (one of `site_holds_us`) and gives `departure_revs` (count at departure), `to_assessment_revs` (turns from then to the judged moment), `stated_anchor_revs` (count at the anchor: needed with `limit_revs` for `arrived` and `pour-started`, else null). A row that fits no trip refuses the file (606).",
            ),
            (
                "load_evidence[]",
                "One row per possible trip (named by `pour`, `load`, `route`, `truck`, `batch_us`, `added_site_hold_us`) with `volume_yd3` and `audit`. A trip without a row is dropped (103); a row that fits no trip refuses the file (606).",
            ),
            (
                "returned_inventory",
                "A whole `fconc.load.returns.v1` file (see `fconc robot-docs load returns`). After its last event its clock must stand at the plan's `as_of_us`, and its trucks must all be in `resources`. A truck that still holds a returned, quarantined or reassigned lot gets no new load (866). If no truck holds any: the same `as_of_us`, `opening_lots` `[]`, `events` `[]`.",
            ),
            (
                "keys of returned_inventory",
                "`money` (`currency`, `nominal_year`, `basis`). `opening_lots[]`, what is in the drums at the start: `source_load`, `source_ticket`, `job`, `truck`, `source_mass_ug` (whole load), `mass_ug` (left, in micrograms), `physical_water_ug`, `density_kg_m3`, `density_evidence`, `first_contact_us`, `reading` (`at_us`, `revolutions`), `fresh_until_us`, `max_revolutions`, `freshness_evidence`, `reason`, `source_evidence`, `scm_lots`, `additions`, `reuse_authority`, `carrying_cost_quanta`. `events[]`, what then happened: `kind`, `lot`, `child` (new lot), `purpose`, `destination`, `authority` (with `max_mass_ug`), `charge` (`job`, `quanta`), `wash_water`.",
            ),
            (
                "driver_clocks[]",
                "One per driver, at most 128: `clock`, whose `as_of_us` is the plan's, and `available[]`: spans `start_us` to `end_us` in which the driver may be sent out. A span lies at or after `as_of_us`, inside the clock's `coverage`, only where its `segments` say `OnDuty`, and overlaps no other.",
            ),
            (
                "driver_assignments[]",
                "Who would drive a possible trip: the trip (`pour`, `load`, `route`, `truck`, `batch_us`, `added_site_hold_us`), `driver`, `max_air_miles` (farthest from the reporting place, or null), `evidence`. One driver per possible trip. A trip without a row, or not wholly inside the driver's `available` time from loading to ready again, is not used (105). The drives out and back count as driving, the rest of the trip as on duty.",
            ),
        ],
    ),
    (
        &[
            "FMT-DISPATCH-PLAN-IN-1",
            "FMT-DISPATCH-SIMULATE-IN-1",
            "FMT-DISPATCH-REPLAN-IN-1",
            "FMT-DISPATCH-ECONOMICS-IN-1",
        ],
        &[
            ("route_segments[]", "One row per `route`: `segments`, 1 to 512 names of road pieces in driving order."),
            (
                "load_evidence[].audit",
                "A whole `fconc.load.limits.v1` file (see `fconc robot-docs load limits`), made for this trip: in `context`, `vehicle` is the truck, `at_us` the departure, `route_segments` the route's `segments`. A `permit` must cover them from departure to arrival. Other keys: `units` (`mass`, `spacing`, `volume`), `axle_count`, `route_rule`, `gross` (`tare`, `batches`, `retained`, `fuel_water`, each with `value` and `uncertainty`), `required_constraints`, `constraints[]` (`rule`, `precedence`, `limit`, `rounding`, `tie`, `table_edition`, `spacing_ft`, `spacing_convention`, `observation`, `permit`).",
            ),
            (
                "driver_clocks[], the hours",
                "`clock` (or `history`) is a whole `fconc.driver.clocks.v1` file (see `fconc robot-docs driver clocks`): `coverage` from `start_us` to `end_us`, all of it filled by `segments[]` with their `duty`; `rule`, `cycle`, `carrier_day_origin_us`, `records_evidence`, `reporting_location`, `short_haul`, `ready_mixed`, `construction_restart`.",
            ),
        ],
    ),
    (
        &["FMT-DISPATCH-SIMULATE-IN-1"],
        &[
            (
                "events[] (format 1)",
                "At most 256, in time order: `id` (each once), `at_us` from `as_of_us` to `until_us`, `kind`. `release_order`: a new pour in `order`, written like one of `pours`; it goes behind the others. `cancel_unstarted`: `pour`; its loads that have not started are dropped. `block_resource`: `commitment`, written like one of `commitments`, not starting before `at_us`. A new plan is made at the start, after news and when a booking ends.",
            ),
            (
                "budget (format 1)",
                "`max_records` (0 to 16384 happenings), `max_decisions` (0 to 64 plans): when one is used up the run stops there with exit 4.",
            ),
        ],
    ),
    (
        &["FMT-DISPATCH-SIMULATE-IN-1", "FMT-DISPATCH-ECONOMICS-IN-1"],
        &[
            (
                "snapshot, strategy, until_us",
                "`snapshot`: the situation at the start; its plan is made without knowing what follows and stays as it is. `strategy`: `insertion` plans pour by pour, `repair` then also tries exchanges for more cubic yards. `until_us`: the last moment that is played, itself included.",
            ),
            (
                "delays[]",
                "Optional. One row per load: `pour`, `load` and the time to add to `batching_us`, `outbound_us`, `unloading_us`, `inbound_us`: all four, 0 or more.",
            ),
            (
                "outages[]",
                "Optional: `id`, `resource`, `start_us`, `end_us`. Work that needs it pauses and goes on at `end_us`.",
            ),
            (
                "cancellations[]",
                "Optional: `pour`, `at_us` (`as_of_us` or later), one per pour. Loads not yet started are dropped; unloading that has begun is finished. A truck that is loading or loaded comes back with its concrete and is not used again.",
            ),
            (
                "desk_ranks[], max_events, max_work",
                "Optional. `pour` and `rank`: when two loads want the same plant or pump at one moment, the lower rank goes first; 0 if not given. `max_events` (16384 if not given) and `max_work` (2000000) stop a long run with exit 4.",
            ),
            (
                "how_the_day_is_played",
                "No load starts before its planned `batch_us`; a truck takes its loads in the planned order. It also waits for the end of the last booking in `commitments` on that truck, even one after the trip. A load that can no longer be unloaded by `closes_us`, or whose pause after the load before it has passed `max_gap_us`, is stopped; so are the later loads of that pour. The end of the shift is not checked again.",
            ),
        ],
    ),
    (
        &["FMT-DISPATCH-SIMULATE-IN-1"],
        &[
            (
                "tickets[] (format 3)",
                "One row per load of every pour: `pour`, `load`; `edition` such as `C94-24`; `source` `purchaser`, `producer-set` or `specification`; `anchor`, when the count starts: `first-contact` (water meets cement), `departed`, `arrived`, `pour-started`; `assessment` only `start` (of unloading); `limit_min` minutes, `limit_revs` drum turns, one may be null, exactly at the limit passes; `valid_from_us` up to before `valid_until_us`; `first_contact` `\"batch_start\"` or `{\"at_us\":...}`.",
            ),
            (
                "tickets[].readings, release_forecast",
                "Drum turns; both may be null without `limit_revs`. `readings`: the counts `departure_revs`, `arrival_revs`, `discharge_revs` (start of unloading), never falling. `release_forecast`, expected at departure: `to_discharge_revs` (turns until unloading starts), `stated_anchor_revs` (count at the anchor, for `arrived` and `pour-started`; else null).",
            ),
            (
                "load_evidence[] (format 4)",
                "At most one row per load: `pour`, `load`, `route`, `volume_yd3`, `observed_at_us` (weighed, after loading), `available_at_us` (known), `valid_until_us`, `audit`, whose `at_us` is the moment at which the truck really leaves. The row must be known by then and still valid. Without a passing row the truck stays at the plant (103, 104).",
            ),
            (
                "driver_clocks[] (format 5)",
                "One per driver: `history`, which ends at `as_of_us` of the snapshot; `staffed_until_us`: until then idle time counts as on duty, and a drive that would end later is refused; `standby_max_air_miles` or null; `evidence`. No rest is added by itself.",
            ),
            (
                "driver_assignments[] (format 5)",
                "One per load: `pour`, `load`, `driver`, `truck` and `route` as the plan picks them, `max_air_miles` or null, `evidence`. Without a row the load is not started (105). A driver stays with the truck until it is ready.",
            ),
        ],
    ),
    (
        &["FMT-DISPATCH-REPLAN-IN-1"],
        &[
            (
                "selection[]",
                "The timetable in force, one row per pour of `initial`: `pour` and `trips`, null if the pour waits, else one row per load: `load` and `alternative`, the name of the trip. In `fconc.dispatch.qualified-replan.v1` this is the `alternative` that `dispatch plan` gives in its `trips`. A timetable that does not work is refused (606).",
            ),
            (
                "revisions[]",
                "1 to 32 pieces of news in time order: `id` (each once), `scenario`, `freeze_until_us`, `frozen`. Each starts from the result of the one before.",
            ),
            (
                "revisions[].scenario",
                "The whole situation now, not only the change; its `as_of_us` is the moment of the news. New pours may be added; `commitments` may change. A pour of the timetable must stay, with the same `pump`, loads, order and volumes. Trips under way must still be listed unchanged as possible trips until the truck is back, or the pour is held; do not also book them in `commitments`. Trips whose truck is back may be left out.",
            ),
            (
                "what_is_kept",
                "Trips that have started by `as_of_us` are always kept. Also kept: trips that start before `freeze_until_us` (`as_of_us` or later; give `as_of_us` to keep only started ones) and those in `frozen[]` (`pour`, `load`; must be in the timetable, stays kept in later revisions). All others may move.",
            ),
            (
                "what_carries_over (qualified)",
                "`returned_inventory` keeps its `as_of_us`, `money` and `opening_lots` from the first file on; new `events` are added at the end. In `driver_clocks` no driver may go missing, `rule`, `cycle` and the like stay, elapsed `segments` stay as they were (with the driving that the kept trips brought), and `short_haul` only grows. The first timetable must keep the driver hours, or the file is refused (105). For a trip under way its start, route and truck must still stand in `shifts`, `routes` and `eligible`.",
            ),
        ],
    ),
    (
        &["FMT-DISPATCH-ECONOMICS-IN-1"],
        &[
            (
                "money",
                "All `..._quanta` are small fixed parts of the money unit: 1 USD, CAD, MXN or EUR is `\"1000000\"`, 1 JPY is `\"10000\"`. $3 for each minute late is `delay_quanta_per_us` `\"0.05\"`. `contract.money`: `currency` `USD`, `CAD`, `MXN`, `EUR` or `JPY`; `nominal_year` 1 to 9999 as a bare number; `basis` `mill_net`, `fob_plant`, `fob_port`, `delivered`, `net_of_freight` or `landed`: a label, nothing is converted.",
            ),
            (
                "contract.project, period",
                "`project`: 64 hexadecimal digits, may be made up. `period`: `start_us` at or before `as_of_us`, `end_us` after `until_us`.",
            ),
            (
                "contract.discounts[]",
                "What money at a later moment is worth now: `at_us`, `factor` above 0. The first is at `as_of_us` with factor `\"1\"`; times rise; in between a straight line. Let the last be at `until_us` or later: without a value for the end of the run the file is refused. For no discounting give two rows with factor `\"1\"`.",
            ),
            (
                "contract.terms[]",
                "One row per load, waiting ones included: `pour`, `load`, `promised_by_us` (inside `period`; unloading should have ended by then), `initial_service_quanta` (loss expected at the start), `delay_quanta_per_us` (per microsecond late), `unserved_quanta` (load never unloaded), `cancellation_quanta` (pour cancelled before that), `initial_return_quanta` (loss from returned concrete expected when loading starts), `return_quanta_per_yd3` (for each cubic yard that comes back). All 0 or more.",
            ),
            (
                "contract.payments[]",
                "What was really paid, `[]` if nothing: `id` and `entity` (who paid), each 64 hexadecimal digits, may be made up; `pour`, `load`; `component` `service` or `returned_material`; `at_us`; `quanta` whole, 0 or more; `class` `operating`, `investing`, `debt_financing`, `owner_transfer` or `tax`. One per load and component; it closes the item. Refused if paid before the outcome is final (606), or if the final loss was 0 (633).",
            ),
            (
                "contract.partial_payments[]",
                "Optional, with the same fields and `remaining_quanta`: what is still owed after it. The item stays open, also at 0. At most 512 payments of both kinds; no two for one item at one moment, none after the closing one.",
            ),
        ],
    ),
    (
        &["FMT-DISPATCH-PLAN-OUT-1"],
        &[
            (
                "the_answer",
                "`pours[]` is a plan: `status` `Scheduled` or `Waitlisted`; `trips[]` says for each load which `truck` to load at which `plant` and when (`batch_us`). `served_yd3` is what it serves. `repair.pours` is the same or a better plan: take it if `repair.gain_yd3` is above 0. `oracle.pours` serves the most that is possible if `oracle.status` is `Exact`, but its trips are not chosen to be early.",
            ),
            (
                "pours[].wait_reason",
                "`InfeasibleWithPriorBookings`: no way was found to serve the whole pour beside those planned before it, or a load has no usable trip at all (see `generation` and the `withheld` lists). `SearchLimit`: the search was cut short, a way may exist. Pours with `max_gap_us` are planned first, then in the order of the file.",
            ),
            (
                "oracle",
                "Tries all combinations if they are not too many. `combinations`; `gap_yd3`: cubic yards that `pours` misses, `relative_gap` as a share. With `OutsideEnumerationBudget` there were too many, and nothing is said about the best.",
            ),
            (
                "repair",
                "`exchanges[]`: which pour was `admitted` and which was `rerouted` for it (null if none). `oracle_gap_yd3`: what it still misses, null if not known. `budget_limited` true: the search was cut short. `policy` is the name of the method.",
            ),
        ],
    ),
    (
        &["FMT-DISPATCH-REPLAN-OUT-1"],
        &[(
            "the_answer",
            "`revisions[]`, one per piece of news; the last is the timetable now. In each, `pours[]` gives for every pour `status` and `trips[]` (when to load which `truck`: `batch_us`), `changes[]` what moved. `initial_pours` is the timetable that you gave.",
        )],
    ),
    (
        &["FMT-DISPATCH-SIMULATE-OUT-1"],
        &[(
            "the_answer",
            "Format 1: `executions[]`, what each started load did, and `decisions[]`, the plans on the way. Formats 2 to 5: `loads[]`, the `planned` and the `actual` times of each load, with `status` and `hold_reason`; `volume_balance` adds up the cubic yards. Exit 4: the run was cut short (formats 3 to 5: or the plan search); what stands there holds up to `stopped_at_us` (`as_of_us` in format 1).",
        )],
    ),
    (
        &["FMT-DISPATCH-ECONOMICS-OUT-1"],
        &[
            (
                "the_answer",
                "`totals`. `accounted_pv` is the whole loss in money of `as_of_us`: `actual_cash_pv` paid plus `open_liability_pv` still open. `actual_cash` is the cash without discounting. `outcomes[]` says per load and component whether the loss is final. Every amount has `major` (dollars, euros, yen; null if too large to write) and `quanta`, both as fractions.",
            ),
            (
                "totals, how they add up",
                "`recognized_pv` (losses expected at first) + `remeasurement_pv` (changes) + `release_pv` (dropped, 0 or negative) + `settlement_residual_pv` (paid plus still owed, less what was on the books) = `accounted_pv`. `reconciliation_residual` is 0.",
            ),
        ],
    ),
    (
        &[
            "FMT-DISPATCH-PLAN-OUT-1",
            "FMT-DISPATCH-SIMULATE-OUT-1",
            "FMT-DISPATCH-REPLAN-OUT-1",
            "FMT-DISPATCH-ECONOMICS-OUT-1",
        ],
        &[(
            "trips[]",
            "`load`, `volume_yd3`, `plant`, `truck`, `route`, `alternative` (name of the trip; made by the program it reads `4:road|2:T1@900000000+0`: route and truck, each after its number of letters, then the start and the extra wait); `batch_us` loading starts, `depart_us`, `arrive_site_us`, `discharge_us` unloading starts, `finish_us` unloading ends, `washout_done_us`, `back_at_plant_us`, `return_us` ready for the next load. `added_site_hold_us` is the extra wait.",
        )],
    ),
    (
        &["FMT-DISPATCH-PLAN-OUT-1", "FMT-DISPATCH-REPLAN-OUT-1"],
        &[
            (
                "trips[].ticket_forecast",
                "The ticket check of the trip: `assessment_us` the judged moment; `first_contact_us`; `physical_age_us` from first contact and `term_age_us` from the `anchor` to that moment; `term_revolutions` drum turns since the anchor; `remaining_us` and `remaining_revolutions` left under the limits. Null: no such limit or count.",
            ),
            (
                "generation",
                "Possible trips: `generated` were worked out. Left out: `above_payload` (load above `max_yd3`), `before_decision` (start before `as_of_us`), `outside_shift`, `outside_site_window` (not unloaded by `closes_us`).",
            ),
            (
                "ticket_qualification",
                "Trips `admitted`, dropped as over the limit (`overrun_101`) or for a missing or invalid ticket or count (`unsupported_102`); `withheld[]` names each with `refusal` and `reason`.",
            ),
            (
                "load_qualification",
                "`candidates[]`, one per possible trip: `identity`, `load_admitted` and `load_refusal` for the weight, `ticket_admitted` and `ticket_refusal`, `admitted` if both passed; `requested_volume_yd3` (load) against `supplied_volume_yd3` (your row, null without one); `findings[]`: `code`, `constraint`, `detail` of what does not fit the trip; `audit`, or `audit_error` if it could not be done. `load_withheld` and `withheld` count what failed.",
            ),
            (
                "return_qualification",
                "`candidates[]` adds `custody_admitted` and `custody_refusal` (866: `custody_truck` still holds concrete); `trucks[]` lists the `lots` in each truck; `inventory` is the answer of `load returns`; `continuity` shows how the record grew (`previous_observed_us`, `retained_events`, `opening_intake`, `subsequent_intake`). `retained_history`: the trip had already started. `custody_withheld` counts.",
            ),
            (
                "keys of inventory",
                "`lots[]`: `root` (first lot), `parent`, `created_by`, `created_at_us`, `volume_m3`, `physical_age_at_observation_us`, `assignment`, `status` (`output_kind`). `events[]`: `outcome`, `refusal`, `reason`, `replayed`, `observed_at_us`, `observation`, `receipt` (`consumed`, `created`, `received`, `charge`, `wash_water`). `charges`; `authorities[]` (`authority`, `used_mass_ug`); `unique_events`, `duplicate_events`, `refused_events`, `last_observed_us`.",
            ),
            (
                "inventory.balances",
                "`opening`, `received`, `active`, `terminal` in micrograms (`events[]` give the `amount`); `concrete_mass_residual_ug`, `contained_water_residual_ug`, `wash_water_residual_ug` are 0 when nothing is lost (`wash_water_in_ug`, `wash_water_out_ug`). Costs: `opening_carrying_cost_quanta`, `received_carrying_cost_quanta`, `active_carrying_cost_quanta`, `terminal_carrying_cost_quanta`, `carrying_cost_residual_quanta`, `incurred_cost_quanta`. `cost_totals_rounded` appears, as true, when the exact shares of many loads do not add up in 128 bits: active and terminal cost are then rounded load by load. `custody_history_complete` (`custody_history_scope`) speaks only of what you supplied; `inventory_completeness_authenticated` is false: nobody checked that all concrete is listed.",
            ),
            (
                "driver_qualification, driver_schedule",
                "`candidates[]`: `assignable`, or `refusal` and `reasons`. `baseline_drivers`: hours without the trips. `driver_schedule`: hours with the chosen trips: `admissible`, `admission_refusal`, `assignments[]`, `drivers[]` (one check per driver), `conflicts[]` in words. `binding_scope`, `binding_interpretation`, `hos_scope`, `audit_digest_scope`: fixed texts.",
            ),
        ],
    ),
    (
        &[
            "FMT-DISPATCH-PLAN-OUT-1",
            "FMT-DISPATCH-SIMULATE-OUT-1",
            "FMT-DISPATCH-REPLAN-OUT-1",
            "FMT-DISPATCH-ECONOMICS-OUT-1",
        ],
        &[
            (
                "keys of a weight check (audit)",
                "`verdict` `Compliant`, `NonCompliant` or `Indeterminate`; `admissible`, `admission_refusal`; `gross_lb` from `lower` to `upper`; per constraint `observed` and `limit`; for a `bridge` limit `axle_count`, `measured_spacing_ft`, `applied_spacing_ft`, `raw_lb`, `rounded_lb`, `table_edition`, `spacing_rounding`, `weight_rounding` (`increment`, `policy`, `residual`, `residual_convention`, `cause`).",
            ),
            (
                "keys of a driver check",
                "`evaluated_through_us`, `admissible`, `findings[]` (`kind`, `at_us`, `until_us`, `historical`, `observed_us`, `limit_us`, `detail`), `exceptions[]`. `at_decision` and `at_end`: `shift_start_us`, `driving_us`, `driving_since_break_us`, `driving_left_us` (of 11 hours), `window_left_us` (of 14), `cycle_on_duty_us`, `cycle_left_us` (of 60 or 70).",
            ),
            (
                "fixed words",
                "`conduct_scope`: which checks were made. `evaluation`, `rule_scope`, `limitation`, `input_digest_scope`: fixed texts. `permission_to_release` is always false: this is a calculation, no order to send a truck. `supplied`: your input.",
            ),
        ],
    ),
    (
        &["FMT-DISPATCH-SIMULATE-OUT-1", "FMT-DISPATCH-REPLAN-OUT-1"],
        &[
            (
                "decisions[] or revisions[]",
                "`complete_pour_yd3`: cubic yards of pours with every load planned or done; `discharged_yd3`: already unloaded; `warm_started_pours`: how many pours first kept their trips; `budget_limited`: the search was cut short; `dispatch_withheld` true: a started trip clashes with a new booking (or with driver hours), so nothing new is sent. `frozen[]`: kept trips and `reason` (`Started`, `Completed`, `Explicit` you named it, `Imminent` before `freeze_until_us`). `changes[]`: `previous` trip and its `replacement`, null if none.",
            ),
            (
                "pours[].status, holds[]",
                "`Scheduled`, `Completed`, `Waitlisted` (with `wait_reason`) or `Held`: it has a kept trip but cannot be planned to its end, or nothing new is sent. `holds[]`: `reason` and `detail`.",
            ),
        ],
    ),
    (
        &["FMT-DISPATCH-SIMULATE-OUT-1"],
        &[(
            "format 1",
            "`stop`: `Complete`, `RecordBudget` or `DecisionBudget` (then `pending_at_us` is the first moment not done). `executions[].phase`: `Batching`, `Released` (under way), `Discharging`, `Returning`, `Returned`; `elapsed_since_batch_us`. `returned_yd3`: loads whose truck is back, not returned concrete. `work`: `records` and `decisions` used. `trace[]`: all happenings.",
        )],
    ),
    (
        &["FMT-DISPATCH-SIMULATE-OUT-1", "FMT-DISPATCH-ECONOMICS-OUT-1"],
        &[
            (
                "stop",
                "`Complete`: every load came to an end; `Horizon`: `until_us` reached; `Blocked`: loads are open but nothing more can happen. Exit 4: `EventLimit`, `WorkLimit`. `stopped_at_us`: the last moment played.",
            ),
            (
                "loads[].status",
                "`Unselected` (not in the plan), `Waiting`, `Batching`, `AwaitingRelease` (loaded, at the plant), `Outbound`, `AtSite`, `Discharging`, `Washout`, `AwaitingReturn`, `Inbound`, `Turnaround`, `Delivered`, `Retained` (truck at the plant, still full, not used again), `Cancelled`, `Held` (never loaded), `DriverHeld` (at the site, driver may not drive back).",
            ),
            (
                "loads[].hold_reason",
                "`Cancelled`; `WindowClosed`: too late for `closes_us`; `ContinuityLost`: pause above `max_gap_us`; `PredecessorUndelivered`: a load before it failed; `ExternalCommitment`: truck booked too long. A check failed: `ReleaseRefused` at departure (ticket, weight, driver), `DischargeRefused` at unloading (ticket), `DriverRefused` before loading or driving back.",
            ),
            (
                "loads[].actual",
                "Real moments, named as in `trips`; `ready_us`: truck free again. Null: has not happened.",
            ),
            (
                "volume_balance",
                "Cubic yards: `requested_yd3` = `delivered_yd3` + `retained_yd3` (loaded, not unloaded, also those on the way) + `unbatched_yd3`. `selected_yd3`: in the plan.",
            ),
            (
                "planning",
                "The plan before the day: `scheduled_yd3`, `exact_optimum_yd3` (the most possible, null if not worked out), `budget_limited` (search cut short), `objective`, `pours`. Fixed rules: `execution_model`, `execution_policy` (`same_tick_precedence`, `queue_order`).",
            ),
            ("events[]", "All happenings: `sequence`, `at_us`, `kind`, `resource`, `detail` (reason, outage or pour)."),
            (
                "ticket_checks[]",
                "`stage` `Release` or `Discharge`; `accepted`, or `refusal` and `reason`; `source_event`: its `sequence` in `events`; `clock`: `first_contact_us`, `stated` (the anchor); `reading`: `revolutions` then; `assessment_us`: judged moment; `prediction`: `arrival_us` and more, expected at departure; `margins`: age from first contact (`physical_age_us`) and from the anchor (`term_age_us`, `term_revolutions`), what is left (`remaining_us`, `remaining_revolutions`). `ticket_contracts`: your tickets.",
            ),
            (
                "load_checks[], driver_checks[]",
                "`admitted`, or `refusal` and `findings`; `audit` or `audit_error`. Weight: `batch_completed_us`, `predicted_arrival_us`, `requested_volume_yd3`. Driver: `stage` `Batch`, `Release` or `Return`; the next drive, `predicted_driving_start_us` to `predicted_driving_end_us`; `effective_clock`: hours used. `ignored_short_haul_starts_us`: short-haul claims not used, as their return lay ahead. `driver_states[]`: `observed_clock` at the end, `occupied_by`: with which load.",
            ),
            (
                "fixed words of the checks",
                "A check looks ahead with the planned times, not with the `delays` to come. Fixed: `ticket_assessment`, `release_prediction`, `load_prediction`, `driver_prediction`, `driver_execution_model`, `result_digest_domain`, `load_audit_digest_scope`, `driver_audit_digest_scope`.",
            ),
        ],
    ),
    (
        &["FMT-DISPATCH-ECONOMICS-OUT-1"],
        &[
            (
                "planning, execution",
                "What `dispatch simulate` answers for `simulation` (`work`: steps used). `source_event` is the `sequence` of the row in `execution.events` that caused a booking.",
            ),
            (
                "outcomes[]",
                "`component` `service` (late, unserved, cancelled) or `returned_material`; `finalized` false: the end is not known yet, the first estimate still counts; `recognized_at_us`, `finalized_at_us`; `final_trigger`: what settled it (`Discharged`, `Cancelled`, `Held`, `Retained`, `Unselected`). `unresolved_outcome_count`: how many are not final; `open_exposure_count`: how many are not closed (money may still be owed); `exposure_count`: all.",
            ),
            (
                "postings[]",
                "The bookings: `trigger` (what caused it), `kind` `recognize` (loss expected), `remeasure` (now known), `release` (no loss), `settle` (paid and closed), `partial_settle`; `value`: the loss after it, for `partial_settle` what is still owed, null for `release` and `settle`; `discount`: factor used; `cause`; `cash_ids`: payments.",
            ),
            (
                "exposures[]",
                "One item per load and component: `id` (`alias` is the same), `state` `Open`, `Settled` or `Released`, `value`, `liability_pv`: open amount in money of `as_of_us`, as of `valuation_at_us`. `history[]`: `liability_before_pv`, `liability_after_pv`, `delta_pv`, `actual_cash_pv`. `key`: `subject`, `component` (`liquidated_damages` is service, `remediation` returned material), `period`, `party`.",
            ),
            (
                "cash_flows[], horizon",
                "`cash_flows[]`: payments counted: `amount`, `paid_at_us`, `discount`, `class`, `entity`, `exposure`. Payments after `economic_horizon_us` (`until_us`, or where the run stopped) are not counted; they stand in `deferred_payments`, `deferred_partial_payments`, the others in `applied_payments`, `applied_partial_payments`. `payment_horizon_inclusive` false: those at that very moment are left out too.",
            ),
        ],
    ),
    (
        &["FMT-DISPATCH-REPLAN-OUT-1"],
        &[
            (
                "qualified: trips[]",
                "`load_audit_ref`, `return_audit_ref`: the check that let the trip in (`snapshot` tells in which situation). `historical_load_audit_ref`: null if that is also the current one. `current_load_audit_ref`, `current_return_audit_ref`: the check in the situation now, null if the trip is no longer listed. `current_candidate_admitted`: would it pass today (`current_candidate_admission_scope`: without driver hours); `current_candidate_matches_trip`: same times as before. `driver`, `driver_binding_ref`, `driver_audit_ref`, `current_driver_binding_matches`: same driver as before.",
            ),
            (
                "qualified: replay_work and digests",
                "`replay_work`: size of the job: `candidate_combinations` (at most 8192), `constraints` (32768), `evidence_items`, `driver_records`, `return_events` (131072 each). `initial_snapshot`: the same checks for `initial`. `snapshot_digest`, `snapshot_digest_encoding`, `source_schema` identify the situation.",
            ),
        ],
    ),
    (
        &["FMT-LOAD-CHECK-IN-1"],
        &[
            (
                "the_clock",
                "All times are whole microseconds since water first touched cement; that moment is 0. One minute is 60000000. All drum turns are counted from the same moment. No date and no time of day is needed.",
            ),
            (
                "--stage",
                "Required. `release`: the load is not discharged yet, the truck still to be sent or already at the site (then `--latency-us 0`); the program adds `--latency-us` and `--to-discharge-us` to `--at-us` and checks the discharge that this foretells. `discharge`: the load was or will be discharged at `--at-us`. If the order means that the truck must be empty in time, that is the end of unloading; the program judges the moment that you give; the four options that foretell something are then refused (exit 2).",
            ),
            (
                "--limit-min, --limit-revs",
                "The order's limit in whole minutes, and in drum turns (each 0 to 65535). At least one is required; with both, both must hold. There is no default: the program knows no 90 minutes and no 300 turns.",
            ),
            (
                "--at-us, --at-revs",
                "Now, for a release; the moment of the discharge, for a discharge. And the turns that the drum has made by then. `--at-us` is always required.",
            ),
            (
                "--latency-us, --to-discharge-us",
                "For a release both are required: how long it still takes until the truck goes (0 if it goes at once), and how long from then to the discharge, with the unloading if the truck must be empty by the limit.",
            ),
            (
                "turns",
                "With `--limit-revs` every count is needed: `--at-revs`; for a release also `--latency-revs` and `--to-discharge-revs` (0 if none); with a later `--anchor` also `--anchor-revs`. One that is missing is refused (102). Without `--limit-revs` they may all be left out.",
            ),
            (
                "--source",
                "Required: who set the limit. `purchaser`, `producer-set` (the producer, because the purchaser said nothing) or `specification`. It is repeated in the answer and changes no number.",
            ),
            (
                "--edition",
                "Required: the edition of ASTM C94 that the order names, as `C94-` with two digits and, if it has one, a small letter: `C94-21`, `C94-21b`. Any other form, also `C94/C94M-21`, is refused (102, exit 3). No limit is taken from it.",
            ),
            (
                "--valid-from-us, --valid-until-us",
                "The time in which this limit applies, on the same clock; `--valid-from-us` may be left out and is then 0. `--at-us` and the discharge must both lie in it, the start included, the end not; otherwise 102. If the order has no such end, write one that is surely later, such as 86400000000 (24 hours).",
            ),
            (
                "--anchor, --anchor-us, --anchor-revs",
                "From which event the limit counts: `first-contact` (the default), `departed`, `arrived` or `pour-started`. For the last three `--anchor-us` says when it was; for a release it may still be ahead, up to the foretold discharge. `--anchor-revs` is the drum's total count at that event. With `first-contact` neither is allowed (exit 2).",
            ),
        ],
    ),
    (
        &["FMT-LOAD-CHECK-OUT-1"],
        &[
            (
                "the_answer",
                "An answer with exit 0 says that the load is within every limit that you gave; `remaining_us` and `remaining_revolutions` say how much is left. Exactly at the limit passes, with 0 left. Too late comes as a refusal with exit 3 and without these fields: 101 for a release, 102 for a discharge; `refusal.what` says by how many minutes or drum turns. 102 also stands for a check that cannot be made, such as a missing count; its message says which.",
            ),
            (
                "remaining_us",
                "Microseconds left under the minute limit at the moment of discharge (60000000 are one minute); null without `--limit-min`.",
            ),
            ("remaining_revolutions", "Drum turns left at the discharge; null without `--limit-revs`."),
            (
                "term_age_us, term_revolutions",
                "Time and turns at the discharge as the order counts them, from the event in `clock`. The turns are null if a count was not given.",
            ),
            (
                "physical_age_us",
                "The concrete's age at the discharge, from first contact, also where the order counts from a later event.",
            ),
            (
                "your_input_again",
                "`stage`, `source`, `edition`, `clock` (your `--anchor`), `valid_from_us`, `valid_until_us`, `limit_min`, `limit_revs`.",
            ),
            ("scope", "Always `SimToy`: arithmetic on your numbers. It sends and stops no truck."),
        ],
    ),
    (
        &["FMT-LOAD-ADJUST-IN-1"],
        &[
            (
                "schema",
                "`fconc.load.adjust.v1`. The file describes one load: the order's rule for added water, the load at the start, and what happened, in order.",
            ),
            (
                "two_books",
                "The program keeps two books of the load. `measured` is what was asked for and allowed: only `admit`, `mixing`, `sample` and `measured_discharge` change it, and only here the order's rule is checked. `physical` is what really happened: only `actual_add` and `actual_discharge` change it, and nothing is checked against the order. Neither changes the other, so water that was allowed and then added needs two events, and so does a discharge.",
            ),
            (
                "protocol.source, protocol.edition",
                "Which clause of which order, and its version. Any text of your own, not blank.",
            ),
            (
                "protocol.mode",
                "`{\"kind\":\"Forbidden\"}`: no water may be added. `{\"kind\":\"SingleBeforeDischarge\"}`: once, before the first `measured_discharge`. `{\"kind\":\"Incremental\",\"max_discharged_fraction\":\"0.1\"}`: several times, as long as no more than this part of the load (0 to 1) has been discharged; exactly this part still passes.",
            ),
            (
                "protocol.max_wcm, protocol.max_total_kg",
                "The highest water-cement ratio of what is left in the drum, by mass of all cementitious material, and the highest sum of added water in kg (null or left out: no such cap). Exactly at either passes.",
            ),
            (
                "protocol.authorizers",
                "List of who may allow water, any texts of your own. An `admit` must name one of them, letter by letter. An empty list allows nobody.",
            ),
            (
                "protocol.permits[]",
                "Where, how and when: `location` (`Plant`, `InTransit` or `Site`), `automated` (true: added by an automatic system, false: by hand), `earliest_s` and `latest_s` (whole seconds since water first touched cement, both included), `increment_max_kg` (the most for one addition; null or left out: no cap). One permit must fit in all of these. An empty list permits nothing.",
            ),
            (
                "protocol.min_mixing_revs",
                "Drum turns at mixing speed after each allowed addition, a whole number. Until a `mixing` event shows them, the next `admit`, `sample` and `measured_discharge` are refused.",
            ),
            (
                "measured",
                "The load at the start as the records have it, in kg: `mass_kg` (all of it), `cementitious_kg` (above 0) and `dosage_water_kg` (the water that counts for w/cm, so without what the aggregate absorbs).",
            ),
            (
                "physical",
                "The load as it really was batched, in kg: `mass_kg`, `cementitious_kg`, and every source of water: `metered_kg`, `ice_kg`, `admixture_water_kg`, `wash_water_kg` (left in the drum) and `wash_solids_kg` (the solids in it). Write `\"0\"` where there was none; null or a missing one is refused (198). The parts may not weigh more than `mass_kg`.",
            ),
            (
                "physical.aggregates[], physical.uptake",
                "For each aggregate `oven_dry_kg`, `moisture` and `absorption`, both as parts of the dry mass (4% is `\"0.04\"`); the list may be empty. `uptake`: `Immediate` if dry aggregate takes its water out of the free water at once, `Delayed` if not. It changes `mobile_kg` only, not w/cm.",
            ),
            (
                "events[].id",
                "Any text of your own, not blank, at most 1024 bytes. The same event twice is a retry and changes nothing. The same id with another content stops the run (107). A refused event stays refused when it comes again: ask again under a new id.",
            ),
            (
                "events[].kind, asked and measured",
                "`admit`: may this water go in? With `authority`, `kg`, `location`, `automated`, `elapsed_s` (whole seconds since first contact, not less than at the last allowed addition). `mixing`: `increment` (id of the last allowed addition) and `revolutions` (all turns since it, not those since the last reading). `sample`: a sample taken after the addition `increment`. `measured_discharge`: `kg` of concrete.",
            ),
            (
                "events[].kind, what really happened",
                "`actual_add`: `kg` of water that went in, and `authority` (null if nobody allowed it). `actual_discharge`: `kg` of concrete. An amount of 0, more concrete than is left, or water into an empty drum stops the run here (107, exit 3), while in the measured events it is only noted as refused.",
            ),
        ],
    ),
    (
        &["FMT-LOAD-ADJUST-OUT-1"],
        &[
            (
                "the_answer",
                "`events` has a row for each of your events, in your order. For an `admit`, `admitted` says whether the order allowed the water, and `reason` why not. The top `measured` and `physical` are the load after the last event. Exit 0 says only that the file was worked through; water that was not allowed shows in `refused_measured_events`, not in the exit.",
            ),
            (
                "events[]",
                "`result`: `Admitted`, `Recorded` (another measured event), `Refused` (with `refusal` 107 and `reason`; the measured book stays as it was and the run goes on) or `Observed` (it really happened, so nothing is judged). `admitted` is null for all but `admit`. `duplicate` true: a retry, shown with its first result. `measured` and `physical`: both books after the event.",
            ),
            (
                "measured, physical",
                "What is left in the drum: `mass_kg`, `cementitious_kg`, `dosage_water_kg` and `wcm` (null when the drum is empty). A discharge takes all of them away in proportion. `initial` has both books before the first event.",
            ),
            (
                "measured.wcm_margin_kg, measured.total_allowance_remaining_kg",
                "How much water could still go in: under `max_wcm` with the cement that is left, and under `max_total_kg` (null without that cap). The smaller one counts, and the mode and the permits must fit as well. Below 0: already over.",
            ),
            (
                "measured, what is still due",
                "`mixing_revolutions_due`: turns still to be made. `sample_due`: a sample is owed since the last allowed addition; only the discharge of the whole rest waits for it, not a part. `last_increment`: the addition that both are about. `cumulative_admitted_kg`: all water allowed so far, also what was discharged since. `admitted_count` and `sample_count`: how many.",
            ),
            (
                "physical.mobile_kg, physical.addition_count",
                "Free water in the drum in kg (without ice and without what is in the aggregate), and how many real additions there were.",
            ),
            (
                "lists",
                "`admitted_records`: ids of the allowed additions. `sample_receipts`: `record` (the sample's id) and `after_increment`. `actual_additions`: `record`, `authority` (null: nobody) and `kg`. `unique_events` and `duplicate_events`: how many events without the retries, and how many retries. `protocol` is your rule again.",
            ),
            (
                "permission_to_actuate",
                "Always false: the program checks what is in the file. It allows nobody to add water.",
            ),
        ],
    ),
    (
        &["FMT-LOAD-LIMITS-IN-1"],
        &[
            (
                "schema, units",
                "`fconc.load.limits.v1`, and exactly `{\"mass\":\"lb\",\"spacing\":\"ft\",\"volume\":\"yd3\"}`: weights in pounds, distances in feet, drum volume in cubic yards.",
            ),
            (
                "an_observation",
                "`{\"value\":\"39000\",\"uncertainty\":\"20\",\"evidence\":\"scale ticket 7\"}`: the reading, how far it may be off either way (0 or more, same unit), and where it is from, any text of your own. Without `evidence` (null or left out) the reading counts as unknown.",
            ),
            (
                "a_rule",
                "`id`, `edition`, `source` and `precedence`: which law or document sets the limit. Texts of your own, none blank; `precedence` is a list with at least one name, the highest first. The program checks only that they are there; it looks no law up. A `rule` that is null or left out leaves the check undecided.",
            ),
            (
                "context",
                "`vehicle`: any name; a permit must have the same. `route_segments`: list with at least one name of your own; a permit must list them all. `at_us`: the time of the trip in whole microseconds, from any zero that the permits use too. `axle_count`: 1 to 32; null if unknown, but then nothing passes. `route_rule`: a rule as above.",
            ),
            (
                "gross",
                "What the whole truck weighs, in parts that the program adds, their uncertainties too: `tare` (the empty truck), `batches` (list, one for each weighing; may be empty), `retained` (old concrete in the drum), `fuel_water`. A part that is null or left out makes the gross unknown: for none write value `\"0\"` with evidence.",
            ),
            (
                "required_constraints",
                "The `id`s of the limits that must be checked on this trip, at least one. One that is not among `constraints` leaves the result undecided.",
            ),
            (
                "constraints[].id, kind, scope",
                "`id`: a name of your own, each once. `kind` with the `scope` that it allows: `Gross` and `GVWR` take `{\"kind\":\"Gross\"}`; `Axle` takes `{\"kind\":\"AxleGroup\",\"first\":\"2\",\"last\":\"3\"}`; `Bridge`, `Posting` and `Permit` take either; `Drum` takes `{\"kind\":\"DrumVolume\"}`. Axles count from 1, both ends included; one axle has the same number twice.",
            ),
            (
                "constraints[].limit",
                "`{\"kind\":\"Fixed\",\"value\":\"80000\"}`: pounds, for `Drum` cubic yards. Or, for the kind `Bridge` and only there, `{\"kind\":\"Bridge\"}` with `spacing_ft` (an observation: feet from the first to the last axle of the scope), `rounding` and `spacing_convention`. That limit is 500 x (L x N / (N - 1) + 12 x N + 36) pounds for N axles over L feet, rounded to the nearest 500.",
            ),
            (
                "rounding, spacing_convention",
                "`rounding.tie`: what to do exactly halfway between two steps: `HalfUp`, `HalfDown` or `HalfEven` (to the even step). `rounding.table_edition`: which bridge table this follows, any text. `spacing_convention.kind`: `MeasuredInterval` (feet as measured), `WholeFeetFloor` (down to whole feet) or `WholeFeetNearest` (with a `tie` of its own). There is no default: if `rounding` or `spacing_convention` is null or left out, the check stays undecided.",
            ),
            (
                "constraints[].observation",
                "The reading for this scope: the weight on the axle group in lb, or the volume in the drum in yd3. For the scope `Gross` it must be null or left out: the sum of `gross` is used.",
            ),
            (
                "constraints[].permit",
                "Only for the kind `Permit`: `evidence`, `vehicle`, `route_segments`, `valid_from_us` (included), `valid_until_us` (not included). The weight that it allows stands in `limit`. A permit lifts no other limit: all constraints in the file count, so a limit that the permit replaces must not stand there too.",
            ),
            (
                "impossible_input",
                "A kind with the wrong scope, a group outside the axles, a negative weight, a name used twice: refused with 103 and exit 3, without an answer. At most 512 constraints and 1024 batches.",
            ),
        ],
    ),
    (
        &["FMT-LOAD-LIMITS-OUT-1"],
        &[
            (
                "the_answer",
                "`verdict` for the truck, and in `constraints` one for each limit. `Compliant`: even the highest possible weight is not above the lowest possible limit; equal passes. `NonCompliant`: even the lowest possible weight is above the limit, or a permit does not fit. `Indeterminate`: the uncertainty does not decide it, or something is missing. `admissible` is true for `Compliant` only. The exit is 0 in all three cases: read the field, not the exit.",
            ),
            (
                "how_the_verdicts_combine",
                "One `NonCompliant` limit makes the whole `NonCompliant`. Otherwise one `Indeterminate` limit, or any row in the top `findings`, makes it `Indeterminate`.",
            ),
            (
                "admission_refusal, constraints[].refusal",
                "null, 103 (too heavy or undecided) or 104 (the permit is for another vehicle, another road or another time).",
            ),
            (
                "gross_lb",
                "The truck's weight from its `lower` to its `upper` possible value; null if a part is unknown.",
            ),
            (
                "constraints[]",
                "In the order of your file. `observed`: the weight (or volume) from `lower` to `upper`. `limit`: what it was compared with, also as `lower` and `upper` (they differ only for a bridge limit with an uncertain distance). What is surely left is `limit.lower` minus `observed.upper`. `observed` or `limit` null: not known.",
            ),
            (
                "constraints[].bridge",
                "Only for the bridge formula: `axle_count`, `measured_spacing_ft`, `applied_spacing_ft` (after your convention for feet), `raw_lb` (the formula), `rounded_lb` (the limit that counts), `table_edition`. `spacing_rounding` and `weight_rounding` show each rounding: `input`, `increment` (the step), `policy` (`Floor` or `Nearest` with its `tie`), `output`, `residual` (output minus input, as `residual_convention` says) and `cause` (your names for the limit and its rule).",
            ),
            (
                "findings",
                "Why something fails or is undecided: `code`, `constraint` (its id, or null if it is about the whole file) and `detail` in words. `limit_exceeded` is a real excess, `uncertainty_overlap` a reading that is too uncertain, `invalid_permit_scope` a permit that does not fit. Codes with `missing`, `unknown`, `unpinned`, `incomplete` or `no_constraints` say what to add; codes with `contradictory` or `inconsistent` say which readings cannot all be true.",
            ),
            (
                "rule_scope, permission_to_release",
                "`SuppliedRulesAndRequiredManifest`: only the limits in your file were checked, not whether the law has more. `permission_to_release` is always false.",
            ),
        ],
    ),
    (
        &["FMT-LOAD-RETURNS-IN-1"],
        &[
            (
                "schema",
                "`fconc.load.returns.v1`. The file says which returned concrete is on which truck at the start (`opening_lots`), and then what is done with it (`events`, in order of time).",
            ),
            (
                "units",
                "`_us`: whole microseconds from any zero that you choose, the same in the whole file. `_ug`: whole micrograms; 1 kg is 1000000000. `quanta`: money; 1 dollar is 1000000 (also CAD, MXN, EUR; 1 yen is 10000). Names and evidence are texts of your own, not blank; ids at most 256 bytes. From `valid_from_us` to `valid_until_us` the start counts, the end does not.",
            ),
            (
                "as_of_us, money",
                "`as_of_us`: the moment of the opening lots; no event may be earlier. `money`: `currency` (`USD`, `CAD`, `MXN`, `EUR` or `JPY`), `nominal_year` (a bare number here, 1 to 9999) and `basis` (`mill_net`, `fob_plant`, `fob_port`, `delivered`, `net_of_freight` or `landed`). Nothing is converted.",
            ),
            (
                "opening_lots[], what and where",
                "At most 256, each with another `truck` and another `source_load`. `id`, `source_load` (the first load), `source_ticket`, `job` (the first job, which pays), `truck`, `source_mass_ug` (the whole first load), `mass_ug` (what came back), `physical_water_ug` (the water in it, part of the mass), `density_kg_m3` with `density_evidence`, `source_evidence`.",
            ),
            (
                "opening_lots[], how fresh",
                "`first_contact_us`: water met cement. `reading`: `at_us` and `revolutions`, all drum turns since then (null if unknown). `fresh_until_us`: the last moment for any fresh use, included. `max_revolutions`: the most turns for a fresh use, included; null for no limit. `freshness_evidence`: who says so.",
            ),
            (
                "opening_lots[], the rest",
                "`reason`: `Leftover`, `SiteRejected`, `PastTerm`, `OrderCancelled` or `Uncoded` (not known); it decides nothing. `scm_lots`: names of the fly ash or slag lots, may be empty. `additions[]`: what was added on the way and is already in the mass (`id`, `at_us`, `mass_ug`, `physical_water_ug`, `evidence`), may be empty. `carrying_cost_quanta`: what the lot stands at in the books, 0 or more.",
            ),
            (
                "opening_lots[].reuse_authority",
                "The paper that allows fresh use of this load: `id`, `source_load`, `valid_from_us`, `valid_until_us`, `evidence`. It must be valid at the event, for `reassign` also at the foretold discharge. null, or a paper for another `source_load`: the lot is quarantined from the start, and only `Reclaim` and `Disposal` are open to it.",
            ),
            (
                "events[]",
                "Each has `id`, `at_us` (not before the last event) and `kind`. `split`, `quarantine`, `reassign`, `deliver` and `transfer` use up the whole `lot` and make a new one, `child` (or `children`), with a new id of your own; use that one afterwards. The same event twice is a retry; the same id with another content stops the run (231). A `lot` that was used up is refused.",
            ),
            (
                "events[].kind, simple ones",
                "`advance`: only time passes. `observe`: `lot`, `revolutions` (all turns since first contact; never fewer). `split`: `lot`, `children[]` (2 to 64, each `id`, `mass_ug`, `physical_water_ug`), which must add up exactly to mass and water. `quarantine`: `lot`, `child`, `reason` (any text). `receive`: `lot` is a whole new lot as in `opening_lots`; its truck must be empty of returned concrete. A `receive` that fails stops the run.",
            ),
            (
                "events[].kind, `reassign` and `deliver`",
                "`reassign` gives the lot to another order on the same truck: `lot`, `child`, `order`, `authority`, `term`, `stated_anchor`, `revolutions` (now, or null) and `forecast`. It is checked for the foretold discharge: now + `latency_us` + `to_discharge_us` (turns: `latency_revs`, `to_discharge_revs`, or null). `deliver` (`lot`, `child`, `revolutions`) checks again at the real discharge, only after a `reassign`.",
            ),
            (
                "events[].term",
                "The new order's limit: `source` (`purchaser`, `producer-set`, `specification`), `source_ref`, `edition` (any texts), `anchor` (`first-contact`, `departed`, `arrived`, `pour-started`), `valid_from_us`, `valid_until_us`, `limit_min` (minutes) and `limit_revs` (one of them may be null). `stated_anchor`: null for `first-contact`; else `event`, `at_us` and `revolutions`, and the event must already have happened.",
            ),
            (
                "events[].kind, `transfer`",
                "The lot leaves the truck: `lot`, `child`, `purpose`, `destination` (any name), `authority`, `revolutions` (or null), `charge`, `wash_water`. `purpose`: `FreshReuse` (into a new batch), `Stabilize`, `SecondaryProduct` (blocks and the like); these three need the lot fresh and `reuse_authority`. `Reclaim` and `Disposal` need neither.",
            ),
            (
                "events[].authority",
                "The paper for this use: `id`, `source_load`, `purpose` (`Reassign` for an order, `WashWater` for water, else that of the event), `destination` (the order or place, letter by letter), `valid_from_us`, `valid_until_us`, `max_mass_ug` and `evidence`. `max_mass_ug` is shared by all events that use the same `id`. null is refused: 118 for `Reclaim`, `Disposal` and `WashWater`, else 119.",
            ),
            (
                "events[].charge, events[].wash_water",
                "`charge`: `job` (must be the first job), `quanta` (whole, 0 or more), `evidence`; null for none, but `Disposal` must have one, if only of 0. `wash_water`, only with `Reclaim` or `Disposal`, else null: `child`, `physical_water_ug` (water brought from outside), `inflow_evidence`, `destination`, `authority`.",
            ),
        ],
    ),
    (
        &["FMT-LOAD-RETURNS-OUT-1"],
        &[
            (
                "the_answer",
                "`custody` lists the trucks that still carry returned concrete at the end, with `mass_ug`; empty means that all of it is gone. `events` says for each step whether it was accepted. `lots` says where each piece ended. Exit 0 says only that the file was worked through; a step that was not allowed shows in `refused_events` and in its row, not in the exit.",
            ),
            (
                "events[]",
                "`outcome`: `Recorded` or `Refused` (with `refusal` and `reason`; no concrete and no money moved, but time and a valid count of turns are kept). `replayed` true: a retry, shown with its first result. `observed_at_us`: the program's clock after it. `observation`: the turns that it told, as `lot` and `reading`.",
            ),
            (
                "events[].receipt",
                "What an accepted step did: `consumed` and `created` (ids of lots), `received` (a new lot, with its `amount`), `charge`, `wash_water`, and `discharge` for `reassign` and `deliver`: age at the discharge (`physical_age_us`), age and turns as the order counts them (`term_age_us`, `term_revolutions`) and what is left (`remaining_us`, `remaining_revolutions`; exactly 0 passes).",
            ),
            (
                "lots[]",
                "Every piece that ever was, also those used up. `status.kind`: `Returned` (on the truck), `Quarantined` (on the truck, only `Reclaim` or `Disposal`), `Reassigned` (on the truck, for `order`), `Delivered`, `Transferred` (with `purpose`, `destination`; `output_kind` says that only the handover is known, not what became of it) or `Consumed` (used up by `event`).",
            ),
            (
                "lots[], more",
                "`root`: the lot that it came from first; `parent`: the one just before; `created_by` and `created_at_us`: the event that made it (null for an opening lot) and when. `volume_m3`: cubic metres, from mass and density. `physical_age_at_observation_us`: age at the end of the file. `reading`: the last known turns. `carrying_cost_quanta`: its share of the cost. `assignment`: the order that took it, with its paper and limit.",
            ),
            (
                "lots_past_their_time",
                "A lot past `fresh_until_us` keeps its status and stays on its truck. Nothing ends by itself: only a fresh use is refused then.",
            ),
            (
                "balances",
                "`opening` + `received` = `active` (still on trucks) + `terminal` (gone), for the mass and the water in it, and in the same way for the money: `opening_carrying_cost_quanta`, `received_carrying_cost_quanta`, `active_carrying_cost_quanta`, `terminal_carrying_cost_quanta`. The differences `concrete_mass_residual_ug`, `contained_water_residual_ug`, `carrying_cost_residual_quanta` and `wash_water_residual_ug` must be 0. `wash_water_in_ug` and `wash_water_out_ug`: water from outside. `incurred_cost_quanta`: the sum of `charges`, which is not in the carrying cost.",
            ),
            (
                "charges, wash_water, authorities",
                "`charges`: each cost with its `event` and `job`. `wash_water`: each handover of water. `authorities`: each paper with `used_mass_ug`, to compare with its `max_mass_ug`; also papers whose event was refused.",
            ),
            (
                "custody_history_complete, custody_history_scope, inventory_completeness_authenticated",
                "The first is true in every answer: every `receive` in the file went through, as `SuppliedOpeningLotsAndRecordedIntakes` says. The last is always false: the program cannot know of concrete that is not in the file.",
            ),
            (
                "as_of_us, last_observed_us",
                "Your start, and the time of the last event. `unique_events` and `duplicate_events`: events without the retries, and the retries.",
            ),
        ],
    ),
    (
        &["FMT-DRIVER-CLOCKS-IN-1"],
        &[
            (
                "schema",
                "`fconc.driver.clocks.v1`: one driver, what the driver did, and what is planned. All times are whole microseconds from any zero that you choose, the same in the whole file; below 0 is allowed. One hour is 3600000000.",
            ),
            (
                "the_rules",
                "Driving must end by 11 hours of driving since the last 10 hours off, by 14 hours after duty began, by 8 hours of driving since the last 30 minutes without driving, and by 60 (70) hours on duty in 7 (8) carrier days. Exactly 11, 14, 8, 60 or 70 hours passes; a microsecond more does not. Only driving is judged: other work after these hours gives no finding, but it counts toward the 60 or 70.",
            ),
            (
                "how_much_history",
                "Before the first driving the file needs 10 hours off in one piece. And for the 60 or 70 hours it needs all time since the start of the carrier day six days earlier (`SixtyInSeven`) or seven days earlier (`SeventyInEight`), or else 34 hours off in one piece, from which that count begins anew. Without this `admissible` is false. Do not invent hours: see `what_you_do_not_know`.",
            ),
            (
                "what_you_do_not_know",
                "Write the time that you know nothing about as a segment with `{\"kind\":\"Unknown\"}`. If it is older than the days that count, or 34 hours off follow it, it only leaves a finding with `historical` true. Otherwise `cycle_left_us` is null and each planned driving gets `HistoryUnknown`. If at least 10 hours off follow it, the 11, 14 and 8 hours are still worked out: see whether `findings` has anything but `HistoryUnknown`.",
            ),
            (
                "as_of_us, coverage",
                "`coverage.start_us` to `coverage.end_us`: the time that the file tells about, at most 64 days. `as_of_us`: now, within it. What is before is history, what is after is the plan; put the trip that you ask about there.",
            ),
            (
                "segments[]",
                "The whole coverage in pieces, in order, without a gap and without an overlap (1 to 4096). `id`: a name of your own, each once. `start_us`, `end_us`. `evidence`: where you have it from, any text. `max_air_miles`: the farthest from `reporting_location` in that time, in air miles (not road miles), or null; only `short_haul` and `construction_restart` use it.",
            ),
            (
                "segments[].duty",
                "`{\"kind\":...}` with `OffDuty`, `Sleeper` (sleeper berth), `Driving`, `OnDuty` (other work, loading too), `Unknown`, or `{\"kind\":\"Waiting\",\"location\":\"Jobsite\",\"other_work\":false}`. Only `OffDuty` and `Sleeper` are rest. `Waiting` counts as on duty; any 30 minutes in one piece without driving are the break. `location`: `Jobsite`, `Terminal` or `Other`; `other_work`: true if the driver also did something else.",
            ),
            (
                "cycle, carrier_day_origin_us",
                "`SixtyInSeven` (60 hours in 7 days) or `SeventyInEight` (70 in 8), as the carrier has chosen. `carrier_day_origin_us`: any moment at which one of the carrier's 24-hour days begins; the days run on from it both ways, so 05:00 is right only if the carrier's day begins at 05:00. Either may be null, but then nothing is admissible.",
            ),
            (
                "rule",
                "`id` and `source`: any text. `edition` must be `2025`, the only one that the program has. `valid_from_us` and `valid_until_us` must span `as_of_us` to the end of the coverage. null or another edition: `RuleUnknown`, not admissible.",
            ),
            (
                "records_evidence, reporting_location, driver",
                "Any texts of your own. `records_evidence`: where the hours come from; null counts as unknown history. `reporting_location`: where the driver normally reports for work.",
            ),
            (
                "short_haul[]",
                "May be empty. A claim lifts only the 30-minute break, for one day's work. `duty_start_us` (the first duty after 10 hours off), `returned_at_us`, `released_at_us` (the end of the last duty, at most 14 hours after the first), `return_location` (the same text as `reporting_location`) and `records_evidence`. Every segment of the day that is not rest, driving included, needs `max_air_miles` of 150 or less. The last four may be null, but then the claim fails.",
            ),
            (
                "ready_mixed",
                "true, false or null. It only decides whether a wait is reported as `ReadyMixWaiting30`; it changes no clock and not `admissible`.",
            ),
            (
                "construction_restart",
                "null, or the claim that 24 hours off in place of 34 begin the 60 or 70 hours anew: `evidence`; `valid_from_us` and `valid_until_us` (must span the whole coverage); `primarily_construction`, `active_sites` and `no_placarded_hazmat` (each must be true); `radius_limit_air_miles` (50 to 75) and `radius_rule` (its source). Every segment that is not rest, driving included, needs `max_air_miles` within that radius, and no segment may be `Unknown`.",
            ),
        ],
    ),
    (
        &["FMT-DRIVER-CLOCKS-OUT-1"],
        &[
            (
                "the_answer",
                "`admissible`: true if nothing speaks against the driving after `as_of_us`. If false, `admission_refusal` is 105 and `findings` says why. The exit is 0 in both cases: read the field, not the exit. If the file has no driving after `as_of_us`, true says nothing about a trip.",
            ),
            (
                "findings[]",
                "`at_us`: from this moment the rule is broken; `until_us`: to the end of that driving, or the span that is not known. `observed_us` and `limit_us`: the hours reached at `until_us` and the hours allowed, both in microseconds, null where nothing is counted (`DailyRestUnknown` has the 10 hours that are missing as `limit_us`). `historical` true: it lies wholly before `as_of_us` and does not make the plan inadmissible. `detail` says it in words.",
            ),
            (
                "findings[].kind",
                "`DrivingLimit` (11 hours), `WindowLimit` (14 hours), `BreakRequired` (8 hours without a break), `CycleLimit` (60 or 70 hours), `DailyRestUnknown` (no 10 hours off before this driving), `HistoryUnknown` (the days before are not all told, or `records_evidence` is null), `CycleUnknown` (no `cycle` or no `carrier_day_origin_us`), `RuleUnknown` and `RuleOutsideSupport` (the `rule` is missing, not 2025, or not valid for the whole plan).",
            ),
            (
                "at_decision, at_end",
                "The clocks at `as_of_us` and at the end of the coverage, in microseconds. `driving_left_us`, `window_left_us`, `cycle_left_us`: what is left of the 11, 14 and 60 or 70 hours; not below 0, null if unknown. `shift_start_us`: when duty began after the last 10 hours off; null if it has not. `driving_us`, `driving_since_break_us`, `cycle_on_duty_us`: what is used.",
            ),
            (
                "exceptions[]",
                "Each claim to an exception: `kind` (`ShortHaul150`, `ConstructionRestart24` or `ReadyMixWaiting30`), its time, `eligible`, and in `reasons` what is missing. A claim that fails takes nothing away: the ordinary rules were applied. `ReadyMixWaiting30` appears for every wait and is for information only.",
            ),
            ("evaluated_through_us", "The end of your coverage, up to which the plan was checked."),
            (
                "rule_scope, permission_to_release",
                "`FixedFederalPropertyCarrierRules2025WithSuppliedPins`: the federal rules for trucks that carry goods, 49 CFR 395.1 to 395.3, edition 2025. State rules, split sleeper time and bad-weather hours are not in it. `permission_to_release` is always false.",
            ),
        ],
    ),
    (
        &["FMT-LOAD-ADJUST-OUT-1"],
        &[(
            "scope, evaluation, input_digest, limitation",
            "The same in every answer, but for the hash: `Sim` (a calculation on what the file says, no real operation), `CompletedAudit` (worked through to the end), the BLAKE3 hash of your file, and what the program did not check.",
        )],
    ),
    (
        &["FMT-QUALITY-FCR-IN-1"],
        &[
            ("--fc-psi", "Required: the specified strength f'c in psi, above 0."),
            (
                "--sd-psi, --tests",
                "The plant's own record: the standard deviation of its strength tests in psi, and how many tests that record has. Both together, or `--no-record` in their place.",
            ),
            (
                "--tests, which counts",
                "15, 20, 25, or any count from 30 to 65535. The standard deviation is multiplied by 1.16, 1.08, 1.03 and 1.00 for them. Any other count is refused (115, exit 3), and nothing is worked out in between. With 22 tests give 20, with 27 give 25: the lower count has the larger factor, so the result is on the safe side. With fewer than 15 use `--no-record`.",
            ),
            (
                "--no-record",
                "No usable test record. The required average is then f'c + 1000 psi below 3000 psi, f'c + 1200 psi from 3000 to 5000 psi, and 1.10 x f'c + 700 psi above 5000 psi.",
            ),
            (
                "--target-psi",
                "May be left out: the average strength that a mix is designed for. If it is below the required average, the command refuses (131, exit 3) and the message names both numbers; exactly equal passes.",
            ),
        ],
    ),
    (
        &["FMT-QUALITY-FCR-OUT-1"],
        &[
            (
                "the_answer",
                "`required_strength`: the average strength in psi that the mix must be designed for (often written f'cr), so that low tests stay rare. It is the larger of `trend_candidate` and `individual_candidate`, exact and not rounded.",
            ),
            (
                "trend_candidate, individual_candidate",
                "The two rules, in psi, with s the standard deviation and k its factor. `trend_candidate` = f'c + 1.34 x k x s, for the average of three tests. `individual_candidate` = f'c + 2.33 x k x s - 500, and above 5000 psi 0.90 x f'c + 2.33 x k x s, for a single test. Both are null with `--no-record`.",
            ),
            (
                "governing",
                "Which one decided: `ThreeTestAverage`, `IndividualTest`, `Both` (they are equal) or `NoRecord`.",
            ),
            ("margin", "`required_strength` minus `specified_strength`, in psi."),
            (
                "basis, k_n",
                "`basis.kind` is `Documented` (with your `standard_deviation` and `tests`) or `NoRecord`. `k_n`: the factor for the number of tests; null with `NoRecord`.",
            ),
            (
                "target, target_meets_floor",
                "Your `--target-psi` and true; both null if you gave none. False never comes, since a target that is too low is refused.",
            ),
            (
                "scope, maturity, table_evidence",
                "`SimToy`, `ToyFixture` and `FACT[U]` in every answer. The arithmetic is complete, but nobody has checked the program's factors and its no-record table against the printed standard. Compare them with the edition that your contract names before you use the number.",
            ),
            (
                "rule, basis.record, source",
                "Ids that the program makes up for this run, and a note on where its rule is from. They prove nothing.",
            ),
        ],
    ),
    (
        &["FMT-QUALITY-EVALUATE-IN-1"],
        &[
            ("--fc-psi", "Required: the specified strength f'c in psi, above 0."),
            (
                "--tests",
                "Required: the strength of every cylinder in psi, commas between the cylinders of one test, semicolons between tests, in the order in which the concrete was sampled. Put it in quotes, or the shell ends the command at the first semicolon. `'3900,3700;4050,4100'` are two tests of two cylinders. All cylinders count; none is dropped as an outlier.",
            ),
            (
                "--specimen",
                "Required, for all tests: `6x12` (at least 2 cylinders in each test) or `4x8` (at least 3). Fewer are refused (130).",
            ),
            (
                "--protocol-age-days, --age-days",
                "Both required. The age for which the strength is specified (7, 28, 56 or 90 days), and the age at which the cylinders were broken, the same for all tests in the command.",
            ),
            (
                "--tolerance-seconds",
                "May be left out and is then 0: the two ages must be equal. Otherwise they may differ by this much. Outside it: refused (132).",
            ),
        ],
    ),
    (
        &["FMT-QUALITY-EVALUATE-OUT-1"],
        &[
            (
                "the_answer",
                "`tests` has a row for each test, in your order. `single_ok` false: this test alone is too low. `avg_ok` false: the average of this test and the two before it is too low. If no row has a false, the series meets both rules. Low results are an answer with exit 0, not a refusal.",
            ),
            (
                "tests[].test_mean, single_ok",
                "The average of the test's cylinders in psi. It is too low if it is more than 500 psi under f'c; for f'c above 5000 psi, if it is under 0.90 x f'c. Exactly at that line passes.",
            ),
            (
                "tests[].running_avg3, avg_ok",
                "The average of three tests in a row, this one the last; too low if it is under f'c, and exactly f'c passes. Both are null for the first two tests.",
            ),
            (
                "tests[].triggers",
                "What went wrong, empty if nothing: `kind` `IndividualTestDeficiency` (`test`: which one) or `StrengthTrendNonconformance` (`window`: the three tests of the low average). One test can have both.",
            ),
            (
                "trend_episodes, trend_episode_count",
                "Low averages of three that share a test are one episode, so a long weak stretch counts once. `windows` are its groups of three, `tests` all the tests in it. A single low test is no episode.",
            ),
            (
                "ids",
                "`test:...`, `protocol:...` and the like are made up by the program for this run. The first row is your first test, and so on; the numbers rise in the same order.",
            ),
            (
                "protocol",
                "What was applied: `specified_strength`, `test_age_us` and `age_tolerance_us` (microseconds; a day is 86400000000), `specimen`, `cure` (always `Standard`: cured in the laboratory, not at the site). `id`, `version`, `criterion`, `graph` and `fixture_approval` are fillers; nobody approved anything.",
            ),
            (
                "scope, rule, limitation",
                "The same in every answer: arithmetic on your numbers. It accepts or rejects no concrete.",
            ),
        ],
    ),
    (
        &["FMT-QUALITY-CORES-IN-1"],
        &[
            ("--fc-psi", "Required: the specified strength f'c in psi, above 0."),
            (
                "--cores",
                "Required: the strengths of exactly three cores from the structure in psi, with commas between them. Another number of cores ends with exit 2. Give them as the laboratory reports them: the program corrects nothing for length, diameter or moisture.",
            ),
        ],
    ),
    (
        &["FMT-QUALITY-CORES-OUT-1"],
        &[
            (
                "the_answer",
                "`mean_meets_threshold` and `minimum_meets_threshold`: the average of the three cores is at least 85% of f'c, and the lowest one at least 75%. The usual rule wants both true; the program does not join them into one verdict. Exactly at the line passes. A false comes with exit 0, not as a refusal.",
            ),
            (
                "mean, minimum, mean_threshold, minimum_threshold",
                "The average and the lowest core, and 0.85 x f'c and 0.75 x f'c, all in psi. `specified_strength` is your f'c.",
            ),
            (
                "cores[]",
                "Your three strengths in your order; `specimen` and `evidence` are ids that the program makes up.",
            ),
            (
                "scope, maturity, measurand, reference_status",
                "The same in every answer: arithmetic on your numbers (`SimToy`, `ToyFixture`) about cores from the structure (`InPlaceCore`), not about cylinders, with a rule that nobody has checked against the printed standard (`Unverified`).",
            ),
            (
                "case_scope, source",
                "Fillers: made-up ids of a `protocol` with its `protocol_version`, a `graph`, a `test` and an `element`, and a note on where the rule is from.",
            ),
        ],
    ),
    (
        &["FMT-QUALITY-INVESTIGATION-IN-1"],
        &[
            (
                "schema",
                "`FMT-QUALITY-INVESTIGATION-1`. The file tells one case: a strength test that was too low on its own, and what was found and decided about it, in order. The program checks that no required step was left out; the findings and decisions are yours.",
            ),
            (
                "labels",
                "`label`, `graph`, `element`, `id`, `claim`, `specimen` and the like are names of your own, not blank, at most 128 bytes. The same name means the same thing in the whole file, so write it letter by letter alike.",
            ),
            (
                "protocol",
                "`label`; `version` (whole number, 1 to 65535); `graph` (a name for the procedure; the program always uses its own); `specified_psi` (f'c, above 0); `age_days` (7, 28, 56 or 90); `specimen` (`6x12` or `4x8`).",
            ),
            (
                "test",
                "`label`; `element` (the part of the structure, such as a footing); `age_days` (must equal that of the protocol, otherwise 132); `specimens[]` with `label` and `strength_psi`, at least 2 of `6x12` or 3 of `4x8`. Their average must be more than 500 psi under f'c (above 5000 psi: under 0.90 x f'c); a test that is not that low is refused (130).",
            ),
            (
                "the_order",
                "`validity` first. After `TestInvalidated` only `close` is left. After `LowStrengthConfirmed` comes `structural`. After `AdequacyNotSignificantlyReduced` go to `close`; after `SignificantlyReduced` to `cores`. Their `disposition` leads to `close`, `additional_tests` or `remediation`. A step before its time is refused (234), a `close` with a required step open too (116). The first refusal ends the command without an answer. The file may also end before `close`.",
            ),
            (
                "events[].action, findings",
                "`validity`: `finding` `LowStrengthConfirmed` (the test was sound) or `TestInvalidated`. `structural`: `finding` `AdequacyNotSignificantlyReduced` or `SignificantlyReduced`, and `evidence`. `ndt` (rebound hammer and the like; optional, any time after `LowStrengthConfirmed`): `evidence`. `skip`: `branch`, and only `ComparativeNdt` can be skipped.",
            ),
            (
                "events[].action, decisions",
                "`cores`: `cores[]`, exactly three with `specimen`, `strength_psi` and `evidence` (a name), and `disposition` `NoFurtherAction`, `AdditionalTestsRequired` or `RemediationRequired`. `additional_tests`: `evidence` and `disposition` `NoFurtherAction` or `RemediationRequired`. `remediation`: `evidence`. `close`: only the determination. The program does not derive a disposition from the core strengths, and does not object if yours does not fit them.",
            ),
            (
                "events[].evidence",
                "`element` (the same as in `test`) and `claim` (a name for the report). The claim must also stand in the determination's `evidence`; for `cores` the names of all three core reports must.",
            ),
            (
                "events[].determination",
                "The engineer's decision, required for every action but `skip`: `id`; `scope`; `branch`; `evidence` (list of at least one name, none twice); `rationale` (any text, not blank, at most 4096 bytes). null, no evidence or a blank rationale is refused with 871 and exit 7.",
            ),
            (
                "determination.scope, determination.branch",
                "`scope` repeats the case: `protocol` (its label), `version`, `graph`, `test` (its label), `element`; any difference is refused (234). `branch` belongs to the action: `ValidityReview`, `StructuralCalc`, `ComparativeNdt`, `Cores`, `AdditionalTests`, `Remediation`, and `Closure` for `close`.",
            ),
            (
                "repeats",
                "The same event twice changes nothing. Another finding for a step that is already recorded is refused (234), and so is anything new after `close`.",
            ),
        ],
    ),
    (
        &["FMT-QUALITY-INVESTIGATION-OUT-1"],
        &[
            (
                "the_answer",
                "`status`: `Closed` if your last step closed the case, otherwise `Open`. `pending_mandatory` lists the required steps that are still open, `Closure` among them until the case is closed. `Closed` says that the procedure is complete, not that the concrete is good.",
            ),
            (
                "branches[]",
                "The seven steps, each with `applicability`, `reason`, `state` and the `determination` that settled it (`record` is its id; `authority_status` always says that nobody checked it).",
            ),
            (
                "validity_finding, structural_finding, core_disposition, follow_up_disposition",
                "What your events said, null if there was none. `follow_up_disposition` is that of `additional_tests`.",
            ),
            (
                "core_assessment",
                "The arithmetic on the three cores, null without cores: `mean` and `minimum` against 85% (`mean_threshold`) and 75% (`minimum_threshold`) of f'c, with `mean_meets_threshold` and `minimum_meets_threshold`. It decides nothing about the case. `measurand` and `reference_status` say that these are cores from the structure and an unchecked rule, `source` where that rule is from.",
            ),
            (
                "original_test",
                "The low test as you gave it, kept also if it was found invalid: `mean` in psi, `specimen_size` and each cylinder. `first_contact_at_us`, `sampled_at_us`, `broken_at_us` and `reported_at_us` are made up from the age, with the sampling at 1 microsecond; `disposition` is always `Measured`.",
            ),
            (
                "trace[]",
                "For each of your events: `index` (from 1), `action`, `changed` (false: a repeat), `status` and `pending_mandatory` after it. `event_count`: how many events.",
            ),
            (
                "synthetic_identity_map",
                "Which made-up id (`synthetic_id`) stands for which of your names (`label`), with its `kind`. `case_scope` has the ids of this case and its `protocol_version`.",
            ),
            (
                "scope, maturity, writes_performed, input_digest, limitations",
                "The same in every answer, but for the BLAKE3 hash of your file: a calculation on what the file says (`SuppliedSimInvestigation`, `ToyFixture`); nothing is stored; nobody's authority is checked. `supplied` is your file again.",
            ),
        ],
    ),
    (
        &["FMT-QUALITY-SEASON-IN-1"],
        &[
            (
                "schema",
                "`FMT-QUALITY-SEASON-1`. The file holds every strength test of one mix in one season, those without a result too, and the results that have come in. The program says what was known at `as_of_us`.",
            ),
            (
                "times_and_names",
                "`_us`: whole microseconds from any zero that you choose, the same in the whole file; a day is 86400000000. Names (ids, `lab`, `method`, `evidence` and so on) are texts of your own, not blank, at most 128 bytes; write each alike everywhere. Tests sampled at the same moment are put in the order of the alphabet.",
            ),
            (
                "season_start_us, season_end_us, as_of_us",
                "Every test's first contact must be at the start or later, and its sampling before the end. `as_of_us`: now, not before the start; it may be after the end. Results reported later than now are treated as not yet there.",
            ),
            (
                "protocol, the numbers",
                "`specified_psi` (f'c, above 0); `test_age_us` (7, 28, 56 or 90 days: 604800000000, 2419200000000, 4838400000000 or 7776000000000); `age_tolerance_us` (how far a break may be off that age, 0 or more); `reporting_lag_us` (days that the laboratory has for its report, 0 or more); `specimen` (`6x12` or `4x8`); `version` (1 to 65535); `pinned_at_us` (when all this was laid down, not after any test was registered).",
            ),
            (
                "protocol, the names",
                "`id`, `criterion`, `graph`, `approval`, `project`, `family` (the mix), `lab` and `method`. They are repeated in the answer; the program looks none of them up. `invalidation_reasons`: the reasons agreed beforehand for which a cylinder may be thrown out: any of `DamagedSpecimen`, `MalformedSpecimen` and `ProcedureDeviation`, each once; may be empty.",
            ),
            (
                "roster[]",
                "Every test, up to 512, also those still without a result: `test` and `sample` (each name once), `first_contact_at_us`, `sampled_at_us`, `registered_at_us` (not after the sampling) and `assignments[]`. The order in the file does not matter: `sampled_at_us` decides which three tests are neighbours.",
            ),
            (
                "roster[].assignments[]",
                "The cylinders: `specimen` (a name, once in the season), `role` and `age_us`. `Acceptance` cylinders make the result, at least 2 of `6x12` or 3 of `4x8`, and their `age_us` must equal `test_age_us`. `Reserve`, `Contingency` and `Companion` never count, whatever the others show.",
            ),
            (
                "reports[]",
                "One for each test that has its results: `test` and `specimens[]`. Every `Acceptance` cylinder must be there (otherwise 106). Leave a test without results out of `reports`, never out of `roster`.",
            ),
            (
                "reports[].specimens[]",
                "`specimen`, `broken_at_us`, `reported_at_us` (not before the break) and either `strength_psi` or `invalidation`; leave the other one out, null is refused. `broken_at_us` minus `first_contact_at_us` must be `test_age_us`, give or take the tolerance (otherwise 132).",
            ),
            (
                "invalidation",
                "`reason` (one of the agreed `invalidation_reasons`, otherwise 106), `evidence` and `determination` (names of the report and of the decision). The cylinder then does not count. At least 2 of `6x12` or 3 of `4x8` must be left, otherwise 130.",
            ),
        ],
    ),
    (
        &["FMT-QUALITY-SEASON-OUT-1"],
        &[
            (
                "the_answer",
                "`cases`: the low results that somebody has to follow up, as known at `as_of_us`; empty if there are none. `tests` shows each test with its result. `status` says only whether all results are in: `ReportsComplete` (all), `InSeason` (some missing, season still on) or `ReportRunOut` (some missing, season over). Low results are an answer with exit 0.",
            ),
            (
                "cases[]",
                "`kind`: `IndividualTestDeficiency` (one test too low: more than 500 psi under f'c, above 5000 psi under 0.90 x f'c) or `StrengthTrendNonconformance` (averages of three tests in a row under f'c). `tests`: those in it. `windows`: the groups of three that were low. `opened_at_us` and `updated_at_us`: when the last result came in that opened or enlarged it. `closed` is always false: this command closes no case.",
            ),
            (
                "one_case_or_two",
                "Low averages of three that share a test are one case. If a late result joins two such cases, the older one goes on and the other ends in it: `case_aliases` has `retired`, `survivor` and `at_us`. A single low test always has a case of its own.",
            ),
            (
                "case_events",
                "What happened when: `at_us` and `change` with `kind` `Opened` (with the `trigger`), `Extended` (another low `window`) or `Merged` (`survivor`, `retired`). `case_id` is made from the protocol and the tests with which the case began, so it stays the same in later runs.",
            ),
            (
                "tests[].report_status",
                "`Reported`, `Pending` (not in, still in time) or `Overdue` (not in, and `report_horizon_us` has passed). `report_horizon_us` = first contact + test age + tolerance + the laboratory's days. `available_at_us`: when the last cylinder's result came. `reported_beyond_lag` true: it came after the deadline; it counts all the same.",
            ),
            (
                "tests[].report, tests[].criterion",
                "null until the results are in. `report`: `mean_psi` and each cylinder. `criterion`: `individual_meets_threshold` and, from the third test on, `three_test_mean_psi` with `three_test_meets_threshold` (null as long as one of the three is missing). Exactly at the line passes. `triggers` says what was too low.",
            ),
            (
                "tests[].rolling",
                "The average of this test and the two sampled before it. `status`: `Evaluated`, `Pending` (`missing` names the tests without a result; no later test takes their place) or `NotApplicable` (the first two tests). `window`: the three tests.",
            ),
            (
                "report_horizon_us",
                "At the top: the day by which every result must be in, or the season's end if that is later.",
            ),
            (
                "protocol, tests[]",
                "Your entries again. `cure` is always `StandardCured` (cured in the laboratory). `authority_status`: nobody checked your `approval`.",
            ),
            (
                "synthetic_identity_map",
                "The made-up id (`synthetic_id`) for each of your names (`label`) with its `kind`. The answer uses your names.",
            ),
            (
                "scope, writes_performed, input_digest, limitations",
                "The same in every answer, but for the BLAKE3 hash of your file: a calculation on what the file says (`SuppliedSimQualitySeason`); nothing is stored and no concrete accepted.",
            ),
        ],
    ),
    (
        &["FMT-QUALITY-EVALUATE-OUT-1"],
        &[
            (
                "tests[].obligations",
                "The steps that the low result calls for, empty if nothing was low. Here `state` is always `Pending` and `determination` null, because this command sees only the strengths. `quality investigate` follows a low test to its end.",
            ),
            (
                "tests[].what_it_means",
                "Null if nothing was low. Otherwise always the same words: a low result calls for steps, and it does not by itself reject the concrete.",
            ),
        ],
    ),
    (
        &["FMT-QUALITY-SEASON-OUT-1"],
        &[("initial_obligations", "The steps that a case calls for when it opens. Here `state` is always `Pending`.")],
    ),
    (
        &["FMT-MATURITY-APPLICABILITY-IN-1"],
        &[
            (
                "schema",
                "`fconc.maturity.applicability.v1`. The file holds the temperatures of one placement and the strength curve that was measured for its mix. The program estimates the strength, but only if the curve covers everything that the concrete went through.",
            ),
            (
                "mix_version, dosage_w_cm",
                "The mix, a name of your own that must be the same in `calibration`; and its water to cementitious ratio by mass, such as `\"0.45\"`.",
            ),
            (
                "first_contact_us, as_of_us",
                "When water met cement, and the moment for which you want the strength, which must be later. Whole microseconds from any zero that you choose, the same in the whole file; an hour is 3600000000.",
            ),
            (
                "clock",
                "`kind`: only `NurseSaul`. `datum_c`: the temperature in °C at which hardening is taken to stop, such as `\"-10\"`. `reference_c`: the curing temperature in °C for which the age is expressed, above the datum.",
            ),
            (
                "history[]",
                "The time from `first_contact_us` to `as_of_us` in pieces, in order, without a gap or an overlap: `start_us`, `end_us`, `logger` (where the reading is from, any text, not blank), `temperature_c` (the concrete's temperature in that piece, not the air's; not below `datum_c`) and `curing`. A gap or a history that ends too early is refused (190, exit 3).",
            ),
            (
                "history[].curing",
                "`record` (where you know it from), `regime` (how it was cured, a word of your own that must be the same in `calibration`) and `internal_rh` (humidity inside the concrete, 0 to 1). null or left out: not known, and then no strength is given.",
            ),
            (
                "calibration",
                "null or left out: the maturity is worked out, but no strength. Otherwise `kind` (only `Hyperbolic`), `evidence` (which tests), `mix_version`, `clock` (must equal the one above), and the curve: strength = `ultimate_psi` x t / (`tau_hours` + t), with t the equivalent age in hours. `error_psi`: how far the curve may be off either way, 0 or more.",
            ),
            (
                "calibration, the ranges",
                "What the curve was measured for, each `{\"low\",\"high\"}` with both ends included: `w_cm`, `age_hours` (real age at the end), `equivalent_hours` (age at the reference temperature at the end), `temperature_c` (every piece of the history must be in it) and `internal_rh` (every piece). `regime`: the curing under which it was measured.",
            ),
        ],
    ),
    (
        &["FMT-MATURITY-APPLICABILITY-OUT-1"],
        &[
            (
                "the_answer",
                "`applicability.estimate`. `state` `SupportedSimEstimate`: `psi` is the estimated strength at `as_of_us`, `low_psi` and `high_psi` the same minus and plus `error_psi` (not below 0). `state` `Refused`: the curve does not cover this concrete, so there is no strength; `reason` says why. The exit is 0 in both cases: read the field, not the exit.",
            ),
            (
                "estimate.reason, refusal, exposure_index",
                "`MissingCalibration` (191). `MixClockOrDosageOutsideCalibration`, `TemperatureOutsideCalibration`, `AgeOutsideCalibration` (190). `MissingCuringEvidence`, `CuringOutsideCalibration` (861). `exposure_index`: the first piece of the history at fault, counted from 0; null if it is about the whole. One bad piece is enough, also if the concrete was kept wet again later.",
            ),
            (
                "clock",
                "`age_hours`: real age. `degree_hours`: temperature above the datum times hours, in °C x h. `equivalent_hours`: the age at `reference_c` that has the same sum. They are given also when the strength is refused. `basis` is your `clock` again.",
            ),
            (
                "exposures[]",
                "One for each piece of the history: `observation` (your entry), and the sums up to its end, `cumulative_degree_hours` and `cumulative_equivalent_hours`.",
            ),
            (
                "scope, input_digest, limitation",
                "`Sim` (a calculation on what the file says), the BLAKE3 hash of your file, and the reminder that an estimate is no test result and allows nobody to strip forms or load a slab. `applicability` also repeats your `mix_version`, `dosage_w_cm` and `calibration`.",
            ),
        ],
    ),
    (
        &[
            "FMT-LOAD-ADJUST-IN-1",
            "FMT-LOAD-LIMITS-IN-1",
            "FMT-LOAD-RETURNS-IN-1",
            "FMT-DRIVER-CLOCKS-IN-1",
            "FMT-QUALITY-INVESTIGATION-IN-1",
            "FMT-QUALITY-SEASON-IN-1",
            "FMT-MATURITY-APPLICABILITY-IN-1",
        ],
        &[(
            "how_to_write_numbers",
            "Every number is a text in quotes. Times, counts and masses in ug are whole: `\"3600\"`. Other quantities are a decimal such as `\"0.45\"` (not `\".45\"`, `\"+1\"` or `\"045\"`) or, where a decimal does not come out even, `{\"numerator\":\"1\",\"denominator\":\"3\"}` in lowest terms. A bare number is refused (175). An unknown field name and a missing field end with exit 2; what may be left out or be null is said at the field.",
        )],
    ),
    (
        &[
            "FMT-LOAD-ADJUST-OUT-1",
            "FMT-LOAD-LIMITS-OUT-1",
            "FMT-LOAD-RETURNS-OUT-1",
            "FMT-MATURITY-APPLICABILITY-OUT-1",
            "FMT-QUALITY-FCR-OUT-1",
            "FMT-QUALITY-EVALUATE-OUT-1",
            "FMT-QUALITY-CORES-OUT-1",
            "FMT-QUALITY-INVESTIGATION-OUT-1",
            "FMT-QUALITY-SEASON-OUT-1",
        ],
        &[(
            "how_to_read_numbers",
            "`{\"numerator\":\"11320\",\"denominator\":\"3\"}` is an exact value: divide the first by the second (3773.33). A `unit`, where it stands, says of what. Nothing is rounded before a comparison.",
        )],
    ),
    (
        &["FMT-LOAD-LIMITS-OUT-1", "FMT-LOAD-RETURNS-OUT-1", "FMT-DRIVER-CLOCKS-OUT-1"],
        &[(
            "scope, evaluation, input_digest, limitation, supplied",
            "`Sim` (a calculation on what the file says, no real operation), `CompletedAudit` or `CompletedReplayAudit` (worked through to the end), the BLAKE3 hash of your file, what the program did not check, and your file again.",
        )],
    ),
    (
        &["FMT-LOAD-RETURNS-OUT-1", "FMT-DRIVER-CLOCKS-OUT-1"],
        &[("input_digest_scope", "`ExactContainingInputBytes`: the hash is of the whole file, byte by byte.")],
    ),
    (
        &["FMT-QUALITY-EVALUATE-OUT-1", "FMT-QUALITY-SEASON-OUT-1", "FMT-QUALITY-INVESTIGATION-OUT-1"],
        &[
            (
                "branch",
                "A step after a low result. `ProcessCorrection`: raise the average strength of the mix (for a low average of three). `ValidityReview`: was the test itself sound? `StructuralCalc`: does the part still carry its load? `ComparativeNdt`: tests without damage, such as a rebound hammer. `Cores`, `AdditionalTests`, `Remediation` (repair or strengthen), `Closure` (record the end).",
            ),
            (
                "applicability, reason, state",
                "`Mandatory`: must be done. `Optional`: may be done. `Inapplicable`: not now, with the `reason`; a later finding can change that. `state`: `Pending` (open), `Resolved` (settled) or `Skipped`.",
            ),
        ],
    ),
    (
        &["FMT-MIX-CHECK-IN-1"],
        &[
            (
                "the_two_files",
                "`--input` is the file that `mix solve` takes: the limits and the materials, as described here. `--recipe` is a second file with the recipe: one of your own, or an answer of `mix solve`, saved whole as it was printed (not only its `data`).",
            ),
            (
                "recipe of your own",
                "`{\"schema\": \"fconc.mix.recipe.v1\", \"draws\": [{\"material\": \"cement\", \"dry_kg\": \"150\"}, ...], \"metered_water_kg\": \"114\"}`. `draws` has every `id` of `materials` exactly once, with `\"0\"` for one that is not used. `dry_kg` is its dry mass (an `Aggregate`: oven-dry) in the whole batch. `metered_water_kg` is the water added at batching, without what comes in with the aggregate.",
            ),
            (
                "recipe from mix solve",
                "The input file has to be the one that was solved, byte for byte. The masses, the cost and the proof are worked out again, and any difference is refused (453). An answer with exit 4 is accepted if it has a `batch`.",
            ),
            (
                "no_tolerance",
                "The volume and `dosage_water_kg` have to come out exactly. A recipe in rounded kilograms therefore nearly always gives `feasible` false, with a small `slack` below 0 in an `absolute_volume` or `dosage_water` row. `as_batched` in the answer then says what the recipe makes and whether it meets the other limits.",
            ),
        ],
    ),
    (
        &["FMT-MIX-SOLVE-IN-1", "FMT-MIX-CHECK-IN-1"],
        &[
            (
                "numbers",
                "Every number is a text in quotes: `\"0.45\"`, or a fraction in lowest terms, `{\"numerator\": \"9\", \"denominator\": \"20\"}`. A bare JSON number, `.5`, `5.`, `+5`, `1e3` and `1,000` are refused (175). Counts, years and times are whole numbers in quotes. Every field is required unless its text here says otherwise; an unknown field is an error (exit 2).",
            ),
            (
                "units",
                "Masses are kg for the whole batch of `volume_m3`, not per m3 (the same if `volume_m3` is `\"1\"`). 1 lb = 0.45359237 kg; 1 short ton = 907.18474 kg; 1 cubic yard = 0.764554857984 m3. A price per ton of damp aggregate, times (1 + `moisture`), over the kg of that ton, is its price per dry kg.",
            ),
            ("schema", "Always `fconc.mix.solve.v1`."),
            (
                "water_model",
                "Only `FullDeficitAbsorption`: every aggregate is taken to soak up water to its full `absorption`. What it holds beyond that is free water in the mix; what it lacks it takes from the mixing water.",
            ),
            ("nominal_usd_year", "The year of all prices, 1 to 65535. A label: it changes no number."),
            ("volume_m3", "Volume of the batch, air included, above 0. The mix fills it exactly."),
            ("air_fraction", "Air as a share of `volume_m3`: `\"0.02\"` is 2%. From 0 to below 1."),
            (
                "dosage_water_kg",
                "The mixing water that counts for the water/cementitious ratio: metered water plus the aggregates' free water, without the water inside the aggregate. 0 or more. You give it and the mix has exactly that much; the solver does not look for a better amount. So `max_water_cementitious_ratio` in effect sets a least amount of cementitious material, `dosage_water_kg` / the ratio.",
            ),
            ("water_density_kg_m3", "Above 0; usually `\"1000\"`."),
            ("water_usd_per_kg", "Price of the metered water, 0 or more."),
            ("minimum_cementitious_kg", "The least cement and `Scm` together, above 0."),
            (
                "max_water_cementitious_ratio",
                "The highest `dosage_water_kg` / (cement + `Scm`), by mass, above 0. The limit itself passes, as with every limit here.",
            ),
            (
                "max_scm_fraction",
                "The highest share of all `Scm` together in cement + `Scm`, by mass: `\"0.5\"` is 50%. 0 to 1.",
            ),
            (
                "max_pivots",
                "After how many steps the search gives up, 0 to 2048. The example needs fewer than 20. A higher limit never changes a finished answer, so `\"2048\"` is safe. `mix check` wants the field and does not use it.",
            ),
            (
                "materials",
                "1 to 31 materials, at least one of them `Cement` or `Scm`. Rows of the answer count them from 0 in this order.",
            ),
            ("materials[].id", "A name of your own, each only once."),
            ("materials[].source", "Any text that says where the figures come from. Not empty; not looked up."),
            (
                "materials[].kind",
                "`Cement`; `Scm`, a supplementary cementitious material such as slag or fly ash; `Filler`, a powder that does not count as cementitious; `Aggregate`, sand or stone.",
            ),
            ("materials[].density_basis", "`SSD` for an `Aggregate`, `DryParticle` for the three others."),
            (
                "materials[].density_kg_m3",
                "Density of the particles themselves, above 0: specific gravity times 1000, never the bulk density. For an `Aggregate` in the saturated surface-dry state.",
            ),
            ("materials[].minimum_dry_kg", "The least that has to go into the batch, dry; `\"0\"` if nothing has to."),
            (
                "materials[].available_dry_kg",
                "The most that may go in, dry; not below `minimum_dry_kg`. For an `Aggregate` both are oven-dry kg.",
            ),
            ("materials[].usd_per_dry_kg", "Price per kg of the same dry mass, 0 or more."),
            (
                "materials[].moisture",
                "Only for an `Aggregate`, and required there: all the water in it as batched, as a share of its oven-dry mass. `\"0.05\"` is 5%; `\"5\"` would be 500% and is not accepted. 0 or more.",
            ),
            (
                "materials[].absorption",
                "Only for an `Aggregate`, and required there: the water that it holds when saturated and surface-dry, as a share of its oven-dry mass. 0 or more.",
            ),
        ],
    ),
    (
        &["FMT-MIX-SOLVE-IN-1"],
        &[
            (
                "what_it_leaves_out",
                "It knows no strength, slump, grading or admixture dose. Nothing ties sand to stone: it fills the volume with whatever is cheapest for it, normally one aggregate (or a `Filler`), up to its `available_dry_kg`, and gives the others only their `minimum_dry_kg`. To hold a proportion, set `minimum_dry_kg` and `available_dry_kg` of each. Among several `Scm` it chooses by cost alone as well.",
            ),
            (
                "too_many_digits",
                "The answer is given in exact fractions of at most 38 digits above and below the stroke. Nine materials whose densities, masses and prices all have four to six digits needed more in a trial, which is refused (172); with the densities rounded to whole kg/m³ the same mix was solved.",
            ),
        ],
    ),
    (
        &["FMT-MIX-SOLVE-OUT-1"],
        &[
            (
                "the_answer",
                "`batch`: weigh `batch.draws[].batched_kg` of each material (its moisture is included) and add `batch.metered_water_kg` of water, for the whole `volume_m3`. `minimum_cost_usd` is the cost of it. No cheaper mix meets the limits if `solve_status` is `VerifiedOptimal`.",
            ),
            (
                "solve_status, verified_optimal",
                "`VerifiedOptimal` with true (exit 0): the least cost is proved. `FeasibleIncumbent` with false (exit 4): `max_pivots` ran out; the `batch` meets every limit and costs `incumbent_cost_usd`, but a cheaper one may exist. Raise `max_pivots`. If it ran out before any mix was found, the answer is refusal 451, also exit 4, without a `batch`.",
            ),
            (
                "no mix is possible",
                "Refusal 454 (exit 3). Its text lists the rows that cannot all hold: `material[0].stock` and `material[0].minimum` (`available_dry_kg` and `minimum_dry_kg` of the first material), `absolute_volume` and `dosage_water` (each with `.upper` and `.lower`), `cementitious.minimum`, `water_cementitious.maximum`, `scm_fraction.maximum`. Ease one of those far enough.",
            ),
            (
                "certificate",
                "The proof: `dual_lower_bound_usd` equals the cost and `gap_usd` is 0. `row_multipliers` lists the limits that keep the cost up: easing that `row` by one kg (one m3 for `absolute_volume`) can save at most `multiplier` dollars. A `max_water_cementitious_ratio` or `max_scm_fraction` that is 0.01 higher eases its row by 0.01 x `cementitious_kg`; `robot-docs mix check` tells what each row compares. A row that is not listed has 0.",
            ),
            (
                "lower_bound, gap_usd, budget_code",
                "Only with exit 4. `lower_bound.value_usd` is always 0 with empty `row_multipliers`, so `gap_usd` is the whole cost: it does not tell how near the least cost is. `budget_code` is 451.",
            ),
        ],
    ),
    (
        &["FMT-MIX-CHECK-OUT-1"],
        &[
            (
                "the_answer",
                "`feasible`: true if the recipe meets every limit of the input file. If false, the rows of `constraints` with `satisfied` false say which it breaks and `slack` by how much. The exit is 0 either way. A recipe in rounded kilograms is nearly always false, as volume and water have to come out exactly: read `as_batched` for it.",
            ),
            (
                "constraints[].slack",
                "What is left before the limit; below 0 it is broken. m3 for `absolute_volume`, otherwise kg. `absolute_volume.upper` above 0: the batch comes out that much too small; below 0: too large. `dosage_water.upper` above 0: that much mixing water is missing; below 0: too much. The `.lower` rows are the same with the other sign, and both have to be 0.",
            ),
            (
                "constraints[].row",
                "`material[0]` is the first of `materials`: `.stock` is its `available_dry_kg`, `.minimum` its `minimum_dry_kg`, `.nonnegative` that its mass is not below 0. `cementitious.minimum`; `water_cementitious.maximum`: `max_water_cementitious_ratio` times the cementitious mass, less `dosage_water_kg`; `scm_fraction.maximum`: `max_scm_fraction` times the cementitious mass, less the `Scm`.",
            ),
            ("candidate_cost_usd", "What the recipe costs, also where it is not `feasible`."),
            (
                "verified_optimal, verified_lower_bound_usd, gap_usd",
                "For a recipe of your own always false, null and null: it is checked against the limits and not against the cheapest mix. For a saved answer of `mix solve` with exit 0: true, the least cost and 0. For one with exit 4: false, 0 and the whole cost.",
            ),
            ("recipe_digest", "A fingerprint of the recipe file's exact bytes."),
            ("batch: null", "The recipe is not `feasible`, so no batch is worked out."),
            (
                "as_batched",
                "What the recipe makes by itself, `feasible` or not, as rounded decimals. `volume_m3` has the air as `air_fraction` of it; `yield_percent` is that volume over the one asked for. `dosage_water_kg` is the metered water plus the aggregates' free water, and `dosage_water_off_kg` how much more than asked for (below 0: less). `water_cementitious_ratio` and `scm_fraction` are over `cementitious_kg` and null without any. `batched_mass_kg` is the weight of everything. `meets_other_limits`: true if stocks, minimums, `max_scm_fraction` and `max_water_cementitious_ratio` hold with the water that is really there. How far volume and water may be off is yours to say. The whole field is null if its numbers do not fit the program's fractions.",
            ),
        ],
    ),
    (
        &["FMT-MIX-SOLVE-OUT-1", "FMT-MIX-CHECK-OUT-1"],
        &[
            (
                "numbers_in_the_answer",
                "Amounts are exact fractions: `{\"numerator\": \"11307\", \"denominator\": \"250\"}` is 11307 / 250 = 45.228. Divide and round them yourself. Counts and years are whole numbers in quotes.",
            ),
            (
                "batch.draws[]",
                "`material` is your `id`. `dry_kg`: its dry mass (`mass_basis` `DryPowder`, or `OvenDry` for an `Aggregate`). `batched_kg`: the same with its moisture, as the scale shows it. `ssd_kg`: saturated surface-dry, null for a powder. `free_water_kg`: what it adds to the mixing water, below 0 if it takes some. `absolute_volume_m3`: volume of its particles. `cost_usd`: its cost. The other fields repeat your input; `moisture` and `absorption` are null for a powder.",
            ),
            (
                "batch, water",
                "`metered_water_kg`: water to add. `dosage_water_kg`: that plus all `free_water_kg`, as you asked for. `total_water_kg`: metered water plus all water in the aggregate, the absorbed too.",
            ),
            (
                "batch, the rest",
                "`cementitious_kg`: cement + `Scm`. `water_cementitious_ratio`: `dosage_water_kg` over it. `scm_fraction`: `Scm` over it. `batched_mass_kg`: weight of everything, water included. `volume_m3`: air included. `cost_usd`: materials and metered water.",
            ),
            ("limits", "The limits of your input file again, as fractions."),
            (
                "scope, input_digest",
                "`scope` is always `Sim`: a calculation on your figures; nothing was measured, looked up or ordered. `input_digest` is a fingerprint of the input file's exact bytes.",
            ),
        ],
    ),
    (
        &["FMT-MIX-MATCH-RISK-IN-1"],
        &[
            ("schema, at", "`fconc.mix.match-risk.v1` and `AcceptanceProbability`; nothing else is accepted."),
            (
                "target_probability",
                "The chance that you want that a whole series of tests passes, above 0 and at most 1: `\"0.99\"`. A series passes if no test is more than 500 psi (above 5,000 psi specified: 10%) under `specified_psi` and no average of three tests in a row is under it.",
            ),
            (
                "reference_law, candidate_law",
                "For each mix, your assumption of how a whole series may turn out: `id` (a name of your own), `mix_version` (the same as in that mix), `evidence` (any text of your own), `sampled_at_us` and `paths`. If both have the same `id`, everything in them has to be the same.",
            ),
            (
                "sampled_at_us (in each law)",
                "One time for each test, 1 to 128, rising, from `support.start_us` to before `support.end_us`. The same list in both laws.",
            ),
            (
                "paths[] (in each law)",
                "One path is one way in which the whole series may turn out: `id` (a name of your own, once in its law), `probability` (above 0; all add up to exactly 1, so write a third as a fraction) and `offsets_psi`: for each test, in order, its strength less the mean that the mix aims at. For each test the offsets of all paths, weighted by `probability`, have to average exactly 0. At most 1,024 paths and 32,768 offsets in a law.",
            ),
        ],
    ),
    (
        &["FMT-MIX-COMPARE-IN-1"],
        &[("schema, at", "`fconc.mix.compare.v1` and `Acceptance`; nothing else is accepted.")],
    ),
    (
        &["FMT-MIX-COMPARE-IN-1", "FMT-MIX-MATCH-RISK-IN-1"],
        &[
            (
                "numbers",
                "Every number is a text in quotes: `\"0.45\"`, or a fraction in lowest terms, `{\"numerator\": \"9\", \"denominator\": \"20\"}`. A bare JSON number, `.5`, `5.`, `+5`, `1e3` and `1,000` are refused (175). Counts, years and times are whole numbers in quotes. Every field is required unless its text here says otherwise; an unknown field is an error (exit 2).",
            ),
            (
                "reference, candidate",
                "The two mixes, the old one and the new one, say. Each has `mix`, `mix_version`, `scope` and `dispersion`. A `mean_strength_psi` is refused.",
            ),
            (
                "names",
                "`mix`, `project`, `family`, `protocol`, `lab`, `method`, `sampling_point`, `record` and `evidence` are texts of your own, not empty, at most 128 bytes, `population` 256. Nothing is looked up; they only have to be spelled the same where they mean the same.",
            ),
            ("mix_version", "64 hexadecimal digits that stand for the version of the mix. You may make them up."),
            (
                "scope",
                "What both are judged by. It has to be the same in both mixes, field by field, or the command refuses (111).",
            ),
            ("scope.protocol_version", "A whole number, 1 to 65535."),
            (
                "scope.criterion, scope.fcr_rule",
                "Always `ACI318-19-26.12.3.1` (the two strength tests for acceptance) and `Plan20.3.FCR` (the program's name for the formulas of the required average strength, f'cr).",
            ),
            ("scope.specified_psi", "The specified strength f'c in psi, above 0."),
            (
                "scope.age_days, scope.age_tolerance_days",
                "The age at test: 7, 28, 56 or 90 days. The tolerance: 0 or more days, less than the age.",
            ),
            (
                "scope.specimen",
                "`size`: `6x12` or `4x8` inch cylinders. `cure`: `StandardCured`; `FieldCured` is refused (111). `lab`, `method`, `sampling_point`: your texts.",
            ),
            (
                "scope.support",
                "What the records cover: `population` in your words, and the time from `start_us` to before `end_us`, in microseconds from any zero that you choose, the same in the whole file.",
            ),
            (
                "dispersion",
                "The record of past tests. `kind`: always `Documented`. `rule`: always `Plan20.3.FCR`. `standard_deviation_psi`: 0 or more. `observations`: how many tests it rests on: `15`, `20`, `25`, or `30` and more; any other count is refused (115), so with 22 tests give 20, which errs on the safe side. `record`: a name for the record; the same name in both mixes needs the same two figures.",
            ),
            (
                "cement_response",
                "Optional; leave it out or null for no cement or cost figures. `material`: `Cement`. `volume_basis`: `YieldedConcreteYd3`. `psi_per_lb_per_yd3`: how many psi one more pound of cement in a cubic yard brings, above 0; your assumption for both mixes. `evidence`: a text of your own.",
            ),
            (
                "cement_response.price",
                "Optional; leave it out or null for no dollars. `currency`: `USD`. `basis`: `Nominal`. `year`: 1 to 9999. `usd_per_lb`: 0 or more. `evidence`: a text of your own.",
            ),
        ],
    ),
    (
        &["FMT-MIX-COMPARE-OUT-1"],
        &[
            (
                "the_answer",
                "`required_average_reduction_psi`: the reference's required average strength (f'cr) less the candidate's. Above 0, the candidate may aim that much lower; below 0, it has to aim higher. Each one's f'cr is `required_average_psi` in `reference` and `candidate`.",
            ),
            (
                "comparison_kind, acceptance_probability_status",
                "`MatchedRequiredAverageFloor` and `NotEvaluated`: only the two f'cr are compared. How likely either mix is to fail a test is not worked out; `mix match-risk` does that.",
            ),
            (
                "maturity, reference_kind",
                "`ToyFixture`: an example calculation, not for accepting real concrete. `FileLocalSyntheticLabels`: your names are only labels in this file.",
            ),
        ],
    ),
    (
        &["FMT-MIX-MATCH-RISK-OUT-1"],
        &[
            (
                "the_answer",
                "`required_mean_psi` in `reference` and in `candidate`: the least mean strength that each mix has to aim at. `required_mean_reduction_psi` is the reference's less the candidate's: above 0, the candidate may aim that much lower; below 0, it has to aim higher.",
            ),
            (
                "required_mean_psi, binding",
                "The highest of three, and `binding` names which: `DocumentedFloor`, f'cr (`documented_floor.required_average_psi`); `ProbabilityTarget`, the least mean that reaches `target_probability` (`probability_quantile_psi`); `NonnegativeStrengthSupport`, the least mean at which no test of any path is below 0 psi (`minimum_physical_mean_psi`). Equal ones are all named.",
            ),
            (
                "probabilities",
                "At `required_mean_psi`. `all_criteria`: the whole series passes. `any_individual_deficiency`: at least one test is too low by itself. `any_trend_nonconformance`: at least one average of three in a row is under `specified_psi`. `both_trigger_types`: both happen in one series. `target_overshoot`: `all_criteria` less the target.",
            ),
            (
                "probabilities_at_documented_floor",
                "The same if the mix aimed only at f'cr; null if some test would then be below 0 psi.",
            ),
            (
                "probability_below_quantile, probability_at_quantile",
                "The chance that the series passes with a mean just under `probability_quantile_psi` (short of the target) and at it (the target or more).",
            ),
            (
                "path_thresholds[]",
                "For each path the least mean at which it passes: `individual_mean_psi` for the single tests, `rolling_mean_psi` for the averages of three (null with fewer than three tests), `required_mean_psi` the higher of them.",
            ),
            (
                "dependence",
                "How far the tests move together. `offset_variances_psi2`: variance of each test. `offset_means_psi`: always 0. `variance_of_series_average_psi2`: of the average of the series. `average_pair_covariance_psi2`: null with one test. `average_pair_correlation`: 0 if on average unrelated, 1 if they move as one. `effective_test_count`: so many unrelated tests would average out as well. The last two are null where the tests have different variances or none. `joint_law_replaced_by_correlation` is always false: the chances come from your paths.",
            ),
            ("documented_floor_reduction_psi", "The difference of the two f'cr alone, as `mix compare` gives it."),
            (
                "achieved_probabilities_equal",
                "Whether `all_criteria` is the same for both. Both reach the target, but one may pass it by more.",
            ),
            (
                "supplied_joint_law, series_test_count, limits",
                "Your law again, as you wrote it; the number of tests in a series; and the most that a law may have: `max_paths_per_law`, `max_tests_per_series`, `max_path_test_values_per_law` (paths times tests).",
            ),
            (
                "fixed words",
                "`law_scope`, `probability_semantics`, `matching_rule`, `effective_count_semantics`, `empirical_calibration` (`NotAssessed`) and `generalizes_to_unlisted_paths` (false) never change. They say: the chances are exact for the paths that you gave, and nobody has compared those paths with real tests.",
            ),
        ],
    ),
    (
        &["FMT-MIX-COMPARE-OUT-1", "FMT-MIX-MATCH-RISK-OUT-1"],
        &[
            (
                "numbers_in_the_answer",
                "Amounts are exact fractions: `{\"numerator\": \"11307\", \"denominator\": \"250\"}` is 11307 / 250 = 45.228. Divide and round them yourself. Counts and years are whole numbers in quotes.",
            ),
            (
                "required average strength (f'cr)",
                "In `reference` and `candidate` (`mix match-risk`: in their `documented_floor`). With s the standard deviation and k `sample_factor` (1.16 for 15 tests, 1.08 for 20, 1.03 for 25, 1 from 30): `three_test_average_psi` is f'c + 1.34 k s; `individual_test_psi` is f'c + 2.33 k s - 500, or 0.90 f'c + 2.33 k s if f'c is above 5,000 psi. `required_average_psi` is the higher one, `margin_psi` that less f'c.",
            ),
            (
                "governing_branch",
                "Which one is higher: `ThreeTestAverage`, `IndividualTest`, or `Both` if they are equal.",
            ),
            (
                "source_status, source",
                "`FACT[U]`: the formulas and factors have not been checked against the printed standard. `source` names the project's own notes.",
            ),
            (
                "cement_equivalent",
                "Null without a `cement_response`. `reduction_lb_per_yd3`: the difference in psi (`required_average_reduction_psi`; in `mix match-risk` `required_mean_reduction_psi`) over your `psi_per_lb_per_yd3`, the cement per cubic yard that the candidate could save; below 0 it needs more. `reduction_usd_per_yd3`: that at your price, null without one. `evidence_class` `Assumed` and `actual_savings_established` false always: it follows from your assumption, not from tests. `supplied_response` repeats it.",
            ),
            ("matched_scope", "The `scope` that both mixes share, as you wrote it."),
            ("difference_direction", "Always `ReferenceMinusCandidate`, for every difference."),
            (
                "scope, input_digest",
                "`scope` is always `Sim`: a calculation on your figures; nothing was measured, looked up or ordered. `input_digest` is a fingerprint of the input file's exact bytes.",
            ),
        ],
    ),
    (
        &["FMT-RAWMIX-CHECK-IN-1"],
        &[
            (
                "the_two_files",
                "`--input` is the file that `rawmix solve` takes: the lots, assays and windows, as described here. `--recipe` is a second file with the tonnes: a recipe of your own, or an answer of `rawmix solve`, saved whole as it was printed (not only its `data`).",
            ),
            (
                "recipe of your own",
                "`{\"schema\": \"fconc.rawmix.recipe.v1\", \"draws\": [{\"lot\": \"limestone\", \"dry_tonnes\": \"50\"}, ...]}`. `draws` has every `id` of `lots` exactly once, with `\"0\"` for one that is not used. The tonnes are dry and have to add up to the input's `dry_tonnes` exactly; there is no tolerance.",
            ),
            (
                "recipe from rawmix solve",
                "The input file has to be the one that was solved, byte for byte. The tonnes, the cost and the proof are worked out again, and a difference is refused (453). An answer with exit 4 is accepted if it has `draws`.",
            ),
        ],
    ),
    (
        &["FMT-RAWMIX-SOLVE-IN-1", "FMT-RAWMIX-CHECK-IN-1"],
        &[
            (
                "numbers",
                "Every number is a text in quotes: `\"0.45\"`, or a fraction in lowest terms, `{\"numerator\": \"9\", \"denominator\": \"20\"}`. A bare JSON number, `.5`, `5.`, `+5`, `1e3` and `1,000` are refused (175). Counts, years and times are whole numbers in quotes. Every field is required unless its text here says otherwise; an unknown field is an error (exit 2).",
            ),
            ("schema", "Always `fconc.rawmix.solve.v1`."),
            (
                "basis",
                "Always `OvenDryMassPercent`: oxides as a percent of the lot's oven-dry mass, before firing. If the laboratory reports them loss-free (on the ignited mass), multiply by (1 - loss on ignition) first.",
            ),
            (
                "lsf_convention",
                "Always `Uncorrected_2.8S_1.18A_0.65F`: LSF = 100 x CaO / (2.8 x SiO2 + 1.18 x Al2O3 + 0.65 x Fe2O3), with no correction for SO3. SM = SiO2 / (Al2O3 + Fe2O3). AM = Al2O3 / Fe2O3.",
            ),
            (
                "set_kind",
                "`AdmittedFinite`: you give a list of assays in `members` and no `outer_box`. `ConservativeOuter`: you give a range for each oxide in `outer_box` and no `members`. Anything else is refused (178).",
            ),
            ("nominal_usd_year", "The year of the prices, 1 to 65535. A label: it changes no number."),
            ("dry_tonnes", "Dry metric tonnes to make, above 0; the blend has exactly that."),
            (
                "windows",
                "`lsf`, `sm` and `am`, all three. `low` and `high`: the least and the highest value allowed, 0 or more, both included. LSF is on the scale of 100: write `\"95\"`, not `\"0.95\"`.",
            ),
            (
                "windows.*.min_denominator_pct",
                "The least that the lower part of the ratio may be, in percent of the dry blend, above 0: for `lsf` 2.8 x SiO2 + 1.18 x Al2O3 + 0.65 x Fe2O3, for `sm` Al2O3 + Fe2O3, for `am` Fe2O3. It keeps a ratio from resting on almost nothing; a small figure hardly limits the blend.",
            ),
            (
                "lots",
                "1 to 12 stockpiles. `id`: a name of your own, once. `available_dry_t`: dry metric tonnes on hand, 0 or more; the most that may be drawn. `usd_per_dry_t`: price per dry metric tonne, 0 or more. `custody`: your reference to the pile's receipt. `loi_ref`: your reference to its loss on ignition. These two are any text, not empty, and are neither looked up nor used in the arithmetic. A least amount of a lot cannot be asked for.",
            ),
            (
                "members",
                "1 to 12 sets of assays, each a way in which all lots may turn out at the same time (a sample of each lot from the same day, say). One set of tonnes has to keep all three ratios in their windows in every member.",
            ),
            (
                "members[]",
                "`id`: a name of your own, once. `support`: any text that says what was sampled. `assays`: one for each lot: `lot` (its `id`), `cao`, `sio2`, `al2o3`, `fe2o3` in percent, 0 or more, together at most 100.",
            ),
            (
                "outer_box",
                "`support`: any text that says where the ranges come from. `assays`: one for each lot: `lot`, `low` and `high`, each with `cao`, `sio2`, `al2o3`, `fe2o3` in percent; `high` not below `low` and at most 100, the four of `low` together at most 100. The blend has to hold for every combination inside the ranges, also ones that no real sample has.",
            ),
            (
                "max_pivots",
                "After how many steps the search gives up, 0 to 2048. The examples need fewer than 20. A higher limit never changes a finished answer, so `\"2048\"` is safe. `rawmix check` wants the field and does not use it.",
            ),
        ],
    ),
    (
        &["FMT-RAWMIX-SOLVE-IN-1"],
        &[(
            "too_many_digits",
            "Each number that you give may have up to 38 digits. The answer has as many as it needs: with eight lots and six members often more than 38 above and below the stroke, so read it with whole numbers of any length, or take `about_t` and `about_usd`. `rawmix check` takes such answers, up to 1,000 digits a number.",
        )],
    ),
    (
        &["FMT-RAWMIX-SOLVE-OUT-1"],
        &[
            (
                "the_answer",
                "`draws[].dry_tonnes`: dry metric tonnes to take of each lot, exactly, and `about_t` the same to three decimals. `minimum_cost_usd`, and `about_usd` to three decimals: what they cost; no cheaper blend meets the windows (exit 0).",
            ),
            (
                "the steps ran out",
                "Exit 4. `solve_status` `FeasibleIncumbent`: the `draws` meet every window and cost `incumbent_cost_usd`, but cheaper ones may exist. `dual_lower_bound_usd`: no blend costs less; it is the price of the cheapest lots that make up the tonnes, chemistry left aside (`bound_basis` says so). `gap_usd`: the difference. `verified_optimal` is false, `budget_code` 451. If the steps ran out before any blend was found, the answer is refusal 451, also exit 4, without `draws`. Raise `max_pivots`.",
            ),
            (
                "no blend is possible",
                "Refusal 454 (exit 3). Its text lists the rows that cannot all hold, such as `lot[0].available` (stock of the first lot), `dry_tonnes.min`, `member[1].lsf.max` (the upper LSF limit with the second member) or `outer_box.sm.min`.",
            ),
            (
                "certificate_scope",
                "`TestedMembers`: the windows hold for each of your `members`, and nothing is said of other assays. `ConservativeOuter`: they hold for every assay inside your `outer_box`.",
            ),
            (
                "members[].moduli",
                "What the blend reaches with each `member`: `value` of `lsf` (scale of 100), `sm` and `am`, and `denominator_pct`, the lower part of that ratio in percent of the dry blend.",
            ),
            (
                "outer_box.moduli",
                "The worst that the ranges allow: `minimum` and `maximum` of each ratio, and `min_denominator_pct`, the least lower part. `lower_face`, `upper_face` and `floor_face` say which ends of the oxide ranges give them. `warning`: some of those combinations may be impossible in a real stone.",
            ),
            (
                "certificate",
                "The proof: `status` `VerifiedOptimal`, `dual_lower_bound_usd` equal to the cost, `gap_usd` 0. `row_multipliers` lists the limits that keep the cost up; a `row` that is not listed has a `multiplier` of 0. Easing a `dry_tonnes` or `lot` row by one tonne can save at most `multiplier` dollars.",
            ),
            ("limitation", "What is not counted: fuel ash, minor oxides, assays other than yours. Absent with exit 4."),
            ("total_dry_t", "The `dry_tonnes` asked for."),
        ],
    ),
    (
        &["FMT-RAWMIX-CHECK-OUT-1"],
        &[
            (
                "the_answer",
                "`feasible_on_set`: true if the recipe keeps every limit with every member (or everywhere in the `outer_box`). If false, the rows of `constraints` with `satisfied` false say which it breaks. The exit is 0 either way.",
            ),
            (
                "constraints[].row",
                "`lot[0]` is the first of `lots`, `member[0]` the first of `members`. `dry_tonnes.max` and `.min`: the total; both 0 if it is met. `lot[0].available`: stock left. `lot[0].nonnegative`: its tonnes. `member[0].lsf.min` and `.max`: the window's two ends; `.denominator`: `min_denominator_pct`; `sm` and `am` alike. With an `outer_box` they are called `outer_box.lsf.min` and so on.",
            ),
            (
                "constraints[].slack",
                "What is left before the limit; below 0 it is broken. Dry tonnes in the `dry_tonnes` and `lot` rows. In a `.min` or `.max` row it is not in units of the ratio: divide it by `dry_tonnes` and by the ratio's lower part in percent to get how far the ratio is from the limit. With `members` that lower part is the `.denominator` `slack` / `dry_tonnes` + `min_denominator_pct`. The example: 4140 / 100 + 1 = 42.4, and -45000 / 100 / 42.4 is an LSF 10.6 above its limit.",
            ),
            ("draw_cost_usd", "What the recipe costs, also where it breaks a limit."),
            (
                "verified_optimal",
                "True only for a saved answer of `rawmix solve` with exit 0, whose proof held. For a recipe of your own always false: it is not compared with the cheapest blend.",
            ),
            (
                "dual_lower_bound_usd, gap_usd",
                "Only for a saved answer with exit 4: no blend costs less than the first, and the recipe costs `gap_usd` more.",
            ),
            ("certificate_scope", "`TestedMembers` with `members`, `ConservativeOuter` with an `outer_box`."),
            ("recipe_digest", "A fingerprint of the recipe file's exact bytes."),
        ],
    ),
    (
        &["FMT-RAWMIX-SOLVE-OUT-1", "FMT-RAWMIX-CHECK-OUT-1"],
        &[
            (
                "numbers_in_the_answer",
                "Amounts are exact fractions: `{\"numerator\": \"11307\", \"denominator\": \"250\"}` is 11307 / 250 = 45.228. Divide and round them yourself. Counts and years are whole numbers in quotes.",
            ),
            (
                "scope, input_digest",
                "`scope` is always `Sim`: a calculation on your figures; nothing was measured, looked up or ordered. `input_digest` is a fingerprint of the input file's exact bytes.",
            ),
        ],
    ),
    (
        &["FMT-TWIN-BOUNDS-IN-1"],
        &[
            (
                "what_it_is_for",
                "You know a few totals (a district's, say) and a ceiling for each plant, and want to know between which figures a single plant must lie. The program gives the lowest and the highest that fit. It holds no data of real plants: every figure is yours.",
            ),
            (
                "numbers",
                "Every number is a text in quotes: `\"0.45\"`, or a fraction in lowest terms, `{\"numerator\": \"9\", \"denominator\": \"20\"}`. A bare JSON number, `.5`, `5.`, `+5`, `1e3` and `1,000` are refused (175). Counts, years and times are whole numbers in quotes. Every field is required unless its text here says otherwise; an unknown field is an error (exit 2).",
            ),
            (
                "basis.quantity",
                "`PeriodOutput`: tonnes made in one period. Then `basis` also has `product` (`Clinker` or `Cement`), `unit` (always `MetricTonne`), `period_start_us` and `period_end_us` (microseconds from any zero that you choose, the end later) and `population`. `Capacity`: what plants could make. Then it has only `measure` and `population`.",
            ),
            (
                "names",
                "`population`, every `id`, `scope` and `scope_evidence` are texts of your own, not empty, at most 256 bytes. Nothing is looked up. An `id` stands only once in its list.",
            ),
            (
                "assets",
                "1 to 32 plants: `id` and `upper`, the most that it can have made (or its highest capacity), 0 or more. The least is always 0. Their order is the order of all `coefficients`.",
            ),
            (
                "disclosures",
                "The totals that you know; may be an empty list. At most 128, and the plants plus twice the exact totals at most 128. `coefficients`: one number for each plant: `\"1\"` if the total counts it, `\"0\"` if not. Shares and negative numbers are allowed. `value`: the total.",
            ),
            (
                "disclosures[].noise_variance",
                "`\"0\"`: the total is exact, and the bounds use it to the last digit, also if it was rounded. Above 0 (the square of its standard error): the total is uncertain, and the bounds ignore it; it only counts for `data_identifiability`.",
            ),
            (
                "disclosures[].provenance_cluster",
                "64 hexadecimal digits that stand for one published figure; you may make them up. Copies of the same figure get the same digits and count once; they must agree in `coefficients`, `value` and `noise_variance`, or the command refuses (455). Two different figures need different digits, also if one report has both.",
            ),
            (
                "disclosures[].scope_evidence",
                "In your words, how you know that the total covers just those plants. Required, not checked.",
            ),
            (
                "functionals",
                "What you ask, 1 to 32 questions: `id` and `coefficients`, one for each plant. `[\"1\",\"0\",\"0\"]` asks for the first plant, `[\"1\",\"1\",\"0\"]` for the first two together, `[\"1\",\"-1\",\"0\"]` for their difference.",
            ),
            (
                "max_pivots_per_endpoint",
                "After how many steps the search for one end of one answer gives up, 0 to 4096; times 2, times the number of `functionals`, at most 16384. `\"256\"` always fits.",
            ),
            (
                "measure (Capacity)",
                "All seven fields are required. `total_over_days`: null for a rate; for a total, the days that it covers. `operating_hours_per_year`: 1 to 8784, or null. `scope`: which kilns or mills it takes in; it has to be the same text everywhere. `kind`: a figure of another kind than that of `basis` is refused (166), and so is one of the other product. A `ton` of `Unstated` is always refused (162).",
            ),
            (
                "year, measure of a figure (Capacity)",
                "Each of `assets` and `disclosures` needs `year`, 1 to 65535; years may differ. Its own `measure` is needed only if it is not the one of `basis`. The one conversion is from a total to the rate of `basis`, if both state the same `operating_hours_per_year`: total x 365 x hours in the `per` of `basis` (1, 24 or 8760) / (`operating_hours_per_year` x `total_over_days`). 990,000 t in 365 days at 7,920 hours is 3,000 by the `Day`, a day of 24 running hours. A rate by the `Day` does not become one by the `Year`.",
            ),
        ],
    ),
    (
        &["FMT-TWIN-BOUNDS-OUT-1"],
        &[
            (
                "the_answer",
                "`results[]`, one for each of your `functionals` by `id`: `interval.lower` and `interval.upper` are the least and the highest value that fit the ceilings and the exact totals, in the units of `basis`. Every value between them is possible; which is likelier is not said. Look at `state` first.",
            ),
            (
                "results[].state",
                "`CertifiedBounds`: there is an `interval`. `InfeasibleCertified`: your exact totals and ceilings contradict each other; `interval` is null, and the exit is still 0. `Incomplete`: the steps ran out; raise `max_pivots_per_endpoint` (exit 4).",
            ),
            (
                "numbers_in_the_answer",
                "Amounts are exact fractions: `{\"numerator\": \"11307\", \"denominator\": \"250\"}` is 11307 / 250 = 45.228. Divide and round them yourself. Counts and years are whole numbers in quotes.",
            ),
            (
                "results[].data_identifiability.state",
                "What the totals say about the question, uncertain ones included, ceilings left aside. `IdentifiedFunctional`: it can be put together from the totals; with an uncertain one the `interval` can still be wide. `UnidentifiedDirection`: it can shift with no total changing, so the totals alone say nothing about it; `nullspace` lists the shifts among the plants that leave every total as it is. `PartiallyIdentifiedSet`: something in between, with the `interval` again.",
            ),
            (
                "results[].certificate (InfeasibleCertified)",
                "The rows of `constraints` whose `weight` in `row_multipliers` is not 0 are the ones that contradict each other. `kind` is `Farkas`.",
            ),
            (
                "minimum_certificate, negative_maximum_certificate",
                "The proofs of the two ends; you need them only to check the program. `point`: a `quantity` for each `asset` that gives that end. `minimized_objective`: the end; in the second it has the other sign. `row_multipliers`: a `weight` for each row of `constraints`. `kind` is `Optimal`.",
            ),
            (
                "minimum, negative_maximum (Incomplete)",
                "How far each end came: `state` is `CertifiedEndpoint` (done, with its `certificate`) or `BudgetExhausted`, with an `incumbent` or null: a possible `point`, its `objective` and a `dual_lower_bound` or null. `feasibility` is `VerifiedFeasible` if some set of figures was found that fits, else `NotEstablished`.",
            ),
            (
                "constraints",
                "Your ceilings and exact totals as rows: the sum of `coefficients` times the plants is at most `upper_bound`. `upper:A` is the ceiling of A; `total:...:upper` and `total:...:lower` are the two sides of an exact total, named by its `provenance_cluster`. `implicit_nonnegativity` true: besides, no plant is below 0.",
            ),
            (
                "assets, basis, supplied_disclosures",
                "Your input again, as you wrote it. `fitted_provenance_clusters`: the different figures among the totals, each counted once.",
            ),
            (
                "fixed words",
                "`semantics` is `ExactFeasibleSet`, `posterior_contraction` null and `empirical_calibration` `NotAssessed` always: no chance is given, and nothing was compared with real plants.",
            ),
            (
                "scope, input_digest",
                "`scope` is always `Sim`: a calculation on your figures; nothing was measured, looked up or ordered. `input_digest` is a fingerprint of the input file's exact bytes.",
            ),
        ],
    ),
    (
        &["FMT-FORECAST-SCORE-IN-1"],
        &[
            (
                "which_rule",
                "`--rule` follows the form of the forecast. `quantile`: values with the chance of staying below each. `winkler`: one range. `wis`: a middle value with several ranges. `brier`: the chance of a yes-or-no event. `categorical`: chances of several classes, of which one comes true. An option that belongs to another rule is refused with exit 2.",
            ),
            (
                "--quantiles",
                "One `LEVEL:VALUE:WEIGHT` for each quantile. LEVEL is the share of cases, between 0 and 1, in which the outcome should lie below VALUE. VALUE is in `--unit`. WEIGHT says how much that quantile counts; use 1 for all if you have no reason to do otherwise. The weights are used as given, so twice the weights give twice the score.",
            ),
            (
                "--alpha",
                "The share of outcomes that may fall outside the range, not the share inside: 0.2 goes with a range that should hold 80 percent of the outcomes. The ALPHA in `--intervals` means the same. `--lower` and `--upper` may be equal.",
            ),
            (
                "--outcome",
                "What really happened. For `quantile`, `winkler` and `wis` an amount in `--unit`. For `brier` 1 if the event came and 0 if not. For `categorical` the place of the class that came true in `--probabilities`, counted from 0. Negative amounts are written as they are, such as `--outcome -1.5`.",
            ),
            (
                "--unit",
                "Only a label that is repeated in the answer. Nothing is converted, so all amounts must already be in that unit.",
            ),
        ],
    ),
    (
        &["FMT-FORECAST-SCORE-OUT-1"],
        &[
            (
                "the_answer",
                "`score`: divide `numerator` by `denominator`. It is an exact fraction in `unit`, which is your `--unit`, or `ratio` for the two rules on chances. Lower is better and 0 is perfect (`direction` `LowerIsBetter`). A score alone does not say whether a forecast was good: compare it with the score of another forecast for the same outcome under the same rule and weights.",
            ),
            (
                "rule",
                "`QuantileScore`, `Winkler`, `WIS`, `BinaryBrier` or `CategoricalBrier`, for `--rule` `quantile`, `winkler`, `wis`, `brier` and `categorical`.",
            ),
            (
                "normalization",
                "The rule in words. In full: `QuantileScore` adds, for each quantile, weight times level times (outcome less value) if the outcome is at or above the value, else weight times (1 less level) times (value less outcome). `Winkler` is the width of the range, plus 2 / alpha times the distance by which the outcome missed it; an outcome on an end is inside. `WIS` is (half the miss of the median plus the sum of alpha / 2 times each range's Winkler score) / (number of ranges + 0.5).",
            ),
            (
                "brier_scores",
                "`BinaryBrier` is (chance less outcome) squared, from 0 to 1. `CategoricalBrier` adds the squares over all classes, from 0 to 2.",
            ),
            (
                "forecast",
                "Your forecast repeated in exact fractions, to check that it was read as you meant it: `quantiles` with `level`, `value` and `weight`, or `alpha`, `lower` and `upper`, or `median` and `intervals`, or `probability`, or `probabilities`. `target_unit` is the unit of the amounts.",
            ),
            (
                "outcome",
                "An amount as a fraction; `true` or `false` for `brier`; the class's place, counted from 0, for `categorical`.",
            ),
            (
                "scope",
                "`SimToy`, `maturity` `ToyFixture` and `source` are the same in every answer. They mean that the program did not check your numbers against any record. The arithmetic is exact.",
            ),
        ],
    ),
    (
        &["FMT-FORECAST-REPLAY-1"],
        &[
            (
                "what_you_need",
                "Two methods that forecast the same published figures, and what the figures turned out to be. You bring all of it in the file; the project's own forecasts and outcomes are not in the program (`fconc forecast lanes` says what is known of those). For each series and each month or quarter there is one pair: a forecast of the method that you judge (`candidate`) and one of the method that it has to beat (`baseline`).",
            ),
            ("schema", "Always `FMT-FORECAST-REPLAY-1`."),
            (
                "names",
                "`lane` (the group of series), `candidate_protocol` and `baseline_protocol` (the two methods, which must differ), `author`, `measurand`, `unit`, `support`, `source` and `vintage` are text of your own, at most 512 bytes, not empty and without spaces at the ends. They are only compared with each other.",
            ),
            (
                "expected_series",
                "The names of all series that belong to the comparison, each once. `expected_periods`: all its months as `2026-01`, or all its quarters as `2026-Q1`, not mixed, each once. Every series needs a pair for every period, at most 4096 pairs, also where the outcome is not known yet: a missing pair is refused with 214. That way no bad result can be left out unseen.",
            ),
            (
                "pairs",
                "Each has `candidate`, `baseline` and `resolution`. `resolution` is the outcome, or null while it is not known.",
            ),
            (
                "pairs[].candidate",
                "The same fields as `baseline`: `registration_sha256` and `build_sha256` (the digests of the written forecast and of the program that made it, 64 lowercase hexadecimal digits; you may make them up, but each `registration_sha256` may stand only once in the file), `author`, `protocol` (equal to `candidate_protocol` or `baseline_protocol`), `target`, `recorded_at_us`, `information_cutoff_us`, `input_available_at_us`, `horizon_us` and `quantiles`. All are required.",
            ),
            (
                "pairs[].candidate.target",
                "What is forecast: `lane`, `series`, `period`, `measurand` (what is measured), `unit`, `support` (what the figure covers, such as a region), `source` (who publishes it) and `vintage` (which edition). Candidate, baseline and outcome of a pair must agree in all of them, or 216 refuses. `measurand` and `unit` are the same in the whole file, `support` and `source` in a whole series.",
            ),
            (
                "times",
                "`input_available_at_us` is when the data behind the forecast were there, `recorded_at_us` when it was written down, `information_cutoff_us` the time after which it would no longer count, `published_at_us` when the outcome came out, `captured_at_us` when it was fetched. Whole microseconds from any zero that you choose, the same in the whole file; only their order counts. The order is input, recorded, cutoff, published, captured. `recorded_at_us` must be before the cutoff; the other neighbours may be equal. Anything else is refused with 214.",
            ),
            (
                "horizon_us",
                "How far ahead the forecast looks, in microseconds, 0 or more. It must be equal in both forecasts of a pair, as must the cutoff. It is not used in the score.",
            ),
            (
                "quantiles",
                "`level` (between 0 and 1, rising), `value` (in the unit, never falling) and `weight` (0 or more, at least one above 0), as exact decimals in text. At most 1024. Levels and weights must be the same in every forecast of the file.",
            ),
            (
                "pairs[].resolution",
                "`target` as in the forecasts, `snapshot_sha256` (digest of the captured publication, 64 hexadecimal digits, may be made up), `vintage_kind`, `published_at_us`, `captured_at_us` and `outcome` (the published figure in the unit, a decimal in text). `vintage_kind` must be `FirstPrint`, the figure as first published; `Revised` is refused with 216.",
            ),
        ],
    ),
    (
        &["FMT-FORECAST-SCORECARD-1"],
        &[
            (
                "the_answer",
                "`complete_panel_mean`: `candidate_loss` and `baseline_loss` are the mean scores of the two methods, lower is better, and `baseline_minus_candidate` is their difference. If it is positive, the judged method (`candidate`) did better than the `baseline`. It is null until every pair has an outcome; until then use `periods[]`.",
            ),
            (
                "numbers",
                "Every score is an exact fraction, `numerator` over `denominator`, in `unit`. It is the quantile score: for each quantile, weight times level times (outcome less value) if the outcome is at or above the value, else weight times (1 less level) times (value less outcome), added up.",
            ),
            (
                "periods[]",
                "One row for each month or quarter: `expected_pairs`, `resolved_pairs` and `unresolved_pairs`, `unresolved_series` (names without an outcome), `resolved_subset_mean` (the mean over the pairs that have an outcome, null if none has) and `complete_period_mean` (null unless all have one). Be careful with `resolved_subset_mean`: the figures that are missing may be the bad ones.",
            ),
            (
                "weighting",
                "Within a period each series counts the same, and in `complete_panel_mean` each period counts the same.",
            ),
            (
                "rows[]",
                "One for each pair, by period and then series. `status` is `ResolvedReplay` (it has an outcome) or `Unresolved`. `candidate`, `baseline` and `resolution` repeat your input. `scores` holds `candidate_loss`, `baseline_loss` and `baseline_minus_candidate` of this pair, or null.",
            ),
            (
                "counts",
                "`registered_periods` is all periods of the file, `complete_periods` those in which every series has an outcome, `incomplete_periods` the rest. `sample_unit` is `calendar_month` or `calendar_quarter`.",
            ),
            (
                "skill_count",
                "Always `0`, and `inference` always `NotPerformed`: the command works out scores and does not test whether the difference could be luck. Nor does it check that your forecasts were really made before the outcome (`provenance_status` `SuppliedUnverified`).",
            ),
        ],
    ),
    (
        &["FMT-CALIBRATION-IN-2"],
        &[
            (
                "what_you_need",
                "`schema` is `FMT-CALIBRATION-IN-2`. Counts, not single forecasts: for each month or quarter, how many outcomes there were and how many of them the forecast range held. `subject` is any text that says what is judged; it is repeated in the answer.",
            ),
            (
                "promise",
                "What the forecasts claim, one of two forms. `range`: the share of outcomes that a range should hold, such as `0.8`. `quantiles`: 2 to 99 rising levels, such as `0.1`, `0.5`, `0.9`; the range then runs from the lowest to the highest. Shares lie between 0 and 1, with at most 6 decimals, as text.",
            ),
            ("confidence", "How sure the verdict has to be, between 0 and 1, such as `0.9`."),
            (
                "claim",
                "Null, or the verdict that you state: `Calibrated`, `Miscalibrated` or `InsufficientEvidence`. If the counts give another verdict, 247 refuses. `InsufficientEvidence` is never refused.",
            ),
            (
                "independent_periods",
                "`false`: the usual case. Each forecast must have been issued at or after the `resolved_us` of the period before it, and only the last period may lack outcomes; otherwise 217 refuses. `true`: you state that the periods do not hang together, and their times may overlap.",
            ),
            (
                "least_periods",
                "How many periods with all outcomes the verdict `Calibrated` needs at least; 0 is allowed. Each entry of `strata` has its own.",
            ),
            (
                "strata",
                "Groups that are judged one by one as well, such as regions: `name` and `least_periods` each, at most 64, `[]` for none. Choose them before you look at the outcomes.",
            ),
            (
                "baseline",
                "Null, or the method to compare with: `name`, and `lags`, 0 to 120, the number of periods over which a good or bad spell may carry on. It is used only for `standard_error` in the answer.",
            ),
            (
                "support",
                "Null, or how many forecasts were asked for (`asked`, above 0) and how many were given (`forecast`, not more than `asked`). It shows how much the method left out. The outcomes in the file may not be more than `forecast`.",
            ),
            (
                "monitors",
                "Alarms that you set up beforehand and may read after every period, at most 16, `[]` for none. `watches`: `Range` (whether the ranges hold the promised share, no less and no more) or `Side` (how many outcomes lie below the quantiles; it finds forecasts that are all too high or all too low, and needs `quantiles`). The other fields must be there too; a missing one is refused with 248.",
            ),
            (
                "monitors[].budget",
                "The chance of a false alarm that you accept for all monitors together, between 0 and 1, the same in each. `instance`: 1 to 10000, another in each; number n gets `budget` / (n x (n + 1)). `filtration`, `increments`, `restart`: in your words, what is known at each step, what is counted, and what happens after an alarm. Only that they are there is checked.",
            ),
            (
                "periods",
                "At most 1024, by rising `issued_us`, when the forecasts of the period were made. `resolved_us`: when its last outcome was known, later than `issued_us`, or null while one is missing. Whole numbers in text, in any unit and from any zero that you choose, since only their order counts; the project's own files use microseconds since 1970.",
            ),
            (
                "periods[].cells",
                "One entry for each stratum that has outcomes in the period, under its name; without strata the single name `all`. `of`: the number of outcomes, 1 or more. With `range`: `held`, how many lay in the range. With `quantiles`: `under`, for each level how many lay below that quantile, and `up_to`, how many lay below it or exactly on it. In a period without `resolved_us` only `of` counts, but the other fields must be there.",
            ),
            (
                "periods[].cells.width",
                "Only with a `baseline`, and then `width`, `loss` and `baseline_loss` are all required: the sums over the cell's outcomes of the widths of the ranges, of the scores of your forecasts and of the baseline's scores. 0 or more, at most 12 decimals; the mean per outcome may not be above 1000, so choose the unit accordingly.",
            ),
        ],
    ),
    (
        &["FMT-CALIBRATION-OUT-2"],
        &[
            (
                "the_answer",
                "`verdict`. `Calibrated`: the outcomes agree with the promise, and there are enough periods. `Miscalibrated`: the promise is broken; `fault` says how. `InsufficientEvidence`: too few periods, or a doubt that is not strong enough to decide. It is the worst of `whole` (everything together) and of each entry of `strata`; `Miscalibrated` is worst and `Calibrated` best. How near it is: compare `promise.range` with `whole.range.interval`.",
            ),
            (
                "range",
                "`held`: how many outcomes lay in the range. `interval`: the lowest and the highest true share that these counts leave possible at your `confidence`. If the promise lies inside, nothing speaks against it. If it lies outside, it is broken or nearly so: with `quantiles` or `strata` the verdict asks for more than the interval, because it answers several questions at once, and may still say `InsufficientEvidence`. Null means that no single share fits all periods.",
            ),
            (
                "fault",
                "Null, or: `TooNarrow`, the range holds less than promised. `TooWide`, it holds more. `TooHigh`, more outcomes lie below the quantile than its level says, so the quantile is too high. `TooLow`, the opposite. `Unsteady`, too many in some periods and too few in others.",
            ),
            (
                "quantiles[]",
                "One for each level, read like `range`: `level`, `verdict`, `fault`, `interval`, `under` (outcomes below the quantile) and `up_to` (below it or on it).",
            ),
            (
                "periods",
                "How many periods were judged. `open_periods`: periods that were not, namely the first one without all outcomes and all after it. `outcomes`: how many outcomes the judged ones have. Each period counts once, whatever its number of outcomes, because one event can hit all of them.",
            ),
            (
                "method",
                "`ClopperPearson` when every period has exactly one outcome; it is good for one look at a time planned beforehand (`holds_for` `OnePlannedReading`). `Betting` otherwise; you may look after every period (`EveryReading`).",
            ),
            (
                "score",
                "Null without a baseline. Means over the periods: `mean_width` of the ranges, `mean_loss` of your forecasts, `baseline_mean_loss`, and `difference`, the baseline's loss less yours: positive means that your forecasts did better. `standard_error` belongs to `difference` and is null while there are too few periods (fewer than `lags` + 2). The command draws no conclusion from them.",
            ),
            ("support.share", "`forecast` divided by `asked`."),
            (
                "monitors[]",
                "`alarm`: whether it has gone off. `alarm_at_issued_us`: the issue time of the period whose outcomes set it off, else null. `false_alarm_budget`: the chance that it ever goes off though the promise is kept. `stake` starts at 1 and grows while the promise is being broken; the alarm comes when it reaches 1 / `false_alarm_budget`. `highest_stake` is its highest value so far. An alarm stays on when the stake falls again.",
            ),
            (
                "limits",
                "`skill_count` is always `0`: this is no proof that the forecasts are worth anything. Forecasts can keep their promise with ranges so wide that they are of no use; look at `mean_width`. The counts are taken from your file and not checked.",
            ),
        ],
    ),
    (
        &["FMT-FORECAST-LANES-IN-1"],
        &[(
            "input",
            "None. The command takes no options and reads no file. What it prints is part of the program, so it stays the same until you get a newer program.",
        )],
    ),
    (
        &["FMT-FORECAST-LANES-OUT-1"],
        &[
            (
                "the_answer",
                "This is the project's own record of public forecasts. A lane is one group of published figures that the project forecasts by a fixed rule; each forecast is written down and gets a time stamp from an outside service, so that anybody can see that it was made before the figure came out. For how good they were, look only at `lanes[].settlements`. For what has been forecast, look at `lanes[].versions[].targets`.",
            ),
            (
                "state",
                "A lane whose `settlements` are empty has no score yet: its forecasts wait for their figures. A few scores prove nothing; whether a lane's forecasts beat the simple baseline is decided once, by its `verdict`, after 24 months. Until then nothing shows that they do. `last_evidence_us` says how new this list is.",
            ),
            (
                "cement_shipments",
                "Four lanes: RL-CON-01 and RL-CON-02, and the same months once more from weather and working days, RL-CON-01-WX and RL-CON-02-WX. USGS publishes a month's shipments three to four months later, so scores come late. How the first two rules would have done in earlier years is in the project's repository, `archive/forecasts/replays/rl-con-01.json` and `rl-con-02.json`, files for `fconc forecast calibration`; that is a replay and no published forecast.",
            ),
            (
                "lanes[].lane",
                "RL-CON-01: USGS cement shipments by origin, and clinker production. RL-CON-02: USGS cement shipments by destination. RL-CON-03: BLS producer prices of cement and concrete. RL-CON-04: Census construction spending. RL-CON-05: tons and prices of listed cement companies. RL-CON-06: greenhouse gas emissions of plants. RL-CON-07: Statistics Canada, ready-mix sales and cement by rail. RL-CON-08: hours worked in each cement plant (MSHA). RL-CON-BID-01: winning bids for concrete in place at Caltrans. `subject` says it in the answer too.",
            ),
            (
                "lanes[].role",
                "`primary`, `second_registration` (the same months by another method) and `experimental` have a test, fixed beforehand, of whether the forecasts beat the baseline; it is made once, after 24 months. `monitor` and `activity_covariate` are forecast and scored without such a test. `calibration`: planned, without forecasts so far.",
            ),
            (
                "lanes[].settlements[]",
                "One for each month or quarter whose figures came out. `registered_pairs`: forecasts, each with one of the baseline. `statuses`: what became of them. `candidate_better` and `baseline_better`: how many each won. `mean_difference`: the baseline's score less the forecast's, a fraction, averaged over the scored pairs; positive means that the forecasts were better, null that none was scored. `open_pairs`: not settled yet. `skill_count` `0`: a settlement alone proves no skill.",
            ),
            (
                "lanes[].settlements[].statuses",
                "`Resolved`: scored against the figure as first published. The others are final too and never scored: `Missed` (nobody fetched the publication in time), `ConflictingEditionVersions` (two copies of it disagree), `ValueUnavailable` (it gives no number), `SeriesAbsent` (the series is not in it), `NotWitnessed` (a forecast without a time stamp before its cutoff), `AbsenceAtCutoffNotShown` (it is not shown that the figure was still unpublished at the cutoff).",
            ),
            (
                "lanes[].versions[]",
                "One for each `protocol` (a rule of forecasting) and `forecaster_version` (the digest of the script that ran it). A protocol with `null0` in its name is the simple baseline. `counted`: how many forecasts count for the test; `0` for none, null for not decided yet. `test`: the terms of the test, fixed beforehand, or null. `verdict`: the outcome of the test, null while there is none.",
            ),
            (
                "lanes[].versions[].targets[]",
                "`target_period`: the month or quarter that is forecast. `registrations`: how many series. `witnessed_before_cutoff`: how many of them have an outside time stamp from before `information_cutoff`; `late` were written at that time or after it, `unwitnessed_on_time` have no stamp in time. `basis`: which publication decides. `snapshot_digests`: the data that the forecast used.",
            ),
            (
                "lanes[].day1",
                "The sealed plan of the lane's test, written before the first forecast counted: `record`, and `amendment` if it was corrected, each with `registration` (the text), `sha256`, `witness_status` and `t_hi` (stamped no later than this). Null if the lane has no such plan.",
            ),
            (
                "lanes[].registration_timing[]",
                "Only for the USGS lanes, because USGS gives no release dates. `last_absent_poll`: the last look at the USGS page on which the month was not listed yet, with the `latest_listed_period`. `timing`: `WitnessedBeforeAbsentPoll`, stamped before such a look, so surely before the figures; `AwaitingAbsentPoll`, such a look has not come yet; `HindcastOnly`, too late; `NoOnTimeWitness`, no stamp in time.",
            ),
            (
                "inputs[]",
                "The files that the list was made from: `tape` (one line for each forecast) and `witness_file` (its time stamps), with SHA-256 digests. They are in the project's repository under `archive/forecasts`, not in the program. There too are the forecast values, and in `archive/forecasts/settlements` the outcomes and the score of every series. `last_evidence_us`: the newest record in the list, microseconds since 1970. `mis_listing_source`: the USGS page.",
            ),
        ],
    ),
    (
        &["FMT-FORECAST-IMPORT-IN-1"],
        &[
            (
                "what_it_is_for",
                "It keeps a checked copy of the project's forecasts in a folder of yours. You need two files from the project's repository, folder `archive/forecasts`: `NAME.jsonl`, the tape, with one forecast on each line, and `NAME.witness.jsonl`, with one signed time stamp for each. They are not part of the program. For forecasts of your own there is `fconc forecast register`, which can use the same folder.",
            ),
            (
                "--store",
                "The folder of the ledger. It is made if it is missing; the folder above it must exist. You can put several tapes into the same one, and the same tape again later: only new lines are added.",
            ),
            (
                "errors",
                "All lines are checked before anything is written. One wrong line refuses with 222, and nothing is imported. A file that is no such tape gives exit 2, a missing file exit 5.",
            ),
        ],
    ),
    (
        &["FMT-FORECAST-IMPORT-OUT-1"],
        &[
            (
                "the_answer",
                "`added_registrations` forecasts and `added_timestamps` time stamps were written now. `already_held` counts the lines of both files that were there before. `lanes` says what the ledger holds after that, not only from this file.",
            ),
            ("created", "`true` if the ledger was made by this run."),
            (
                "replayed",
                "`true` if the tape is byte for byte one of those listed by `fconc forecast lanes` (`inputs[].tape_sha256`). `false` is normal for a tape that is newer or older than the program.",
            ),
            (
                "checkpoint",
                "The state of the ledger after the import, in four parts: `cell` (its number, always 1 here), `seq` (the number of entries), `last` (digest of the last entry) and `root` (digest over all). Write it down in another place: `fconc ledger restore-verify` checks a ledger against it.",
            ),
        ],
    ),
    (
        &[
            "FMT-LEDGER-VERIFY-IN-1",
            "FMT-LEDGER-RESTORE-VERIFY-IN-1",
            "FMT-LEDGER-ANCHOR-IN-1",
            "FMT-LEDGER-RECOVER-IN-1",
            "FMT-LEDGER-RECOVER-APPLY-IN-1",
            "FMT-LEDGER-BACKUP-IN-1",
            "FMT-LEDGER-RESTORE-IN-1",
        ],
        &[
            (
                "--store",
                "The folder of a ledger. Help and answers call the same thing a ledger, a store, a cell or a journal: one folder with the files `HEAD` and `journal` and the folders `objects`, `staging` and `orphans`. With this program you get one from `fconc forecast import-preledger`, `fconc forecast register` or `fconc ledger restore`.",
            ),
            (
                "checkpoint",
                "The state of a ledger in four parts, which every ledger command prints: `cell` (the ledger's own number, not 0), `seq` (how many entries it has, 0 for none), `last` (digest of the last entry) and `root` (digest over all entries). The digests have 64 hexadecimal digits. Two ledgers with the same four parts hold the same entries.",
            ),
            (
                "which_command",
                "Is it whole: `verify`. Is it still the state that I wrote down: `restore-verify`. Does it still begin with the entries that it had on a day in the past, in a way that others can check: `anchor`. Copy it: `backup`. Bring a copy back: `restore`. After a crash: `recover` shows what is left over, `recover-apply` clears it away.",
            ),
            (
                "errors",
                "No ledger at that place gives exit 5 without a code. 224, exit 6: another program is writing to it; try again later. 240, exit 6: a write was interrupted; run `fconc ledger recover`. 222, exit 8: entries that were already kept are damaged; no command here repairs that, so restore a backup. (From `anchor` it can also mean that the time stamp is not one of the given line; `refusal.what` then says that the ledger was not looked at.) 239, exit 8: the ledger, or the folder of backups, has another state than the one you gave.",
            ),
        ],
    ),
    (
        &["FMT-LEDGER-VERIFY-IN-1"],
        &[(
            "what_it_tells",
            "Whether the ledger is whole in itself. It cannot tell whether somebody swapped it for another whole one, or whether the newest entries are gone; for that compare it with a checkpoint that you wrote down, by `fconc ledger restore-verify`, or with one that a time stamp authority signed, by `fconc ledger anchor`.",
        )],
    ),
    (
        &["FMT-LEDGER-RESTORE-VERIFY-IN-1"],
        &[(
            "--cell --seq --last --root",
            "The four parts of the checkpoint that you wrote down earlier, for example from the answer of `fconc ledger backup`. All are required, and all must fit. The ledger must stand exactly there: if entries were added since, it refuses with 239 although nothing is wrong. `fconc ledger anchor` puts up with later entries.",
        )],
    ),
    (
        &["FMT-LEDGER-ANCHOR-IN-1"],
        &[
            (
                "what_it_is_for",
                "Whoever can write to a ledger's folder can write all of it again, with other entries and digests that fit, and `fconc ledger verify` finds nothing wrong. An anchor is the ledger's state as one line, with a time stamp from outside. Three steps. Run it with `--store` alone and save the answer as `answer.json`. Run the shell line in `authority.how`, which makes a new folder with the line, `anchor.txt`, and the time stamp, `anchor.tsr`. Later run it again with `--anchor` and `--token` and these two files. Keep every such folder: an older time stamp proves more than a newer one of the same entries. Only a digest leaves your machine, and the program itself sends nothing.",
            ),
            (
                "--anchor",
                "The line that stood in `anchor.text` when it was signed, byte for byte; a newline at its end is allowed. A text that is no such line gives exit 2 (175, exit 3, if it is no JSON), another such line than the one that was signed 222.",
            ),
            (
                "--token",
                "What the authority answered, as it came: an RFC 3161 response of about 6 kB. It must be DigiCert's, and for this very line; otherwise 222.",
            ),
            (
                "--as-of, --within",
                "`--as-of` is the time now, in UTC, by your word; with it the answer has `age_days`. `--within` is the number of days that an anchor may be old: 30 refuses one signed more than 30 times 24 hours before `--as-of` (225, exit 6). Without it 31 days count, the registered cadence. It is the age of the time stamp: the old line, signed once more, counts as new, so look at `held.entries_since` too.",
            ),
            (
                "239_here",
                "The ledger does not begin with the entries that were signed: it is another one, entries are gone, or others stand in their place. That is so even if `verify` calls it whole.",
            ),
        ],
    ),
    (
        &["FMT-LEDGER-RECOVER-APPLY-IN-1"],
        &[(
            "--cell --seq --last --root",
            "Copy them from `checkpoint` in the answer of `fconc ledger recover`, run just before. Any other state is refused with 239 and nothing is changed.",
        )],
    ),
    (
        &["FMT-LEDGER-BACKUP-IN-1"],
        &[(
            "--to",
            "A folder that exists already, outside the ledger's own folder and best on another disk. The file's name is made from the checkpoint, so backups of several states and of several ledgers can lie in one folder. A second run for the same state writes nothing and checks the file that is there.",
        )],
    ),
    (
        &["FMT-LEDGER-RESTORE-IN-1"],
        &[
            ("--from", "The folder that was `--to` in the backup, not the backup file itself."),
            (
                "--store, the new folder",
                "The new folder. Nothing may be at that place yet; otherwise it ends with exit 5 without a code and changes nothing. So nothing can be overwritten, and a second run with the same place fails too.",
            ),
            (
                "--cell --seq --last --root",
                "The four parts of `checkpoint` from the answer of `fconc ledger backup`. They also stand in the name of the file, as CELL-SEQ-LAST-ROOT.fcla; that finds the file, but only a copy that you kept elsewhere shows that nobody put another backup there.",
            ),
        ],
    ),
    (
        &["FMT-LEDGER-VERIFY-OUT-1", "FMT-LEDGER-RESTORE-VERIFY-OUT-1", "FMT-LEDGER-RESTORE-OUT-1"],
        &[(
            "checks",
            "What was found in order. The list is always the same, because a check that fails refuses instead: `committed_journal_chain` (each entry follows on the one before it), `referenced_cas_objects` (everything that the entries refer to is there and unchanged), `mmr_frontier` (`root` fits all entries), `no_uncommitted_bytes` (nothing is left over from an interrupted write).",
        )],
    ),
    (
        &["FMT-LEDGER-VERIFY-OUT-1", "FMT-LEDGER-RESTORE-VERIFY-OUT-1"],
        &[(
            "the_answer",
            "Any answer with exit 0 means that the ledger is whole; `store_state` is then always `Clean`. `checkpoint` is the state that was found. Write its four parts down in another place. `expected_checkpoint` is what you gave to `restore-verify`, equal in all four parts, and null for `verify`. `writes_performed` is always `false`.",
        )],
    ),
    (
        &["FMT-LEDGER-ANCHOR-OUT-1"],
        &[
            (
                "the_answer",
                "Without `--anchor`, `held` is null: nothing was compared, and the answer is what you need to have the ledger's state signed. With it, exit 0 means that the ledger still begins with exactly the entries that were signed.",
            ),
            (
                "held",
                "The anchor that you gave: its `digest`, its `checkpoint`, and `signed_by`, the latest time at which the authority can have signed it. These entries existed by then. `entries_since`: how many came later; the anchor says nothing about them. `age_days`: whole days until `--as-of`; `within_days`: how many are allowed. Both are null without `--as-of`.",
            ),
            (
                "anchor",
                "The present state, to be signed next. `text` is the line, `digest` its SHA-256, and `request` the RFC 3161 request in base64, which holds that digest and a number made from it. The same state always gives the same three.",
            ),
            (
                "authority",
                "Where the request goes. `how` is a shell line for it (jq, base64 and curl) that expects this answer in a file `answer.json` and makes a folder named after `cell` and `seq`. It stops if the folder is there already; to have the same state signed once more, change the name in it. If curl fails, the folder has only `anchor.txt`; delete it and try again. DigiCert takes such requests without an account.",
            ),
            ("checkpoint", "The ledger's present state, the same as `fconc ledger verify` prints."),
        ],
    ),
    (
        &["FMT-LEDGER-RECOVER-OUT-1"],
        &[
            (
                "the_answer",
                "`needs_recovery`: `false` means that nothing is to be done. `true` means that a write was interrupted: run `fconc ledger recover-apply` with the four parts of `checkpoint`. This command changed nothing (`preview_only`).",
            ),
            (
                "store_state",
                "`Clean`, or `InterruptedPublish`: the last write did not come to its end. All entries up to `checkpoint` are whole and stay. What was being written is among them or it is not: look at `seq` before you write it again.",
            ),
            (
                "leftovers",
                "`tail_bytes`: bytes at the end of the journal that belong to no finished entry. `committed_journal_bytes`: the size of the good part before them. `orphan_files`: files that no finished entry refers to; `relative_path` is the path within the store, null if the name is not plain text, and `encoded_path_hex` is the name in hexadecimal, explained by `path_encoding`.",
            ),
        ],
    ),
    (
        &["FMT-LEDGER-RECOVER-APPLY-OUT-1"],
        &[
            (
                "the_answer",
                "With exit 0 the ledger is whole again and stands at `checkpoint`, the state that you gave. `writes_performed` `false` means that there was nothing to clear away; `archive` and `receipt` are then null.",
            ),
            (
                "archive",
                "The folder within the store, `orphans/` and the receipt's digest, into which the leftovers were moved. They are kept as they were and never made part of the ledger. `receipt` is the digest of the list of what was moved, which lies there too as the file `receipt`.",
            ),
            (
                "archived_files",
                "How many files were moved, not counting the end of the journal; its size is `archived_journal_bytes`.",
            ),
        ],
    ),
    (
        &["FMT-LEDGER-BACKUP-OUT-1"],
        &[
            (
                "the_answer",
                "`file` is the backup, `bytes` its size, and `checkpoint` the state that it holds. The ledger was checked before and the file read back after (`checks`: `store_verified`, `file_read_back`). `writes_performed` `false`: the same backup was there already and is in order.",
            ),
            (
                "keep",
                "Advice, the same in every answer, and not a command to run: write down the four parts of `checkpoint` somewhere else than on this disk. The restore asks for them: `fconc ledger restore --from FOLDER --store NEW --cell CELL --seq SEQ --last LAST --root ROOT`.",
            ),
            (
                "same_disk",
                "`true`: the backup is on the same disk as the ledger and is lost with it if the disk fails. `false`: on another. Null: the system does not say.",
            ),
        ],
    ),
    (
        &["FMT-LEDGER-RESTORE-OUT-1"],
        &[
            (
                "the_answer",
                "With exit 0 the new ledger is at `store`, was checked, and stands at `checkpoint`, equal to `expected_checkpoint`, the state that you asked for. `folder` is where the backup came from. From now on write only to the new one.",
            ),
            (
                "after_240",
                "If it refuses with 240, the new folder is there but the system did not confirm that its name is safely on the disk. Check it with `fconc ledger restore-verify`.",
            ),
        ],
    ),
    (
        &["FMT-CERTIFY-IN-1"],
        &[
            (
                "COMMAND",
                "Write any command after `certify` as you would after `fconc`. The files that it needs are that command's own; `fconc robot-docs COMMAND` explains their fields, for the second example `fconc robot-docs econ replay`.",
            ),
            (
                "how_to_keep_a_record",
                "Save two files: the answer, `fconc COMMAND > answer.json`, and the certificate, `fconc certify COMMAND > certificate.json`. The certificate does not contain the answer. A colleague needs `fconc`, the certificate, and the same input files at the same paths, and runs `fconc replay --certificate certificate.json`.",
            ),
            (
                "what_cannot_be_certified",
                "`certify`, `replay`, `doctor`, `gym env`, `mirror verify`, `forecast import-preledger`, `forecast register`, `forecast results` and all ledger commands that name a folder (`verify`, `restore-verify`, `anchor`, `recover`, `recover-apply`, `backup`, `restore`): exit 2. If the command itself is refused, you get its refusal and no certificate.",
            ),
        ],
    ),
    (
        &["FMT-CERT-1"],
        &[
            (
                "the_certificate",
                "It is the field `data` in the answer of `certify`. You may save the whole answer; `fconc replay --certificate FILE` takes both forms. It is not signed, holds no time and no name, and says nothing about whether the inputs are true. Do not edit it: any change is refused with 222.",
            ),
            ("command", "The words after `fconc`, one by one."),
            (
                "inputs[]",
                "Every file that the command read: `option` (without the dashes), `path` as you wrote it, `bytes` and `root`, its digest. A path that is not absolute starts at the folder in which `replay` is run.",
            ),
            (
                "answer",
                "`exit`, `0` or `4` (4: the command itself ended with a usable but unfinished answer), and `bytes` and `root`, size and digest of the field `data` of its answer. Time, build and all else around `data` are left out.",
            ),
            (
                "compare_a_saved_answer",
                "`root` is a digest of the project's own kind, so common tools such as `b3sum` give another value. To check a saved answer: run `replay`; if it accepts, run the command itself and compare its `data` with the saved `data`. They must be the same.",
            ),
            (
                "build",
                "Digest of the program that made the certificate. Another build may replay it; only another answer is refused.",
            ),
            (
                "determinism",
                "How far the same answer is promised. `Exact`: whole numbers and fractions only, the same on every machine. `BitwisePortable`: with floating-point numbers, but only operations that are the same on every machine; only `twin bounds` has it. A certificate that promises more than its command can give is refused with 220.",
            ),
            (
                "numeric_profile",
                "The rules of the arithmetic, for a program that wants to repeat it; nothing in it is for you to set. `record`: `class` (as `determinism`), `math` (the method), `toolchain` (`channel`, `version` and `target` of the compiler; `target` is the type of machine), `target_features` (special processor features used, none), `fma` `Forbidden` (no fused multiply-add), `reduction` `Sequential` (sums run from left to right), `nan_zero_subnormal` (`nan_refuses`: an undefined number stops the command, `canonicalize_neg_zero`: minus zero becomes zero, `keep_subnormals`: tiny numbers are kept) and `threshold_eps` (tolerance `num` / `den`, 0). `digest` is its digest.",
            ),
            ("anchor", "Always null: nobody outside has confirmed when the certificate was made."),
            ("certificate", "The digest of the certificate itself, by which you can quote it."),
        ],
    ),
    (
        &["FMT-REPLAY-OUT-1"],
        &[
            (
                "the_answer",
                "Exit 0 with `same_answer` `true`: the command gave the same answer again, byte for byte. `same_answer` is never `false`; another answer is refused with 221. `answer_exit`, `answer_bytes` and `answer_root` are those of the certificate.",
            ),
            (
                "same_program",
                "`false` only says that another build of `fconc` ran now than then. That is no fault; the answer was still the same. Commands that read public tables inside the program may rightly answer differently in a newer build, which gives 221.",
            ),
            (
                "files_checked",
                "How many input files were compared with the certificate; `0` for a command that takes only words. A changed file is refused with 222, a missing one gives exit 5.",
            ),
            (
                "certified_on",
                "The type of machine for which the program that made the certificate was built; `replayed_on`: that of this program. They may differ.",
            ),
            (
                "input_digest",
                "BLAKE3 digest of the file that you gave. `certificate` is the digest by which the certificate names itself; they are different things.",
            ),
        ],
    ),
    (
        &["FMT-ENVELOPE-VERIFY-IN-1"],
        &[
            (
                "what_it_checks",
                "Give a whole answer of `fconc`, saved with `> FILE`, by `--file`, or its text by `--json-input`; one of the two, at most 4 MiB. It checks the form: every field is there and in order, the words are allowed ones, and `status`, `exit`, `refusal` and `epistemic` fit together. It does not check that the numbers in `data` are right; for that see `fconc certify`. With `--epistemic-fragment` give only `{\"epistemic\": {...}}`. The fields below are those of every answer of the program.",
            ),
            (
                "status",
                "Read this first. `ok`: the answer is in `data`. `degraded`: there is an answer in `data` and you can use it, but it is partial or unfinished; `data.degraded_reason` says why. `refused`: a rule stopped the command; `refusal` says which. `failed`: it did not run for a reason without a rule, such as a wrong option or a missing file. In the last two `data` has only `error`, in words.",
            ),
            (
                "exit",
                "The same number as the program's exit code. 0 answered. 2 wrong words or options. 3 refused by a rule. 4 `degraded`. 5 a file or the system. 6 something is in use or was interrupted. 7 refused for safety or missing authority. 8 something does not match or has the wrong form. 9 nobody knows whether an effect happened; no command here gives it. 1 is never used. `verb` is the command, or `cli` if none was recognized.",
            ),
            (
                "world",
                "`kind` is `Sim` in every answer, also when the figures are real: it means that nothing outside the program is steered. (`Replay`, `Shadow` and `Real` are allowed by the format only.) `effects_real` `false`: nothing was ordered, sent or paid. `instance`, `tenant` and `campaign` would name a simulated site, a customer and a series of runs. `clock`: `now` as `anchor.as_of`, `mode` `paced` or `wall`, `charged_us` the simulated time that the command cost, 0 here, and `charge_rule`, where that is laid down.",
            ),
            (
                "anchor",
                "What the answer rests on. `as_of`: microseconds since 1970 of the newest public record behind it, or `0` if it rests on your input alone. `build`: digest of the program. `data_hash`: a digest that changes with the words of the command and, where files or public data are read, with the answer; two equal runs have the same. `freshness`: `current` or `stale`, with the outdated parts in `stale_parents`; always `current` here.",
            ),
            (
                "epistemic",
                "How far the answer may be trusted. `decision_grade` is `false` in every answer of this program: none is meant as the only basis of a real decision. `non_decision_reasons` says why: `refusal_fired`, `claim_not_known_or_estimated` (nothing usable known), `unmodeled_risk_missing` (what the model leaves out is not estimated), `class_below_modelled_calibrated` (`weakest_class` is too weak), `outside_validity_support` (used outside the range it holds for), `synthetic_origin` (inputs not from observed records), `miscalibrated_in_stratum`, `world_not_real`.",
            ),
            (
                "epistemic.weakest_class",
                "The weakest thing that the answer rests on, from strong to weak: `Measured`, `Derived` (worked out from records), `ModelledCalibrated` (a tested model), then `ModelledUncalibrated`, `Transferred` and `Elicited` (an untested model, taken over from elsewhere, an expert's view), `Assumed` (your input or an assumption), `Assertion` (somebody says so). A calculator has `Assumed`, because it takes your numbers unchecked; that is no judgment on its arithmetic.",
            ),
            (
                "epistemic.origins",
                "Where the facts come from: `Synthetic` (supplied or made up), `ObservedPublic` (public records), `ObservedTenant` (a customer's records), `Experiment`, `HistoricalObservation`, `CounterfactualInference` (worked out for something that did not happen). `validity_ok`: inputs are within the range the method holds for. `calibration.kind`: `NotAssessed`, `InsufficientEvidence`, `Calibrated` or `Miscalibrated`. `uu` (what the model leaves out), `states`, `families`, `absence` and `determinations` are empty in this program.",
            ),
            (
                "epistemic.no_claim",
                "Eight things that no answer claims. `false` means: this answer does not say so. It never means that the thing itself is false. They are, in the order of the fields: a reserve estimate, leave to carry something out, compliance with regulations, an engineer's approval, acceptance of a mix, approval of a source, a verified environmental declaration, clearance under competition law.",
            ),
            (
                "effect_state",
                "Whether the command left something behind. `state` `none`: nothing half done. `partial_recoverable`: a ledger holds an interrupted write, only with refusal 240; `fconc ledger recover` shows it. `unknown`: only with exit 9. `none` also stands on a finished backup or import; whether files were written is in `data.writes_performed`, or for the import in `data.added_registrations`. `occurrence` would name the effect; it is null.",
            ),
            (
                "refusal",
                "Null, or `code` and `name` of the rule, `what` went wrong in this case (read this), `fix_hint` how to mend it, `fix_cmd` a ready command (`verb` and `argv`) or null, `where` the field, here always null, `why` the entry in the project's list of refusals, `docs` the help on it (`fconc robot-docs refusals`). `retryable` is always `false` here, also for 224, where a later try may succeed. `also_failed` lists the other codes that the same input fails by, in a fixed order; only `claim assess` looks for more than the first, elsewhere it is empty. `requires_input` (what a person must supply) and `alternatives` are empty here. `fconc refusal explain CODE` tells more.",
            ),
            (
                "next_actions[]",
                "A suggestion for the next call, not a duty: run `fconc`, then `verb`, then the words in `argv`. `why` gives the reason; `unlocks` is empty here. After a wrong option it names the help of that command.",
            ),
            (
                "receipts",
                "Always `[]` here: a receipt would record a real action. `x-fconc-untrusted` is always `{}`; it is the place for text of unknown origin, which an agent must not obey. `v` is always 1 and `contract_version` always `1.1.0`: the version of this form.",
            ),
            (
                "the_example",
                "`fixtures/env/fx-env-ex-01.json` is made up and names a command that this program does not have. Its `data.perishability` is about concrete in a truck: `load`, `age_s` its age, `limit_s` the greatest age allowed, `limit_source` who set that (`kind`, and the `order`), `remaining_s` the time left, all in seconds as whole numbers in text.",
            ),
        ],
    ),
    (
        &["FMT-ENVELOPE-VERIFY-OUT-1"],
        &[
            (
                "the_answer",
                "Exit 0 with `verified` `true`: the form is right. It is never `false`: a fault ends with exit 3 or 8, and `data.error` names the field.",
            ),
            (
                "mode",
                "`envelope`, or `epistemic_fragment` if you used that switch; then `v`, `contract_version`, `verb`, `status`, `exit`, `world_kind`, `effect_state` and `refusal_code` are null and both counts `0`.",
            ),
            (
                "fields",
                "All others are copied from the answer that you gave: `verb`, `status`, `exit`, `world_kind` (`world.kind`), `effect_state` (`effect_state.state`), `refusal_code` (`refusal.code` or null), `weakest_class`, and how many `next_actions` and `receipts` it has. So `status` `refused` here is that of the answer you gave, not of this check. `input_digest` is the BLAKE3 digest of the text.",
            ),
        ],
    ),
    (
        &["FMT-SOURCES-AUDIT-IN-1"],
        &[
            (
                "what_you_need",
                "For each source of data that went into your work, what its terms allow, and one thing that you want to do with the result. You read the terms and fill them in; the program knows no licences and looks nothing up. It works out what the terms of all sources together allow.",
            ),
            (
                "sources[]",
                "Every source, also those behind your sources. `source`: a name of your own, at most 128 letters, digits, dots, underscores and hyphens. `terms_sha256`: the SHA-256 of the text of the terms, by which you show which text you read; null makes every right but `Access` unknown, unless it is denied. `matdb_pack`: optional, `true` for a table of material data; only the code of the refusal changes, to 548.",
            ),
            (
                "work_kind",
                "What the source is, and in `output_work_kind` what you make: `SourceMaterial` (the thing itself), `Database`, `CollectiveDatabase` (several put side by side), `DerivedDatabase` (data worked over into new data), `ProducedWork` (a report, chart or map made from data).",
            ),
            (
                "sources[].matrix",
                "One right for each operation. `Access`: get it. `InternalAnalysis`: work with it in house for a purpose that is not commercial. `CommercialAnalysis`: the same for a commercial one. `Adaptation`: change it for yourself. `CacheForReuse`: keep a copy. `RedistributeSource`: pass it on unchanged. `PublishProducedWork`: publish a report or chart. `RedistributeDatabase` and `RedistributeDerivedDatabase`: pass on the data, or data made from them. The last four are sharing. An operation that you leave out is unknown, and unknown is never admitted.",
            ),
            (
                "rights",
                "`Granted`: allowed. `GrantedWith`: allowed under `obligations`. `RequiresPermission`: only with a permission of the owner; `grant` is the digest of the permission that you have, or null; the same digest must stand as `reference` in `request.grants`. `Denied`: forbidden; `basis` says in words where the terms say so. `Unknown`: the terms do not say.",
            ),
            (
                "obligations[]",
                "`Attribution`: name the source (`notice`, digest of the wording). `KeepNotice`: carry a notice along (`text`, its digest). `ShareAlike`: share under the same licence (`licence`, its name), for results of the kind `scope`, a work kind. `NonCommercialPurpose`. `NoSharedAdaptation`: do not share changed versions. `CacheLimit`: keep copies at most `max_age_us` microseconds. `KeyHolderOnly`: only who has the key; `env` is the name of the setting that holds it. `ContractualUse`: only under a contract (`contract`, its digest). A condition of one operation is applied to all operations of the result.",
            ),
            (
                "request",
                "What you want to do. Required: `operation` (one of the nine; `RedistributeSource` needs the output kind `SourceMaterial`, `PublishProducedWork` `ProducedWork`, `RedistributeDatabase` `Database` or `CollectiveDatabase`, `RedistributeDerivedDatabase` `DerivedDatabase`), `purpose` (`Commercial` or `NonCommercial`) and `destination`, who gets the result. If left out, `output_licence` and `cache_age_us` are null, `shared_adaptation` is `false` and the lists are empty. `output_licence`: the licence that you share under. `cache_age_us`: for how long you keep copies. `shared_adaptation`: `true` if you share a changed version.",
            ),
            (
                "request.notice",
                "For the four sharing operations you must list every obligation of every source, of any kind, as `{source, obligation}`; a missing one is a violation. That shows that you know of them.",
            ),
            (
                "request.grants",
                "Permissions that you have: `reference` (digest), `source`, `operation`, `terms_sha256` and `waived_obligations`, which may name only `NonCommercialPurpose` and `NoSharedAdaptation`. Source, operation and terms must be the ones asked about. A grant helps with `RequiresPermission` and with a waiver, not with `Denied` or `Unknown`. `available_credentials`: the names, not the values, of keys that you hold. `accepted_contracts`: digests of contracts that you signed.",
            ),
            (
                "conf",
                "Who may see the source, apart from its licence: `Public`, or labels: `tenants` and `firms` (whose data it is), `cbi_sources` (sources with confidential business information), `personal_data`, `embargo_until_us` (not before this time). `destination` takes the same form, and must have every label that a source has. The embargo is only compared for being the same; no clock is read, so a past date does not lift it.",
            ),
        ],
    ),
    (
        &["FMT-SOURCES-AUDIT-OUT-1"],
        &[
            (
                "the_answer",
                "`admitted`: may you do the `requested_operation` with the result? `true` only if `violations` is empty. The command also ends with exit 0 when the answer is no. It is worked out from what you wrote about the terms and is no legal advice.",
            ),
            (
                "violations[]",
                "Each reason against it: `source`, or null if it is about the request as a whole, `code` of the rule and `detail` in words. Mend all of them, or drop the source.",
            ),
            (
                "effective_right",
                "The right for the operation that you asked for, over all sources: the worst of them counts. `kind`, from worst to best: `Denied`, `Unknown`, `RequiresPermission`, `GrantedWith`, `Granted`. `denied_sources` and `unknown_sources` name those that stand in the way, `permissions` the `source`, `operation` and `grant` of each permission needed. `GrantedWith` also appears if only another operation of a source has a condition.",
            ),
            (
                "operation_rights[]",
                "The same for all nine operations: `operation` and `effective`. It shows what else you could do. It does not apply the conditions, your purpose or the confidentiality to them; ask for an operation to see `admitted` for it.",
            ),
            (
                "obligations[]",
                "Everything that you have to keep to, with the `source` that asks for it. For sharing, copy this list into `request.notice`.",
            ),
            (
                "sources",
                "`sources` and `request` repeat your file. `source_count`: how many different sources it has; one that is listed twice in the same way counts once.",
            ),
        ],
    ),
    (
        &["FMT-SOURCES-AVAILABILITY-IN-1"],
        &[
            (
                "what_you_need",
                "The history of one published source: when it was to come out, what you found each time you looked, and what an archive holds of it. The program looks nothing up; it works out from your list whether the source is alive, late or ended, and whether the archive proves what you want to say.",
            ),
            (
                "times",
                "All fields that end in `_us` are whole microseconds, as text, from any zero that you choose, the same in the whole file; they are only compared. A window `{start_us, end_us}` includes its start and not its end. `as_of_us` is the moment for which you ask: events, the policy's registration, the check of the archive and searches may not be later. Digests (`evidence`, `zero_evidence`, `catalog_digest`) have 64 lowercase hexadecimal digits and are not checked against anything; you may make them up.",
            ),
            (
                "clocks",
                "`regulatory_effective_us`: when the rule behind the publication took effect; only repeated in the answer. `reporting_deadline_us`: by when the reports are due at the agency; that is not the date of publication. `publication_policy`: null, or when you expect the publication: `window`, with `registered_at_us`, when you wrote that down, before the deadline. Without a policy nothing can count as late or expired.",
            ),
            (
                "events[]",
                "In order of `at_us`. `Fetch`: you looked. `ExpirePublicationWindow`: you state that the window ended without a publication; allowed only from its end on. `TemporarilyUnavailable`: the publisher says it is down. `AccessRegression`: it can no longer be reached as before. `Discontinued`: the publisher ended it. `FormallyRepealed`: the rule behind it was repealed; `rule` names it in words, and `effective_us` is from when.",
            ),
            (
                "events[].response",
                "What a `Fetch` gave. `status`: the web server's number, 200 to 299 for success, 0 for no reply. `api_error`: the reply was an error message. `schema_valid`: the reply had the expected form. `records`: how many. `withheld`: the publisher says that it holds the figures back; then `records` is 0. `zero_evidence`: digest of the proof that 0 is the true number, else null.",
            ),
            (
                "events[].published_at_us",
                "When the publisher brought it out, not later than `at_us`. Required if there are records or a proven zero, and then the same in every `Fetch`; null in all other cases.",
            ),
            (
                "archive",
                "What a store of old editions holds. `AuthenticVintages`: all first editions within `coverage`. `Partial`: the same, less the `gaps`, at least one, which may not overlap. `ProspectiveOnly`: nothing old, only what was collected from `since_us` on. `audited_at_us`: when that was checked, not before the end of `coverage` or before `since_us`.",
            ),
            (
                "support_requests[]",
                "The question whether you may say that a figure is as first published. `support`: the span that the figure covers. `as_of_us`: at what moment you want to say it. `capture`: null, or a copy that you have yourself: `support` it covers, `published_at_us`, `captured_at_us`, `first_print` (`true` for the first edition) and `evidence`. A copy that is no first edition or does not cover the span makes the answer no, even where the archive would do.",
            ),
            (
                "assertions[]",
                "What you found when you searched a catalogue for data, noted so that nobody makes more of it. `facet`: the kind of data, `Identity` (which plants there are), `Capacity`, `RealizedProduction` (what was made), `Flows` (what went where) or `OwnershipStatus`. `claim`: `NoComprehensiveSeriesFound`, `SeriesAvailable`, or `SparseOnly` with `count`, the few figures found. `exclusions`: what you did not search. `coverage`: how much of the subject the data found cover, 0 to 1, as you judge it. `supersedes`: null for the first on a facet, `previous` or the digest of the one before for each later one.",
            ),
        ],
    ),
    (
        &["FMT-SOURCES-AVAILABILITY-OUT-1"],
        &[
            (
                "the_answer",
                "`lifecycle` at `as_of_us`. `Active`: nothing speaks against it. `AtRisk`: the last look failed, or the figures are withheld, or it is reported down or hard to reach; that lasts until records or a proven zero come in. `Retired`: discontinued, or repealed and the repeal is in force, or the expected window passed with nothing. After the first two it stays `Retired`; after an expired window, figures that come in later make it `Active` again. An empty reply or a missed reporting deadline changes nothing.",
            ),
            (
                "support_results[]",
                "One for each request, in your order. `admitted` `true`: the archive, or your own copy, shows the figure as first published. `false`: it does not; `refusal` has the `code`, 278, and the `detail`. The command ends with exit 0 all the same. It is also `false` if the span ends, or the archive was checked, after the request's own `as_of_us`. With `ProspectiveOnly` it needs a `capture` of something published since `since_us`.",
            ),
            (
                "history[]",
                "Your events as they were judged. `outcome.kind` of a `Fetch`: `Records` (with `count`), `TrueZeroRecords` (a proven zero), `NotYetPublished` (empty, without proof), `Withheld`, or `QueryOrApiFailure` (with the server's `status`), which wins over everything else in the reply. The program adds two kinds of its own: `LatePublication` (it came out at or after the end of the window) and `Active` (it is back). `policy_evidence` is the digest of the policy whose window ran out (`PublicationWindowExpired`).",
            ),
            (
                "clocks",
                "`expected_publication`: the window of the policy, or null. `observed_release_us`: when it was published, null if that was not seen. `last_successful_fetch_us`: the last look that got a proper reply, even an empty one or one that withholds the figures. `clocks_through_us`: the time of the last event.",
            ),
            (
                "assertions[]",
                "`digest` is the name of the assertion, for a later `supersedes`. It is BLAKE3 (`digest_algorithm`) over `canonical_json`, the exact text, under the label `digest_domain`. `current_assertions`: for each `facet` the one that holds now; earlier ones stay in the list.",
            ),
            (
                "input",
                "Your file, repeated. `limitations`: what the command does not check, above all whether your statements are true.",
            ),
        ],
    ),
    (&["FMT-ORIENT-IN-1"], &[("input", "None: neither `triage` nor `capabilities` takes an option or a file.")]),
    (
        &["FMT-ORIENT-OUT-1"],
        &[
            (
                "the_answer",
                "`start`: a few commands to begin with. Those with a path that begins with `fixtures/` or `archive/` read an example file of the project; if you do not have it, `fconc robot-docs file PATH` prints it. `scope` says in a sentence what the program covers. `unimplemented` lists what it does not have. `fconc` without any words prints the same.",
            ),
            (
                "status",
                "Always `M0ArithmeticAvailable`; the command checks nothing. For the state of your copy ask `fconc doctor`; for the list of all commands `fconc robot-docs guide`, which is shorter than `fconc capabilities`.",
            ),
        ],
    ),
    (
        &["FMT-CAPABILITIES-OUT-1"],
        &[
            (
                "the_answer",
                "`verbs`: one entry for each command of this program, with its arguments, examples and usual mistakes. It is long. For one command use `fconc robot-docs COMMAND`, which also explains the fields; for all names and summaries `fconc robot-docs guide`.",
            ),
            (
                "verbs[]",
                "`name` (type it after `fconc`), `summary`, `kind` (`read` changes nothing on your disk, `write` does), `arguments`, `examples`, `mistakes`, `input_schema` and `output_schema` (names of the forms; `fconc robot-docs schema NAME` lists the fields), `refusals` (codes that it can give; `fconc refusal explain CODE`), `exits` (its possible exit codes) and `next_action` (a call that fits afterwards). `worlds` is always `Sim`: nothing outside the program is steered. `milestone` is the project's stage of building and has no use for you.",
            ),
        ],
    ),
    (
        &["FMT-DOCTOR-IN-1"],
        &[(
            "--sealer-socket",
            "Leave it out unless you run the project's sealer: a second program, meant to run under another user and to score gym days there, which is not built to the end. The path is that of its socket. The check creates one small file in the folder `drop` beside the socket and removes it again.",
        )],
    ),
    (
        &["FMT-DOCTOR-OUT-1"],
        &[
            (
                "the_answer",
                "Exit 4 and `status` `Degraded` are normal and come every time, also on a copy that is in order; `degraded_reason` says which part of the project is missing, and that is always about the sealer or the runtime. All calculators, twin commands and ledger commands work without either. Your copy is in order if `available` begins with `check: asupersync runtime probe` and `check: pinned toolchain`.",
            ),
            (
                "available",
                "First the checks that passed just now, each beginning with `check:`, then the names of all commands. The commands are listed, not tried.",
            ),
            (
                "toolchain",
                "The compiler that built this copy: `channel`, `version`, `target` (type of machine) and `required`. `matches_pin` `false`: it was built with another compiler than the project tests with.",
            ),
            (
                "runtime",
                "A short self-test of a part for background work. `state` is `Integrated` if it passed. The rest are its details: `asupersync_version` and `call_site` (which part), `cx_checkpoint_ok` and `child_scope_opened` (`true` is good), `cancel_requested` (`false` is good), `budget_poll_quota` and `budget_cost_quota` (its work limits). If it failed there is also `reason`.",
            ),
            (
                "sealer",
                "`state`: `not configured` (you gave no socket), `separated` (it runs under another user, as it should), `absent` (it answers but runs under the same user), `unmeasured` (that could not be found out), `unreachable` (no usable reply). `reason` says it in words; `answer` is the sealer's own reply or null.",
            ),
            ("ledger", "Always the same text: the ledger commands are part of the program. No ledger was looked at."),
        ],
    ),
    (
        &["FMT-REFUSAL-IN-1"],
        &[(
            "CODE",
            "The number from `refusal.code` of an answer, as `131` or `FCONC-REF-131`. `fconc robot-docs refusals` lists all. Only the general rule is explained; what was wrong in your case stands in `refusal.what` of the answer that was refused.",
        )],
    ),
    (
        &["FMT-REFUSAL-OUT-1"],
        &[
            ("the_answer", "`meaning`: what the rule refuses, in short. `fix_hint`: what to do, or null."),
            (
                "fix_cmd_template",
                "A command of this program that helps to mend it, or null. Words in angle brackets are for you to fill in.",
            ),
            (
                "exit",
                "The exit code of a command that is refused with this code, not of this one. It counts when the whole command is refused. Some commands instead put the code on a single row of an answer that itself ends with 0. So does `quality approvals` with 233.",
            ),
            (
                "effect_state",
                "What such a refusal leaves behind: `none` (nothing changed), `partial_recoverable` (an interrupted write that can be cleared away) or `unknown` (nobody knows whether the effect happened; do not simply try again).",
            ),
            (
                "code_233",
                "It is about a determination: somebody's written decision that an answer relies on, such as an approval of a mix or a change by the engineer or an authority. 233 means that nobody has checked it against its document, or that the one who issued it is a program (`Agent`, `Service`) and not a person or an organization, or that its dates leave no day on which it holds.",
            ),
            (
                "section",
                "The place in the project's plan, a document that is not part of the program. You do not need it.",
            ),
        ],
    ),
    (
        &["FMT-RAWMIX-CLINKER-IN-1"],
        &[
            (
                "numbers",
                "Every number is a text in quotes: `\"0.45\"`, or a fraction in lowest terms, `{\"numerator\": \"9\", \"denominator\": \"20\"}`. A bare JSON number, `.5`, `5.`, `+5`, `1e3` and `1,000` are refused (175). Every field is required unless its text here says otherwise; an unknown field is an error (exit 2).",
            ),
            ("schema", "Always `fconc.rawmix.clinker.v1`."),
            (
                "basis",
                "Always `OvenDryMassPercent`: oxides as a percent of the lot's oven-dry mass, before firing. If the laboratory reports them loss-free (on the ignited mass), multiply by (1 - loss on ignition) first.",
            ),
            (
                "lsf_convention",
                "Always `Uncorrected_2.8S_1.18A_0.65F`: LSF = 100 x CaO / (2.8 x SiO2 + 1.18 x Al2O3 + 0.65 x Fe2O3). SM = SiO2 / (Al2O3 + Fe2O3). AM = Al2O3 / Fe2O3.",
            ),
            (
                "heat_basis",
                "Always `Gross`: the kiln's heat and every fuel's heating value are the higher heating value. Anything else is refused (183).",
            ),
            (
                "heat_gj_per_t",
                "The heat that the kiln takes for a tonne of clinker, in GJ, from 2 to 12. U.S. dry kilns took 4.1 to 4.8 in 2023 (`twin energy`).",
            ),
            (
                "major_pct",
                "If wanted, how many percent of the clinker the five oxides come to, 90 to 100; the rest is alkalis, sulfur and traces. Without it, what thirteen burns came to.",
            ),
            ("nominal_usd_year", "The year of the prices. A label: it changes no number."),
            ("clinker_t", "Tonnes of clinker to make, from 1 to 1000000000. All stocks have to last for them."),
            (
                "windows",
                "What the clinker has to have, not the feed: `lsf`, `sm` and `am`, all three, each with `low` and `high`, both included. LSF is on the scale of 100: write `\"95\"`, not `\"0.95\"`.",
            ),
            (
                "limits",
                "If wanted, the most that there may be of some oxides, each one if wanted. `clinker_mgo_pct`: MgO in percent of the clinker. `clinker_na2oeq_pct`: Na2O + 0.658 x K2O in percent of the clinker; it needs `k2o` and `na2o` in every assay and in every ash. `feed_so3_pct` and `feed_cl_pct`: in percent of the dry feed; they need `so3` or `cl` in every assay. For the clinker of a low-alkali cement 0.6 is a common limit on Na2O + 0.658 x K2O.",
            ),
            (
                "lots",
                "1 to 12 stockpiles. `id`: a name of your own, once. `available_dry_t`: dry metric tonnes on hand, 0 or more; the most that may be drawn. `usd_per_dry_t`: price per dry metric tonne, 0 or more. `custody`: your reference to the pile's receipt. `loi_ref`: your reference to its loss on ignition. These two are any text, not empty, and are neither looked up nor used in the arithmetic.",
            ),
            (
                "members",
                "1 to 6 sets of assays, each a way in which all lots may turn out at the same time (a sample of each lot from the same day, say). One recipe has to give the wanted clinker with every one of them. The more they differ, the dearer the recipe, until there is none. The answer says what a recipe for each member alone would cost.",
            ),
            (
                "members[]",
                "`id`: a name of your own, once. `support`: any text that says what was sampled. `assays`: one for each lot: `lot` (its `id`), `cao`, `sio2`, `al2o3`, `fe2o3`, `mgo`, and if you have them `k2o` and `na2o` (both or neither), `so3` and `cl`, in percent, together at most 102 (laboratories' totals often lie a little above 100). Of the first five a lot needs at least 10% together.",
            ),
            (
                "fires",
                "1 to 12 choices of fuels; each gets a recipe of its own. Each has `id` and `fuels`, and each fuel `id` and `heat_share_pct`, its share of the kiln's heat; the shares of a fire add up to 100. A fuel is described by `gj_per_t`, `ash_pct` and `ash` {cao, sio2, al2o3, fe2o3, mgo, and if wanted k2o and na2o}, the oxides in percent of the ash; a fuel without ash needs no `ash`. Or `coal` names a U.S. coal, such as KY-BIT, WY-SUB or PETCOKE, by the names in `robot-docs kiln ash`; what you give beside it goes before the table's. Heating value and ash go together: both dry or both as received.",
            ),
        ],
    ),
    (
        &["FMT-RAWMIX-CLINKER-OUT-1"],
        &[
            (
                "the_answer",
                "One entry of `fires` for each choice of fuels. `feasible` true: `recipe` is the cheapest that makes the wanted clinker, and `usd_per_t` what its raw materials cost for a tonne of clinker, `usd` for all of `clinker_t`. If no choice of fuels has a recipe, the answer is refusal 454 (exit 3), and its text says what each limit would have to be.",
            ),
            (
                "fires[].recipe",
                "For each lot, `dry_kg_per_t`: dry kilograms for a tonne of clinker; `feed_share_pct`: its part of the dry feed, for the weigh feeders; `dry_t`: dry tonnes for all of `clinker_t`. `feed_kg_per_t` is the sum for a tonne of clinker. It is above 1000 because limestone loses its carbon dioxide in the kiln.",
            ),
            (
                "fires[].members",
                "What the recipe gives with each member's assays. `alone_usd_per_t`: what a recipe made for this member alone would cost for a tonne of clinker; the difference to `usd_per_t` is the price of one recipe for all. `feed`: `lsf`, `sm` and `am` of the raw feed, which is what the X-ray analyser at the mill sees, with `so3_pct` and `cl_pct` (null where an assay lacks them). `clinker`: its oxides in percent, fuel ash included, then `lsf`, `sm`, `am`, Bogue's `phases` and `alkalis` (null where an assay or an ash lacks them), as in `kiln ash`.",
            ),
            ("fires[].ash_kg_per_t", "Kilograms of fuel ash in a tonne of clinker."),
            (
                "fires[].worth",
                "What the limits cost that hold the recipe. Each `limit` was loosened by one step to `loosened_to`, alone, and the recipe worked out again: `saves_usd_per_t` is how much cheaper a tonne of clinker gets. Steps: 1 of LSF, 0.1 of SM, AM and MgO, 0.01 of Na2O + 0.658 x K2O and SO3, 0.001 of Cl, and for a stock a hundredth of `clinker_t`. A limit that is not listed costs nothing.",
            ),
            (
                "fires[].conflict",
                "With `feasible` false: the limits that cannot be met together. `enough_alone`: the value at which that one, all others unchanged, lets a recipe through, found in the same steps; null if 64 steps are not enough. If the text names only stocks and the lower LSF limit, stone rich in lime is what is missing. `clinker.fe2o3.least_0.1_pct` is the program's own limit: without iron the ratios would have nothing to divide by. `members` then has only `alone_usd_per_t`; where it is a number, that member alone has a recipe, and the samples are too far apart for one that suits them all.",
            ),
            (
                "fires[].assays_rounded_to_pct",
                "Each lot's analysis with its part of the ash was rounded to this before the search, which moves the cost by less than a cent a tonne at `0.001`. `0.01`, which can move it by some cents, is used only if the exact numbers grow too long.",
            ),
            (
                "certificate_scope",
                "Always `TestedMembers`: the windows hold for each of your `members`, and nothing is said of other assays.",
            ),
            (
                "major_pct",
                "How many percent of the clinker the five oxides come to: yours, or the mean of thirteen burns.",
            ),
            ("limitation", "What is not counted, and what the answer does not show."),
            (
                "scope, input_digest",
                "`scope` is always `Sim`: a calculation on your figures; nothing was measured or ordered. `input_digest` is a fingerprint of the input file's exact bytes.",
            ),
        ],
    ),
    (
        &["FMT-KILN-LINE-IN-1"],
        &[
            (
                "numbers",
                "Every number is a text in quotes: `\"3.4\"`, or a fraction in lowest terms, `{\"numerator\": \"17\", \"denominator\": \"5\"}`. A bare JSON number, `.5`, `5.`, `+5`, `1e3` and `1,000` are refused (175). Percents are percents: write `\"94\"`, not `\"0.94\"`. Names that end in `_kg` or `_mj` are for a tonne of clinker, those in `_c` are degrees Celsius. An unknown field is an error (exit 2).",
            ),
            ("schema", "Always `fconc.kiln.line.v1`."),
            (
                "heat_basis",
                "Always `Net`: every fuel's `gj_per_t` is its lower heating value. Anything else is refused (183). `kiln ash` and `twin energy` count by the higher one, which is about 4% more for coal, 6% for oil and 11% for gas.",
            ),
            (
                "like",
                "If wanted, a line of the table to start from: CEMCAP-GS or CEMCAP-VDZ (a European reference plant of 3,000 t a day, coal, five stages, worked out by two programs), ELIZABETH (Brazil, petroleum coke, five stages) or MUGHER (Ethiopia, heavy oil, six stages). The last two were measured. Without it, `line` needs every setting.",
            ),
            (
                "line",
                "Your line: the settings below. What you give goes before the settings of `like`, one by one; a setting that is itself a list or a group is replaced as a whole. The answer shows all settings that were used.",
            ),
            (
                "changes",
                "If wanted, up to 40 changes to compare with the line. Each has `id`, a name of your own, and `line`, the settings that differ. Each change starts from the line, not from the change before it.",
            ),
            (
                "line.cyclones_pct",
                "How much of the meal each cyclone catches, from the top stage down; the last one is the calciner's. 2 to 8 numbers from 40 to 100, one for each stage. Usual: 95 at the top, 86 in between, 76 at the bottom.",
            ),
            (
                "line.false_air_kg",
                "Kilograms of cold air that leak into each stage, from the top down; the last number is the leak at the kiln's inlet and in the calciner. As many numbers as `cyclones_pct`.",
            ),
            (
                "line.meal",
                "The raw meal in percent of its dry mass: `cao`, `sio2`, `al2o3`, `fe2o3`, `mgo` and `loi`, its loss on ignition; together 90 to 102. Lime and magnesia are taken as carbonates, and what the loss has beyond their gas is water bound in the clay.",
            ),
            (
                "line.meal_water_pct, line.meal_c, line.air_c",
                "Water that the meal still carries, in percent of the dry meal; the temperature of the meal when it is fed, and of the air outside.",
            ),
            (
                "line.kiln_fuel, line.calciner_fuel",
                "The fuel as it is burnt: `c`, `h`, `s`, `n`, `o`, `water` and `ash` in percent of its mass, together about 100 (leave out what it has none of); `gj_per_t`, its net heat; `ash_oxides`, {cao, sio2, al2o3, fe2o3, mgo} in percent of the ash, needed if it leaves ash. For a mix of fuels give the mean by mass.",
            ),
            (
                "line.calcined_pct, line.calciner_c",
                "How much of the limestone the calciner calcines, and its temperature.",
            ),
            (
                "line.kiln_gas_c, line.burning_c",
                "The temperature of the gas at the kiln's inlet, and of the clinker when it falls into the cooler (at most 1500).",
            ),
            (
                "line.kiln_o2_pct, line.calciner_o2_pct",
                "Oxygen in the dry gas, by volume, at the kiln's inlet and behind the calciner.",
            ),
            (
                "line.kiln_primary_air_kg, line.calciner_primary_air_kg",
                "Cold air that is blown in through the burners, with the air that carries the fuel.",
            ),
            (
                "line.cooling_air_kg, line.clinker_out_c",
                "All air that is blown into the cooler, and the clinker's temperature behind it. From these two the program finds how good the cooler is. A change that gives `clinker_out_c` gets another cooler, any other change keeps the line's.",
            ),
            (
                "line.losses_mj",
                "Heat that leaves through the walls, in MJ for a tonne of clinker: `tower` (the stages above the calciner), `calciner` with its cyclone, `kiln`, `duct` (which brings the cooler's air to the calciner) and `cooler`. To compare, the reference plant has 19, 96, 180, 85 and 11.",
            ),
            (
                "line.free_lime_pct, line.kiln_dust_kg",
                "Free lime in the clinker, and the dust that goes round between the kiln and the calciner.",
            ),
        ],
    ),
    (
        &["FMT-KILN-LINE-OUT-1"],
        &[
            (
                "the_answer",
                "`cases[]`: the line first, called `the line`, then each change. `fuel_gj_per_t` is the net heat of all fuel for a tonne of clinker, and `more_than_the_line_mj` how much more a change takes, in MJ for a tonne: below zero it saves. For the higher heating value, as `twin energy` counts, multiply by the fuel's gross heat over its net heat.",
            ),
            ("line", "Every setting that was used: those of `like` with yours in their place."),
            (
                "heat_by_elements_gj_per_t",
                "The net heat that each fuel's elements promise, by Mendeleev's rule. If your `gj_per_t` is more than about 4% above it, you may have given the higher heating value.",
            ),
            (
                "cases[].kiln_share_pct, cases[].kiln_fuel_kg, cases[].calciner_fuel_kg",
                "The kiln's part of the heat, and the kilograms of each fuel for a tonne of clinker. The part comes out at 23 to 28 where plants have about 38 to 40: use it only to compare cases.",
            ),
            (
                "cases[].meal_kg, cases[].meal_fed_kg",
                "Dry meal that becomes a tonne of clinker, and dry meal that is fed: more, because the top cyclone lets some fly out with the gas.",
            ),
            (
                "cases[].stages_c",
                "The temperature of each stage from the top down. The last is the calciner's, as you gave it.",
            ),
            (
                "cases[].exhaust",
                "The gas behind the top stage: `c` its temperature, `kg` its mass, `nm3` its volume at 0 °C and 1 atm, wet; carbon dioxide and oxygen in percent of the dry volume; `above_100c_mj`, the heat it holds above 100 °C, which can dry raw material or coal; `dust_kg`, the dust it carries.",
            ),
            (
                "cases[].co2_kg",
                "Kilograms of carbon dioxide in the gas, from the meal's carbonates and from the fuel. Masses of a gas and nothing else: no footprint, no credit, no report to an authority.",
            ),
            (
                "cases[].cooler",
                "`clinker_c` behind the cooler; `air_c`, the temperature of the air that goes to the burners, `kiln_air_kg` and `calciner_air_kg`; `vent_kg` and `vent_c` of the air that leaves unused; `exchange_pct`, the cooler's only number: how far the air comes to the clinker's temperature in each of ten layers.",
            ),
            (
                "cases[].heat_in_mj, cases[].heat_out_mj",
                "Where the heat comes from and where it goes, in MJ for a tonne of clinker, counted from 25 °C; both add up to the same but for rounding. `clinker_making`: what it takes to make clinker of dry meal, the water bound in clay included. `meal_water`: drying the meal. `shells`: the losses that you gave.",
            ),
            (
                "checks",
                "`lines`: the program beside four lines that others worked out or measured: fuel, the stages' temperatures, the exhaust's mass, the kiln's part of the fuel, and the temperatures of the cooler's waste air (`vent_c`) and of its hot air (`air_c`). `exhaust_off_mj` and `vent_off_mj` say how much more heat the program lets out with each than at the temperature that the source has. `stages`: what a stage more or less changes, in MJ/t, beside the European reference document (`bref`). Nothing was fitted to these, but for the cooler and what each line's `set` names.",
            ),
            (
                "credit, limitation, scope, input_digest",
                "Whose numbers the table holds; what is not counted and how far to trust the answer. `scope` is always `Sim`: a calculation on your figures; nothing was measured. `input_digest` is a fingerprint of the input file's exact bytes.",
            ),
        ],
    ),
    (
        &["FMT-FORECAST-REGISTER-IN-1"],
        &[
            (
                "what_it_is_for",
                "It puts forecasts of your own on a lane that the project forecasts too, so that nobody can doubt later when they were made. Three steps. First run it with the file alone: the answer has a `digest` and a `request` for each forecast, and the cutoff. Then send each request to the time stamp authority; `authority.how` in the answer is a shell line that does it (jq, base64 and curl). Then run it again with `--tokens` and `--store`. Nothing but the digests leaves your machine, and the program itself sends nothing.",
            ),
            (
                "--lane",
                "Whose figures you forecast. `fconc robot-docs file archive/forecasts/terms.json` lists every lane with its series, what is forecast (`measurand`), from which publication it is settled (`resolution`) and the release dates that are known. `fconc forecast lanes` shows the project's own forecasts.",
            ),
            (
                "--period",
                "The month whose figures you forecast, not the month in which they come out: `2027-01`. RL-CON-08 has quarters: `2027-Q1`.",
            ),
            (
                "--tokens",
                "A folder with the authority's answers, each in a file named after the forecast's `digest` with the ending `.tsr`. A forecast without its file stays `Unwitnessed`; you can add the file later and run the command again.",
            ),
            (
                "--store",
                "The folder of a ledger, made if it is missing; the folder above it must exist. It can hold several lanes and also what `fconc forecast import-preledger` puts there. Nothing in it is ever changed: a second, different forecast of the same series and period by the same `forecaster` and `learning_protocol` is refused (222). Keep your forecasts here as soon as they are signed. A later version of this program may word a lane's terms differently; the same file then has another digest, and the old answers no longer fit it. What the ledger holds stays valid. `fconc forecast import-preledger` counts your forecasts among its lane's if they are in the same folder.",
            ),
            (
                "forecaster, learning_protocol",
                "Two names of your choice, up to 80 letters, digits, dots, hyphens or underscores. The protocol names the method: change it whenever the method changes, since a record of hits belongs to one method. Names that begin with `week1-` are the project's own.",
            ),
            (
                "build_sha256, input_snapshot_sha256",
                "SHA-256 digests (64 lower-case digits) of the program or the notes that make the forecast, and of the data behind it. Keep both files: without them nobody can check later what the forecast rested on.",
            ),
            (
                "input_captured_at, recorded_at",
                "When you fetched the data and when you wrote the forecast, in UTC: `2027-01-05T09:30:00Z`. `recorded_at` must not be later than the time stamp, or the stamp is refused. At or after the cutoff the forecast is `Late`.",
            ),
            (
                "posted_release_at",
                "Only for lanes whose cutoff is two days before the figures come out (`cutoff_rule` `T-2d`), and only for a period that the project has not forecast yet: the publisher's date and hour in UTC. Take it from the publisher's calendar. It must lie within 120 days after the month. If the date turns out later than the true one, the lane's true cutoff decides whether `fconc forecast results` scores the forecast. Leave it out otherwise.",
            ),
            (
                "forecasts[]",
                "One entry for each `series`, spelled as in the lane's list; not all are needed. `quantiles` has one entry for each `level` of the lane, exactly 0.1, 0.5 and 0.9, with your `value` as a decimal string, none smaller than the one before. Look at the lane's `measurand` first: mostly it is the natural logarithm of a ratio, so 5% more is about `\"0.049\"` and 5% less about `\"-0.051\"`.",
            ),
            (
                "errors",
                "A series that the lane doesn't have, or a release date other than the one in the project's forecasts, is refused with 216, quantiles that cross or have other levels with 244, a number that is no plain decimal with 175, an answer of the authority that belongs to something else with 222. Then nothing is written.",
            ),
        ],
    ),
    (
        &["FMT-FORECAST-REGISTER-OUT-1"],
        &[
            (
                "the_answer",
                "`cutoff` is the last moment, in UTC, at which a forecast for this period counts. Every forecast is in one of three states, and `counted`, `late` and `unwitnessed` say how many there are of each.",
            ),
            (
                "forecasts[]",
                "`standing`: `Counted` if the authority signed the digest before the cutoff, `Late` if the file says that it was written at or after the cutoff, else `Unwitnessed`. `signed_by`: the moment before which it was signed, or null. `digest`: the forecast's identity, SHA-256 of what stands under `registration` in `line`. `request`: what the authority must get, in base64. `line`: the forecast with all that the lane adds, in the form of the project's own tapes.",
            ),
            (
                "release",
                "Null if the lane counts from the period itself. Otherwise `at` is when the figures come out, and the cutoff is two days before. `on_tape`: `true` if the project's own forecasts for the period name the same moment, `false` if only your file does.",
            ),
            (
                "next",
                "The period after this one. `cutoff`: until when a forecast of it counts, or null as long as the project does not know its release date.",
            ),
            (
                "terms",
                "What the lane fixes for everybody: what is forecast, from which publication it is settled, how it is scored. When the figure is out, `fconc forecast results` scores the forecasts in a ledger that count. For a trial of your own, `fconc forecast score --rule quantile` takes your three quantiles as `LEVEL:VALUE:1`, separated by semicolons, and the figure.",
            ),
            (
                "authority",
                "`url` is the time stamp authority whose signatures count, DigiCert's. `how` is a shell line for the second step; it expects this answer in `answer.json` and writes the folder `tokens`.",
            ),
            (
                "kept",
                "Null without `--store`: then nothing was written. Otherwise what was added to the ledger now, how many of these lines it had already (`already_held`), and its state afterwards. Write `checkpoint` down in another place: `fconc ledger restore-verify` checks a ledger against it.",
            ),
        ],
    ),
    (
        &["FMT-FORECAST-RESULTS-IN-1"],
        &[
            (
                "what_it_is_for",
                "It shows how the forecasts in a ledger did: yours, if you put them there with `fconc forecast register --store`, and the project's own, if you add them with `fconc forecast import-preledger`. It reads the ledger and changes nothing.",
            ),
            (
                "--store",
                "The ledger's folder. Every forecast and every time stamp in it is checked again before anything is scored.",
            ),
            (
                "--lane, --period",
                "Only the forecasts of this lane, or for this month (`2026-10`) or quarter (`2027-Q1`), which is the period that was forecast and not the date of publication. If the ledger has none that fits, the command says what it holds (exit 2).",
            ),
            (
                "which_figures",
                "Those that the project had settled when this program was built: the first figures printed for each lane, `archive/forecasts/outcomes.json`. The program looks nothing up. For later figures you need a newer build.",
            ),
        ],
    ),
    (
        &["FMT-FORECAST-RESULTS-OUT-1"],
        &[
            (
                "methods[]",
                "One entry for each `lane`, `forecaster` and `learning_protocol` with a scored forecast. `mean_score` is the mean over its `scored` forecasts; `project_mean_score` and `baseline_mean_score` are the means of the project's forecast and of the lane's baseline for the same figures, so the three can be compared. `better_than_project` and `better_than_baseline` count the figures for which this method scored better; a tie counts for neither. `figure_inside_range` counts the figures between the lowest and the highest quantile: with 0.1 and 0.9 that should be 8 of 10 in the long run. The names are those in the lines; nobody checks who wrote them. A mean is null if the exact sum has too many digits.",
            ),
            (
                "baseline",
                "A simple rule that the project registers beside each forecast; `baseline_rule` has its name. For cement shipments, ready-mix sales and mill hours it says that the latest yearly change goes on (`persistence`), for producer prices that the change of the same month a year before comes back (`seasonal-naive`), for construction spending that nothing changes (`zero`). These say one value for all three quantiles, which the score punishes by itself, so beating them is no great feat. The baselines of the second cement lanes (`-WX`) and of the highway bids state a range.",
            ),
            (
                "score",
                "The lane's quantile score: for each of the three quantiles the distance to the figure, times the level if the figure is above it and times one minus the level if it is below. Less is better. Scores of two lanes cannot be compared, since they measure different things.",
            ),
            (
                "forecasts[]",
                "The scored forecasts, the newest period first, at most 50; `forecasts_left_out` says how many more there are, and `--lane` or `--period` shows them. `quantiles` and `figure` are in the lane's `measurand`, mostly the natural logarithm of a ratio: 0.05 is about 5% more. `published_at` is when the figure came out, by what `published_at_basis` says: for cement shipments, the last time that it was not there yet. `source_sha256`: the archived publication that the figure was taken from. Numbers are rounded to six decimals; the sums behind the means are exact.",
            ),
            (
                "not_scored[]",
                "The others, by period, lane and method, with `why`. `NotSettledYet`: this build knows no figure. `NoFigure`: the project has no figure to settle by, so nobody's forecast is scored; `settlement` has the word in its log, mostly `Missed`: nobody kept the first print on its day. `Late`: written at or after the `cutoff`. `Unwitnessed`: no time stamp from before the `cutoff`. `OtherTerms`: the line names another measurand, publication or weight than the lane. `TooManyDigits`: its exact score does not fit. As long as a period is not settled, `cutoff` is what the line says; after that the lane's true one decides, and a line's own release date cannot move it back.",
            ),
            (
                "figures",
                "What this build knows: `settled` figures, the newest `published_at` among them (`latest`), and `without_figure` series that ended without one. `sha256` is the digest of the list.",
            ),
            ("checkpoint", "The ledger's state, the same as `fconc ledger verify` prints."),
        ],
    ),
    (
        &["FMT-RECON-RUN-IN-1"],
        &[
            (
                "--loads, --billing",
                "`--loads`: what happened to the loads, as for `fconc load tickets` (`robot-docs load tickets`), or a saved answer of `fconc gym loads --events yes`. `--billing`: what was agreed, charged and given back; all other names here are its fields. The two are tied together by the ids of orders and tickets.",
            ),
            (
                "numbers",
                "Every number is a text in quotes, from 0 to less than a billion: prices with up to four decimals (`\"121.50\"`), dollar amounts with up to two, volumes in cubic yards with up to three. A bare JSON number is refused (175). Every field has to be there: null where the contract has no such clause, `[]` where there is nothing. An unknown field is an error (exit 8).",
            ),
            ("schema, world", "Always `fconc.recon.billing.v1` and `Sim`. Real records are refused (320)."),
        ],
    ),
    (
        &["FMT-RECON-RUN-IN-1", "FMT-RECON-MARGIN-IN-1"],
        &[
            (
                "clock[]",
                "What clocks at the sites showed. `at_us` is an instant in microseconds since 1970-01-01T00:00Z, and `local` the local time then, `YYYY-MM-DDThh:mm`. A row holds until the next, so a year with daylight saving time needs three. The first must not lie after any ticket. Local days decide on prices and winter, local hours on odd hours.",
            ),
            (
                "contracts[]",
                "`contract_id`: a name of your own, once. `orders`: the ids of its orders. `from`: its first day; `until`: the day after its last. The local day on which a ticket was printed counts. No two contracts may cover an order on the same day; a ticket without one lands in `unsettled`.",
            ),
            (
                "contracts[].prices",
                "`usd_per_yd3` for a `mix_code` from the day `from` on. For a price that rises, add a row with the day of the rise: the latest row that has begun counts.",
            ),
            (
                "contracts[].short_load",
                "What a small load (`per`: `load`) or a small order with all its loads (`per`: `order`) costs more, if it came to less than `below_yd3`. Either `steps`, smallest first: the first with `up_to_yd3` at or above the volume counts, and costs `usd`. Or `steps` is `[]` and `usd_per_missing_yd3` the price of each cubic yard that is missing; otherwise that is null.",
            ),
            (
                "contracts[].waiting",
                "For the time from the truck's arrival to the end of its unloading. Free are `free_min` minutes, or `free_min_per_yd3` for each cubic yard delivered if that is more. The rest costs `usd` per `minute` or `hour`, by the minute.",
            ),
            (
                "contracts[].winter",
                "`usd_per_yd3` more from the day `from` of a year to the day before `until`, both `MM-DD`; it may run over New Year.",
            ),
            (
                "contracts[].after_hours",
                "`usd` per `load` or `yd3` if the truck arrives at or after `after`, or before `before` (`hh:mm`, or null), or on a day of the weekend whose field, `saturday` or `sunday`, is true.",
            ),
            (
                "contracts[].returned",
                "For concrete that the site ordered and sent back as `Leftover`: `usd` per `yd3` or per `load`, from `from_yd3` on. Its volume follows from its weight, so it counts to the next quarter of a cubic yard, down or up.",
            ),
            (
                "contracts[].each_load",
                "Charges that every delivered load has, such as haul, fuel or an environmental fee: `charge` is a name of your own, `usd` the amount for each load.",
            ),
            (
                "invoices[]",
                "`invoice_id`, once, and its `lines`: `ticket_id`, `charge`, `quantity`, `usd_each` and `usd`, the amount of the line. Only `usd` counts; if the other two give something else, the answer says so. A charge is `concrete`, `short_load`, `waiting`, `winter`, `after_hours`, `returned` or a name from `each_load`; any other counts as not due. The charge for a small order may stand on any of its tickets.",
            ),
            (
                "credits[]",
                "Credit memos: `credit_id`, once, `ticket_id`, the `charge` that it gives back, `usd`, and `cause`: `rejected` (the site refused the load), `late` (the ticket's discharge limit was passed), `over_billed`, `goodwill`, or null if nobody wrote it down.",
            ),
        ],
    ),
    (
        &["FMT-RECON-RUN-OUT-1"],
        &[
            (
                "summary",
                "`tickets`: each counted once, however often it was printed. `delivered` and `yd3`: loads that a site signed for, and their volume. `undercharged_usd`, `overcharged_usd` and `to_ask_usd` are the sums of the items by `side`, and `undercharged_usd_per_yd3` the first divided by `yd3`. `conceded_usd`: credits given for goodwill or lateness. `billed_usd` and `credited_usd`: all lines and all credits. `items` and `unsettled`: how many of each.",
            ),
            (
                "contracts[], plants[]",
                "The same sums for each contract and each plant. An item whose ticket no contract covers counts only for its plant, and one whose ticket no load has for neither.",
            ),
            (
                "items[]",
                "One thing for a person to look at. `usd`: by how much the bill lies outside of what was due, for a credit to ask about its amount, and null where there is none. `why` says it in words. `due_usd` is the least and the most that was due: contracts rarely say how a part of a cent or of a minute is rounded, so any bill between the two is right. `events` with their local times, `invoice_lines` and `credit_ids` are what it rests on.",
            ),
            (
                "items[].side",
                "`undercharged`: the customer was charged less than was due. `overcharged`: more than was due. `ask`: somebody has to say why first. None of them is a claim: a producer may have good reasons for a lower bill, and nobody wrote them down here.",
            ),
            (
                "items[].kind",
                "undercharged: `ticket_not_billed` (delivered, and neither an invoice nor a credit names it), `charge_missing`, `billed_short`, `credit_too_large` (a credit for a wrong charge gave back more than was wrong). overcharged: `billed_over`, `not_due` (nothing was due, a refused load for example), `no_such_ticket`. ask: `credit_without_cause`, `credit_not_borne_out` (the records contradict its cause), `return_without_reason`.",
            ),
            (
                "conceded[]",
                "Credits that stand and take back no wrong charge: `goodwill`, and `late` where the ticket's discharge limit was in fact passed. They are money given away for a reason, and no item.",
            ),
            (
                "unsettled[]",
                "What the records cannot decide, with `why`: a ticket whose load was neither unloaded, refused nor brought back, a mix code without a price, a ticket without a contract, a batch that never got a ticket, one ticket number for two trips (then both are listed), a small order whose loads came under more than one contract. `charge` is null if no charge of the ticket can be checked. `billed_usd` is what the invoices charge for it; of a ticket's two trips the last one shows it.",
            ),
            (
                "waiting_and_dispatch",
                "A waiting charge may be due by the contract although the producer caused the wait. If another truck of the same order still stood at the site when this one arrived, `why` says so.",
            ),
            (
                "scope, input_digest, billing_digest",
                "`scope` is always `Sim`. The digests are fingerprints of the exact bytes of the two files.",
            ),
            ("limitation", "What is not checked, and what the answer does not show."),
        ],
    ),
    (
        &["FMT-YIELD-CAUSES-IN-1"],
        &[
            (
                "numbers",
                "All in quotes, as a decimal (`\"5639.2\"`) or a reduced fraction (`{\"numerator\": \"6\", \"denominator\": \"11\"}`), from 0 to 10,000,000 with at most three decimals. A number without quotes is refused (175). `_lb` is pounds, `gal_per_yd3` US gallons a cubic yard. An unknown field is an error (exit 2). `scale_test`, `draw_down`, `fresh_tests` and `cement_usd_per_ton` may be left out or null.",
            ),
            (
                "schema, plant, silo, batch_scale",
                "`schema` is `fconc.yield.causes.v1`. The others are names of your own. One file is about one silo and the one scale that weighs its cement; a silo that feeds two scales can be told only as a whole.",
            ),
            (
                "cement_usd_per_ton",
                "What a short ton of cement costs, if the answer shall give the excess in dollars too.",
            ),
            (
                "readings[]",
                "8 to 400 readings of the silo on rising days (`day`, like `2026-09-01`), each taken at rest, not while a truck unloads. `stock_lb`: what the level says is in it. The first row has only these two and opens the period. In the others stands what moved since the row before: `received_lb` by the delivery tickets, `batched_lb` as the batch scale showed it, `designed_lb` as the mix designs ask for the same batches, and `other_lb`, cement that left the silo without going over the scale, a draw-down for example (may be left out). A month needs about 20 rows; 40 show much smaller differences.",
            ),
            (
                "scale_test",
                "Known weights put on the batch scale on a `day` of the period. `evidence`: any text that names the record. `adjusted_in_period`: false if nobody adjusted the scale between the first and the last reading; with true the file is refused (171): end it on the day of the adjustment, give the test as the scale was found before it, and begin another file. `same_on`: another day on which the scale showed the same, at least four fifths of the period away (else 171); may be left out, but then the test counts for the whole period only as far as the readings agree with it. `capacity_lb`: what the scale can weigh. `test_weights_lb`: the certified weights at hand, a tenth of that or more. `error_lb`: the most that a point may be off. `batches_from_lb`, `batches_to_lb`: the lightest and the heaviest batch of cement of the period, which the points must cover. Points that do not cover them are refused (110).",
            ),
            (
                "scale_test.points[]",
                "At least two, both weights rising. `applied_lb`: what lay on the scale. `indicated_lb`: what it showed. `substitution_ref`: names the record of a test with substitute load; needed where `applied_lb` is above `test_weights_lb`.",
            ),
            (
                "draw_down",
                "Cement drawn out of the silo and weighed on another scale, on a `day` of the period. Name the cement in `other_lb` of the next reading too, or the book is wrong. `evidence`: names the record. `before_lb`, `after_lb`: what the level said before and afterwards. `reading_error_lb`: the most that the difference of these two may be off. The `error_lb` of the answer is a standard deviation; of two such readings the difference may be off by 3.6 times as much. `weighed_lb`: what the cement weighed; `weighed_error_lb`: the most that this may be off. Draw out as much as you can: the errors of the two readings count against the whole.",
            ),
            (
                "fresh_tests[]",
                "Loads tested on the site, each on a `day` of the period, `load` being any name. `ticket_gal_per_yd3`: water added after batching that the ticket shows, `0` if none. `metered_gal_per_yd3`: what the water meter of the truck counted into the drum after batching, without rinse water, and `metered_error_gal_per_yd3`: the most that its difference from the ticket may be off, rounding included (a ticket in steps of 5 gallons is up to 2.5 off, 0.5 a yard in a load of 5 yards). Leave both out if nobody read it. A load needs this or the next three.",
            ),
            (
                "fresh_tests[], weight",
                "`pcf`: the weight of the fresh concrete, pounds a cubic foot, sampled after the last water. `air_percent`: its air. `airfree_pcf`: what the batch as recorded at the plant, without water added later, would weigh without any air, from the batch weights with the moisture of the aggregates and from the densities of the materials.",
            ),
        ],
    ),
    (
        &["FMT-YIELD-CAUSES-OUT-1"],
        &[
            (
                "causes[]",
                "Five causes, each with its `state`: `scale`, `deliveries_or_losses`, `silo`, `dosing`, `field_water`. `what` says what it means and `settled_by` which measurement decides it. More than one can be true.",
            ),
            (
                "causes[].state",
                "`Shown`: its own measurement is there and shows it. `RuledOut`: its own measurement leaves no room for it. `Indeterminate`: the records fit it, but others as well; make the measurement in `settled_by`. `NotSeen`: the records do not show it. It may be small (`least_percent`, `least_gal_per_yd3`), or two causes cancel: a scale that shows 0.7% too much hides deliveries that are 0.7% short. `Unknown`: nothing here can tell. A cause that stays open although you gave its measurement needs a sharper one, for the scale a second day, and for field water the weight of the concrete too. A scale counts as off beyond 0.2% (one division in 500), dosing beyond 0.5%, water beyond 0.3 gallons; a silo whose density is within 2% is ruled out, and shown if it is surely off and most likely by more than 2%.",
            ),
            (
                "with_batching",
                "What grows with the cement batched, in percent of it. Above 0: the scale shows more than left the silo by the readings and the tickets, so it shows too much or deliveries are heavier than their tickets. Below 0: it shows too little, deliveries are lighter, or cement is lost. A level sensor that drifts does the same in either direction. The number is the sum of all of them. `low` to `high` holds the true value 99 times in 100 if the errors of the readings are independent, and about 94 times if they last for days. A low `lasting` does not prove that they are independent. `seen`: whether that range lies wholly beyond 0.2%, `Above` or `Below`. `least_percent`: the smallest difference that such readings would mostly show, nine times in ten if there are 22 or more and their errors are independent.",
            ),
            (
                "with_stock",
                "What follows the silo's own rise and fall: how much heavier (above 0) or lighter the cement is than its level is taken for. It shows only from many readings that go far up and down. Deliveries that are 1% short look like cement that is 1% heavier here. `seen` counts from 0 on. Null if the readings hardly follow the book.",
            ),
            (
                "scale_test, draw_down",
                "What your measurements say, in percent: the least and the most that the scale shows too much (below 0: too little), and that the cement in the silo is heavier than taken for. Null without the measurement.",
            ),
            (
                "dosing",
                "`batched_percent`: cement batched beyond the designs by the word of the scale. `low`, `high`: what really went in beyond them. This needs a `scale_test`, and `same_on` or `with_batching`, else it is null. With one test the range reaches from what the test says to what the readings say; with `same_on` the test alone decides. A scale that was far off for a few days at the start or the end can escape it.",
            ),
            (
                "totals",
                "Sums over the period. `used_lb`: received, less `other_lb`, less what the silo gained (`stock_change_lb`). `batched_less_used_lb`: above 0 if the scale showed more than was used. `used_less_designed_lb`: cement used beyond the designs, whatever the cause, and `used_less_designed_usd` its price. These rest on two readings of the silo and on the tickets; the causes rest on all readings.",
            ),
            (
                "water",
                "`tests`: how many loads. `by_weight`: water beyond batch and tickets by the weight of the fresh concrete, the mean of the days; null with fewer than three days. The fields are as in `with_batching`, in gallons a cubic yard. Wet aggregates look just the same. `metered_loads` had their meter read, `loads_over` of them surely took more than 0.3 gallons beyond the ticket, and `metered_gal_per_yd3` is their mean. `not_metered`: what the weight says beyond the meter, which points to the moisture of the aggregates, to `airfree_pcf` or to water that came past the meter.",
            ),
            (
                "readings, noise_rule",
                "`error_lb`: what one reading is off, its standard deviation. `lasting`: how much of an error is taken to be there still at the next reading, from 0 to 0.95. `noise_percent`: what two readings a month apart are off, in percent of a month's cement, and `at_least_percent` the same at the lower end. Is that above 1%, `attribution` is `refused` and what rests on the readings is `Unknown` (KILL-CONS-1).",
            ),
            (
                "period, plant, silo, batch_scale",
                "`from`, `to`: the first and the last day. `days`: how many lie between them. `readings`: how many there are. The names are yours.",
            ),
            (
                "scope, input_digest",
                "`scope` is always `Sim`: calculated from what you supplied, nothing was looked up or done. The digest is the BLAKE3 fingerprint of the exact bytes of the file.",
            ),
            ("limitation", "What is not checked, and what the answer does not show."),
        ],
    ),
    (
        &["FMT-UNITS-CONVERT-IN-1", "FMT-UNITS-EXPLAIN-IN-1"],
        &[
            (
                "--value, --from",
                "A decimal number without commas, and its unit: `--value 1300 --from lb`. `fconc units bridges` lists the units. `st` is a ton of 2,000 lb and `t` one of 1,000 kg; `ton` alone is refused (162).",
            ),
            (
                "--material, --state, --support",
                "What the amount is an amount of. `--state` is for a mass: `oven_dry`, `ssd` (saturated, surface dry) or `as_batched` (with all of its water). `--support` says what it holds for, a place and a time: `load,instant` for one batch, `plant,period` for a month of a plant. Plain changes of unit need none of them. A new moisture state or a volume from a mass needs all three.",
            ),
            (
                "--input",
                "A file with one quantity, in place of the options above; every answer's `quantity` can be saved as one. `q` is the number of whole quanta in quotes; `dim` and `unit` go together: `mass` in `ug`, `volume` in `1e-12m3`, `energy` in `1e-8J`; another unit is refused (163). `basis` says what it is, and every field must be there. For a mass: `material`, `moisture` (`OvenDry`, `Ssd` or `AsBatched`), `support` with `spatial` and `temporal`, and `co2`, which is null for all but `Co2`. For a volume: `material`, `origin` (`FromMass`, or `Reported` if somebody only states it) and `support`. For an energy: `heating_value` (`Higher`, `Lower` or `NotApplicable`) and `support`.",
            ),
            (
                "basis.co2",
                "For a mass of `Co2`. `origin` has a `kind`: `Process` (with a `source`, `RawCarbonate` or `RawOrganic`), `FossilFuel`, `BiogenicFuel`, `PurchasedElectricity`, or `Mixed` with two or more `shares`, each an `origin` and a `share` as a reduced fraction (`numerator`, `denominator`), which add up to 1. `boundary` has a `kind`: `FacilityGhgrp` with the `edition` of EPA's rule, `ProductA1A3` with the product category rule `pcr`, or `PhysicalStack`. `denominator`: `FacilityYear`, `PerTonneClinker`, `PerTonneCement`, `PerCubicYard` or `PerCubicMetre`. `method`: `Cems`, `EqH3` or `Inventory`.",
            ),
        ],
    ),
    (
        &["FMT-UNITS-CONVERT-IN-1"],
        &[
            (
                "--from, --to",
                "A unit, one per another (`lb/yd3`, `kWh/st`), or `fraction:wet` and `fraction:dry` for a share of water. Both sides must measure the same thing, else 160.",
            ),
            (
                "--to-state, --moisture, --absorption",
                "Which moisture state the mass is to have. `--absorption` is needed if one of the two states is `ssd`, `--moisture` if one is `as_batched`. Give both for `free_water`. `dry:0.06` is 6% of the oven-dry mass, all water counted, that inside the stones too; `wet:0.06` is 6% of the wet mass, which is 6.38% of the dry. A share is from 0 to 1. Neither CO₂ nor water has a moisture state.",
            ),
            (
                "--unit-weight-pcf",
                "What a cubic foot of this concrete or material weighs, in lb, at most 1,000. With it a mass becomes the volume that it yields. It has to be the weight in the state that the mass has then, which is `--to-state` or else `--state`: a dry unit weight on a wet mass gives too much.",
            ),
            (
                "--bridge",
                "The id of a bridge that you expect on the way. The command refuses if it is shut (161) or not used.",
            ),
        ],
    ),
    (
        &["FMT-UNITS-CONVERT-OUT-1"],
        &[
            (
                "given, result",
                "`numerator` / `denominator` is the exact value in `unit`. `decimal` is the same number written out: all of it if it has at most twelve decimals, else rounded to seven digits that count; `decimal_is_exact` tells which. A number too small for 36 decimals is given as its fraction.",
            ),
            (
                "bridges",
                "The registered rules on the way, with the reason why each holds. A plain change of unit, such as lb to kg, needs none, and neither does a volume by a unit weight that you give.",
            ),
            (
                "free_water",
                "Null unless `--to-state`, `--moisture` and `--absorption` are given. The water of the aggregate beyond what it absorbs, which counts as mixing water. Below 0: the aggregate takes that much from the mix. In the unit of `--to`, or in lb if that is a volume.",
            ),
            (
                "quantity, quantity_needs",
                "The result with its basis, as a file for `--input`, in whole quanta. Null if the basis is not known or this is no amount; then `quantity_needs` says what is missing.",
            ),
            (
                "receipts",
                "One for each rounding to a whole quantum: `input` is the exact number of quanta, `output` the whole one, and `residual` what was left, the first less the second. `rule` `HalfEven`: to the nearest, and from the middle to the even one. `resolution` is the step in quanta, and `cause` what was being worked out.",
            ),
            ("input_digest", "BLAKE3 of the file, or null without one."),
        ],
    ),
    (
        &["FMT-UNITS-EXPLAIN-OUT-1"],
        &[
            (
                "given, in_units, largest",
                "Each has the exact fraction, the number written out in `decimal`, and `decimal_is_exact`. `in_units` is the same amount in every unit of its dimension. `largest` is how much of the given unit the format can hold; more than that is refused here (172).",
            ),
            (
                "adds_up, why_not",
                "Whether two amounts on this same basis may be added. Not so for a volume that is only stated, because there is no mass behind it, or for CO₂ per ton or cubic yard. Null if the basis is not known.",
            ),
            (
                "bridges",
                "The registered ways that lead from this amount's kind of ton or moisture state to another basis.",
            ),
            (
                "quantity, quantity_needs, receipts, input_digest",
                "As in `units convert`: the amount with its basis, what is missing if it is null, the roundings to whole quanta, and the file's digest.",
            ),
        ],
    ),
    (
        &["FMT-UNITS-BRIDGES-IN-1"],
        &[(
            "--from, --to",
            "Only the bridges from or to this basis, such as `ton:short`, `moisture:ssd` or `fraction:wet`. A name that no bridge has is an error that lists the names.",
        )],
    ),
    (
        &["FMT-UNITS-BRIDGES-OUT-1"],
        &[
            (
                "bridges",
                "`id`, the two bases, and `why` it holds. A bridge that rests on a rule's constant names the `rule` and the `constant`. `usable` false: known, and refused if you name it (161).",
            ),
            (
                "units",
                "Every unit: `id` is what the commands take, and `quanta` how many of its dimension's smallest steps it is (micrograms for a mass, cubes of a tenth of a millimetre for a volume, hundred-millionths of a joule for an energy). All are whole numbers, so changes between units lose nothing.",
            ),
        ],
    ),
    (
        &["FMT-GYM-DAY-IN-1"],
        &[
            (
                "numbers, times",
                "All in quotes. Numbers are whole (`\"40\"`); volumes may end in .5. A number without quotes is refused (175). Times are `\"07:30\"` of the plant's own clock; a pour that goes past midnight counts on, so `\"25:30\"` is half past one of the next day. An unknown field is an error (exit 2). A day has at most 20 plants, 200 trucks, 250 orders and 800 loads.",
            ),
            (
                "schema, truck_holds_yd3, closes",
                "`schema` is `fconc.gym.day.v1`. Every truck carries at most `truck_holds_yd3`; give what you really load, not the drum's size, because no weight limit is checked. From `closes` on no truck is sent to be loaded; one that stands in line by then still is. Nobody loads early because of it: concrete that would be due for loading later is never poured. So `closes` is the time of the last loading, not of the last pour.",
            ),
            (
                "load_minutes, yard_minutes, wash_minutes",
                "Average minutes under the plant, in the yard after it (washing down, checking the load), and washing at the site. Without them 6, 11 and 8, the averages of US producers. A plant loads one truck at a time.",
            ),
            (
                "plants[], trucks[]",
                "`id` is your own name for the plant. A row of `trucks` is `count` trucks that start their shift at `plant` at `on_duty`. From a site the dispatcher may send a truck to another plant than its own. An empty truck that stands at a plant is never driven to another one, so give every plant that shall load some trucks.",
            ),
            (
                "orders[]",
                "`start` is when the crew wants the first concrete, not before the first shift, and `yd3` how much in all. `yd3_an_hour` is how fast the crew takes it; without it 8.5 cubic yards take 16 minutes. `longest_gap_minutes` is the longest pause that the pour stands; leave it out where a pause does no harm. The answer counts how often it is broken, but the dispatcher does not know it. `called` is when the dispatcher hears of the order; without it, before the day begins.",
            ),
            (
                "orders[].begin_within_minutes",
                "The site refuses a load if its discharge has not begun so many minutes after its loading began. It has no default, because it is the purchaser's to say (102). If your limit counts to the end of discharge, take off the minutes that a load takes to pour. A plant whose average way leaves less than 6 minutes of it never loads for this order; if that is every plant, the day is refused (101).",
            ),
            (
                "orders[].drive_minutes",
                "Average minutes from each plant to the site with a full truck, by the plant's `id`, one for every plant: `{\"north\": \"22\", \"south\": \"35\"}`. The way back takes 16% longer, as it does on average in the US.",
            ),
            (
                "stops[]",
                "A plant that loads nothing from `from` to `to`: `{\"plant\": \"north\", \"from\": \"10:00\", \"to\": \"11:30\"}`. One for each plant at most. The dispatcher learns of it when it happens and is not told how long it will last, also if you know it the day before. `punctual` and `rolling` then load elsewhere; `nearest` goes on sending trucks into the line of that plant.",
            ),
            (
                "--days, --dispatcher",
                "How many times the day is played, 100 without it. A day with several hundred loads may take minutes, so begin such a one with `--days 10`. `punctual` plans all loads of the next three hours together, or an hour beyond the longest way if a site is far; `rolling` does so with simpler guesses. `nearest` plans nothing: it serves each order from its nearest plant, first come first served, and orders that came at the same time in the order of the file.",
            ),
            (
                "--late-sites yes, --fleets yes",
                "`--late-sites yes`: a site is ready some time after its `start`, 10 minutes on average and an hour at most, and nobody knows when before it is. `--fleets yes`: the same days are also played with 60 to 120 percent of the trucks, which takes seven times as long. A row of few trucks may lose all of them.",
            ),
        ],
    ),
    (
        &["FMT-GYM-DAY-OUT-1"],
        &[
            (
                "half_of_days, nine_in_ten_days",
                "What the figure does not exceed on at least half of the days, and on at least nine in ten. Null means never: on more than half, or more than one in ten, of the days it did not happen.",
            ),
            ("means", "The average minutes that were played: yours, or the usual ones where the file has none."),
            (
                "day",
                "The whole day. `crews_wait_hours_a_day` is the time of all crews together, from being ready to the first pour and between loads, on average; `crews_wait_minutes` the same on half of the days and on nine in ten. A crew that does not get all of its concrete counts as waiting until `closes`. `days_gap_too_long`, `days_load_refused` and `days_not_all_poured` are how many of the days had an order with a pause above its `longest_gap_minutes`, a load that came too late for its limit, or concrete that was never poured; `yd3_not_poured_a_day` is how much, on average. `truck_hours_a_day` counts from the start of loading until the truck stands empty at a plant. `most_trucks_out` and `last_truck_home` hold for nine days in ten.",
            ),
            (
                "orders[]",
                "`with_mean_times` is the day on which everything takes exactly its average. The rest is over all days. `first_pour_late_minutes` counts from when the crew is ready. `crew_waits_minutes` is all of its waiting, that before the first load too; without all of its concrete it waits until `closes`. `ends` is when the last of the concrete was poured, `yd3_not_poured` what never was. `days_gap_too_long` is null where the order names no longest gap. `plants_too_far` never load for this order.",
            ),
            (
                "timetable",
                "The loads of the day on which everything takes its average, in the order of their loading. `truck` is named by the plant where its shift starts. `loads_from` and `loads_to`: the same load of the order began to load at or before the first on at least one day in ten, and at or before the second on at least nine in ten. It is what the dispatcher did, not a schedule to follow: on other days it sends other trucks.",
            ),
            (
                "fleets",
                "Null without `--fleets yes`. Each row is the same days with so many trucks, spread over the rows of `trucks` in their proportions (`of_each_row`). The other fields are those of `day`.",
            ),
        ],
    ),
    (
        &["FMT-MILL-HOURS-IN-1"],
        &[
            (
                "numbers",
                "All in quotes. Tons have at most one decimal, prices at most two, power and `start_usd` none. A number without quotes is refused (175), and an unknown field is an error (exit 2). Tons may be short or metric, as long as all of them are the same.",
            ),
            (
                "schema, mill",
                "`schema` is `fconc.mill.hours.v1`. `tons_per_hour` is what the mill makes in an hour that it runs, and `power_kw` what it takes with everything that runs only when it does: separator, fans, conveyors. `start_usd` is what a start costs in wear, heating and product that is not right yet; without it 0, and then the plan may start and stop often. `runs_now` is true or false.",
            ),
            (
                "silo",
                "`holds_tons` is what fits, `in_it_tons` what is there now, `keep_tons` what you want to keep in case the mill breaks. The plan goes below `keep_tons` only where it cannot be helped; its `hours_below_keep` tells how often. In the trials of `mill year` 30% of the silo was kept.",
            ),
            (
                "hours[]",
                "One row for each hour from now on, without a gap, at most 168. `starts` is your own label. `price_usd_per_mwh` is what one more MWh costs you in that hour, with every charge that differs from hour to hour; below zero is allowed. `drawn_tons` is what leaves the silo in that hour. `must_stand` is true for an hour in which the mill cannot or must not run. For days whose prices are not published yet, the mean of the past two weeks at the same hour does nearly as well as the truth (`mill year`).",
            ),
        ],
    ),
    (
        &["FMT-MILL-HOURS-OUT-1"],
        &[
            (
                "busy_percent, left_counts_at_usd_per_mwh",
                "`busy_percent` is the share of the hours that the mill needs for what is drawn. What is left in the silo at the end is worth something: grinding it later would cost the price that this share of your hours does not exceed. Without that the plan would leave the silo empty.",
            ),
            (
                "plan, until_full",
                "`plan` is the cheapest way there is, `until_full` a mill whose crew looks at no price: it runs until the silo is full and again when a third of it is gone. `total_usd` is `energy_usd` and the starts. `least_tons` is the lowest that the silo gets; below zero is what it lacks.",
            ),
            (
                "saves_usd",
                "What `plan` costs less than `until_full`. More or less left in the silo is counted at `left_counts_at_usd_per_mwh`, so it is not simply the difference of the two totals.",
            ),
            (
                "runs_empty_at",
                "The first hour in which the silo cannot give what is drawn, even by the plan; null if there is none. Then the mill cannot keep up with your numbers.",
            ),
            (
                "hours[]",
                "One row for each of your hours. `run` is true if the mill is to run in it, and `tons_after` is what the silo then holds at its end. `price_usd_per_mwh` is your price.",
            ),
            (
                "plan.run_hours, ends_with_tons, hours_below_keep",
                "How many hours the mill runs, what the silo holds after the last hour, and in how many hours it holds less than `keep_tons`. `until_full` has the same fields.",
            ),
        ],
    ),
    (
        &["FMT-MILL-YEAR-OUT-1"],
        &[
            (
                "sources, areas",
                "The prices are those of the day-ahead auction of California's grid operator, for each hour from `first_day` to `last_day`. The plays begin at `told_from`. The days before it give the timetable, and on them the numbers under `plans` were chosen.",
            ),
            (
                "plans",
                "How `planned` works. Every day at `made_at_hour`, when the next day's prices are published, it plans the next `look_hours` hours, and again after each breakdown. A day whose prices are not known yet is taken to be like the mean of so many days before it, hour by hour. It keeps so many percent of the silo back for breakdowns.",
            ),
            (
                "told",
                "One mill, played from `told_from` on, `plays` times with other breakdowns; all ways meet the same ones. `busy_percent` is the share of all hours that it has to run, and `silo_days` how long its full silo lasts. The mill breaks once in `stops_apart_hours` hours of running on average and then stands for `stop_hours` on average. `timetable_stands` are the hours of the day at which `timetable` stands; none, if the mill has no hour to spare.",
            ),
            (
                "told.ways[]",
                "`until_full` looks at no price: it runs until the silo is full and again when a third of it is gone. `timetable` stands at the same hours every day, those that were dearest before `told_from`. `planned` follows `plans`. `all_known` does the same but knows every price beforehand, as nobody can: it shows how little a better forecast would add.",
            ),
            (
                "told.ways[].usd_per_mwh, against_until_full_percent",
                "Energy and starts for each MWh of grinding that was delivered, at the wholesale price alone. The silo begins half full, and what it holds more or less in the end is counted at the mean price. `usd_a_year` is the same as a sum.",
            ),
            (
                "told.ways[].not_delivered_percent",
                "What could not be drawn because the silo was empty. If it is not close to zero, the mill is too small for `busy_percent` with these breakdowns, and the costs of the ways are not worth comparing.",
            ),
            (
                "by_year",
                "What the prices were like: their mean, the share of hours below zero, the lowest and the highest, and the mean at each hour of the day, midnight to one o'clock first.",
            ),
        ],
    ),
    (
        &["FMT-CLAIM-ASSESS-OUT-1"],
        &[
            (
                "as_of, taken_for, used_for",
                "What you asked: the day, at the end of which by UTC something had to be known to count, the quantity for which you take the claim, and whether you only show it or decide by it. An answer means that this use is allowed as far as the evidence goes. If it is not, there is a refusal instead: `refusal.code` is the first failure in a fixed order, `refusal.also_failed` lists the others, and `refusal.what` says it for each. Mend them all.",
            ),
            (
                "tonnes",
                "What the plant reported for its kilns for 2023: CO2, 25 times the methane and 298 times the nitrous oxide, in tonnes. Null for a plant without a report, and that is not zero.",
            ),
            (
                "assessment",
                "The claim as it stood on the day. `claim` is its id. `colour` is the class under which the figure may be shown, null if none may be. `state`: `Known` (this is what was reported), `Unknown` (nothing was found), and in general also `Estimated`, `Conflicted` (the source says something else) and `Stale` (a newer claim took its place, `stale_since_us`). `calibration` tells how such claims did against outcomes; here nobody has looked. `authority` lists who had decided to use it; here nobody.",
            ),
            (
                "digest",
                "The hash of `assessment`. Write it down with a decision: it proves later what was known then, whatever has come in since.",
            ),
            (
                "claim",
                "The whole claim, which never changes; its hash is the id. `value.ug` is in micrograms, or `value.absent` gives the kind of nothing and `q`, the share of such plants that the search does find. `stamp` says for which time it holds and when it was read. `inputs` are the claims from which it was worked out. `risk` lists what it leaves out: `eps 1/93` is how often a figure of this kind is misread. It was counted when the workbook was opened, so on an earlier day the claim has no risk, and nothing may be decided by it (402).",
            ),
            (
                "check",
                "The look into EPA's workbook as a claim of its own, or null if there was none by that day. `assessment.agrees` says whether the workbook has the same figure, give or take `within_ug` micrograms, and `place` where it stands. Both come from one report, so this is no second measurement.",
            ),
        ],
    ),
    (
        &["FMT-KILN-YEAR-IN-1"],
        &[
            (
                "numbers",
                "All in quotes. Tons per day and `runs_percent` have at most one decimal, `clinker_per_ton` at most three, all others none. A number without quotes is refused (175), and an unknown field is an error (exit 2). Tons may be short or metric, as long as all of them are the same.",
            ),
            (
                "schema, kiln",
                "`schema` is `fconc.kiln.year.v1`. `tons_per_day` is the clinker that the kiln makes on a day without a stop. A plant with 2 to 5 kilns gives `tons_per_day_each` instead, a list with one number for each. `runs_percent` is the part of the time that it runs outside of its overhaul, from 50 to 99. Without it the kiln runs as the one in the record did, 88.4%; with it all of that kiln's stops are made longer or shorter alike.",
            ),
            (
                "overhaul",
                "`days` is how long the yearly overhaul takes, with heating up. `starts` is the date that you have in mind, a month and a day such as `02-16`; it may be left out. Several kilns begin on it together, unless you give `starts_each`, a list with a date for each kiln in the order of `tons_per_day_each`.",
            ),
            (
                "clinker_store, cement_silos",
                "`holds_tons` is what you can take out when the store or all silos together are full, not what lies there for good.",
            ),
            (
                "mills",
                "`tons_per_day` is the cement that all mills together grind in a day. `clinker_per_ton` is the clinker in a ton of cement, such as `0.92`.",
            ),
            (
                "sales",
                "Either `months`, the twelve months of your plan, January first; or `like` with `year_tons`, a year's sales spread over the months as in a region of the USGS. A wrong name is answered with the names of the 18 regions.",
            ),
        ],
    ),
    (
        &["FMT-KILN-YEAR-OUT-1"],
        &[
            (
                "runs_percent, kiln_makes_tons, sales_need_tons",
                "Clinker that the kiln makes in a year with its overhaul if no full store stops it, in the mean, and clinker that your plan of sales needs. If the first is not clearly more than the second, no date and no store helps much.",
            ),
            (
                "best, yours",
                "The start with the least `short_tons`, and the start in your file or null. `short_tons` is the cement of a year that your stock could not give, in the mean of all played years; in one year of ten it is more than `one_in_ten_tons`. `not_made_tons` is clinker that a full store kept the kiln from making. `years_short` counts the played years, of 200, in which anything was short. `stock_days` is all cement and clinker in stock at the end of each month, in days of your mean sales: a tenth of the years have less than `one_in_ten`, a tenth more than `nine_in_ten`.",
            ),
            (
                "nearly_as_good",
                "The starts that leave at most half a percent of a year's sales more short than the best one. If nearly all weeks stand here, the date does not matter for your sales, and other reasons may decide.",
            ),
            (
                "without_overhaul_short_tons",
                "What would be short if the kiln had no overhaul at all: the part that comes from its other stops and from sales above the plan.",
            ),
            (
                "stores",
                "The same with other clinker stores: `short_tons` and `not_made_tons` at the best start, `yours_short_tons` at yours, or null. A large store lets a plant choose its date freely.",
            ),
            (
                "one_plant",
                "The same `without_overhaul_short_tons` and `stores`, at the same two starts, with sales that miss by more; the row with your own store tells how `best` and `yours` do. The answers above let your sales miss as all plants of a region together did. One plant misses by more, so each year here also has a year of a single plant: what its kilns made against its region, from its reports to EPA. That has the kilns' own trouble in it and so is more than sales miss by. Your plant should lie between the two. In the examples much more is short, but a better week and a larger store save about as much.",
            ),
            (
                "starts",
                "Every week of the year as the start. Several kilns all stand together here, as in all answers above.",
            ),
            (
                "ways",
                "Only with several kilns, else null: where their overhauls could lie, with a date for each kiln in the order of your file. `together` is the best week for all at once, `in turn` the best for one right after the other, `spread evenly` the best with equal gaps over the year, and `each at its best` lets each kiln go to its own week, from the best of the other ways on, until no single move helps. `yours` has the dates of your file. `one_plant_short_tons` is what would be short with the larger misses of `one_plant`. The kilns stop each for itself, which is assumed, and nothing is said of crews or costs.",
            ),
            (
                "played_with",
                "What the years are made of. The kiln's stops are those of a real kiln, between `from` and `to`; its own `overhauls`, a date and days each, are not among them. Each played year begins at another place in that record. The plan of sales misses, month by month, as one of `years_of_sales` did: what a region sold in a year, against the year before. `years_of_plants` counts the years of single plants behind `one_plant`.",
            ),
            (
                "region",
                "Only with `like`: the years that gave the season, and the month in which the region's kilns made the least clinker a day, over 2005 to 2023, against their mean day. It tells when kilns there usually stand.",
            ),
        ],
    ),
    (
        &["FMT-MILL-BILL-IN-1"],
        &[
            (
                "numbers",
                "All in quotes. `energy_usd_per_kwh` has at most five decimals, the charges at most two, all others none. A number without quotes is refused (175), and an unknown field is an error (exit 2).",
            ),
            (
                "schema, tariff_from, year",
                "`schema` is `fconc.mill.bill.v1`. `tariff_from` is your own note of where the tariff stands and may be left out. `year` decides which days are weekdays.",
            ),
            (
                "mill",
                "`power_kw` is what the mill takes with everything that runs only when it does: separator, fans, conveyors. `busy_percent` is the share of all hours that it has to run for your sales, 20 to 95 in steps of 5. `start_usd` is what a start costs in wear, heating and product that is not right yet. It breaks once in `stops_apart_hours` hours of running on average and then stands for `stop_hours` on average, anything from 1 hour to twice as long less one.",
            ),
            (
                "silo",
                "`holds_days` is how long the full silo lasts, 1 to 7 days. `lacking_usd_per_hour` is what an hour of the mill's output costs you that the silo cannot give. With a low number the best way is to let it run empty.",
            ),
            (
                "periods[]",
                "Up to four, as your tariff names them. `energy_usd_per_kwh` is what one more kWh costs in the period with all that goes by the kWh. `highest_load_usd_per_kw` is the month's charge for each kW of the highest load in the period; 0 if there is none.",
            ),
            (
                "any_hour_usd_per_kw",
                "The month's charge for the highest load at whatever hour. Every way pays it in every month, so it changes no plan; leave it out if you have none.",
            ),
            (
                "hours[]",
                "Which hours lie in which period: the first row that fits an hour decides. `from` and `to` are full hours of the day, 0 to 24, `to` not included. `months` is a list of numbers and `weekdays` true for Monday to Friday without `holidays`; without them the row fits every month and every day. Let the last row be from 0 to 24 for all that is left.",
            ),
            ("holidays", "Dates such as `2027-07-04` on which the rows for weekdays do not fit."),
        ],
    ),
    (
        &["FMT-MILL-BILL-OUT-1"],
        &[
            (
                "periods[]",
                "How many hours of the year lie in the period, and what the mill adds to a month's bill as soon as it has run one hour in it.",
            ),
            (
                "ways[]",
                "`until_full` looks at no tariff: the mill runs until the silo is full and again when a third of it is gone. `never_in_dearest` stands in all hours of the period with the highest charge, even if the silo runs empty. `best` costs the least of all rules that know the tariff, the silo and what is paid already, but not the next breakdown.",
            ),
            (
                "ways[].total_usd",
                "The mean of the year: `energy_usd`, `highest_load_usd`, the starts, and what is lacking. The silo begins half full, and what it holds more or less in the end is counted at the cheapest energy.",
            ),
            (
                "ways[].periods[]",
                "Hours of running, and in how many months of the year the charge is due, both in the mean. 0.10 is one month in ten years.",
            ),
            (
                "run_if_silo_holds[]",
                "What `best` does with a mill that stands, in the first hour of the period on the month's first, middle and last day that has one, if of the month's charges only the lower ones are paid. Each pair is a range of the silo's content in hours of your sales: with that much in it, run. An empty list means wait, whatever is in it. Often there is one range from 0 on. A second one comes from whole hours: a mill that starts later may not have the silo full when the cheap hours end.",
            ),
        ],
    ),
    (
        &["FMT-KILN-STOCK-IN-1"],
        &[
            (
                "numbers",
                "All in quotes. The daily outputs and `runs_percent` have at most one decimal, `clinker_per_ton` at most three, all others none. A number without quotes is refused (175), and an unknown field is an error (exit 2). Tons are metric; use your own if all are the same.",
            ),
            (
                "schema, today",
                "`schema` is `fconc.kiln.stock.v1`. `today` is the day before whose shift you took stock, such as `2027-02-08`. It is the first of the 365 days.",
            ),
            (
                "kiln",
                "`tons_per_day` is the clinker of a day without a stop, not the mean of a year. `runs_percent`, 50 to 99, is the share of the time that it runs outside its overhaul; without it the kiln stops as often as the one in the record. `now` is `runs` or `stands`; leave it out if you do not know or if the overhaul goes on. A plant with 2 to 5 kilns gives `tons_per_day_each` and `now_each` instead, lists with a place for each kiln; null in `now_each` where you do not know.",
            ),
            (
                "overhaul",
                "`days`, 1 to 120, and the day on which it `starts`: one of the 365, or an earlier one if it still goes on. Leave `overhaul` out if none is planned. With several kilns `starts_each` has a day for each, or null for one that has none in these days.",
            ),
            (
                "clinker_store, cement_silos",
                "`holds_tons` is what can be taken out of the full store and `has_tons` what can be taken out today.",
            ),
            (
                "clinker_bought[]",
                "Clinker from elsewhere: `tons` that come in the morning of the day `on`, at most 60 rows. It may be left out.",
            ),
            (
                "clinker_offered",
                "One shipload that you could still buy, in `tons`, without a day: the program tries every week. It may be left out.",
            ),
            ("mills", "`tons_per_day` of cement at most, and the clinker in a ton of cement, 0.3 to 1."),
            (
                "sales",
                "What you plan to sell: `months` with twelve numbers, January first, or `like`, one of the regions that a wrong name lists, with your `year_tons`. A month's number holds for that month whether it comes this year or next.",
            ),
        ],
    ),
    (
        &["FMT-KILN-STOCK-OUT-1"],
        &[
            ("today, until, plays", "The first and the last of the 365 days, and how often they were played."),
            (
                "plan",
                "Your file as it is. In `plays_short` of the 1,000 plays some cement was lacking on some day. `short_tons` is what was lacking in the mean of all plays, and `one_in_ten_tons` is exceeded in one play of ten. By the day `one_in_ten_short_by` a tenth of the plays had run short, by `half_short_by` half of them; null if that did not happen. `no_room_tons` is clinker, made or bought, for which the store had no room, in the mean.",
            ),
            (
                "plan.stock[]",
                "All cement in stock, with the clinker as cement, at the end of each month and of the last day. A tenth of the plays have less than `one_in_ten_tons`, a tenth more than `nine_in_ten_tons`. Compare it with your own count at that date: if you have less than `one_in_ten_tons`, something goes worse than these plays, so play again from there. `plays_short` counts the plays that had run short by then.",
            ),
            (
                "without_overhaul",
                "The same plays if the kiln had no overhaul: what comes from its other stops and from sales above the plan. Null without `overhaul`.",
            ),
            (
                "starts[]",
                "The overhaul from today on or from a week later, two weeks later and so on, as long as it ends within the days. Empty if it goes on already. `left_tons` is the stock at the end of the last day, in the median: a late overhaul can look good here only because its gap comes after these days.",
            ),
            (
                "moves[]",
                "Only for a plant with several kilns, and then instead of `starts`: for each `kiln`, by its place in your list, the rows of `starts` with only its overhaul moved and the others as planned. Empty for a kiln that is in its overhaul or has none.",
            ),
            (
                "offered",
                "Null without `clinker_offered`. `arrivals[]` is the plan with that clinker as one more delivery, today or on every seventh day after. `saves_tons` is by how much less cement is short than in `plan`, in the mean; `no_room_tons` then has what found no place, and `left_tons` is the stock at the end of the last day, in the median. `nearly_as_good` names the days that save at least nine tenths of the most: among them price and freight may decide. It is empty if no day saves anything.",
            ),
            (
                "one_plant",
                "`plan`, `without_overhaul`, `starts`, `moves` and `offered` once more, with sales that miss by more. The first answers let your sales miss as all plants of a region together did. One plant misses by more, so each play here also has two years in a row of a single plant: what its kilns made against its region, from its reports to EPA. That has the kilns' own trouble in it and so is more than sales miss by. Your plant should lie between the two answers.",
            ),
            (
                "played_with",
                "The kiln whose stops these are, and from when to when. Each play begins at another minute of that record, one in which the kiln did what yours does `now`. Of several kilns each has a minute of its own.",
            ),
            ("region", "Only with `like`: the years that gave the season, and when kilns there make the least."),
        ],
    ),
    (
        &["FMT-TWIN-DOCKS-IN-1"],
        &[
            (
                "--state",
                "Two capital letters. All docks of the state for which something says that cement is handled there, on the sea, a river or a lake.",
            ),
            (
                "--id",
                "The Corps of Engineers' id of one dock, four letters and digits such as `0Y5E`. Not together with `--state`.",
            ),
        ],
    ),
    (
        &["FMT-TWIN-DOCKS-OUT-1"],
        &[
            (
                "ships",
                "All sure calls of the year at docks that a ship from the sea can reach. `hours_at_the_dock`: one ship in ten, half of them and nine in ten left within so many hours. `from_anchor` counts the ships that lay at anchor straight before they came to the dock; the mean of `hours_at_anchor` is over all of them. Stays that the turn of the year cuts off are left out of the hours. `loads_known` counts the ships whose tons customs tells (`load_t` in `calls[]`), and `tons_an_hour` is what they landed in an hour at the dock, over days, nights and Sundays: the slowest, half of them and the fastest. Reckon with it rather than with `unloads_an_hour`.",
            ),
            (
                "docks[]",
                "Without `--id` each dock is a short row, with `--id` its whole record. `known_by`: `words`, the Corps calls it a dock for cement; `name`, it belongs to a cement firm; `ships`, only the ships tell, for vessels that `sure_by` calls `ship` lay there at least twice. `takes` is `cement` where nothing says that the dock takes other goods too.",
            ),
            ("depth_ft", "The depth of the water in feet as the Corps lists it, not as it was dredged last."),
            (
                "silos_hold, unloads_an_hour",
                "Short tons of cement, by the Corps' surveys: what all the silos behind the dock hold together, and how fast a ship or barge is unloaded. `silos_words` and `unloads_words` quote the survey. Most surveys have no date and some are decades old. Ships lay as long at docks with a high rate as at those with a low one, and landed far less than it. Null means that the Corps does not say it, not that there are none.",
            ),
            (
                "cargo_ships, cement_ships",
                "Calls in the year of cargo ships from 80 to 235 m that lay there at least three hours, and those among them that surely came for cement. A call is one stay of one ship.",
            ),
            (
                "calls[]",
                "The sure calls: when the ship came (UTC), hours at the dock, hours from its first still place at an anchorage to the dock (0: it came straight in, or from another dock), its length to 10 m, and the draught in metres that its crew gave at first and at last, which is often not kept up to date. `sure_by`: `dock`, nothing but cement is handled there; `voyage`, the ship lay at such a dock within 30 days and mostly at docks for cement; `ship`, by its name or by most of its calls the vessel is one that carries cement. `cut`: the stay goes on beyond the year. `load_t`: the metric tons that customs counted, told only where the month had one load from overseas in the district and one such ship; null otherwise.",
            ),
            (
                "hours_at_the_dock, most_hours, most_days_without",
                "The median and the longest stay of the ships with cement, without the ones that the turn of the year cuts off, and the longest time in the year from one ship's leaving to the next one's coming.",
            ),
            (
                "districts[]",
                "Customs counts what comes from abroad by district and not by dock. `imported_t` is cement and clinker in metric tons over every port and border crossing of the district, by month and by country (those with 1,000 t or more). Set `imported_by_month_t` beside `cement_ships_by_month` to see how much of it the sure ships can be; customs may count a ship in the month after it came. `silos_hold` adds up the docks in this table whose silos the Corps tells, in short tons.",
            ),
        ],
    ),
    (
        &["FMT-TWIN-HEAT-IN-1"],
        &[(
            "--case",
            "One of the four ids that the command lists: `austin-column-8`, `austin-column-9`, `kiln-elizabeth`, `kiln-mugher`. Without it each case is a short row.",
        )],
    ),
    (
        &["FMT-TWIN-HEAT-OUT-1"],
        &[
            (
                "made_with",
                "What solved the cases: the commit of FrankenSim (`frankensim`) and of this project's solver on it (`worker_commit`), its compiler, and how many of the solver's own tests ran and passed. The solver is a program apart, in `workers/fsim`.",
            ),
            (
                "cases[]",
                "`kind` is `column`, a bridge column with thermometers cast into it, or `kiln`, a cement kiln whose steel shell was measured. `source` and `read_from` say where the measurements are printed, `caveats` what is wrong with them. `tetrahedra`: into how many pieces the concrete or the kiln's lining was cut.",
            ),
            (
                "far_off, of a column",
                "Computed less measured, in °F: minus means computed too cold. `centre_mean_f` over all hours, `centre_peak_f` at each one's warmest hour; `widest_difference_f` is the error of the difference between centre and corner, from which concrete cracks. `least_rms_f` and `most_rms_f` over the thermometers, as root mean square. `hours_late_to_3000_psi_at_most`: at the worst place the concrete was so many hours earlier at 3,000 psi than computed, and `hours_early_to_3000_psi_at_most` later. The last two compare the centre with ConcreteWorks, the program that Texas uses, on the same inputs.",
            ),
            (
                "far_off, of a kiln",
                "Computed less measured, in °C, over the stretches of shell that count: `shell_mean_c`, and `shell_rms_c` as root mean square. `measured_shell_varies_by_c` is how far the measured stretches themselves lie from their mean; a computation that is further off than that says less than the mean would.",
            ),
            (
                "widest_difference",
                "By how much the centre was warmer, at most, than the thermometer that fell furthest behind it in the same hour, computed and measured, in °F, each with its hour after placing.",
            ),
            (
                "thermometers[]",
                "With `--case` only. `name` is the thermometer and the side it was on. `C` sat in the centre, `F8` 8 inches behind the middle of a wide face, `D9` 9 inches from that face on the line to a corner. `computed_f` and `measured_f` have one value for each whole hour after placing, over the `hours` that the thermometer worked, so the lists of two thermometers can differ in length.",
            ),
            (
                "thermometers[].reaches[]",
                "Hours after placing at which that place has 1,000, 2,000 and 3,000 psi, once by the computed and once by the measured temperature. Both read the cylinders of the same concrete at the equivalent age, which counts an hour in warm concrete as more than one. No core was tested, so neither is proof of a strength. Null: not within the record.",
            ),
            (
                "what_moves_it[]",
                "With `--case` of a column only: the model solved again with one input changed and all others as they were. `by` is 10%, or 5 °F for a temperature. `centre_peak_f` and `widest_difference_f` are what more of it and less of it do to the computed peak of the centre and to its widest lead over another thermometer, in °F. The first rows are what to measure before a thick pour. These runs are of the second program, which agrees with FrankenSim within half a degree; nothing was fitted to a thermometer.",
            ),
            (
                "shell[]",
                "With `--case` only, from the end where the clinker leaves: each stretch whose temperature was published. `counts` is false where the measurement can't be used, such as at the cooled nose ring; these stay out of `far_off`.",
            ),
            (
                "inside[]",
                "Gas, bed, inner wall and shell every 2 m or so along the kiln, in °C. Nobody measured the first three, and another set of them could give the same shell.",
            ),
            (
                "lining_from, fitted_to_its_own_shell",
                "Nobody published how much brick and coating the kilns had. Its resistance was fitted to the shell of `kiln-elizabeth`, ten metres at a time. If `fitted_to_its_own_shell` is true, the small error is no test. `kiln-mugher` is the test: it was computed with the other kiln's lining.",
            ),
            (
                "heat_kj_per_kg_clinker, fuel_heat_unexplained_percent",
                "Heat that comes in with fuel, air, meal and dust, and goes out with gas and clinker and through the shell. The two sides are equal. For that, the share of the fuel's heat in `fuel_heat_unexplained_percent` had to be left out: the plant's printed figures give it nowhere to go.",
            ),
            (
                "residence_minutes, turns_a_minute",
                "How long the material stays in the kiln, by the published formula 1.77 √A · L / (S · D · N) with the angle of repose and the slope in degrees.",
            ),
        ],
    ),
    (
        &["FMT-RECON-MARGIN-IN-1"],
        &[
            (
                "--loads, --billing, --costs",
                "`--loads`: what happened to the loads, as for `fconc load tickets`, or a saved answer of `fconc gym loads --events yes`. `--billing`: what was agreed, charged and given back, as for `fconc recon run`; its fields are `clock[]`, `contracts[]`, `invoices[]` and `credits[]`. `--costs`: what the concrete costs you; its fields are `materials[]`, `truck`, `each_batch[]` and `each_yd3[]`.",
            ),
            (
                "--revenue",
                "`billed`: the invoice lines that name a batch's tickets, less the credits. `agreed`: the least that the contract gives for its tickets, whatever was billed. With `agreed` a file may have `[]` for invoices and credits, so it can tell what the same loads would have brought under other prices.",
            ),
            (
                "numbers",
                "In the file with the costs every number is a text in quotes, from 0 to less than a billion with up to four decimals (`\"0.95\"`). A bare JSON number is refused (175). Every field has to be there; an unknown one is an error (exit 8).",
            ),
            (
                "schema, world",
                "`fconc.recon.costs.v1` for the costs, and `Sim` in all three files. Real records are refused (320).",
            ),
            (
                "materials[]",
                "`usd` for one unit (`per`: `short_ton`, `tonne`, `lb` or `kg`) of what the batch record weighed. Either `name`, as the batch record writes it, or the `lot_id` of one lot, and null for the other; a lot's own price comes first. An admixture that was added on the way has only a lot. If the list is `[]` weights do not count: give the materials' cost in `each_yd3`. Otherwise everything that was weighed needs a price, water too, or its batch stays open.",
            ),
            (
                "truck",
                "`usd_per_hour`: a truck with its driver, fuel and wear. `plant_min`: the minutes at the plant that each batch takes besides, such as waiting for the next load and washing out.",
            ),
            (
                "each_batch[]",
                "What every batch costs besides, whatever its size: `cost` is a name of your own, `usd` the amount.",
            ),
            (
                "each_yd3[]",
                "What every cubic yard costs besides, by the size that the ticket states: `cost`, `usd`, and the `mix_code` that has this cost, or null for all mixes. A batch that never got a ticket has no size, so it stays open when this list is not `[]`.",
            ),
        ],
    ),
    (
        &["FMT-RECON-MARGIN-OUT-1"],
        &[
            (
                "left_usd",
                "`charged_usd` less `credited_usd`, `materials_usd`, `truck_usd` and `other_usd`: what the batch, order or customer left to pay for the plant, the office and the owners. A minus sign means that it cost more than it brought. `other_usd` is the costs from `each_batch` and `each_yd3`.",
            ),
            (
                "left_usd_per_truck_hour, left_usd_per_yd3",
                "What is left for each hour of a truck and each cubic yard delivered. On a day when trucks are short an hour is what you run out of, so the first tells which order made the most of it; on a slack day `left_usd` itself counts. Null where there is no hour or no yard.",
            ),
            (
                "batches[]",
                "One row for each load that was batched, with everything that became of it: its parts if it was divided, and every ticket if it went on to a second site. `order_ids`: the orders that its tickets name, or the order that it was batched for if it never got one.",
            ),
            (
                "truck_min, site_min",
                "`truck_min`: from the batching until the truck is back, plus `plant_min`. Nobody records the way back, so it is taken to last as long as the longest way out, but not past the time when the truck was loaded again. If a second truck took a part, its time counts too. `site_min`: the minutes of it from arrival to the end of unloading or to the refusal.",
            ),
            (
                "batches[].not_known",
                "Why the batch is open: no end of the trip on record, a truck that was loaded again before it was done, a material without a price, no ticket with a size. With `agreed` also a ticket without a contract or a mix without a price. An open batch shows what is known, has null for `left_usd` and is in no sum.",
            ),
            (
                "orders[], customers[]",
                "The sums of the batches, the least for an hour of a truck first. `batches` counts all and `open` those that the sums leave out. A batch whose tickets name two orders is in neither list. `customer_id` is null for orders whose records name no customer, or two.",
            ),
            (
                "open_order_charges",
                "With `agreed`: charges for a small order that nobody can work out, because one of its loads is open or came under another contract. A charge for a whole order that is known is in the order's sums and in no batch.",
            ),
            (
                "summary",
                "All batches together. `nothing_delivered`: batches of which no site took anything, and what they left, mostly a loss. `between_orders`: batches that went to two orders, or to none; the orders' `left_usd` and this one add up to the summary's. `not_counted`: invoice lines and credits for open batches or for tickets that no load has, so that all invoices are accounted for; null with `agreed`.",
            ),
            (
                "rounding",
                "Materials, truck and other costs are rounded to the cent for each batch, a half upwards, and the sums add these cents. Minutes are shown to the tenth, and the cents come from the exact time.",
            ),
            (
                "scope, input_digest, billing_digest, costs_digest, revenue",
                "`scope` is always `Sim`. The digests are fingerprints of the exact bytes of the three files, `revenue` the option that was used.",
            ),
            ("limitation", "What is assumed, and what the answer does not show."),
        ],
    ),
    (
        &["FMT-KILN-CARBON-IN-1"],
        &[
            (
                "numbers",
                "All in quotes. Tons and amounts have at most 2 decimals, percentages at most 3, `mmbtu_per_unit` at most 6. A number without quotes is refused (175), and an unknown field is an error (exit 2). Tons in the file are short tons of 2,000 pounds, as in the rule, but for `measured_co2_t`, which is in metric tons.",
            ),
            (
                "schema, year",
                "`schema` is `fconc.kiln.carbon.v1`. `year` is the year of the records, from 2023 to 2026; the numbers of the rule are those of its edition of July 2025.",
            ),
            (
                "cement_short_tons",
                "The cement that the plant made in the year. It may be left out; then nothing is told for a ton of cement.",
            ),
            (
                "kilns",
                "1 to 10 kilns. `name` is yours to choose. `clinker` has a row for each `month` from `01` to `12` with its `short_tons`, and `cao_pct` and `mgo_pct`, the lime and magnesia in it; a month without clinker has `short_tons` 0. `uncalcined_cao_pct` and `uncalcined_mgo_pct` are the parts of these that gave off no CO2 in the kiln, because the raw materials brought them in without it or because they are still carbonate. `dust_not_returned` has the same for each `quarter` from `1` to `4`: kiln dust that left the plant or was buried. Dust that goes back into the kiln does not count. If all of it goes back, give `[]`. `raw_materials` has the `dry_short_tons` of the year for each, by a `name` of yours, and its `organic_carbon_pct`. `rated_mmbtu_per_hour` is the heat that the kiln can burn in an hour by its rating; with it the answer says which fuels need a measurement. `measured_co2_t` is the CO2 that instruments in the stack measured in the year, from stone and fuels together and with the biogenic part.",
            ),
            (
                "fuels",
                "In each kiln, and it may be left out; then only the CO2 of the stone is told. `fuel` is a name of the rule's table C-1, such as `Bituminous`, `Petroleum Coke`, `Natural gas` or `Tires`; a wrong one is answered with all 59. `unit` is the table's: `short tons`, `gallons` or `scf`, cubic feet at 68 °F; or `mmbtu` if a bill tells the heat. `amount` is that of the year. `mmbtu_per_unit` is the fuel's measured heat, the higher heating value, and `carbon_pct` the measured carbon of a fuel in short tons, both for the fuel as it was weighed. Without them the rule's own numbers are taken. `biogenic_pct` is the part of the fuel's CO2 that comes from plants; without it the rule's, 24 for tires, 60 for municipal waste, 100 for biomass, 0 for all others.",
            ),
        ],
    ),
    (
        &["FMT-KILN-CARBON-OUT-1"],
        &[
            (
                "plant",
                "The year of all kilns together, in metric tons. `co2_t` is what counts: for each kiln the CO2 that was worked out, or the measured CO2 where the file gives it (`measured_kilns` says for how many), less the biogenic part. `stone_co2_t` is the worked-out CO2 of the raw materials, `fuel_co2_t` that of the fuels without `biogenic_co2_t`. `ch4_t` and `n2o_t` are methane and nitrous oxide as such, not turned into CO2. `stone_pct` is the stone's part of `co2_t`. `one_point_less_clinker_t` is the CO2 that the same cement would have saved with one percentage point less clinker in it, if another material without CO2 of its own took its place. What the file does not tell is null. If a kiln is measured and its fuels are not told, nobody can take the biogenic part off, and `co2_t` still holds it.",
            ),
            (
                "among_plants",
                "`yours` beside the plants that measured their stacks in `year`, as EPA published them, in tons of CO2 a ton without the biogenic part: a quarter of the plants lay under `lowest_quarter_under`, half under `middle`, a quarter over `highest_quarter_over`.",
            ),
            (
                "kilns",
                "Each kiln. `clinker_factor` is the CO2 of its stone in a ton of clinker, in the mean of the year, `dust_factors` the same for the dust of each quarter, null if there was none. `organic_co2_t` comes from organic carbon in the raw materials. `worked_out_co2_t` is stone and fuels with the biogenic part, so that it can stand beside `measured_co2_t`; `measured_less_worked_out_t` and `_pct` say how far apart they are. If that is much, look for a wrong weight, analysis or instrument; the program does not say which one is right. `heat_mmbtu_per_short_ton` is the heat for a short ton of clinker.",
            ),
            (
                "fuels",
                "In each kiln. `way` says how the fuel's CO2 was found: `measured carbon`, `measured heat`, `heat of a bill` or `the rule's heat`. `heat_pct` is its part of the kiln's heat. `still_wanted` is what the rule wants measured for a kiln without instruments in the stack: `its measured carbon`, `its measured heat` or `nothing`. A kiln rated for more than 250 million Btu an hour needs it for each fossil fuel that gives a tenth or more of the heat. Null if `rated_mmbtu_per_hour` is not given.",
            ),
            (
                "assumed",
                "What the file leaves out and the rule lets a plant assume: that all lime and magnesia came from carbonate, and 0.2% organic carbon in raw materials. `one_point_co2_t` is what `worked_out_co2_t` would change by if the true number were one percentage point higher. The largest one is the analysis most worth paying for.",
            ),
            (
                "report",
                "The numbers that 40 CFR 98.86 asks for and that the file can give, in the rule's units, each with its paragraph: those of (b), or of (a) if every kiln has instruments in its stack. The rule asks for more than stands here, such as methods and missing data. Means are those of months or quarters, whatever their tons, as the rule wants them.",
            ),
        ],
    ),
    (
        &["FMT-REG-JURISDICTION-IN-1"],
        &[
            (
                "schema, places",
                "`schema` is `fconc.reg.jurisdiction.v1`. `places` has 1 to 200 workplaces. Take a site apart where the work changes: a cement plant with a concrete plant on its land is two places.",
            ),
            ("name", "Yours to choose, and no name twice."),
            (
                "activity",
                "`quarry`, `stone_mill` (crushing, grinding or drying what was mined), `cement_plant` (raw mill, kiln, finish mill, silos, packing), `concrete_plant`, `cement_terminal` or `other`. If it is left out, nothing can be said.",
            ),
            (
                "on_mine_property",
                "true or false, or null if nobody knows. It decides for a cement terminal and for work before a concrete plant's stockpile.",
            ),
            (
                "work",
                "Only for a `concrete_plant`: `before_stockpile` for what happens before sand and stone have arrived at the plant's stockpile, `after_stockpile` for what comes after. Left out, the answer is for the plant as a whole.",
            ),
            (
                "agency_named",
                "`MSHA` or `OSHA` if somebody holds the place to be under it. `agrees` then says whether the agreement has it so. Without the facts that decide, a named agency is refused (151).",
            ),
            (
                "owner, operator, controller, company, naics, sic",
                "Refused (150). The agreement goes by the work and the place, and a cement company's concrete plant is under OSHA like any other.",
            ),
        ],
    ),
    (
        &["FMT-REG-JURISDICTION-OUT-1"],
        &[
            (
                "msha, osha, open",
                "How many places are under each agency, and how many the facts and the agreement leave open.",
            ),
            (
                "places",
                "Each place with the facts as they were read. `agency` is MSHA, OSHA or Indeterminate. `reason` is missing_facts if a fact is not told, which `needs` then names, or classification if the agreement does not say; then `basis` has the paragraph on who settles it. `basis` is the clause and its words. `line` is there for a concrete plant as a whole that lies on mine property or may do so: OSHA begins only where these words say, and what comes before is still MSHA's. `agrees` compares `agency_named` with the answer and is null where nobody named an agency or the agreement does not say.",
            ),
            (
                "valid, record, silica",
                "With --valid and --record: for each agency that has a place in the file, the federal limits on silica dust on the day `valid`, by what was known on the day `record`. Each row is one of the `rules` of `reg binding`. All three are null without the two days.",
            ),
            ("agreement", "The agreement's date, OSHA's page of it, and the digest of the page as it was read."),
        ],
    ),
    (
        &["FMT-REG-STATUS-OUT-1"],
        &[
            ("checked", "The last day on which the documents were looked through. --record goes no further."),
            (
                "supposed",
                "Null, or with --if-final the proposal that is taken for final from the day `from`. `ends` are the conditions that it would end; the answer is worked out without them. `rewords` are those that it would word anew. What the new words would ask is not worked out, so the answer stays as it is there.",
            ),
            (
                "told_from",
                "The first day about which the table tells of this instrument. Before it `stage` is null and every duty is open.",
            ),
            (
                "status",
                "`stage` is the one that began last on or before `valid`, by what was known on `record`, and `since` the day on which it began: Planned, Proposed, Final (published, its day not come), Effective, Withdrawn, Superseded, Repealed, Vacated or Voluntary. `recorded` is the day from which that could be known. A stage alone does not say what binds; `binding` does.",
            ),
            (
                "modifiers",
                "What moved a day or an edition and left the stage as it is: PendingAction (with its own `stage`, Planned or Proposed), ComplianceDateDeferred, JudicialStay, EnforcementPause, ReportingDeadlineMoved, Phase or Edition. It counts from the day `from` to the day before `until`. If `source` is null, no document could be stored.",
            ),
            (
                "binding",
                "How a duty binds on `valid`, by what was known on `record`. `binds` is Yes, No or Indeterminate with its `reason`: missing_facts, or edition if it hangs on which edition a contract names. No path that holds gives No. `needs` says what would have to be known.",
            ),
            (
                "paths",
                "The ways in which the duty can hold. One is enough, and a path holds if all its `conditions` do. `kind` is Primary, AlternateVerification or IncorporatedPermitTerm, and `route` what the path runs through where there are several. A condition's `source` is the last document about it that was out.",
            ),
            (
                "enforcement, paused_by",
                "Paused if the agency had said that it is not enforcing the rule, with its words. That changes nothing about `binds`.",
            ),
            (
                "watch",
                "Actions that were announced or proposed and not finished on `record`. They bind nobody and change nothing in `binds`. `would_end` and `would_reword` are the conditions of this duty that they aim at; --if-final shows what the first would do.",
            ),
            (
                "next",
                "The next day after `valid` on which `binds` is another, by what was known on `record`; null if none was known.",
            ),
            (
                "source, quote, document",
                "The document that says so and its words. `sha256` is the digest of the text as it was read.",
            ),
        ],
    ),
    (
        &["FMT-TWIN-COST-OUT-1"],
        &[
            (
                "cement, concrete",
                "The two industries in the year `year`: cement plants (NAICS 327310) and ready-mix producers (327320). `places` are plants, `sales_usd` what they sold at the gate, without delivery. `made_t` are the metric tons of cement that USGS counts as made in the country, `kwh_per_t` the power that USGS says they took, and `price_usd_per_t` USGS's average before delivery. `yards` are cubic yards that Census counted, and `price_usd_per_yard` their average at the gate.",
            ),
            (
                "usd_per_hour, cents_per_kwh, yards_per_hour",
                "Wages of production workers for an hour of work, without benefits; what was paid for a kWh; cubic yards of concrete for an hour of a production worker. By Census's definition who delivers is no production worker, but the hours of the ready-mix producers are so many that most must have counted their drivers.",
            ),
            (
                "costs",
                "`share` is percent of sales, `share_2017` the same five years earlier. `usd_per_t` has two numbers: dollars over the tons that USGS counts, and the share of USGS's price. `materials` are materials, parts and packaging with the freight to the plant, without fuels and power. `work_let_out` is work on the plant's own materials that others did. `goods_sold_on` were bought and sold as they were. `pay` is before taxes, of everybody at the plants. `repairs_in_other_expenses` is a part of `other_expenses` and not one more cost. `left` is what the listed costs leave of the sales; it is not profit.",
            ),
            (
                "not_made",
                "What a metric ton of cement saves if it is not made (its materials, fuels and electricity), and what it loses: the price less that. `asked` has the dollars for the tons of --tons-not-made, or null.",
            ),
            (
                "concrete.materials",
                "What was named of the materials that ready-mix producers bought, in percent. Almost half of the dollars were not named to Census; they are taken to be like the others only in `checks`.",
            ),
            (
                "states",
                "One row for each industry in a state, with shares of sales in percent. Null is withheld by Census because it would show one company's number. It is not zero.",
            ),
            (
                "estimated",
                "Census's code, 0 to 9, for how much of the sales it did not get from the companies and filled in from earlier years or the mean of the industry; more for a higher code. Census's glossary does not say which percentages a code stands for. Null where the number itself is withheld.",
            ),
            (
                "checks",
                "`rules` were written down before the results. `ways_apart`: by how many percent USGS's price is above sales over tons made; beyond 15 no dollars a ton are told. `kwh_apart`: Census's kWh against USGS's; beyond 10 only the price of a kWh is used. `cement_kg_per_yard`: cement that went to ready-mix producers by USGS over the yards that Census counted; outside 180 to 240 nothing is told a yard. `cement_bought` was looked at after the rules: the dollars that ready-mix producers paid for cement, if the unnamed materials are like the named ones, beside USGS's tons at USGS's price. The first has the freight to the producer in it and the second has not, so they should be a little apart.",
            ),
        ],
    ),
];
