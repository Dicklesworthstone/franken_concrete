//! Persist a conserved Sim transfer, refuse carbon deletion, and rebuild the same inventory.
//! Usage: cargo run --locked -p fconc-ledger --example conserved_journal -- NEW_DIRECTORY

use fconc_core::blake3::hash_bytes;
use fconc_core::gaterec::json::Json;
use fconc_core::noclaim::NoClaimFlags;
use fconc_core::refusal::RefusalCode;
use fconc_core::units::Rational;
use fconc_core::units::balance::Element;
use fconc_ledger::conservation::persistence::{ConservedJournal, Error, Opening};
use fconc_ledger::conservation::{Species, Stock, StockKey, Transfer, Transition};
use fconc_ledger::durable::restore_verify;
use fconc_ledger::journal::{CellId, Principal};
use std::path::Path;
use std::process::ExitCode;

const MOLES: i128 = 10;

fn stock(compartment: &str, moles: i128) -> Stock {
    Stock { key: StockKey { compartment: compartment.into(), species: "CO2".into() }, moles: Rational::integer(moles) }
}

fn transfer(cause: &[u8], from: &str, to: &str, asserted_destination: i128) -> Transition {
    Transition {
        cause: hash_bytes(cause),
        flows: vec![],
        transfers: vec![Transfer {
            species: "CO2".into(),
            from: from.into(),
            to: to.into(),
            moles: Rational::integer(MOLES),
        }],
        reactions: vec![],
        closing: vec![stock(from, 0), stock(to, asserted_destination)],
        energy: vec![],
        deliveries: vec![],
        journals: vec![],
    }
}

fn demonstrate(path: &Path) -> Result<Json, Error> {
    let opening = Opening {
        species: vec![Species { id: "CO2".into(), atoms: [(Element::C, 1), (Element::O, 2)].into() }],
        reactions: vec![],
        inventory: vec![stock("Gas", MOLES)],
    };
    let author = Principal::Service(hash_bytes(b"conserved-example-service"));
    let segment = hash_bytes(b"conserved-example-plant");
    // This fresh example uses cell 1. Applications must allocate their own distinct namespace.
    let mut journal = ConservedJournal::create(path, CellId::MIN, segment, author, opening)?;
    let writer = journal.writer();

    // Capture transfers all CO2 and therefore all its carbon and oxygen to a new compartment.
    let capture = transfer(b"capture-event", "Gas", "Captured", MOLES);
    let published = journal.append(writer, author, &capture)?;
    let checkpoint = published.checkpoint;
    let inventory = journal.inventory()?;

    // This request moves ten moles but claims only nine survive. No plug adjustment is permitted.
    let impossible = transfer(b"storage-event", "Captured", "Stored", MOLES - 1);
    let refused = journal.append(writer, author, &impossible).expect_err("carbon deletion must refuse");
    assert_eq!(refused.refusal(), Some(RefusalCode::ConservationViolation));
    assert_eq!(journal.checkpoint()?, checkpoint);
    assert_eq!(journal.inventory()?, inventory);
    drop(journal);

    // Verify the independently retained checkpoint, including the absence of uncommitted files.
    // Then replay the typed domain from the committed canonical opening and transition bodies.
    restore_verify(path, checkpoint)?;
    let reopened = ConservedJournal::open(path, segment)?;
    assert_eq!(reopened.checkpoint()?, checkpoint);
    assert_eq!(reopened.inventory()?, inventory);
    assert_ne!(reopened.writer(), writer);

    Ok(Json::obj(vec![
        ("scope", Json::str("SuppliedSimConservation")),
        ("storage", Json::str("DurableLocal")),
        ("world", Json::str("Sim")),
        ("segment", Json::Str(segment.to_hex())),
        ("origin", Json::str("Synthetic")),
        ("evidence_class", Json::str("Assumed")),
        ("writes_performed", Json::Bool(true)),
        ("cell", Json::Str(checkpoint.cell.to_string())),
        ("seq", Json::Str(checkpoint.seq.to_string())),
        ("last", Json::Str(checkpoint.last.to_hex())),
        ("root", Json::Str(checkpoint.root.to_hex())),
        ("rejected_transition", Json::Str(RefusalCode::ConservationViolation.to_string())),
        ("rejection_preserved_checkpoint", Json::Bool(true)),
        ("reopened_inventory_matches", Json::Bool(true)),
        ("reopened_writer_changed", Json::Bool(true)),
        (
            "inventory",
            Json::Arr(
                inventory
                    .iter()
                    .map(|stock| {
                        Json::obj(vec![
                            ("compartment", Json::Str(stock.key.compartment.clone())),
                            ("species", Json::Str(stock.key.species.clone())),
                            ("unit", Json::str("mol")),
                            ("numerator", Json::Str(stock.moles.num().to_string())),
                            ("denominator", Json::Str(stock.moles.den().to_string())),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("no_claim", NoClaimFlags.to_json()),
    ]))
}

fn main() -> ExitCode {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    if arguments.len() != 1 {
        eprintln!("usage: conserved_journal NEW_DIRECTORY (parent must exist; an existing directory is refused)");
        return ExitCode::from(2);
    }
    match demonstrate(Path::new(&arguments[0])) {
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
