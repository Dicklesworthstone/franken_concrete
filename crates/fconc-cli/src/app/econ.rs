//! Read-only replay of supplied additive economic-loss scenarios; no sealer access.

use super::CliError;
use super::scenario::{array, hash, integer, load, object, rational, required, text};
use fconc_core::econ::{
    CashClass, CashFlow, CashFlowId, DatedCause, DatedDiscount, EconomicEvent, ExactMoney, Exposure, ExposureBook,
    ExposureId, ExposureKey, ExposureState, ExposureTransition, LossComponent, MonetaryBasis, PartyOrProject, Posting,
    PostingKind,
};
use fconc_core::gaterec::json::Json;
use fconc_core::money::{Currency, Money, PriceBasis, PriceYear};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::ConcreteTime;
use fconc_core::units::{Rational, UnitError};
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;
use std::collections::BTreeMap;

const LIMITATION: &str = "Supplied simulation identities, causal acts, valuations, payments and discount factors only. No source admission, sealer access, hidden-truth observation, calibration claim or operational accounting authority. Additive nonnegative losses with full or partial settlement; the remaining unpaid loss must be valued explicitly. Shared caps, alternatives, nesting, allocation, supersession, recoveries and enterprise/equity valuation are outside this replay contract. Exact quanta are authoritative; the supplementary major-unit display is null when its rational denominator exceeds i128.";

pub(super) fn replay(args: &[String]) -> Result<VerbOutput, CliError> {
    let input = load(args)?;
    object(&input.value, "scenario", &["version", "anchor_us", "money", "events"])?;
    if required(&input.value, "version")? != &Json::Int(1) {
        return Err(CliError::usage("economic replay requires scenario version 1"));
    }
    let anchor = instant(required(&input.value, "anchor_us")?, "anchor_us")?;
    let basis = monetary_basis(required(&input.value, "money")?)?;
    let events = array(required(&input.value, "events")?, "events")?;
    if events.is_empty() {
        return Err(CliError::usage("economic replay requires at least one event"));
    }
    let mut book = ExposureBook::new(anchor, basis.clone());
    let mut aliases = BTreeMap::new();
    for (index, source) in events.iter().enumerate() {
        apply(&mut book, &mut aliases, source)
            .map_err(|error| CliError { what: format!("Economic event {}: {}", index + 1, error.what), ..error })?;
    }
    let totals = book.totals();
    let exposures = aliases
        .iter()
        .map(|(alias, id)| {
            let exposure = book.exposure(*id).ok_or_else(|| {
                CliError::domain(RefusalCode::InfeasibleAction, "an accepted alias has no economic exposure")
            })?;
            exposure_json(alias, exposure)
        })
        .collect::<Result<Vec<_>, CliError>>()?;
    let cash = book.cash_flows().map(cash_json).collect::<Result<Vec<_>, _>>()?;
    Ok(VerbOutput::EconReplay(JsonDocument(Json::obj(vec![
        ("scope", Json::str("SimToy")),
        ("input_status", Json::str("SuppliedSimulationInputs")),
        ("input_digest", Json::Str(input.digest.to_hex())),
        ("anchor_us", Json::Str(anchor.micros().to_string())),
        ("last_event_us", Json::Str(book.last_at().micros().to_string())),
        ("money", basis_json(&basis)),
        ("events_applied", Json::Str(events.len().to_string())),
        ("exposure_count", Json::Str(exposures.len().to_string())),
        ("cash_flow_count", Json::Str(cash.len().to_string())),
        (
            "totals",
            Json::obj(vec![
                ("recognized_pv", amount_json(totals.recognized_pv())?),
                ("remeasurement_pv", amount_json(totals.remeasurement_pv())?),
                ("release_pv", amount_json(totals.release_pv())?),
                ("settlement_residual_pv", amount_json(totals.settlement_residual_pv())?),
                ("actual_cash", amount_json(&ExactMoney::from_money(totals.cash()))?),
                ("actual_cash_pv", amount_json(totals.cash_pv())?),
                ("open_liability_pv", amount_json(totals.open_liability_pv())?),
                ("accounted_pv", amount_json(&totals.accounted_pv().map_err(failure)?)?),
                ("reconciliation_residual", amount_json(&totals.reconciliation_residual().map_err(failure)?)?),
            ]),
        ),
        ("exposures", Json::Arr(exposures)),
        ("cash_flows", Json::Arr(cash)),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}

fn failure(error: UnitError) -> CliError {
    CliError::domain(error.refusal_code(), error.to_string())
}

fn instant(value: &Json, name: &str) -> Result<ConcreteTime, CliError> {
    let micros = i64::try_from(integer(value, name)?).map_err(|_| {
        CliError::domain(RefusalCode::TimeOverflow, format!("{name} exceeds signed i64 UTC microseconds"))
    })?;
    Ok(ConcreteTime::from_micros(micros))
}

fn discount(source: &Json, time_name: &str) -> Result<DatedDiscount, CliError> {
    DatedDiscount::new(
        instant(required(source, time_name)?, time_name)?,
        rational(required(source, "discount")?, "discount")?,
    )
    .map_err(failure)
}

pub(super) fn monetary_basis(source: &Json) -> Result<MonetaryBasis, CliError> {
    object(source, "money", &["currency", "nominal_year", "basis"])?;
    let currency = match text(required(source, "currency")?, "currency")? {
        "USD" => Currency::Usd,
        "CAD" => Currency::Cad,
        "MXN" => Currency::Mxn,
        "EUR" => Currency::Eur,
        "JPY" => Currency::Jpy,
        _ => return Err(CliError::usage("currency must be USD, CAD, MXN, EUR or JPY")),
    };
    let Json::Int(year) = required(source, "nominal_year")? else {
        return Err(CliError::usage("nominal_year must be an integer year from 1 through 9999"));
    };
    if !(1..=9999).contains(year) {
        return Err(CliError::usage("nominal_year must be an integer year from 1 through 9999"));
    }
    let price_basis = match text(required(source, "basis")?, "money.basis")? {
        "mill_net" => PriceBasis::MillNet,
        "fob_plant" => PriceBasis::FobPlant,
        "fob_port" => PriceBasis::FobPort,
        "delivered" => PriceBasis::Delivered,
        "net_of_freight" => PriceBasis::NetOfFreight,
        "landed" => PriceBasis::Landed,
        _ => return Err(CliError::usage("unknown monetary delivery basis")),
    };
    Ok(MonetaryBasis::new(currency, PriceYear::Nominal { year: *year as u16 }, price_basis))
}

fn alias(source: &Json) -> Result<&str, CliError> {
    let alias = text(required(source, "exposure")?, "exposure")?;
    if alias.is_empty()
        || alias.len() > 96
        || !alias.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
    {
        return Err(CliError::usage(
            "exposure aliases require 1-96 ASCII letters, digits, dots, underscores or hyphens",
        ));
    }
    Ok(alias)
}

fn component(source: &Json) -> Result<LossComponent, CliError> {
    if matches!(source, Json::Obj(_)) {
        object(source, "component", &["other"])?;
        return Ok(LossComponent::Other(hash(required(source, "other")?, "component.other")?));
    }
    match text(source, "component")? {
        "investigation" => Ok(LossComponent::Investigation),
        "remediation" => Ok(LossComponent::Remediation),
        "delay" => Ok(LossComponent::Delay),
        "warranty" => Ok(LossComponent::Warranty),
        "liquidated_damages" => Ok(LossComponent::LiquidatedDamages),
        "churn" => Ok(LossComponent::Churn),
        _ => Err(CliError::usage("unknown additive loss component")),
    }
}

fn economic_key(source: &Json) -> Result<ExposureKey, CliError> {
    let period = required(source, "period")?;
    object(period, "period", &["start_us", "end_us"])?;
    let party = required(source, "party")?;
    object(party, "party", &["kind", "id"])?;
    let party_id = hash(required(party, "id")?, "party.id")?;
    let party = match text(required(party, "kind")?, "party.kind")? {
        "party" => PartyOrProject::Party(party_id),
        "project" => PartyOrProject::Project(party_id),
        _ => return Err(CliError::usage("party.kind must be party or project")),
    };
    ExposureKey::new(
        hash(required(source, "subject")?, "subject")?,
        component(required(source, "component")?)?,
        instant(required(period, "start_us")?, "period.start_us")?,
        instant(required(period, "end_us")?, "period.end_us")?,
        party,
    )
    .map_err(failure)
}

fn valuation(source: &Json, name: &str, basis: &MonetaryBasis) -> Result<ExactMoney, CliError> {
    ExactMoney::from_major(rational(required(source, name)?, name)?, basis.clone()).map_err(failure)
}

fn apply(book: &mut ExposureBook, aliases: &mut BTreeMap<String, ExposureId>, source: &Json) -> Result<(), CliError> {
    let kind = text(required(source, "kind")?, "kind")?;
    let fields: &[&str] = match kind {
        "recognize" => &[
            "kind",
            "exposure",
            "at_us",
            "discount",
            "cause",
            "subject",
            "component",
            "period",
            "party",
            "value_major",
        ],
        "remeasure" => &["kind", "exposure", "at_us", "discount", "cause", "value_major"],
        "settle" => &["kind", "exposure", "at_us", "discount", "cause", "cash"],
        "partial_settle" => &["kind", "exposure", "at_us", "discount", "cause", "cash", "remaining_value_major"],
        "release" => &["kind", "exposure", "at_us", "discount", "cause"],
        _ => return Err(CliError::usage("event.kind must be recognize, remeasure, partial_settle, settle or release")),
    };
    object(source, "event", fields)?;
    let alias = alias(source)?;
    let dated = discount(source, "at_us")?;
    let cause = required(source, "cause")?;
    object(cause, "cause", &["id", "at_us"])?;
    let cause =
        DatedCause::new(hash(required(cause, "id")?, "cause.id")?, instant(required(cause, "at_us")?, "cause.at_us")?);
    let transition = if kind == "recognize" {
        if aliases.contains_key(alias) {
            return Err(CliError::domain(
                RefusalCode::ExposureDoubleCounted,
                "an exposure alias cannot be recognized twice",
            ));
        }
        ExposureTransition::Recognize {
            key: economic_key(source)?,
            value: valuation(source, "value_major", book.basis())?,
        }
    } else {
        let id = *aliases.get(alias).ok_or_else(|| {
            CliError::domain(RefusalCode::InfeasibleAction, format!("unknown exposure alias {alias:?}"))
        })?;
        match kind {
            "remeasure" => {
                ExposureTransition::Remeasure { exposure: id, value: valuation(source, "value_major", book.basis())? }
            }
            "release" => ExposureTransition::Release { exposure: id },
            "settle" | "partial_settle" => {
                let cash = array(required(source, "cash")?, "cash")?
                    .iter()
                    .map(|cash| payment(cash, id, book.basis()))
                    .collect::<Result<Vec<_>, _>>()?;
                if kind == "settle" {
                    ExposureTransition::Settle { exposure: id, cash }
                } else {
                    ExposureTransition::PartiallySettle {
                        exposure: id,
                        cash,
                        remaining_value: valuation(source, "remaining_value_major", book.basis())?,
                    }
                }
            }
            _ => return Err(CliError::usage("unsupported economic transition")),
        }
    };
    let id = book.apply(EconomicEvent::new(dated, cause, transition)).map_err(failure)?;
    if kind == "recognize" {
        aliases.insert(alias.to_owned(), id);
    }
    Ok(())
}

fn payment(source: &Json, exposure: ExposureId, basis: &MonetaryBasis) -> Result<CashFlow, CliError> {
    object(source, "cash", &["id", "class", "amount_major", "paid_at_us", "discount", "entity"])?;
    let class = match text(required(source, "class")?, "cash.class")? {
        "operating" => CashClass::Operating,
        "investing" => CashClass::Investing,
        "debt_financing" => CashClass::DebtFinancing,
        "owner_transfer" => CashClass::OwnerTransfer,
        "tax" => CashClass::Tax,
        _ => return Err(CliError::usage("unknown actual cash class")),
    };
    let amount = Money::from_major(
        rational(required(source, "amount_major")?, "amount_major")?,
        basis.currency(),
        basis.year().clone(),
        basis.price_basis(),
    )
    .map_err(failure)?;
    CashFlow::new(
        CashFlowId::new(hash(required(source, "id")?, "cash.id")?),
        class,
        amount,
        discount(source, "paid_at_us")?,
        hash(required(source, "entity")?, "cash.entity")?,
        exposure,
    )
    .map_err(failure)
}

pub(super) fn fraction(value: Rational) -> Json {
    Json::obj(vec![
        ("numerator", Json::Str(value.num().to_string())),
        ("denominator", Json::Str(value.den().to_string())),
    ])
}

pub(super) fn amount_json(amount: &ExactMoney) -> Result<Json, CliError> {
    // A valid PV in rational quanta must not fail merely because scaling a supplementary display
    // to major units needs a larger denominator. The authoritative quanta remain complete.
    let major = match amount.major() {
        Ok(value) => fraction(value),
        Err(error) if error.refusal_code() == RefusalCode::QuantityOverflow => Json::Null,
        Err(error) => return Err(failure(error)),
    };
    Ok(Json::obj(vec![("quanta", fraction(amount.quanta())), ("major", major)]))
}

pub(super) fn basis_json(basis: &MonetaryBasis) -> Json {
    let currency = match basis.currency() {
        Currency::Usd => "USD",
        Currency::Cad => "CAD",
        Currency::Mxn => "MXN",
        Currency::Eur => "EUR",
        Currency::Jpy => "JPY",
    };
    let year = match basis.year() {
        PriceYear::Nominal { year } => Json::Int(i128::from(*year)),
        _ => Json::Null,
    };
    let price_basis = match basis.price_basis() {
        PriceBasis::MillNet => "mill_net",
        PriceBasis::FobPlant => "fob_plant",
        PriceBasis::FobPort => "fob_port",
        PriceBasis::Delivered => "delivered",
        PriceBasis::NetOfFreight => "net_of_freight",
        PriceBasis::Landed => "landed",
    };
    Json::obj(vec![("currency", Json::str(currency)), ("nominal_year", year), ("basis", Json::str(price_basis))])
}

fn component_json(component: LossComponent) -> Json {
    Json::str(match component {
        LossComponent::Investigation => "investigation",
        LossComponent::Remediation => "remediation",
        LossComponent::Delay => "delay",
        LossComponent::Warranty => "warranty",
        LossComponent::LiquidatedDamages => "liquidated_damages",
        LossComponent::Churn => "churn",
        LossComponent::Other(id) => return Json::obj(vec![("other", Json::Str(id.to_hex()))]),
    })
}

fn key_json(key: &ExposureKey) -> Json {
    let (kind, party) = match key.party() {
        PartyOrProject::Party(id) => ("party", id),
        PartyOrProject::Project(id) => ("project", id),
    };
    Json::obj(vec![
        ("subject", Json::Str(key.subject().to_hex())),
        ("component", component_json(key.component())),
        (
            "period",
            Json::obj(vec![
                ("start_us", Json::Str(key.period().start().micros().to_string())),
                ("end_us", Json::Str(key.period().end().micros().to_string())),
            ]),
        ),
        ("party", Json::obj(vec![("kind", Json::str(kind)), ("id", Json::Str(party.to_hex()))])),
    ])
}

pub(super) fn exposure_json(alias: &str, exposure: &Exposure) -> Result<Json, CliError> {
    let state = match exposure.state() {
        ExposureState::Open => "Open",
        ExposureState::Settled => "Settled",
        ExposureState::Released => "Released",
    };
    Ok(Json::obj(vec![
        ("alias", Json::str(alias)),
        ("id", Json::Str(exposure.id().content_hash().to_hex())),
        ("key", key_json(exposure.key())),
        ("state", Json::str(state)),
        ("valuation_at_us", Json::Str(exposure.valued_at().at().micros().to_string())),
        ("discount", fraction(exposure.valued_at().factor())),
        ("value", amount_json(exposure.value())?),
        ("liability_pv", amount_json(exposure.liability_pv())?),
        ("history", Json::Arr(exposure.history().iter().map(posting_json).collect::<Result<Vec<_>, _>>()?)),
    ]))
}

fn posting_json(posting: &Posting) -> Result<Json, CliError> {
    let kind = match posting.kind() {
        PostingKind::Recognize => "recognize",
        PostingKind::Remeasure => "remeasure",
        PostingKind::Settle => "settle",
        PostingKind::PartiallySettle => "partial_settle",
        PostingKind::Release => "release",
    };
    Ok(Json::obj(vec![
        ("kind", Json::str(kind)),
        ("at_us", Json::Str(posting.dated().at().micros().to_string())),
        ("discount", fraction(posting.dated().factor())),
        (
            "cause",
            Json::obj(vec![
                ("id", Json::Str(posting.cause().id().to_hex())),
                ("at_us", Json::Str(posting.cause().at().micros().to_string())),
            ]),
        ),
        ("liability_before_pv", amount_json(posting.liability_before_pv())?),
        ("liability_after_pv", amount_json(posting.liability_after_pv())?),
        ("delta_pv", amount_json(posting.delta_pv())?),
        ("actual_cash_pv", amount_json(posting.cash_pv())?),
        ("cash_ids", Json::Arr(posting.cash_ids().iter().map(|id| Json::Str(id.content_hash().to_hex())).collect())),
    ]))
}

pub(super) fn cash_json(cash: &CashFlow) -> Result<Json, CliError> {
    let class = match cash.class() {
        CashClass::Operating => "operating",
        CashClass::Investing => "investing",
        CashClass::DebtFinancing => "debt_financing",
        CashClass::OwnerTransfer => "owner_transfer",
        CashClass::Tax => "tax",
    };
    Ok(Json::obj(vec![
        ("id", Json::Str(cash.id().content_hash().to_hex())),
        ("class", Json::str(class)),
        ("amount", amount_json(&ExactMoney::from_money(cash.amount()))?),
        ("paid_at_us", Json::Str(cash.paid().at().micros().to_string())),
        ("discount", fraction(cash.paid().factor())),
        ("entity", Json::Str(cash.entity().to_hex())),
        ("exposure", Json::Str(cash.exposure().content_hash().to_hex())),
    ]))
}
