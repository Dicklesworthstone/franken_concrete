//! Strict supplied return-lot declarations and identified transition requests.
use super::{CliError, Json, s};
use fconc_core::conduct::{AnchorEvent, ClockAnchor, DischargeTerm, LoadReading, TermSource};
use fconc_core::econ::{ExactMoney, MonetaryBasis};
use fconc_core::ids::{IdMint, RuleEdition, RuleEditionId, Source, SourceId};
use fconc_core::money::{Currency, PriceBasis, PriceYear};
use fconc_core::refusal::RefusalCode;
use fconc_core::returns::{
    Addition, Amount, Authority, Charge, Event, Forecast, OpeningLot, Operation, Purpose, ReturnReason,
    SourceAuthority, SplitChild, WashWater,
};
use fconc_core::time::{ConcreteTime as Time, Interval, Span};
use std::collections::BTreeMap;

pub(super) struct Scenario {
    pub(super) as_of: Time,
    pub(super) basis: MonetaryBasis,
    pub(super) opening: Vec<OpeningLot>,
    pub(super) events: Vec<Event>,
    pub(super) terms: BTreeMap<RuleEditionId, (String, String)>,
}

fn text(object: &Json, key: &str) -> Result<String, CliError> {
    let value = s::text(s::required(object, key)?, key)?;
    if value.trim().is_empty() || value.len() > 1024 {
        return Err(CliError::usage(format!("{key} must contain 1 through 1024 UTF-8 bytes and be nonblank")));
    }
    Ok(value.to_owned())
}

fn integer(object: &Json, key: &str) -> Result<i128, CliError> {
    s::integer(s::required(object, key)?, key)
}

fn instant(object: &Json, key: &str) -> Result<Time, CliError> {
    i64::try_from(integer(object, key)?)
        .map(Time)
        .map_err(|_| CliError::domain(RefusalCode::TimeOverflow, format!("{key} exceeds i64 microseconds")))
}

fn duration(object: &Json, key: &str) -> Result<Span, CliError> {
    instant(object, key).map(|value| Span(value.0))
}

fn count(object: &Json, key: &str) -> Result<u32, CliError> {
    u32::try_from(integer(object, key)?).map_err(|_| CliError::usage(format!("{key} must fit a nonnegative u32")))
}

fn optional_count(object: &Json, key: &str) -> Result<Option<u32>, CliError> {
    match s::required(object, key)? {
        Json::Null => Ok(None),
        _ => count(object, key).map(Some),
    }
}

fn amount(object: &Json) -> Result<Amount, CliError> {
    Ok(Amount { mass_ug: integer(object, "mass_ug")?, physical_water_ug: integer(object, "physical_water_ug")? })
}

fn reading(object: &Json) -> Result<LoadReading, CliError> {
    s::object(object, "cumulative material reading", &["at_us", "revolutions"])?;
    Ok(LoadReading { at: instant(object, "at_us")?, revolutions: optional_count(object, "revolutions")? })
}

fn interval(object: &Json) -> Result<Interval<Time>, CliError> {
    Interval::new(instant(object, "valid_from_us")?, instant(object, "valid_until_us")?)
        .map_err(|error| CliError::domain(error.refusal(), error.to_string()))
}

fn basis(object: &Json) -> Result<MonetaryBasis, CliError> {
    s::object(object, "money basis", &["currency", "nominal_year", "basis"])?;
    let currency = match text(object, "currency")?.as_str() {
        "USD" => Currency::Usd,
        "CAD" => Currency::Cad,
        "MXN" => Currency::Mxn,
        "EUR" => Currency::Eur,
        "JPY" => Currency::Jpy,
        _ => return Err(CliError::usage("currency must be USD, CAD, MXN, EUR or JPY")),
    };
    let Json::Int(year) = s::required(object, "nominal_year")? else {
        return Err(CliError::usage("nominal_year must be an integer year from 1 through 9999"));
    };
    if !(1..=9999).contains(year) {
        return Err(CliError::usage("nominal_year must be an integer year from 1 through 9999"));
    }
    let price = match text(object, "basis")?.as_str() {
        "mill_net" => PriceBasis::MillNet,
        "fob_plant" => PriceBasis::FobPlant,
        "fob_port" => PriceBasis::FobPort,
        "delivered" => PriceBasis::Delivered,
        "net_of_freight" => PriceBasis::NetOfFreight,
        "landed" => PriceBasis::Landed,
        _ => return Err(CliError::usage("unknown monetary delivery basis")),
    };
    Ok(MonetaryBasis::new(currency, PriceYear::Nominal { year: *year as u16 }, price))
}

fn source_authority(value: &Json) -> Result<Option<SourceAuthority>, CliError> {
    if value == &Json::Null {
        return Ok(None);
    }
    s::object(value, "source reuse authority", &["id", "source_load", "valid_from_us", "valid_until_us", "evidence"])?;
    Ok(Some(SourceAuthority {
        id: text(value, "id")?,
        source_load: text(value, "source_load")?,
        valid: interval(value)?,
        evidence: text(value, "evidence")?,
    }))
}

fn opening(value: &Json, money: &MonetaryBasis) -> Result<OpeningLot, CliError> {
    s::object(
        value,
        "opening returned lot",
        &[
            "id",
            "source_load",
            "source_ticket",
            "job",
            "truck",
            "source_mass_ug",
            "mass_ug",
            "physical_water_ug",
            "density_kg_m3",
            "density_evidence",
            "first_contact_us",
            "reading",
            "fresh_until_us",
            "max_revolutions",
            "freshness_evidence",
            "reason",
            "source_evidence",
            "scm_lots",
            "additions",
            "reuse_authority",
            "carrying_cost_quanta",
        ],
    )?;
    let reason = match text(value, "reason")?.as_str() {
        "Leftover" => ReturnReason::Leftover,
        "SiteRejected" => ReturnReason::SiteRejected,
        "PastTerm" => ReturnReason::PastTerm,
        "OrderCancelled" => ReturnReason::OrderCancelled,
        "Uncoded" => ReturnReason::Uncoded,
        _ => return Err(CliError::usage("unknown returned-concrete reason")),
    };
    let scm_lots = s::array(s::required(value, "scm_lots")?, "SCM source lots")?
        .iter()
        .map(|value| {
            let label = s::text(value, "SCM source lot")?;
            if label.trim().is_empty() || label.len() > 1024 {
                return Err(CliError::usage("SCM source lot must be nonblank and at most 1024 bytes"));
            }
            Ok(label.to_owned())
        })
        .collect::<Result<_, CliError>>()?;
    let additions = s::array(s::required(value, "additions")?, "included additions")?
        .iter()
        .map(|addition| {
            s::object(addition, "included addition", &["id", "at_us", "mass_ug", "physical_water_ug", "evidence"])?;
            Ok(Addition {
                id: text(addition, "id")?,
                at: instant(addition, "at_us")?,
                amount: amount(addition)?,
                evidence: text(addition, "evidence")?,
            })
        })
        .collect::<Result<_, CliError>>()?;
    Ok(OpeningLot {
        id: text(value, "id")?,
        source_load: text(value, "source_load")?,
        source_ticket: text(value, "source_ticket")?,
        job: text(value, "job")?,
        truck: text(value, "truck")?,
        source_mass_ug: integer(value, "source_mass_ug")?,
        amount: amount(value)?,
        density_kg_m3: s::rational(s::required(value, "density_kg_m3")?, "density_kg_m3")?,
        density_evidence: text(value, "density_evidence")?,
        first_contact: instant(value, "first_contact_us")?,
        reading: reading(s::required(value, "reading")?)?,
        fresh_until: instant(value, "fresh_until_us")?,
        max_revolutions: optional_count(value, "max_revolutions")?,
        freshness_evidence: text(value, "freshness_evidence")?,
        reason,
        source_evidence: text(value, "source_evidence")?,
        scm_lots,
        additions,
        reuse_authority: source_authority(s::required(value, "reuse_authority")?)?,
        carrying_cost: ExactMoney::from_quanta(
            s::rational(s::required(value, "carrying_cost_quanta")?, "carrying_cost_quanta")?,
            money.clone(),
        ),
    })
}

fn purpose(value: &Json) -> Result<Purpose, CliError> {
    match text(value, "purpose")?.as_str() {
        "Reassign" => Ok(Purpose::Reassign),
        "FreshReuse" => Ok(Purpose::FreshReuse),
        "Stabilize" => Ok(Purpose::Stabilize),
        "SecondaryProduct" => Ok(Purpose::SecondaryProduct),
        "Reclaim" => Ok(Purpose::Reclaim),
        "Disposal" => Ok(Purpose::Disposal),
        "WashWater" => Ok(Purpose::WashWater),
        _ => Err(CliError::usage("unknown return destination purpose")),
    }
}

fn authority(value: &Json) -> Result<Option<Authority>, CliError> {
    if value == &Json::Null {
        return Ok(None);
    }
    s::object(
        value,
        "destination authority",
        &["id", "source_load", "purpose", "destination", "valid_from_us", "valid_until_us", "max_mass_ug", "evidence"],
    )?;
    Ok(Some(Authority {
        id: text(value, "id")?,
        source_load: text(value, "source_load")?,
        purpose: purpose(value)?,
        destination: text(value, "destination")?,
        valid: interval(value)?,
        max_mass_ug: integer(value, "max_mass_ug")?,
        evidence: text(value, "evidence")?,
    }))
}

fn anchor(value: &str) -> Result<AnchorEvent, CliError> {
    match value {
        "departed" => Ok(AnchorEvent::Departed),
        "arrived" => Ok(AnchorEvent::Arrived),
        "pour-started" => Ok(AnchorEvent::PourStarted),
        _ => Err(CliError::usage("stated anchor must be departed, arrived or pour-started")),
    }
}

fn stated(value: &Json) -> Result<Option<(AnchorEvent, LoadReading)>, CliError> {
    if value == &Json::Null {
        return Ok(None);
    }
    s::object(value, "stated destination anchor", &["event", "at_us", "revolutions"])?;
    Ok(Some((
        anchor(&text(value, "event")?)?,
        LoadReading { at: instant(value, "at_us")?, revolutions: optional_count(value, "revolutions")? },
    )))
}

struct Parser {
    mint: IdMint,
    editions: BTreeMap<(String, String), RuleEditionId>,
    sources: BTreeMap<String, SourceId>,
}

impl Parser {
    fn term(&mut self, value: &Json) -> Result<Option<DischargeTerm>, CliError> {
        if value == &Json::Null {
            return Ok(None);
        }
        s::object(
            value,
            "destination discharge term",
            &[
                "source",
                "source_ref",
                "edition",
                "anchor",
                "valid_from_us",
                "valid_until_us",
                "limit_min",
                "limit_revs",
            ],
        )?;
        let source_ref = text(value, "source_ref")?;
        let source = match text(value, "source")?.as_str() {
            "purchaser" => TermSource::Purchaser,
            "producer-set" => TermSource::ProducerSet,
            "specification" => {
                let id = match self.sources.get(&source_ref) {
                    Some(id) => *id,
                    None => {
                        let id = self.mint.mint::<Source>()?;
                        self.sources.insert(source_ref.clone(), id);
                        id
                    }
                };
                TermSource::Specification(id)
            }
            _ => return Err(CliError::usage("term.source must be purchaser, producer-set or specification")),
        };
        let key = (source_ref, text(value, "edition")?);
        let edition = match self.editions.get(&key) {
            Some(id) => *id,
            None => {
                let id = self.mint.mint::<RuleEdition>()?;
                self.editions.insert(key, id);
                id
            }
        };
        let label = text(value, "anchor")?;
        let clock =
            if label == "first-contact" { ClockAnchor::FirstContact } else { ClockAnchor::Stated(anchor(&label)?) };
        let small = |key| {
            optional_count(value, key)?
                .map(|v| u16::try_from(v).map_err(|_| CliError::usage(format!("{key} exceeds u16"))))
                .transpose()
        };
        DischargeTerm::new(source, edition, interval(value)?, clock, small("limit_min")?, small("limit_revs")?)
            .map(Some)
            .map_err(|error| CliError::domain(error.code, error.reason))
    }

    fn event(&mut self, value: &Json, money: &MonetaryBasis) -> Result<Event, CliError> {
        let id = text(value, "id")?;
        let at = instant(value, "at_us")?;
        let operation = match text(value, "kind")?.as_str() {
            "advance" => {
                s::object(value, "clock advance", &["id", "at_us", "kind"])?;
                Operation::Advance
            }
            "receive" => {
                s::object(value, "returned-material intake", &["id", "at_us", "kind", "lot"])?;
                Operation::Receive { lot: Box::new(opening(s::required(value, "lot")?, money)?) }
            }
            "observe" => {
                s::object(value, "material turn observation", &["id", "at_us", "kind", "lot", "revolutions"])?;
                Operation::Observe { lot: text(value, "lot")?, revolutions: count(value, "revolutions")? }
            }
            "split" => {
                s::object(value, "return split", &["id", "at_us", "kind", "lot", "children"])?;
                let rows = s::array(s::required(value, "children")?, "split children")?;
                if rows.len() > fconc_core::returns::MAX_SPLIT_CHILDREN {
                    return Err(CliError::usage("split exceeds 64 children"));
                }
                let children = rows
                    .iter()
                    .map(|child| {
                        s::object(child, "split child", &["id", "mass_ug", "physical_water_ug"])?;
                        Ok(SplitChild { id: text(child, "id")?, amount: amount(child)? })
                    })
                    .collect::<Result<_, CliError>>()?;
                Operation::Split { lot: text(value, "lot")?, children }
            }
            "quarantine" => {
                s::object(value, "return quarantine", &["id", "at_us", "kind", "lot", "child", "reason"])?;
                Operation::Quarantine {
                    lot: text(value, "lot")?,
                    child: text(value, "child")?,
                    reason: text(value, "reason")?,
                }
            }
            "reassign" => {
                s::object(
                    value,
                    "return reassignment",
                    &[
                        "id",
                        "at_us",
                        "kind",
                        "lot",
                        "child",
                        "order",
                        "authority",
                        "term",
                        "stated_anchor",
                        "revolutions",
                        "forecast",
                    ],
                )?;
                let forecast = s::required(value, "forecast")?;
                s::object(
                    forecast,
                    "discharge forecast",
                    &["to_discharge_us", "latency_us", "to_discharge_revs", "latency_revs"],
                )?;
                Operation::Reassign {
                    lot: text(value, "lot")?,
                    child: text(value, "child")?,
                    order: text(value, "order")?,
                    authority: authority(s::required(value, "authority")?)?,
                    term: self.term(s::required(value, "term")?)?,
                    stated: stated(s::required(value, "stated_anchor")?)?,
                    revolutions: optional_count(value, "revolutions")?,
                    forecast: Forecast {
                        to_discharge: duration(forecast, "to_discharge_us")?,
                        latency: duration(forecast, "latency_us")?,
                        to_discharge_revs: optional_count(forecast, "to_discharge_revs")?,
                        latency_revs: optional_count(forecast, "latency_revs")?,
                    },
                }
            }
            "deliver" => {
                s::object(
                    value,
                    "reassigned material delivery",
                    &["id", "at_us", "kind", "lot", "child", "revolutions"],
                )?;
                Operation::Deliver {
                    lot: text(value, "lot")?,
                    child: text(value, "child")?,
                    revolutions: optional_count(value, "revolutions")?,
                }
            }
            "transfer" => {
                s::object(
                    value,
                    "returned-material transfer",
                    &[
                        "id",
                        "at_us",
                        "kind",
                        "lot",
                        "child",
                        "purpose",
                        "destination",
                        "authority",
                        "revolutions",
                        "charge",
                        "wash_water",
                    ],
                )?;
                let charge = match s::required(value, "charge")? {
                    Json::Null => None,
                    charge => {
                        s::object(charge, "incurred original-job charge", &["job", "quanta", "evidence"])?;
                        Some(Charge {
                            job: text(charge, "job")?,
                            amount: money.money(integer(charge, "quanta")?),
                            evidence: text(charge, "evidence")?,
                        })
                    }
                };
                let wash_water = match s::required(value, "wash_water")? {
                    Json::Null => None,
                    water => {
                        s::object(
                            water,
                            "separate wash-water stream",
                            &["child", "physical_water_ug", "inflow_evidence", "destination", "authority"],
                        )?;
                        Some(Box::new(WashWater {
                            child: text(water, "child")?,
                            physical_water_ug: integer(water, "physical_water_ug")?,
                            inflow_evidence: text(water, "inflow_evidence")?,
                            destination: text(water, "destination")?,
                            authority: authority(s::required(water, "authority")?)?,
                        }))
                    }
                };
                Operation::Transfer {
                    lot: text(value, "lot")?,
                    child: text(value, "child")?,
                    purpose: purpose(value)?,
                    destination: text(value, "destination")?,
                    authority: authority(s::required(value, "authority")?)?,
                    revolutions: optional_count(value, "revolutions")?,
                    charge,
                    wash_water,
                }
            }
            _ => return Err(CliError::usage("unknown returned-concrete event kind")),
        };
        Ok(Event { id, at, operation })
    }
}

pub(super) fn parse(value: &Json) -> Result<Scenario, CliError> {
    s::object(value, "returned-concrete replay", &["schema", "as_of_us", "money", "opening_lots", "events"])?;
    if text(value, "schema")? != "fconc.load.returns.v1" {
        return Err(CliError::usage("expected fconc.load.returns.v1"));
    }
    let basis = basis(s::required(value, "money")?)?;
    let rows = s::array(s::required(value, "opening_lots")?, "opening return lots")?;
    if rows.len() > fconc_core::returns::MAX_OPENING_LOTS {
        return Err(CliError::usage("return replay exceeds 256 opening lots"));
    }
    let opening = rows.iter().map(|row| opening(row, &basis)).collect::<Result<_, _>>()?;
    // Synthetic identities are interned across this replay. Repeated supplied terms
    // must parse to equal values so an exact retry remains an exact core receipt.
    let mut parser = Parser { mint: IdMint::new(1)?, editions: BTreeMap::new(), sources: BTreeMap::new() };
    let events = s::array(s::required(value, "events")?, "return event receipts")?
        .iter()
        .map(|event| parser.event(event, &basis))
        .collect::<Result<_, _>>()?;
    let terms = parser.editions.into_iter().map(|(labels, id)| (id, labels)).collect();
    Ok(Scenario { as_of: instant(value, "as_of_us")?, basis, opening, events, terms })
}
