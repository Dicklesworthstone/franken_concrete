//! A scenario's carbon by state and its CO₂ by origin (plan P3C §24.4): a well-mixed gas, and what cannot be reported.

use fconc_core::blake3::ContentHash;
use fconc_core::units::Rational;
use fconc_core::units::balance::Element;
use fconc_core::units::measure::{Co2Denominator, Co2Origin, ProcessCarbon};
use fconc_ledger::conservation::carbon::{Accounts, CarbonReport, CarbonState, FlowDir, report};
use fconc_ledger::conservation::{
    BoundaryFlow, Chemistry, Direction, Reaction, ReactionExtent, Species, Stock, StockKey, Transfer, Transition,
};

const LIMESTONE: Co2Origin = Co2Origin::Process { source: ProcessCarbon::RawCarbonate };

fn n(value: i128) -> Rational {
    Rational::integer(value)
}

fn key(place: &str, species: &str) -> StockKey {
    StockKey { compartment: place.to_owned(), species: species.to_owned() }
}

fn stock(place: &str, species: &str, moles: i128) -> Stock {
    Stock { key: key(place, species), moles: n(moles) }
}

/// Limestone, coal, CO₂, and the kiln dust that binds CO₂ again.
fn chemistry() -> Chemistry {
    let species = [
        ("CaCO3", vec![(Element::Ca, 1), (Element::C, 1), (Element::O, 3)]),
        ("CaO", vec![(Element::Ca, 1), (Element::O, 1)]),
        ("C", vec![(Element::C, 1)]),
        ("O2", vec![(Element::O, 2)]),
        ("CO2", vec![(Element::C, 1), (Element::O, 2)]),
    ];
    let reactions = [
        ("calcination", vec![("CaCO3", -1), ("CaO", 1), ("CO2", 1)]),
        ("burning", vec![("C", -1), ("O2", -1), ("CO2", 1)]),
        ("carbonation", vec![("CaO", -1), ("CO2", -1), ("CaCO3", 1)]),
    ];
    Chemistry::new(
        species
            .into_iter()
            .map(|(id, atoms)| Species { id: id.to_owned(), atoms: atoms.into_iter().collect() })
            .collect(),
        reactions
            .into_iter()
            .map(|(id, row)| Reaction {
                id: id.to_owned(),
                stoichiometry: row.into_iter().map(|(name, times)| (name.to_owned(), times)).collect(),
                enthalpy_claim: ContentHash([9; 32]),
            })
            .collect(),
    )
    .unwrap()
}

fn event(number: u8, closing: Vec<Stock>) -> Transition {
    Transition {
        cause: ContentHash([number; 32]),
        flows: Vec::new(),
        transfers: Vec::new(),
        reactions: Vec::new(),
        closing,
        energy: Vec::new(),
        deliveries: Vec::new(),
        journals: Vec::new(),
    }
}

fn react(reaction: &str, moles: i128) -> ReactionExtent {
    ReactionExtent { reaction: reaction.to_owned(), compartment: "kiln".to_owned(), moles: n(moles) }
}

fn transfer(from: &str, to: &str, moles: i128) -> Transfer {
    Transfer { species: "CO2".to_owned(), from: from.to_owned(), to: to.to_owned(), moles: n(moles) }
}

fn flow(place: &str, direction: Direction, moles: i128) -> BoundaryFlow {
    BoundaryFlow {
        key: key(place, "CO2"),
        boundary: "air".to_owned(),
        direction,
        moles: n(moles),
        evidence: ContentHash([8; 32]),
    }
}

fn accounts() -> Accounts {
    Accounts {
        period: "test".to_owned(),
        denominator: Co2Denominator::FacilityYear,
        origins: [("calcination", LIMESTONE), ("burning", Co2Origin::FossilFuel)]
            .into_iter()
            .map(|(reaction, origin)| (reaction.to_owned(), origin))
            .collect(),
        states: [
            (key("kiln", "CaCO3"), CarbonState::Feed),
            (key("kiln", "C"), CarbonState::Feed),
            (key("kiln", "CO2"), CarbonState::Gas),
            (key("cooler", "CO2"), CarbonState::Gas),
            (key("plant", "CO2"), CarbonState::Captured),
            (key("soda", "CO2"), CarbonState::Product { stream: "soda".to_owned() }),
        ]
        .into_iter()
        .collect(),
    }
}

/// 300 mol of limestone and 100 mol of coal become 400 mol of CO₂.
fn burnt() -> (Vec<Stock>, Transition) {
    let opening = vec![stock("kiln", "CaCO3", 300), stock("kiln", "C", 100), stock("kiln", "O2", 100)];
    let mut first = event(
        1,
        vec![
            stock("kiln", "CaCO3", 0),
            stock("kiln", "CaO", 300),
            stock("kiln", "C", 0),
            stock("kiln", "O2", 0),
            stock("kiln", "CO2", 400),
        ],
    );
    first.reactions = vec![react("calcination", 300), react("burning", 100)];
    (opening, first)
}

fn run(opening: &[Stock], events: &[Transition], accounts: &Accounts) -> Result<CarbonReport, u16> {
    report(&chemistry(), opening, events, accounts, ContentHash([7; 32])).map_err(|error| error.code.number())
}

/// `(direction, origin, moles)` of every flow, from its mass.
fn moles(report: &CarbonReport) -> Vec<(FlowDir, Co2Origin, Rational)> {
    let weight = Rational::new(440_095, 10_000_000).unwrap();
    report.flows.iter().map(|row| (row.dir, row.origin.clone(), row.mass.checked_div(weight).unwrap())).collect()
}

fn carbon(report: &CarbonReport) -> Vec<(String, Rational)> {
    let weight = Rational::new(120_107, 10_000_000).unwrap();
    report.states.iter().map(|row| (row.state.name(), row.mass.checked_div(weight).unwrap())).collect()
}

#[test]
fn what_leaves_a_gas_has_the_origins_of_the_gas() {
    let (opening, first) = burnt();
    // To the cooler and on to the capture plant, some of it into soda; the rest goes up the stack.
    let mut second = event(
        2,
        vec![stock("kiln", "CO2", 0), stock("cooler", "CO2", 0), stock("plant", "CO2", 120), stock("soda", "CO2", 40)],
    );
    second.transfers =
        vec![transfer("kiln", "cooler", 400), transfer("cooler", "plant", 160), transfer("plant", "soda", 40)];
    second.flows = vec![flow("cooler", Direction::Output, 240)];
    let got = run(&opening, &[first, second], &accounts()).unwrap();
    // Three parts of limestone to one of coal, everywhere. From kiln to cooler is no flow: the CO₂ stays in the gas.
    let want = [
        (FlowDir::Captured, LIMESTONE, n(120)),
        (FlowDir::Captured, Co2Origin::FossilFuel, n(40)),
        (FlowDir::Utilized, LIMESTONE, n(30)),
        (FlowDir::Utilized, Co2Origin::FossilFuel, n(10)),
        (FlowDir::Emitted, LIMESTONE, n(180)),
        (FlowDir::Emitted, Co2Origin::FossilFuel, n(60)),
    ];
    assert_eq!(moles(&got), want);
    let want = [("gas", 240), ("captured", 120), ("product:soda", 40)].map(|(name, moles)| (name.to_owned(), n(moles)));
    assert_eq!(carbon(&got), want);
}

#[test]
fn dust_that_binds_gas_takes_every_origin_alike() {
    let (opening, first) = burnt();
    let mut second = event(2, vec![stock("kiln", "CaCO3", 40), stock("kiln", "CaO", 260), stock("kiln", "CO2", 360)]);
    second.reactions = vec![react("carbonation", 40)];
    let mut third = event(3, vec![stock("kiln", "CO2", 0)]);
    third.flows = vec![flow("kiln", Direction::Output, 360)];
    let got = run(&opening, &[first, second, third], &accounts()).unwrap();
    let want = [(FlowDir::Emitted, LIMESTONE, n(270)), (FlowDir::Emitted, Co2Origin::FossilFuel, n(90))];
    assert_eq!(moles(&got), want);
    assert_eq!(carbon(&got), [("feed".to_owned(), n(40)), ("gas".to_owned(), n(360))]);
}

#[test]
fn what_cannot_be_traced_is_refused() {
    let (opening, first) = burnt();
    let mut unnamed = accounts();
    unnamed.origins.remove("burning");
    assert_eq!(run(&opening, std::slice::from_ref(&first), &unnamed), Err(161));
    let mut nowhere = accounts();
    nowhere.states.remove(&key("kiln", "CO2"));
    assert_eq!(run(&opening, std::slice::from_ref(&first), &nowhere), Err(226));
    // CO₂ that comes in from outside has no origin.
    let mut bought = event(2, vec![stock("kiln", "CO2", 410)]);
    bought.flows = vec![flow("kiln", Direction::Input, 10)];
    assert_eq!(run(&opening, &[first.clone(), bought], &accounts()), Err(161));
    // The ledger's own refusals stay: this closing lost 1 mol.
    let mut open = first;
    open.closing[4] = stock("kiln", "CO2", 399);
    assert_eq!(run(&opening, &[open], &accounts()), Err(226));
}
