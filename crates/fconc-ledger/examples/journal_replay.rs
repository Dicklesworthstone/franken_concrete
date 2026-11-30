//! Append two synthetic delivery events, replay them in a separate store, then detect a damaged row.
use fconc_core::blake3::hash_bytes;
use fconc_core::refusal::RefusalCode;
use fconc_ledger::cas::Cas;
use fconc_ledger::journal::{CellId, Journal, Principal, Stream, WorldKind, replay};

fn main() {
    let mut journal = Journal::new(CellId::MIN);
    let writer = journal.writer();
    let author = Principal::Service(hash_bytes(b"example-dispatcher"));
    let stream = Stream { world: WorldKind::Sim, segment: hash_bytes(b"toy-plant") };
    journal.append(writer, author, stream, b"loaded").unwrap();
    let checkpoint = journal.append(writer, author, stream, b"delivered").unwrap();

    let mut imported = Cas::default();
    for (key, object) in journal.cas().objects() {
        imported.import(key, object).unwrap();
    }
    let rebuilt = replay(checkpoint, journal.rows(), &imported).unwrap();
    assert_eq!(&rebuilt, journal.projection());
    println!("replayed {} events, MMR {}", rebuilt.entries(stream).len(), checkpoint.root);

    let mut damaged = journal.rows().to_vec();
    *damaged[1].last_mut().unwrap() ^= 1;
    assert_eq!(replay(checkpoint, &damaged, &imported), Err(RefusalCode::DigestMismatch));
    println!("damaged chain refused");
}
