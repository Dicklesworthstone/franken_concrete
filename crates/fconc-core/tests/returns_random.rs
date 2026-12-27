//! Random histories of returned concrete against a model of their own (GATE-FRESH-01, GATE-RMX-PERISH-01).
//!
//! The model is a mass, a first contact and a count of turns for each load, and knows nothing of receipts. For each event
//! it says whether the book must take it and, if not, which refusals are right. So no split, reassignment, quarantine or
//! second ticket makes old concrete younger, none loses a gram, and the last microsecond still counts as in time.

use fconc_core::conduct::{AnchorEvent, ClockAnchor, DischargeTerm, LoadReading, TermSource};
use fconc_core::econ::{ExactMoney, MonetaryBasis};
use fconc_core::ids::{IdMint, RuleEdition, RuleEditionId};
use fconc_core::money::{Currency, PriceBasis, PriceYear};
use fconc_core::refusal::RefusalCode;
use fconc_core::returns::{
    Amount, Authority, Book, Charge, Event, Forecast, LotStatus, OpeningLot, Operation, Purpose, ReturnReason,
    SourceAuthority, SplitChild,
};
use fconc_core::time::{ConcreteTime as T, Interval, Span};
use fconc_core::units::Rational;

const STORIES: u64 = 100_000;
const WORKERS: u64 = 4;
const MINUTE: u64 = 60_000_000;
/// When a story begins, long enough after zero for each load to have been batched before.
const START: i64 = 180 * MINUTE as i64;
const PURPOSES: [Purpose; 5] =
    [Purpose::FreshReuse, Purpose::Stabilize, Purpose::SecondaryProduct, Purpose::Reclaim, Purpose::Disposal];

struct Dice(u64);

impl Dice {
    fn below(&mut self, sides: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (x ^ (x >> 31)) % sides
    }

    fn time(&mut self, sides: u64) -> i64 {
        self.below(sides) as i64
    }

    fn count(&mut self, sides: u64) -> u32 {
        self.below(sides) as u32
    }

    fn one_in(&mut self, sides: u64) -> bool {
        self.below(sides) == 0
    }
}

/// What came back on one truck. Times are in microseconds, masses in grams.
struct Load {
    truck: String,
    source: String,
    contact: i64,
    deadline: i64,
    most_turns: Option<u32>,
    grams: u64,
    dollars: u64,
    /// The last reading of the drum: when, and how many turns since the first contact.
    seen: (i64, u32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Returned,
    Held,
    Promised,
    /// Delivered or handed over.
    Gone,
    /// Cut up or renamed: its successors stand for it.
    Used,
}

/// What an order allows, in minutes and turns after one reading.
#[derive(Clone, Copy)]
struct Promise {
    minutes: Option<u16>,
    turns: Option<u16>,
    from: (i64, u32),
}

impl Promise {
    fn end(&self) -> Option<i64> {
        self.minutes.map(|minutes| self.from.0 + i64::from(minutes) * MINUTE as i64)
    }
}

#[derive(Clone)]
struct Piece {
    name: String,
    load: usize,
    grams: u64,
    water: u64,
    state: State,
    promise: Option<Promise>,
}

impl Piece {
    fn live(&self) -> bool {
        matches!(self.state, State::Returned | State::Held | State::Promised)
    }
}

/// How often something happened, so that the test cannot pass on empty stories.
#[derive(Default)]
struct Tally {
    taken: u64,
    refused: u64,
    /// Refused for its age or its turns alone.
    late: u64,
    /// The same load brought in a second time as a younger one.
    younger: u64,
    /// Taken at the very end of a deadline or a term.
    just_in_time: u64,
}

struct Story {
    seed: u64,
    dice: Dice,
    edition: RuleEditionId,
    book: Book,
    now: i64,
    events: u64,
    loads: Vec<Load>,
    pieces: Vec<Piece>,
    charged: u64,
}

fn basis() -> MonetaryBasis {
    MonetaryBasis::new(Currency::Usd, PriceYear::Nominal { year: 2026 }, PriceBasis::Delivered)
}

fn dollars(n: u64) -> i128 {
    i128::from(n) * 1_000_000
}

fn amount(grams: u64, water: u64) -> Amount {
    Amount { mass_ug: i128::from(grams) * 1_000_000, physical_water_ug: i128::from(water) * 1_000_000 }
}

fn always() -> Interval<T> {
    Interval::new(T(0), T(1_000_000_000_000)).unwrap()
}

fn authority(event: u64, source: &str, purpose: Purpose, grams: u64) -> Authority {
    Authority {
        id: format!("paper-{event}"),
        source_load: source.into(),
        purpose,
        destination: "there".into(),
        valid: always(),
        max_mass_ug: amount(grams, 0).mass_ug,
        evidence: "paper".into(),
    }
}

/// What is too old or too often turned at `finish`, for a load and for the order that took it.
fn too_late(
    load: &Load,
    promise: Option<Promise>,
    finish: i64,
    turns: Option<u64>,
    over: RefusalCode,
) -> Vec<RefusalCode> {
    let mut why = Vec::new();
    let mut turned = |most: Option<u64>| match (most, turns) {
        (Some(_), None) => why.push(RefusalCode::DischargeTermUnmet),
        (Some(most), Some(turns)) if turns > most => why.push(over),
        _ => {}
    };
    turned(load.most_turns.map(u64::from));
    turned(promise.and_then(|p| p.turns.map(|most| u64::from(most) + u64::from(p.from.1))));
    if finish > load.deadline || promise.and_then(|p| p.end()).is_some_and(|end| finish > end) {
        why.push(over);
    }
    why
}

impl Story {
    fn new(seed: u64, edition: RuleEditionId) -> Self {
        let mut dice = Dice(seed);
        let (mut loads, mut pieces, mut opening) = (Vec::new(), Vec::new(), Vec::new());
        for n in 0..1 + dice.below(3) {
            let (load, piece, lot) =
                returned(&mut dice, START, format!("p{n}"), format!("truck-{n}"), format!("load-{n}"));
            loads.push(load);
            pieces.push(Piece { load: pieces.len(), ..piece });
            opening.push(lot);
        }
        let book = Book::new(T(START), basis(), opening).unwrap();
        Self { seed, dice, edition, book, now: START, events: 0, loads, pieces, charged: 0 }
    }

    /// One event, told to the book and to the model.
    fn step(&mut self, tally: &mut Tally) {
        self.events += 1;
        let live: Vec<usize> = (0..self.pieces.len()).filter(|&k| self.pieces[k].live()).collect();
        let target = if live.is_empty() || self.dice.one_in(6) {
            self.dice.below(self.pieces.len() as u64) as usize
        } else {
            live[self.dice.below(live.len() as u64) as usize]
        };
        let piece = self.pieces[target].clone();
        let seen = self.loads[piece.load].seen;
        let (deadline, most_turns) = (self.loads[piece.load].deadline, self.loads[piece.load].most_turns);
        let end = if self.dice.one_in(2) { deadline } else { piece.promise.and_then(|p| p.end()).unwrap_or(deadline) };
        let at = match self.dice.below(16) {
            0 => self.now,
            1 => self.now.max(end),
            2 => self.now.max(end + 1),
            3 => self.now - 1,
            _ => self.now + self.dice.time(4 * MINUTE),
        };
        let most = most_turns.unwrap_or(300);
        let turns = match self.dice.below(10) {
            0 => None,
            1 => Some(seen.1.saturating_sub(1)),
            2 => Some(seen.1.max(most)),
            3 => Some(seen.1.max(most + 1)),
            _ => Some(seen.1 + self.dice.count(12)),
        };
        let kind = self.dice.below(12);
        // What the event says of the drum, before anything else is judged.
        let read = match kind {
            1 => Some(turns.unwrap_or(seen.1)),
            5..=10 => turns,
            _ => None,
        };
        let early = at < self.now;
        let mut why = Vec::new();
        if !early {
            self.now = at;
            if kind != 0 && kind != 11 && !piece.live() {
                why.push(RefusalCode::IdReuse);
            } else if let Some(turns) = read {
                if turns < seen.1 || (at == seen.0 && turns != seen.1) {
                    why.push(RefusalCode::DischargeTermUnmet);
                } else {
                    self.loads[piece.load].seen = (at, turns);
                }
            }
        }
        let (operation, more, made) = self.operation(kind, &piece, at, read, seen);
        let source_again =
            matches!(&operation, Operation::Receive { lot } if self.loads.iter().any(|l| l.source == lot.source_load));
        let clean = why.is_empty();
        why.extend(more);
        if early {
            why = vec![RefusalCode::TimeOverflow];
        }
        let event = Event { id: format!("e{}", self.events), at: T(at), operation };
        let seed = self.seed;
        let place = || format!("story {seed}: {event:?}");
        let told = self.book.apply(event.clone()).unwrap();
        assert!(!told.replayed, "{}", place());
        match &told.outcome {
            Ok(_) => assert!(why.is_empty(), "{}: taken in spite of {why:?}", place()),
            Err(refusal) => assert!(why.contains(&refusal.code), "{}: {} and not {why:?}", place(), refusal.detail),
        }
        if told.outcome.is_ok() {
            tally.taken += 1;
            let term_ends = matches!(kind, 8 | 9) && piece.promise.and_then(|p| p.end()) == Some(at);
            tally.just_in_time += u64::from(term_ends || (matches!(kind, 5..=9) && at == deadline));
            self.charged += made.charged;
            if !made.pieces.is_empty() && kind != 11 {
                self.pieces[target].state = State::Used;
            }
            self.pieces.extend(made.pieces);
            self.loads.extend(made.load);
        } else {
            tally.refused += 1;
            tally.younger += u64::from(source_again);
            let age = [RefusalCode::LoadPastSpecAge, RefusalCode::DischargeTermUnmet];
            tally.late += u64::from(!early && clean && why.iter().all(|code| age.contains(code)));
        }
        if self.dice.one_in(8) {
            let again = self.book.apply(event.clone()).unwrap();
            assert!(again.replayed && again.outcome == told.outcome, "{}: told twice", place());
        }
        self.compare(place);
    }

    /// An event of this kind for a piece, why it must be refused, and what it makes if it is taken.
    fn operation(
        &mut self,
        kind: u64,
        piece: &Piece,
        at: i64,
        turns: Option<u32>,
        seen: (i64, u32),
    ) -> (Operation, Vec<RefusalCode>, Made) {
        let lot = piece.name.clone();
        let child = format!("p{}", self.pieces.len());
        let next = |state: State| Piece { name: child.clone(), state, ..piece.clone() };
        let one = |piece: Piece| Made { pieces: vec![piece], ..Made::default() };
        let unauthorized = RefusalCode::ReturnReuseUnauthorized;
        let load = &self.loads[piece.load];
        let paper = |dice: &mut Dice, purpose: Purpose| {
            (!dice.one_in(12)).then(|| authority(self.events, &load.source, purpose, piece.grams))
        };
        let mut why = Vec::new();
        match kind {
            0 => (Operation::Advance, why, Made::default()),
            1 => (Operation::Observe { lot, revolutions: turns.expect("a reading") }, why, Made::default()),
            2 | 3 if piece.grams >= 2 => {
                let grams = 1 + self.dice.below(piece.grams - 1);
                let low = piece.water.saturating_sub(piece.grams - grams);
                let water = low + self.dice.below(piece.water.min(grams) - low + 1);
                let second = Piece {
                    name: format!("p{}", self.pieces.len() + 1),
                    grams: piece.grams - grams,
                    water: piece.water - water,
                    ..piece.clone()
                };
                let first = Piece { grams, water, ..next(piece.state) };
                let mut children: Vec<SplitChild> = [&first, &second]
                    .map(|part| SplitChild { id: part.name.clone(), amount: amount(part.grams, part.water) })
                    .into();
                if self.dice.one_in(10) {
                    children[0].amount.mass_ug += 1;
                    why.push(RefusalCode::ConservationViolation);
                }
                (Operation::Split { lot, children }, why, Made { pieces: vec![first, second], ..Made::default() })
            }
            2..=4 => (
                Operation::Quarantine { lot, child: child.clone(), reason: "doubt".into() },
                why,
                one(next(State::Held)),
            ),
            5..=7 => {
                let limits = (self.dice.one_in(3), self.dice.one_in(3));
                let minutes = (!limits.0).then(|| 5 + self.dice.count(86) as u16);
                let most = (!limits.1 || limits.0).then(|| 50 + self.dice.count(250) as u16);
                let anchored = self.dice.one_in(4);
                let promise = Promise { minutes, turns: most, from: if anchored { seen } else { (load.contact, 0) } };
                let far = self.dice.one_in(2);
                let (latency, way) = if far { (self.dice.time(MINUTE), self.dice.time(15 * MINUTE)) } else { (0, 0) };
                let (latency_revs, way_revs) = if far { (self.dice.count(10), self.dice.count(60)) } else { (0, 0) };
                let told = !self.dice.one_in(12);
                let total =
                    turns.filter(|_| told).map(|now| u64::from(now) + u64::from(latency_revs) + u64::from(way_revs));
                why.extend(too_late(load, Some(promise), at + latency + way, total, RefusalCode::LoadPastSpecAge));
                let authority = paper(&mut self.dice, Purpose::Reassign);
                if piece.state == State::Held || authority.is_none() {
                    why.push(unauthorized);
                }
                let clock =
                    if anchored { ClockAnchor::Stated(AnchorEvent::Departed) } else { ClockAnchor::FirstContact };
                let reading = LoadReading { at: T(seen.0), revolutions: Some(seen.1) };
                let term =
                    DischargeTerm::new(TermSource::Purchaser, self.edition, always(), clock, minutes, most).unwrap();
                let operation = Operation::Reassign {
                    lot,
                    child: child.clone(),
                    order: "there".into(),
                    authority,
                    term: Some(term),
                    stated: anchored.then_some((AnchorEvent::Departed, reading)),
                    revolutions: turns,
                    forecast: Forecast {
                        to_discharge: Span(way),
                        latency: Span(latency),
                        to_discharge_revs: told.then_some(way_revs),
                        latency_revs: Some(latency_revs),
                    },
                };
                (operation, why, one(Piece { promise: Some(promise), ..next(State::Promised) }))
            }
            8 | 9 => {
                if piece.state != State::Promised {
                    why.push(unauthorized);
                }
                why.extend(too_late(load, piece.promise, at, turns.map(u64::from), RefusalCode::DischargeTermUnmet));
                (Operation::Deliver { lot, child: child.clone(), revolutions: turns }, why, one(next(State::Gone)))
            }
            10 => {
                let purpose = PURPOSES[self.dice.below(5) as usize];
                let cleanup = matches!(purpose, Purpose::Reclaim | Purpose::Disposal);
                let authority = paper(&mut self.dice, purpose);
                if authority.is_none() {
                    why.push(if cleanup { RefusalCode::WashoutUnpermitted } else { unauthorized });
                }
                if !cleanup {
                    why.extend(too_late(load, None, at, turns.map(u64::from), RefusalCode::LoadPastSpecAge));
                    if piece.state == State::Held {
                        why.push(unauthorized);
                    }
                }
                let charged = if purpose == Purpose::Disposal { self.dice.below(200) } else { 0 };
                let charge = (purpose == Purpose::Disposal).then(|| Charge {
                    job: format!("job of {}", load.source),
                    amount: basis().money(dollars(charged)),
                    evidence: "invoice".into(),
                });
                let operation = Operation::Transfer {
                    lot,
                    child: child.clone(),
                    purpose,
                    destination: "there".into(),
                    authority,
                    revolutions: turns,
                    charge,
                    wash_water: None,
                };
                (operation, why, Made { charged, ..one(next(State::Gone)) })
            }
            _ => {
                let truck = if self.dice.one_in(3) { load.truck.clone() } else { format!("truck of {child}") };
                let source = if self.dice.one_in(3) { load.source.clone() } else { format!("load of {child}") };
                if self.loads.iter().any(|known| known.source == source) {
                    why.push(RefusalCode::IdReuse);
                }
                if self.pieces.iter().any(|known| known.live() && self.loads[known.load].truck == truck) {
                    why.push(RefusalCode::CapacityDoubleAllocated);
                }
                let (load, piece, lot) = returned(&mut self.dice, at, child.clone(), truck, source);
                let made =
                    Made { pieces: vec![Piece { load: self.loads.len(), ..piece }], load: Some(load), charged: 0 };
                (Operation::Receive { lot: Box::new(lot) }, why, made)
            }
        }
    }

    /// The book holds what the model holds, piece by piece and in sum.
    fn compare(&self, place: impl Fn() -> String) {
        assert_eq!(self.book.clock(), T(self.now), "{}", place());
        assert_eq!(self.book.lots().len(), self.pieces.len(), "{}", place());
        let (mut active, mut terminal) = ((0, 0), (0, 0));
        for piece in &self.pieces {
            let (lot, load) = (&self.book.lots()[&piece.name], &self.loads[piece.load]);
            let state = match lot.status {
                LotStatus::Returned => State::Returned,
                LotStatus::Quarantined => State::Held,
                LotStatus::Reassigned { .. } => State::Promised,
                LotStatus::Consumed { .. } => State::Used,
                LotStatus::Delivered { .. } | LotStatus::Transferred { .. } => State::Gone,
            };
            assert_eq!(state, piece.state, "{}: {}", place(), piece.name);
            assert_eq!(
                self.book.age(&piece.name).unwrap(),
                Span(self.now - load.contact),
                "{}: {}",
                place(),
                piece.name
            );
            assert_eq!((lot.first_contact, lot.fresh_until), (T(load.contact), T(load.deadline)), "{}", place());
            assert_eq!(lot.amount, amount(piece.grams, piece.water), "{}: {}", place(), piece.name);
            let share = Rational::new(dollars(load.dollars) * i128::from(piece.grams), i128::from(load.grams)).unwrap();
            assert_eq!(lot.carrying_cost.quanta(), share, "{}: {}", place(), piece.name);
            if piece.live() {
                let reading = LoadReading { at: T(load.seen.0), revolutions: Some(load.seen.1) };
                assert_eq!(lot.reading, reading, "{}: {}", place(), piece.name);
                active = (active.0 + piece.grams, active.1 + piece.water);
            } else if piece.state == State::Gone {
                terminal = (terminal.0 + piece.grams, terminal.1 + piece.water);
            }
        }
        let balance = self.book.balance().unwrap();
        assert_eq!(balance.active, amount(active.0, active.1), "{}", place());
        assert_eq!(balance.terminal, amount(terminal.0, terminal.1), "{}", place());
        assert_eq!(balance.incurred_cost.quanta(), Rational::integer(dollars(self.charged)), "{}", place());
    }
}

/// What an event leaves behind if it is taken.
#[derive(Default)]
struct Made {
    pieces: Vec<Piece>,
    load: Option<Load>,
    charged: u64,
}

/// A load that comes back at `now`, some time after its first contact.
fn returned(dice: &mut Dice, now: i64, name: String, truck: String, source: String) -> (Load, Piece, OpeningLot) {
    let contact = now - dice.time(40 * MINUTE);
    let read = contact + dice.time((now - contact) as u64 + 1);
    let turns = if read == contact { 0 } else { dice.count(120) };
    let deadline = contact + (20 + dice.time(70)) * MINUTE as i64;
    let most_turns = dice.one_in(2).then(|| 100 + dice.count(201));
    // In steps of 20 kg: weighed to the kilogram, the shares of the costs of about ten loads no longer add up in 128 bits.
    let grams = 20_000 * (25 + dice.below(475));
    let water = grams / 20 + dice.below(grams / 20);
    let dollars_carried = 1 + dice.below(400);
    let known = !dice.one_in(8);
    let load = Load {
        truck: truck.clone(),
        source: source.clone(),
        contact,
        deadline,
        most_turns,
        grams,
        dollars: dollars_carried,
        seen: (read, turns),
    };
    let state = if known { State::Returned } else { State::Held };
    let piece = Piece { name: name.clone(), load: 0, grams, water, state, promise: None };
    let lot = OpeningLot {
        id: name,
        source_ticket: "ticket".into(),
        job: format!("job of {source}"),
        truck,
        source_mass_ug: amount(20_000_000, 0).mass_ug,
        amount: amount(grams, water),
        density_kg_m3: Rational::integer(2400),
        density_evidence: "weighed".into(),
        first_contact: T(contact),
        reading: LoadReading { at: T(read), revolutions: Some(turns) },
        fresh_until: T(deadline),
        max_revolutions: most_turns,
        freshness_evidence: "limits".into(),
        reason: ReturnReason::Leftover,
        source_evidence: "weighed".into(),
        scm_lots: Vec::new(),
        additions: Vec::new(),
        reuse_authority: known.then(|| SourceAuthority {
            id: "reuse".into(),
            source_load: source.clone(),
            valid: always(),
            evidence: "assessed".into(),
        }),
        carrying_cost: ExactMoney::from_quanta(Rational::integer(dollars(dollars_carried)), basis()),
        source_load: source,
    };
    (load, piece, lot)
}

#[test]
fn no_history_makes_returned_concrete_younger_or_loses_any_of_it() {
    let edition = IdMint::new(19).unwrap().mint::<RuleEdition>().unwrap();
    let parts: Vec<Tally> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..WORKERS)
            .map(|worker| {
                scope.spawn(move || {
                    let mut tally = Tally::default();
                    for seed in (worker..STORIES).step_by(WORKERS as usize) {
                        let mut story = Story::new(seed, edition);
                        for _ in 0..3 + story.dice.below(12) {
                            story.step(&mut tally);
                        }
                    }
                    tally
                })
            })
            .collect();
        workers.into_iter().map(|worker| worker.join().unwrap()).collect()
    });
    let sum = |part: fn(&Tally) -> u64| parts.iter().map(part).sum::<u64>();
    // The stories hold enough of each kind to mean something.
    assert!(sum(|t| t.taken) > 300_000, "{} taken", sum(|t| t.taken));
    assert!(sum(|t| t.refused) > 200_000, "{} refused", sum(|t| t.refused));
    assert!(sum(|t| t.late) > 30_000, "{} late", sum(|t| t.late));
    assert!(sum(|t| t.younger) > 5_000, "{} younger", sum(|t| t.younger));
    assert!(sum(|t| t.just_in_time) > 500, "{} just in time", sum(|t| t.just_in_time));
}
