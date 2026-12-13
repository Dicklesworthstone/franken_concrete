//! Offline semantic verification of a dedicated supplied-Sim economic stream.

use super::{hash_arg, usage};
use fconc_core::econ::{ExactMoney, ExposureState};
use fconc_core::gaterec::json::Json;
use fconc_core::money::{Currency, PriceBasis, PriceYear};
use fconc_ledger::economic::verify_store;
use fconc_ledger::journal::{CellId, Checkpoint};
use fconc_verify::VerifyError;

fn decimal(raw: &str, name: &str) -> Result<u64, VerifyError> {
    if raw.is_empty() || (raw.len() > 1 && raw.starts_with('0')) || !raw.bytes().all(|b| b.is_ascii_digit()) {
        return Err(usage(&format!("{name} must be a canonical u64 decimal integer")));
    }
    raw.parse().map_err(|_| usage(&format!("{name} exceeds u64")))
}

fn amount(value: &ExactMoney) -> Json {
    Json::obj(vec![
        ("numerator", Json::Str(value.quanta().num().to_string())),
        ("denominator", Json::Str(value.quanta().den().to_string())),
    ])
}

pub(super) fn verify(path: &str, segment: &str, rest: &[&str]) -> Result<Json, VerifyError> {
    let segment = hash_arg(segment)?;
    let expected = match rest {
        [] => None,
        ["--checkpoint", cell, seq, last, root] => Some(Checkpoint {
            cell: CellId::new(decimal(cell, "cell")?).ok_or_else(|| usage("cell must be nonzero"))?,
            seq: decimal(seq, "sequence")?,
            last: hash_arg(last)?,
            root: hash_arg(root)?,
        }),
        _ => return Err(usage("expected economic PATH SEGMENT [--checkpoint CELL SEQ LAST ROOT]")),
    };
    let (checkpoint, projection) = verify_store(path, segment, expected).map_err(|error| VerifyError {
        refusal: error.refusal(),
        exit: error.exit(),
        detail: error.to_string(),
    })?;
    let book = projection.book();
    let totals = book.totals();
    let map_domain =
        |error: fconc_core::units::UnitError| VerifyError::refused(error.refusal_code(), error.to_string());
    let currency = match book.basis().currency() {
        Currency::Usd => "USD",
        Currency::Cad => "CAD",
        Currency::Mxn => "MXN",
        Currency::Eur => "EUR",
        Currency::Jpy => "JPY",
    };
    let year = match book.basis().year() {
        PriceYear::Nominal { year } => {
            Json::obj(vec![("kind", Json::str("nominal")), ("year", Json::Int(i128::from(*year)))])
        }
        PriceYear::Real { base_year, deflator } => Json::obj(vec![
            ("kind", Json::str("real")),
            ("base_year", Json::Int(i128::from(*base_year))),
            ("deflator", Json::str(deflator)),
        ]),
        PriceYear::Unstated => Json::obj(vec![("kind", Json::str("unstated"))]),
    };
    let price_basis = match book.basis().price_basis() {
        PriceBasis::MillNet => "mill_net",
        PriceBasis::FobPlant => "fob_plant",
        PriceBasis::FobPort => "fob_port",
        PriceBasis::Delivered => "delivered",
        PriceBasis::NetOfFreight => "net_of_freight",
        PriceBasis::Landed => "landed",
    };
    let exposures = book
        .exposures()
        .map(|exposure| {
            Json::obj(vec![
                ("id", Json::Str(exposure.id().content_hash().to_hex())),
                (
                    "state",
                    Json::str(match exposure.state() {
                        ExposureState::Open => "Open",
                        ExposureState::Settled => "Settled",
                        ExposureState::Released => "Released",
                    }),
                ),
                ("valuation_quanta", amount(exposure.value())),
                ("liability_pv_quanta", amount(exposure.liability_pv())),
                ("posting_count", Json::Str(exposure.history().len().to_string())),
            ])
        })
        .collect();
    Ok(Json::obj(vec![
        ("verified", Json::Bool(true)),
        ("kind", Json::str("economic")),
        ("scope", Json::str("SuppliedSimEconomicHistory")),
        ("world", Json::str("Sim")),
        ("segment", Json::Str(segment.to_hex())),
        ("checkpoint_matched", Json::Bool(expected.is_some())),
        ("cell", Json::Str(checkpoint.cell.to_string())),
        ("seq", Json::Str(checkpoint.seq.to_string())),
        ("last", Json::Str(checkpoint.last.to_hex())),
        ("root", Json::Str(checkpoint.root.to_hex())),
        ("anchor_us", Json::Str(book.anchor().micros().to_string())),
        ("last_event_us", Json::Str(book.last_at().micros().to_string())),
        (
            "money",
            Json::obj(vec![
                ("currency", Json::str(currency)),
                ("price_year", year),
                ("basis", Json::str(price_basis)),
                ("quanta_per_major", Json::Str(book.basis().currency().quanta_per_major().to_string())),
            ]),
        ),
        ("event_count", Json::Str(projection.event_count().to_string())),
        ("cash_flow_count", Json::Str(book.cash_flows().count().to_string())),
        (
            "totals_quanta",
            Json::obj(vec![
                ("recognized_pv", amount(totals.recognized_pv())),
                ("remeasurement_pv", amount(totals.remeasurement_pv())),
                ("release_pv", amount(totals.release_pv())),
                ("settlement_residual_pv", amount(totals.settlement_residual_pv())),
                ("actual_cash", amount(&ExactMoney::from_money(totals.cash()))),
                ("actual_cash_pv", amount(totals.cash_pv())),
                ("open_liability_pv", amount(totals.open_liability_pv())),
                ("accounted_pv", amount(&totals.accounted_pv().map_err(map_domain)?)),
                ("reconciliation_residual", amount(&totals.reconciliation_residual().map_err(map_domain)?)),
            ]),
        ),
        ("exposures", Json::Arr(exposures)),
        (
            "limitation",
            Json::str(
                "Stored supplied-Sim operands were rechecked; source identities, principals and external checkpoint trust are not authenticated, and no sealer or operational authority is conferred.",
            ),
        ),
    ]))
}
