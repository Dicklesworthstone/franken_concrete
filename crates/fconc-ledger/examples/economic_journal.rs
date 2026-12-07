//! Preserve an exact Sim exposure lifecycle across restart and recover an original retry receipt.
//! Usage: cargo run --locked -p fconc-ledger --example economic_journal -- NEW_DIRECTORY

use fconc_core::blake3::{ContentHash, hash_bytes};
use fconc_core::econ::{
    CashClass, CashFlow, CashFlowId, DatedCause, DatedDiscount, EconomicEvent, ExactMoney, ExposureKey,
    ExposureTransition, LossComponent, MonetaryBasis, PartyOrProject,
};
use fconc_core::gaterec::json::Json;
use fconc_core::money::{Currency, PriceBasis, PriceYear};
use fconc_core::noclaim::NoClaimFlags;
use fconc_core::refusal::RefusalCode;
use fconc_core::time::ConcreteTime;
use fconc_core::units::Rational;
use fconc_ledger::economic::{EconomicJournal, Error, Event, Opening, verify_store};
use fconc_ledger::journal::{CellId, Principal};
use std::path::Path;
use std::process::ExitCode;

fn event(id: &[u8], at: i64, factor: Rational, transition: ExposureTransition) -> Result<Event, Error> {
    let at = ConcreteTime::from_micros(at);
    Ok(Event {
        id: hash_bytes(id),
        event: EconomicEvent::new(DatedDiscount::new(at, factor)?, DatedCause::new(hash_bytes(id), at), transition),
    })
}

fn key(subject: &[u8], component: LossComponent) -> Result<ExposureKey, Error> {
    Ok(ExposureKey::new(
        hash_bytes(subject),
        component,
        ConcreteTime::from_micros(0),
        ConcreteTime::from_micros(2_000_000),
        PartyOrProject::Project(hash_bytes(b"economic-example-project")),
    )?)
}

fn check(condition: bool) -> Result<(), Error> {
    if condition { Ok(()) } else { Err(RefusalCode::DigestMismatch.into()) }
}

fn amount(value: Rational) -> Json {
    Json::obj(vec![
        ("numerator", Json::Str(value.num().to_string())),
        ("denominator", Json::Str(value.den().to_string())),
    ])
}

fn demonstrate(path: &Path) -> Result<Json, Error> {
    let basis = MonetaryBasis::new(Currency::Usd, PriceYear::Nominal { year: 2026 }, PriceBasis::Delivered);
    let valued = |major| ExactMoney::from_major(Rational::integer(major), basis.clone());
    let author = Principal::Service(hash_bytes(b"economic-example-service"));
    // Fixed, supplied identities make this example reproducible; applications allocate their own cells.
    let segment = ContentHash([42; 32]);
    let opening = Opening { anchor: ConcreteTime::from_micros(0), basis: basis.clone() };
    let mut journal = EconomicJournal::create(path, CellId::MIN, segment, author, opening)?;
    let writer = journal.writer();
    let remediation = key(b"economic-example-placement", LossComponent::Remediation)?;
    let warranty = key(b"economic-example-placement", LossComponent::Warranty)?;
    let recognition = event(
        b"economic-example-recognize",
        0,
        Rational::ONE,
        ExposureTransition::Recognize { key: remediation.clone(), value: valued(100)? },
    )?;
    let initial = journal.append(writer, author, &recognition)?;
    journal.append(
        writer,
        author,
        &event(
            b"economic-example-warranty",
            0,
            Rational::ONE,
            ExposureTransition::Recognize { key: warranty, value: valued(25)? },
        )?,
    )?;
    journal.append(
        writer,
        author,
        &event(
            b"economic-example-remeasure",
            100,
            Rational::ONE,
            ExposureTransition::Remeasure { exposure: remediation.id(), value: valued(150)? },
        )?,
    )?;
    let factor = Rational::new(10, 11)?;
    let cash = CashFlow::new(
        CashFlowId::new(hash_bytes(b"economic-example-payment")),
        CashClass::Operating,
        basis.money(200 * Currency::Usd.quanta_per_major()),
        DatedDiscount::new(ConcreteTime::from_micros(1_000_000), factor)?,
        hash_bytes(b"economic-example-entity"),
        remediation.id(),
    )?;
    let settlement = event(
        b"economic-example-settle",
        1_000_000,
        factor,
        ExposureTransition::Settle { exposure: remediation.id(), cash: vec![cash] },
    )?;
    let settled = journal.append(writer, author, &settlement)?;
    let checkpoint = journal.checkpoint()?;
    let book = journal.book()?.clone();

    // A new operation identity cannot recognize the same loss for a second time.
    let duplicate = event(
        b"economic-example-duplicate-loss",
        1_000_000,
        factor,
        ExposureTransition::Recognize { key: remediation, value: valued(200)? },
    )?;
    check(
        journal.append(writer, author, &duplicate).err().and_then(|e| e.refusal())
            == Some(RefusalCode::ExposureDoubleCounted),
    )?;
    check(journal.checkpoint()? == checkpoint && journal.book()? == &book)?;
    drop(journal);

    let (_, independent) = verify_store(path, segment, Some(checkpoint))?;
    check(independent.book() == &book)?;
    let mut reopened = EconomicJournal::open(path, segment)?;
    check(reopened.writer() != writer)?;
    check(reopened.append(reopened.writer(), author, &recognition)? == initial)?;
    check(reopened.append(reopened.writer(), author, &settlement)? == settled)?;
    check(reopened.checkpoint()? == checkpoint && reopened.book()? == &book)?;
    check(book.totals().cash_pv().major()? == Rational::new(2000, 11)?)?;
    check(book.totals().open_liability_pv().major()? == Rational::integer(25))?;

    Ok(Json::obj(vec![
        ("scope", Json::str("SuppliedSimEconomicHistory")),
        ("world", Json::str("Sim")),
        ("origin", Json::str("Synthetic")),
        ("evidence_class", Json::str("Assumed")),
        ("segment", Json::Str(segment.to_hex())),
        ("cell", Json::Str(checkpoint.cell.to_string())),
        ("seq", Json::Str(checkpoint.seq.to_string())),
        ("last", Json::Str(checkpoint.last.to_hex())),
        ("root", Json::Str(checkpoint.root.to_hex())),
        ("events", Json::Str(reopened.event_count()?.to_string())),
        ("cash_pv_usd", amount(book.totals().cash_pv().major()?)),
        ("open_liability_usd", amount(book.totals().open_liability_pv().major()?)),
        ("accounted_pv_usd", amount(book.totals().accounted_pv()?.major()?)),
        ("reconciliation_residual_quanta", amount(book.totals().reconciliation_residual()?.quanta())),
        ("duplicate_loss_refused", Json::Str(RefusalCode::ExposureDoubleCounted.to_string())),
        ("reopened_book_matches", Json::Bool(true)),
        ("exact_retries_recovered_original_receipts", Json::Bool(true)),
        ("no_claim", NoClaimFlags.to_json()),
    ]))
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 1 {
        eprintln!("usage: economic_journal NEW_DIRECTORY (parent must exist; existing paths are refused)");
        return ExitCode::from(2);
    }
    match demonstrate(Path::new(&args[0])) {
        Ok(result) => {
            println!("{}", result.encode());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(error.exit())
        }
    }
}
